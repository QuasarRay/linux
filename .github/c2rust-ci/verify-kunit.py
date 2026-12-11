"""Verify one guest's KUnit results and normal shutdown using its Linux tree."""
import argparse
from dataclasses import asdict
import json
from pathlib import Path
import re
import sys


# Kernel console and dmesg formats can prepend a priority, timestamp and caller.
LOG_PREFIX = r"^\s*(?:<\d+>)?(?:\[[^\]\n]+\]\s*)*"
RESTART = re.compile(LOG_PREFIX + r"reboot: Restarting system\s*$")
PANIC = re.compile(LOG_PREFIX + r"(?:---\[ end )?Kernel panic\b")
FAULT = re.compile(LOG_PREFIX + r"(?:Oops:|BUG:|invalid opcode:|general protection fault[, :])")
HEADER = re.compile(r"(?:KTAP|TAP) version \d+\s*$")
RAW_RESULT = re.compile(r"^\s*(?:not )?ok\s+\d+(?:\s|$)")


def results_from_kernel(lines, linux):
    parser_dir = linux / "tools/testing/kunit"
    if not (parser_dir / "kunit_parser.py").is_file():
        raise ValueError(f"Missing original KUnit parser under {parser_dir}")
    sys.path.insert(0, str(parser_dir))
    import kunit_parser
    from kunit_printer import null_printer

    tree = kunit_parser.parse_run_tests(lines, null_printer)
    records = []

    def record(node, parent):
        path = [*parent, node.name]
        for child in node.subtests:
            record(child, path)
        records.append({"path": path, "status": node.status.name,
                        "skip_reason": node.skip_reason, "children": len(node.subtests)})

    for suite in tree.subtests:
        record(suite, [])
    stream = kunit_parser.extract_tap_lines(lines)
    result_lines = []
    while stream:
        index = stream.line_number()
        line = stream.pop()
        if kunit_parser.TEST_RESULT.match(line):
            if len(result_lines) < len(records):
                # KUnit emits a parent result after all its children. Retain the
                # normalized original line for strict parity, including directives.
                records[len(result_lines)]["ktap"] = line
            result_lines.append(index)
    return {"results": records, "counts": asdict(tree.counts),
            "suites": [suite.name for suite in tree.subtests]}, result_lines


def require_normal_boot(lines, last_result, focused):
    start = next((i for i, line in enumerate(lines, 1) if HEADER.search(line)), None)
    if start is None:
        raise ValueError("Missing KUnit header")
    restarts = []
    case_faults = []
    for index, line in enumerate(lines, 1):
        fault = FAULT.match(line)
        if PANIC.match(line) or (fault and (focused or index < start or index > last_result)):
            raise ValueError(f"Guest fault on line {index}: {line}")
        if fault:
            case_faults.append({"line": index, "diagnostic": line})
        if RESTART.match(line):
            restarts.append(index)
    if len(restarts) != 1 or restarts[0] <= last_result:
        raise ValueError("Expected one normal guest restart after the last KUnit result")
    return {"normal_restart_line": restarts[0], "case_fault_diagnostics": case_faults}


def validate(report, indices, lines, args):
    results = report["results"]
    counts = report["counts"]
    if not indices or len(indices) != len(results):
        raise ValueError("Result lines do not match the complete parsed KUnit tree")
    report["completion"] = require_normal_boot(lines, indices[-1], bool(args.filter))
    if (counts["errors"] or counts["failed"] or counts["crashed"] or not counts["passed"]
            or any(row["status"] not in {"SUCCESS", "SKIPPED"} for row in results)):
        raise ValueError(f"Original KUnit reported unsuccessful results: {counts}")
    if args.filter and report["suites"] != [args.filter]:
        raise ValueError(f"Expected suite {args.filter}, observed {report['suites']}")
    if args.expected is not None and (counts["passed"] != args.expected or counts["skipped"]):
        raise ValueError(f"Expected {args.expected} passed cases, observed {counts}")
    if args.baseline:
        baseline = read_report(args.baseline)
        if [row["path"] for row in results] != [row["path"] for row in baseline["results"]]:
            raise ValueError(f"Observed suite or case inventory differs from {args.baseline}")


def read_report(path):
    report = json.loads(path.read_text())
    if report.get("schema") != "kunit-results-v1" or report.get("status") != "passed":
        raise ValueError(f"Expected a successfully verified KUnit report: {path}")
    if not isinstance(report.get("results"), list) or not report["results"]:
        raise ValueError(f"Empty KUnit inventory: {path}")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("--linux", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--filter")
    parser.add_argument("--expected", type=int)
    parser.add_argument("--baseline", type=Path)
    args = parser.parse_args()
    report = {"schema": "kunit-results-v1", "status": "failed", "log": str(args.log)}
    try:
        lines = args.log.read_text(errors="replace").splitlines()
        parsed, indices = results_from_kernel(lines, args.linux)
        report.update(parsed)
        validate(report, indices, lines, args)
        report["status"] = "passed"
    except (OSError, ValueError, ImportError) as error:
        report["error"] = str(error)
        print(error, file=sys.stderr)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    return int(report["status"] != "passed")


if __name__ == "__main__":
    sys.exit(main())
