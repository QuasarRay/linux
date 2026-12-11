"""Read the x86-64 ELF records used by the Linux link-evidence checks."""
import argparse
from collections import defaultdict
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import struct
import sys


class EvidenceError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise EvidenceError(message)


@dataclass(frozen=True)
class Symbol:
    name: str
    binding: int
    kind: int
    section: int
    value: int
    size: int


@dataclass(frozen=True)
class Section:
    name_index: int
    kind: int
    flags: int
    address: int
    offset: int
    size: int
    link: int
    info: int
    alignment: int
    entry_size: int


def string_at(strings, start):
    end = strings.find(b"\0", start)
    require(0 <= start <= end, "invalid ELF string table offset")
    return strings[start:end].decode("utf-8", errors="surrogateescape")


class Elf:
    def __init__(self, path, expected_type):
        self.path = path
        self.data = Path(path).read_bytes()
        header = struct.unpack_from("<16sHHIQQQIHHHHHH", self.data)
        require(header[0][:7] == b"\x7fELF\x02\x01\x01" and header[2] == 62,
                f"{path}: expected little-endian x86-64 ELF")
        require(header[1] == expected_type, f"{path}: unexpected ELF type {header[1]}")
        start, entry_size, count, names = header[6], header[11], header[12], header[13]
        require(entry_size == 64 and 0 < names < count and start + count * 64 <= len(self.data),
                f"{path}: invalid or unsupported ELF section table")
        self.sections = [Section(*struct.unpack_from("<IIQQQQIIQQ", self.data, start + i * 64))
                         for i in range(count)]
        names_data = self.section_data(names)
        self.section_names = [string_at(names_data, s.name_index) for s in self.sections]
        self.symbols = defaultdict(list)
        self.section_symbols = defaultdict(list)
        self.tables = {}
        for idx, section in enumerate(self.sections):
            if section.kind != 2:  # SHT_SYMTAB
                continue
            require(section.entry_size == 24, f"{path}: invalid symbol entry size")
            strings = self.section_data(section.link)
            symbols = []
            for name, info, _, sec, value, size in struct.iter_unpack("<IBBHQQ", self.section_data(idx)):
                sym = Symbol(string_at(strings, name), info >> 4, info & 15, sec, value, size)
                symbols.append(sym)
                if sym.name and sec:
                    self.symbols[sym.name].append(sym)
                    self.section_symbols[sec].append(sym)
            self.tables[idx] = symbols

    def section_data(self, index):
        section = self.sections[index]
        require(section.kind != 8 and section.offset + section.size <= len(self.data),
                f"{self.path}: expected file-backed section {index}")
        return self.data[section.offset:section.offset + section.size]

    def extent(self, name, kind):
        choices = [s for s in self.symbols.get(name, ()) if s.kind == kind]
        require(len(choices) == 1, f"{self.path}: expected one symbol {name} with type {kind}, got {len(choices)}")
        symbol = choices[0]
        section = self.sections[symbol.section]
        start = symbol.value - section.address
        require(symbol.size > 0 and section.kind == 1 and 0 <= start <= section.size - symbol.size
                and section.offset + section.size <= len(self.data), f"{self.path}: invalid extent for {name}")
        offset = section.offset + start
        return symbol, start, bytearray(self.data[offset:offset + symbol.size])

    def relocations(self, target_section):
        for i, section in enumerate(self.sections):
            if section.info != target_section or section.kind not in (4, 9):
                continue
            require(section.kind == 4 and section.entry_size == 24 and section.link in self.tables,
                    f"{self.path}: invalid or unsupported relocation table {i}")
            table = self.tables[section.link]
            for offset, info, addend in struct.iter_unpack("<QQq", self.section_data(i)):
                yield offset, info & 0xFFFFFFFF, table[info >> 32], addend

    def named_target(self, target, addend, pc_bias):
        """Recover a symbol anchor for a section-relative reference when unambiguous."""
        if target.kind != 3:  # STT_SECTION
            return target, addend
        destination = target.value + addend + pc_bias
        candidates = [s for s in self.section_symbols[target.section] if s.kind in (1, 2)
                      and s.value <= destination < s.value + s.size]
        if len(candidates) == 1:
            anchor = candidates[0]
            return anchor, target.value + addend - anchor.value
        return target, addend

    def address(self, name, binding):
        candidates = [s.value for s in self.symbols.get(name, ())
                      if bool(s.binding) == bool(binding)]
        return candidates[0] if len(set(candidates)) == 1 and candidates else None


