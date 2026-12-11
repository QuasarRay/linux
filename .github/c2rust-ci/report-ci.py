#!/usr/bin/env python3
"""Write local and Actions summaries and verify evidence before accepting CI."""

import argparse
from collections import Counter
from html import escape
import json
import os
from pathlib import Path


def load(path):
    return json.loads(path.read_text())


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")


def optional(path):
    try:
        return load(path)
    except (OSError, ValueError):
        return {}


def inline(value):
    return f"<code>{escape(str(value)).replace('|', '&#124;').replace(chr(10), ' ')}</code>"


def show(markdown, path, github=False):
    text = "\n".join(markdown) + "\n"
    path.write_text(text)
    if github and (summary := os.environ.get("GITHUB_STEP_SUMMARY")):
        with Path(summary).open("a") as stream:
            stream.write(text)


def trace_events(directory):
    trace = directory / "trace.jsonl"
    if not trace.is_file():
        return []
    events = []
    for line in trace.read_text().splitlines():
        try:
            events.append(json.loads(line))
        except ValueError:
            break
    return events


def summarize(directory, result=None, github=False, artifact=None):
    result = result or optional(directory / "result.json")
    context = result.get("context", {})
    markdown = [f"## {escape(result.get('name', 'Linux validation'))}",
                "", f"**{escape(result.get('status', 'interrupted')).upper()}** at "
                f"{inline(result.get('phase') or 'initialization')}"]
    if result.get("error"):
        markdown += ["", inline(result["error"][:1000])]
    if artifact:
        markdown += ["", f"Download {inline(artifact)} from this run's Artifacts section for the complete trace."]
    if context.get("rust_version"):
        markdown += ["", f"Rust and Cargo toolchain {inline(context['rust_version'])}"]
    if context.get("compiler_sha256"):
        markdown += ["", f"Compiler SHA-256 {inline(context['compiler_sha256'])}"]
    if result.get("missing"):
        markdown += ["", "**Required evidence missing or inconsistent**",
                     *[f"- {inline(name)}" for name in result["missing"]]]

    events = trace_events(directory)
    if events:
        markdown += ["", "### Recorded phases", "", "| Phase | Result | Seconds |",
                     "| --- | --- | ---: |"]
        end = {event["phase"]: event["data"] for event in events if event["event"] == "phase_finished"}
        for event in events:
            if event["event"] == "phase_started":
                phase = event["phase"]
                data = end.get(phase, {})
                duration = f"{data['duration_ms'] / 1000:.2f}" if data else "—"
                markdown.append(f"| {inline(phase)} | {data.get('status', 'interrupted')} | {duration} |")

    diagnostics = optional(directory / "rustc-diagnostics.json")
    if diagnostics:
        markdown += ["", "### Replacement Rust diagnostics", "",
                     f"{diagnostics['warning_count']} warnings, {diagnostics['error_count']} errors, "
                     f"{diagnostics['review_count']} ABI or function-identity diagnostics to review.",
                     "", "Open `rustc-diagnostics.json` for source spans and `rustc.log` for rendered diagnostics."]
    policy = optional(directory / "generated-toolchain.json")
    if policy:
        markdown += ["", "### Generated project toolchain", "",
                     f"Emitted declaration {inline(policy.get('declared_channel'))}",
                     "", f"Selected stable toolchain {inline(policy['selected'])}",
                     "", f"Stable Cargo check without bootstrap {inline(policy.get('stable_cargo_check', 'pending'))}",
                     "", f"Cargo build with fixture bootstrap settings {inline(policy.get('cargo_build', 'pending'))}",
                     "", f"Original C caller {inline(policy.get('c_caller', 'pending'))}"]
    guests = sorted(directory.glob("*-kunit.json")) + sorted(directory.glob("*-sysctl-userspace.json"))
    if guests:
        markdown += ["", "### Guest results", "", "| Guest | Result | Passed | Skipped |",
                     "| --- | --- | ---: | ---: |"]
        for file in guests:
            report = optional(file)
            counts = report.get("counts", {})
            markdown.append(f"| {inline(file.stem)} | {inline(report.get('status', 'unknown'))} | "
                            f"{counts.get('passed', report.get('repetitions', '—'))} | {counts.get('skipped', '—')} |")
    coverage = sorted(directory.glob("*-trace-coverage.json"))
    if coverage:
        markdown += ["", "### QEMU instruction traces", "",
                     "| Guest | Symbol entries observed | Configured ranges |",
                     "| --- | ---: | ---: |"]
        for file in coverage:
            symbols = optional(file).get("symbols", [])
            markdown.append(f"| {inline(file.name.removesuffix('-trace-coverage.json'))} | "
                            f"{sum(row['entry_seen'] for row in symbols)} | {len(symbols)} |")
        markdown += ["", "The per-symbol files count unique translated instruction addresses."]
    markdown += ["", "Start with `result.json` and `trace.jsonl` for command arguments, exits and log paths."]
    directory.mkdir(parents=True, exist_ok=True)
    show(markdown, directory / "summary.md", github)


