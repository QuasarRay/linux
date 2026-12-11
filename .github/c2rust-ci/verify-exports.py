#!/usr/bin/env python3
"""Compare Linux x86-64 kernel export tuples directly in native and staged ELF objects."""
import argparse
import struct
import sys
from link_elf import Elf, require


def metadata(path):
    elf = Elf(path, 1)
    indices = [i for i, name in enumerate(elf.section_names) if name == ".export_symbol"]
    if not indices:
        return {}
    require(len(indices) == 1, f"{path}: duplicate export sections")
    index = indices[0]
    require(elf.sections[index].kind == 1, f"{path}: invalid export section type")
    raw = elf.section_data(index)
    exports = {}
    start = 0
    for offset, kind, symbol, addend in sorted(elf.relocations(index), key=lambda r: r[0]):
        require(kind == 1 and addend == 0 and symbol.name,
                f"{path}: unsupported export relocation at {offset:#x}")
        require(start <= offset and offset + 8 <= len(raw), f"{path}: invalid export extent")
        fields = raw[start:offset].split(b"\0", 2)
        require(len(fields) == 3 and not any(fields[2]), f"{path}: malformed export strings")
        require(symbol.name not in exports, f"{path}: duplicate export {symbol.name}")
        exports[symbol.name] = (fields[0], fields[1])
        start = offset + 8
    require(start == len(raw), f"{path}: export section contains unaccounted bytes")
    return exports


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--objects", nargs=2, required=True, metavar=("NATIVE_OBJECT", "STAGED_OBJECT"))
    parser.add_argument("--require", nargs="+", default=[])
    args = parser.parse_args()
    try:
        native, staged = map(metadata, args.objects)
        missing = sorted(native.keys() - staged.keys())
        extra = sorted(staged.keys() - native.keys())
        changed = sorted(name for name in native.keys() & staged.keys() if native[name] != staged[name])
        require(native == staged, f"export mismatch: missing={missing}, extra={extra}, metadata changed={changed}")
        required_missing = sorted(set(args.require) - native.keys())
        require(not required_missing, f"missing required exports: {required_missing}")
        print(f"Matched {len(native)} export tuples: " + ", ".join(sorted(native)))
        return 0
    except (OSError, ValueError, IndexError, struct.error) as error:
        print(f"Export evidence failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