# psABI R_X86_64_* types supported in the verifier's ET_REL inputs.
WIDTHS = {1: 8, 2: 4, 4: 4, 9: 4, 10: 4, 11: 4, 24: 8, 41: 4, 42: 4}
PC_RELATIVE = {2, 4, 24}
GOT_RELATIVE = {9, 41, 42}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify_extent(obj, image, name, kind):
    source, start, body = obj.extent(name, kind)
    linked, _, final = image.extent(name, kind)
    require(len(body) == len(final), f"{name}: object/image size differs in {image.path}")
    row = {"size": len(body), "object_sha256": digest(body), "image_sha256": digest(final),
           "relocations": []}
    end = 0
    relocs = sorted(obj.relocations(source.section), key=lambda r: r[0])
    for offset, reloc, target, addend in relocs:
        relative = offset - start
        if not 0 <= relative < len(body):
            if relative < 0 and reloc in WIDTHS and relative + WIDTHS[reloc] > 0:
                raise EvidenceError(f"{name}: relocation crosses the start of the symbol")
            continue
        require(reloc in WIDTHS, f"{name}+{relative:#x}: unsupported x86-64 relocation {reloc}")
        require(kind != 1 or reloc == 1, f"{name}: expected an absolute 64-bit initializer pointer")
        width = WIDTHS[reloc]
        require(end <= relative and relative + width <= len(body), f"{name}: overlapping or out-of-range relocation")
        end = relative + width
        anchor, delta = obj.named_target(target, addend, 4 if reloc in PC_RELATIVE | GOT_RELATIVE else 0)
        anchor_name = anchor.name if anchor.kind != 3 else ""
        record = {"offset": relative, "type": reloc, "target": target.name or obj.section_names[target.section],
                  "addend": addend, "anchor": anchor_name, "anchor_addend": delta,
                  "binding": anchor.binding}
        row["relocations"].append(record)
        address = image.address(anchor_name, anchor.binding) if anchor_name else None
        place = linked.value + relative
        operand = int.from_bytes(final[relative:end], "little")
        record["operand_hex"] = hex(operand)
        # A GOTPCRELX mov can relax to a direct rip-relative lea. Check both the
        # exact opcode/ModRM pattern and the resulting direct address.
        relaxed_lea = (reloc in (41, 42) and relative >= 2 and body[relative-2] == 0x8b
                       and final[relative-2] == 0x8d and body[relative-1] == final[relative-1]
                       and body[relative-1] & 0xc7 == 0x05)
        if address is None:
            record.update(status="unresolved", reason="no unique named target in image")
        elif reloc in GOT_RELATIVE and not relaxed_lea:
            record.update(status="unresolved", reason="GOT entry or linker relaxation requires separate evidence")
        else:
            value = address + delta
            if reloc in PC_RELATIVE or relaxed_lea:
                value -= place
            expected = value % (1 << (width * 8))
            require(operand == expected,
                    f"{name}+{relative:#x}: operand {operand:#x}, expected {expected:#x} for {anchor_name}{delta:+}")
            record["status"] = "checked"
            if relaxed_lea:
                record["relaxation"] = "GOTPCRELX mov-to-lea"
                final[relative-2] = body[relative-2]
        body[relative:end] = final[relative:end] = bytes(width)
    require(body == final, f"{name}: bytes outside verified relocation fields differ in {image.path}")
    row["normalized_sha256"] = digest(body)
    return row


def evidence_cli(description, symbol_kind, complete):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--json", type=Path)
    for arg in ("native_object", "staged_object", "native_elf", "mixed_elf"):
        parser.add_argument(arg)
    if symbol_kind == 2:
        parser.add_argument("symbols", nargs="+")
    args = parser.parse_args()
    report = {"schema": 1, "status": "incomplete", "symbols": []}
    try:
        native_obj, staged = Elf(args.native_object, 1), Elf(args.staged_object, 1)
        native, mixed = Elf(args.native_elf, 2), Elf(args.mixed_elf, 2)
        names = args.symbols if symbol_kind == 2 else ("init_task", "init_task_exec_state")
        for name in names:
            row = {"name": name, "native": verify_extent(native_obj, native, name, symbol_kind),
                   "mixed": verify_extent(staged, mixed, name, symbol_kind)}
            complete(row, native, mixed)
            report["symbols"].append(row)
            records = row["native"]["relocations"] + row["mixed"]["relocations"]
            checked = sum(r["status"] == "checked" for r in records)
            print(f"{name}: {row['classification']}, checked {checked}/{len(records)} final operands")
        report["status"] = "passed"
    except (OSError, ValueError, IndexError, struct.error) as error:
        report.update(status="failed", error=str(error))
        print(f"Link evidence failed: {error}", file=sys.stderr)
    if args.json:
        args.json.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    return 0 if report["status"] == "passed" else 1


def classify_function(row, native, mixed):
    same = row["native"]["normalized_sha256"] == row["mixed"]["normalized_sha256"]
    row["classification"] = "coincident-normalized-body" if same else "distinct-normalized-body"


def function_cli():
    return evidence_cli("Verify linked function bytes and relocations on x86-64", 2, classify_function)