def required_evidence(directory, kind, result):
    events = trace_events(directory)
    missing = []
    if (not events or events[0]["event"] != "run_started" or events[-1]["event"] != "run_finished"
            or any(event["trace_id"] != result.get("trace_id") or event["sequence"] != number
                   for number, event in enumerate(events, 1))):
        missing.append("complete trace.jsonl")
    if kind == "compiler":
        required = ["provisioned-tools.json", "coverage-inventory.json", "candidate.json", "generated-toolchain.json",
                    "cargo-tests.log", "transpiler-tests.log", "asm-casts-tests.log", "harness-python.log",
                    "harness-powershell.log", "asm-objtool/objtool-result.log", "tinycbor-source.json", "cargo-artifacts.json"]
        consumer = optional(directory / "generated-toolchain.json")
        if consumer.get("cargo_build") != "passed" or consumer.get("c_caller") != "passed":
            missing.append("generated project stable Cargo build and original C caller")
    else:
        required = ["provisioned-tools.json", "build-identity.json", "profile.json", "candidate.json", "requested.config", "effective.config",
                    "kbuild-compiled.config", "kernel-rust-target.json", "kconfig-delta.json",
                    "selected-compile-command.json", "generated-before.sha256", "generated-after-rustc.sha256",
                    "generated-after-tests.sha256", "rustc-diagnostics.json", "native-link-input.json",
                    "mixed-link-input.json", "link-verification.json", "exports.log", "image-and-test.sha256"]
        spec = optional(directory / "profile.json")
        for suffix, parity in (("", "focused"), ("-scanf", "scanf"), ("-all", "unfiltered")):
            if (suffix == "-scanf" and not spec.get("extra_test")
                    or suffix == "-all" and not spec.get("include_unfiltered")):
                continue
            required.append(f"ktap-{parity}-parity.log")
            for variant in ("native", "mixed"):
                tag = variant + suffix
                if optional(directory / f"{tag}-kunit.json").get("status") != "passed":
                    missing.append(f"{tag} valid KUnit report")
                if spec.get("symbols"):
                    required.append(f"{tag}-trace-coverage.json")
        if spec.get("userspace_selftest"):
            required += ["sysctl-initramfs.sha256", "original-sysctl-script.sha256", "sysctl-guests.json"]
            facts = optional(directory / "sysctl-guests.json")
            for variant in ("native", "mixed"):
                if facts.get(variant, {}).get("status") != "passed":
                    missing.append(f"{variant} sysctl userspace result")
                if spec.get("symbols"):
                    required.append(f"{variant}-sysctl-userspace-trace-coverage.json")
        if spec.get("id") != result.get("name"):
            missing.append("matching profile identity")
        if optional(directory / "link-verification.json").get("status") != "passed":
            missing.append("successful linked ELF report")
        for variant in ("native", "mixed"):
            if optional(directory / f"{variant}-link-input.json").get("matches_staged_object") is not True:
                missing.append(f"verified {variant} linker input")
        manifest_paths = [directory / f"generated-{phase}.sha256" for phase in ("before", "after-rustc", "after-tests")]
        if all(path.is_file() for path in manifest_paths) and len({path.read_bytes() for path in manifest_paths}) != 1:
            missing.append("consistent generated Rust manifests")

    candidate = optional(directory / "candidate.json")
    meta = result.get("context", {})
    if (candidate.get("checkout_sha") != meta.get("checkout_sha")
            or candidate.get("rust_version") != meta.get("rust_version")
            or candidate.get("files", {}).get("c2rust-transpile") != meta.get("compiler_sha256")):
        missing.append("matching checked compiler bundle")

    missing.extend(name for name in required if not (directory / name).is_file()
                   or (directory / name).stat().st_size == 0)
    for name in set(required) - set(missing):
        if name.endswith(".json"):
            try:
                load(directory / name)
            except (OSError, ValueError):
                missing.append(name)
    return sorted(set(missing))


def finalize(kind, name, directory, receipt_path, artifact):
    result = optional(directory / "result.json")
    if result:
        if result.get("kind") != kind or result.get("name") != name:
            raise ValueError(f"{directory}: result is for a different job")
    else:
        result = {"schema": 1, "kind": kind, "name": name, "status": "incomplete",
                  "context": {"sha": os.environ.get("GITHUB_SHA"), "run_id": os.environ.get("GITHUB_RUN_ID"),
                              "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT")},
                  "error": "Job ended before writing a terminal result"}
    if result["status"] == "passed":
        result["missing"] = required_evidence(directory, kind, result)
        if result["missing"]:
            result["status"] = "incomplete"
    result["complete"] = result["status"] == "passed"
    diagnostics = optional(directory / "rustc-diagnostics.json")
    consumer = optional(directory / "generated-toolchain.json")
    result["observations"] = {
        "abi_diagnostics": diagnostics.get("review_count"),
        "rust_warnings": diagnostics.get("warning_count"),
        "generated_toolchain_differs": consumer.get("declaration_differs"),
        "stable_cargo_check": consumer.get("stable_cargo_check"),
    }
    if artifact:
        result["artifact"] = artifact
    write(receipt_path, result)
    summarize(directory, result, True, artifact)
    return 0 if result["complete"] else 1


