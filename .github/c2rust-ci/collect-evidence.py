#!/usr/bin/env python3
"""Extract reviewable evidence from the original build and guest tools."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import shlex
import subprocess
import tempfile


ABI_LINTS = {
    "improper_ctypes", "improper_ctypes_definitions", "unpredictable_function_pointer_comparisons",
    "invalid_value", "clashing_extern_declarations", "invalid_reference_casting",
}


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


def rustc(raw, report, human):
    diagnostics = []
    rendered = []
    for line in raw.read_text(errors="replace").splitlines():
        try:
            data = json.loads(line)
        except json.JSONDecodeError:
            rendered.append(line + "\n")
            continue
        if not isinstance(data, dict) or data.get("$message_type") != "diagnostic":
            continue
        code = (data.get("code") or {}).get("code")
        if data.get("rendered"):
            rendered.append(data["rendered"])
        if data["level"] not in {"warning", "error", "failure-note"} or not data["spans"]:
            continue
        spans = [
            {"file": span["file_name"], "line": span["line_start"], "column": span["column_start"]}
            for span in data["spans"] if span["is_primary"]
        ]
        diagnostics.append({"level": data["level"], "code": code, "message": data["message"],
                            "primary_spans": spans, "requires_abi_review": code in ABI_LINTS})
    human.write_text("".join(rendered))
    write_json(report, {
        "warning_count": sum(d["level"] == "warning" for d in diagnostics),
        "error_count": sum(d["level"] == "error" for d in diagnostics),
        "review_count": sum(d["requires_abi_review"] for d in diagnostics),
        "by_code": dict(Counter(d["code"] or "unclassified" for d in diagnostics)),
        "diagnostics": diagnostics,
    })


def decode_blocks(blocks):
    standalone = re.compile(r"^\s*([0-9a-f]+):\s+(?:[0-9a-f]{2}\s+)+([a-z][a-z0-9.]*)", re.I)
    with tempfile.TemporaryDirectory(prefix="c2rust-qemu-") as directory:
        paths = {}
        for number, (address, machine_code) in enumerate(blocks):
            path = Path(directory) / f"{number}.bin"
            path.write_bytes(machine_code)
            paths[str(path)] = address
        names = list(paths)
        for offset in range(0, len(names), 128):
            decoded = subprocess.check_output(
                ["objdump", "-D", "-w", "-b", "binary", "-m", "i386:x86-64", *names[offset:offset + 128]],
                text=True,
            )
            base = None
            for line in decoded.splitlines():
                if ": " in line and "file format binary" in line:
                    base = paths[line.split(":", 1)[0]]
                elif base is not None and (instruction := standalone.match(line)):
                    yield base + int(instruction[1], 16), instruction[2].lower()


def instructions(ranges, trace, report):
    entry = re.compile(r"^\s*(0x[0-9a-f]+):\s*(.*)", re.I)
    asm = re.compile(r"^(?:[0-9a-f]{2}\s+)+([a-z][a-z0-9.]*)", re.I)
    raw = re.compile(r"^OBJD-T:\s*((?:[0-9a-f]{2})+)\s*$", re.I)
    addresses = set()
    textual = set()
    blocks = set()
    base = None
    symbols = json.loads(ranges.read_text())
    starts = [int(item["start"], 16) for item in symbols]
    with trace.open(errors="replace") as stream:
        for line in stream:
            if found := entry.match(line):
                base = int(found[1], 16)
                addresses.add(base)
                if instruction := asm.match(found[2]):
                    textual.add((base, instruction[1].lower()))
            elif base is not None and (block := raw.match(line)):
                blocks.add((base, bytes.fromhex(block[1])))
    decoded = textual | set(decode_blocks(sorted(blocks))) if blocks else textual
    decoded_addresses = {address for address, _ in decoded}
    for item, start in zip(symbols, starts):
        end = start + item["size"]
        counts = Counter(mnemonic.rstrip("ql") for address, mnemonic in decoded if start <= address < end)
        item.update(unique_addresses=sum(start <= address < end for address in decoded_addresses),
                    entry_seen=start in addresses or start in decoded_addresses,
                    mulx=counts["mulx"], adcx_adox=counts["adcx"] + counts["adox"])
    trace_format = ("qemu-raw-blocks" if blocks else "qemu-disassembly" if textual
                    else "empty" if trace.stat().st_size == 0 else "unrecognized")
    write_json(report, {"observer": "qemu_tcg_in_asm", "trace_format": trace_format,
                        "raw_block_count": len(blocks), "symbols": symbols})
    if trace_format == "unrecognized" or (blocks and not decoded):
        raise ValueError(f"{trace}: no supported QEMU instruction encoding could be decoded")


def isa_symbols(object_path, output):
    disassembly = subprocess.check_output(["objdump", "-dw", "--no-show-raw-insn", object_path], text=True)
    symbol_header = re.compile(r"^[0-9a-f]+ <([^>]+)>:$")
    target_instruction = re.compile(r"^\s*[0-9a-f]+:\s+(?:mulx|adcx|adox)[ql]?\b")
    current = None
    names = set()
    for line in disassembly.splitlines():
        if match := symbol_header.match(line):
            current = match[1]
        elif current and target_instruction.match(line):
            names.add(current)
    write_json(output, sorted(names))


def compile_command(database, source, output):
    source = source.resolve()
    rows = json.loads(database.read_text())
    selected = [row for row in rows if (Path(row["directory"]) / row["file"]).resolve() == source]
    if len(selected) != 1:
        raise ValueError(f"{source}: expected exactly one original compilation command, found {len(selected)}")
    write_json(output, selected)


def cargo_artifacts(raw, output):
    libraries = set()
    executables = {}
    with raw.open(errors="replace") as stream:
        for line in stream:
            if not line.startswith("{"):
                continue
            entry = json.loads(line)
            if entry.get("reason") != "compiler-artifact":
                continue
            target = entry["target"]
            if target["name"] == "c2rust_bitfields_derive" and "proc-macro" in target["kind"]:
                libraries.update(name for name in entry["filenames"] if name.endswith(".so"))
            if target["name"] in ("c2rust", "c2rust-transpile") and entry["executable"]:
                executables[target["name"]] = entry["executable"]
    if len(libraries) != 1 or len(executables) != 2:
        raise ValueError(f"expected one bitfield proc macro and two compiler binaries, got {libraries}, {executables}")
    proc_macro, = libraries
    for path in [proc_macro, *executables.values()]:
        if not Path(path).is_file():
            raise ValueError(f"Cargo reported missing artifact {path}")
    write_json(output, {"bitfields_proc_macro": proc_macro, "executables": executables})


def archive_input(saved_command, member, expected, output):
    build = saved_command.resolve().parent
    linker = next(line for line in saved_command.read_text().splitlines() if line.startswith("savedcmd_vmlinux.o :="))
    command = linker.split(":=", 1)[1].split(";", 1)[0]
    archives = [build / arg for arg in shlex.split(command) if arg.endswith(".a")]
    matches = []
    wanted = (build / member).resolve()
    for archive in archives:
        names = subprocess.check_output(["ar", "t", archive], text=True, cwd=build).splitlines()
        for name in names:
            if (build / name).resolve() == wanted or (archive.parent / name).resolve() == wanted:
                matches.append((archive, name))
    if len(matches) != 1:
        raise ValueError(f"{saved_command}: expected one {member} archive member, found {len(matches)}")
    archive, name = matches[0]
    contents = subprocess.check_output(["ar", "pP", archive, name], cwd=build)
    observed = hashlib.sha256(contents).hexdigest()
    expected_hash = hashlib.sha256(expected.read_bytes()).hexdigest()
    write_json(output, {"archive": str(archive.relative_to(build)), "member": str(member), "sha256": observed,
                        "expected_sha256": expected_hash, "matches_staged_object": observed == expected_hash,
                        "link_archives": [str(path.relative_to(build)) for path in archives]})
    if observed != expected_hash:
        raise ValueError(f"{archive}: {member} differs from {expected}")


def configuration_delta(requested, effective, output):
    def options(path):
        values = {}
        for line in path.read_text().splitlines():
            if line.startswith("CONFIG_"):
                name, value = line.split("=", 1)
                values[name] = value
            elif line.startswith("# CONFIG_") and line.endswith(" is not set"):
                values[line.removeprefix("# ").removesuffix(" is not set")] = "n"
        return values

    base, actual = options(requested), options(effective)
    write_json(output, [
        {"option": name, "requested": base.get(name), "effective": actual.get(name)}
        for name in sorted(base.keys() | actual.keys()) if base.get(name) != actual.get(name)
    ])


def export_pin(root, pin, output):
    git = ["git", "-C", root]
    revision = str(pin)
    if not re.fullmatch(r"[a-f0-9]{40}", revision):
        raise ValueError(f"expected a Linux commit SHA, got {revision}")
    difference = subprocess.check_output(git + [
        "rev-list", "--objects", revision + "^{tree}", "^HEAD^{tree}",
    ])
    object_ids = [revision.encode("ascii")] + [line.split(b" ", 1)[0] for line in difference.splitlines()]
    with output.open("wb") as stream:
        subprocess.run(git + ["pack-objects", "--stdout"], input=b"\n".join(object_ids) + b"\n",
                       stdout=stream, check=True)
    print(f"Packed {len(object_ids)} Linux pin objects ({output.stat().st_size} bytes)")


def import_pin(root, pin, pack):
    git = ["git", "-C", root]
    revision = str(pin)
    if not re.fullmatch(r"[a-f0-9]{40}", revision):
        raise ValueError(f"expected a Linux commit SHA, got {revision}")
    with pack.open("rb") as stream:
        subprocess.run(git + ["index-pack", "--stdin"], stdin=stream, check=True)
    subprocess.run(git + ["cat-file", "-e", revision + "^{commit}"], check=True)


def inventory(root, catalog_path, output):
    catalog = json.loads(catalog_path.read_text())
    ids = set()
    for profile in catalog:
        identifier = profile["id"]
        if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", identifier) or identifier in ids:
            raise ValueError(f"invalid or repeated profile ID: {identifier}")
        ids.add(identifier)
        if profile["expected_cases"] < 1 or not re.fullmatch(r"[A-Za-z0-9_-]+", profile["filter"]):
            raise ValueError(f"{identifier}: missing focused test contract")
        if profile["named_imports"] and not profile["symbols"]:
            raise ValueError(f"{identifier}: named imports require symbols")
        for key in ("unit", "test", "extra_test"):
            source = profile[key]
            if source and (not re.fullmatch(r"(?:(?:[\w-]+)/)+[\w-]+", source, re.ASCII)
                           or not (root / f"{source}.c").is_file()):
                raise ValueError(f"{identifier}: no original source for {key} {source}")
        if not (catalog_path.parent / "configs" / f"{profile['config']}.config").is_file():
            raise ValueError(f"{identifier}: missing Kconfig seed")
    if not ids:
        raise ValueError("the catalog contains no validation profiles")

    targets = sorted(set(re.findall(
        r"^\s*TARGETS\s*\+=\s*([^\s#]+)", (root / "tools/testing/selftests/Makefile").read_text(), re.M)))
    selected = {profile["userspace_selftest"] for profile in catalog if profile["userspace_selftest"]}
    if selected - set(targets):
        raise ValueError(f"unknown userspace selftest targets: {sorted(selected - set(targets))}")

    found = subprocess.run(
        ["git", "-C", root, "grep", "-l", "-z", "-E",
         r"^[[:space:]]*kunit_test(_init_section)?_suites?[[:space:]]*\(", "HEAD", "--", "*.c",
         ":(exclude)tools", ":(exclude)samples", ":(exclude)vendor", ":(exclude).github"],
        text=True, capture_output=True, check=True,
    )
    registrations = [name.removeprefix("HEAD:") for name in found.stdout.split("\0") if name]
    write_json(output, {
        "profiles": catalog,
        "kselftest": [{"target": name, "selection": "configured" if name in selected else "unselected"}
                      for name in targets],
        "kunit_explicit_registration_files": sorted(registrations),
        "kunit_excluded_roots": ["tools", "samples", "vendor", ".github"],
        "production_units": sorted({profile["unit"] + ".c" for profile in catalog}),
    })


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    implementations = {
        "rustc": (rustc, ("raw", "report", "human")),
        "instructions": (instructions, ("ranges", "trace", "report")),
        "isa-symbols": (isa_symbols, ("object_path", "output")),
        "compile-command": (compile_command, ("database", "source", "output")),
        "cargo-artifacts": (cargo_artifacts, ("raw", "output")),
        "archive-input": (archive_input, ("saved_command", "member", "expected", "output")),
        "configuration-delta": (configuration_delta, ("requested", "effective", "output")),
        "export-pin": (export_pin, ("root", "pin", "output")),
        "import-pin": (import_pin, ("root", "pin", "pack")),
        "inventory": (inventory, ("root", "catalog_path", "output")),
    }
    for name, (_, arguments) in implementations.items():
        sub = commands.add_parser(name)
        for argument in arguments:
            sub.add_argument(argument, type=Path)
    args = parser.parse_args()
    command, arguments = implementations[args.command]
    try:
        command(*(getattr(args, name) for name in arguments))
    except (OSError, ValueError, KeyError, StopIteration, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{args.command}: {error}\n")


if __name__ == "__main__":
    main()