def aggregate(args):
    expected = ["compiler"] + [row["id"] for row in load(args.catalog)]
    seen = {}
    invalid = []
    for path in sorted(args.receipts.glob("*/result.json")):
        receipt = load(path)
        meta = receipt.get("context", {})
        name = receipt.get("name")
        kind = "compiler" if name == "compiler" else "profile"
        if (receipt.get("schema") != 1 or name not in expected or receipt.get("kind") != kind
                or meta.get("run_id") != args.run_id or meta.get("sha") != args.checkout):
            invalid.append(str(path.relative_to(args.receipts)))
            continue
        attempt = int(meta.get("run_attempt") or 0)
        if name in seen and attempt == seen[name][0]:
            invalid.append(str(path.relative_to(args.receipts)))
        if name not in seen or attempt > seen[name][0]:
            seen[name] = (attempt, receipt)
    compiler = seen.get("compiler", (0, {}))[1].get("context", {})
    statuses = {}
    for name in expected:
        if name not in seen:
            statuses[name] = "missing"
            continue
        receipt = seen[name][1]
        meta = receipt["context"]
        if receipt["status"] != "passed" or receipt.get("complete") is not True:
            statuses[name] = receipt["status"] if receipt["status"] != "passed" else "incomplete"
        elif (meta.get("checkout_sha") != args.checkout or not compiler.get("compiler_sha256")
              or not compiler.get("rust_version") or any(meta.get(key) != compiler[key]
              for key in ("compiler_sha256", "rust_version"))):
            statuses[name] = "identity mismatch"
        else:
            statuses[name] = "passed"
    complete = (args.compiler == args.profiles == "success" and not invalid
                and all(status == "passed" for status in statuses.values()))
    counts = dict(Counter(statuses.values()))
    result = {"schema": 1, "checkout_sha": args.checkout, "run_id": args.run_id,
              "status": "passed" if complete else "incomplete", "compiler_job": args.compiler,
              "profile_jobs": args.profiles, "statuses": statuses,
              "missing": [name for name, status in statuses.items() if status == "missing"], "invalid": invalid}
    write(args.output / "result.json", result)
    lines = ["## C2Rust validation complete", "",
             f"**{result['status'].upper()}** for {inline(args.checkout)}", "",
             f"{counts.get('passed', 0)} of {len(expected)} required receipts passed. "
             f"Compiler job {inline(args.compiler)}, profile jobs {inline(args.profiles)}.", "",
             "| Required job | Evidence | Last phase | ABI diagnostics | Artifact |", "| --- | --- | --- | ---: | --- |"]
    for name, status in statuses.items():
        receipt = seen.get(name, (0, {}))[1]
        abi_count = receipt.get("observations", {}).get("abi_diagnostics")
        lines.append(f"| {inline(name)} | {inline(status)} | {inline(receipt.get('phase') or '—')} | "
                     f"{inline(abi_count if abi_count is not None else '—')} | {inline(receipt.get('artifact') or '—')} |")
    if invalid:
        lines += ["", "**Unexpected or duplicate receipts**", *[f"- {inline(path)}" for path in invalid]]
    show(lines, args.output / "summary.md", True)
    return 0 if complete else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    summary = commands.add_parser("summary")
    summary.add_argument("directory", type=Path)
    finalize_parser = commands.add_parser("finalize")
    finalize_parser.add_argument("kind", choices=("compiler", "profile"))
    finalize_parser.add_argument("name")
    finalize_parser.add_argument("directory", type=Path)
    finalize_parser.add_argument("receipt", type=Path)
    finalize_parser.add_argument("--artifact")
    aggregate_parser = commands.add_parser("aggregate")
    for field in ("catalog", "receipts", "output"):
        aggregate_parser.add_argument(field, type=Path)
    for flag in ("checkout", "run-id", "compiler", "profiles"):
        aggregate_parser.add_argument(f"--{flag}", required=True)
    args = parser.parse_args()
    if args.command == "summary":
        summarize(args.directory)
        return 0
    if args.command == "finalize":
        return finalize(args.kind, args.name, args.directory, args.receipt, args.artifact)
    return aggregate(args)


if __name__ == "__main__":
    raise SystemExit(main())
