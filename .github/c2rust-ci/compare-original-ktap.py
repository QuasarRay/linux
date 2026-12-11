"""Compare ordered KUnit results, including parameter outcomes and skip reasons."""
import argparse
import difflib
from importlib import import_module
import json
from pathlib import Path
import sys

oracle = import_module("verify-kunit")


def outcomes(path, linux):
    if path.suffix == ".json":
        return oracle.read_report(path)["results"]
    lines = path.read_text(errors="replace").splitlines()
    if linux:
        parsed, indices = oracle.results_from_kernel(lines, linux)
        if not indices or len(indices) != len(parsed["results"]) or parsed["counts"]["errors"]:
            raise ValueError(f"Incomplete KUnit results: {path}")
        return parsed["results"]
    # Preserve the standalone two-log interface. Strip the console prefix
    # using the first KTAP header, as the upstream KUnit extractor does.
    header = next(((i, oracle.HEADER.search(line)) for i, line in enumerate(lines)
                   if oracle.HEADER.search(line)), None)
    start, prefix = (header[0], header[1].start()) if header else (0, 0)
    normalized = [line[prefix:].rstrip() for line in lines[start:]]
    return [line for line in normalized if oracle.RAW_RESULT.match(line)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native", type=Path)
    parser.add_argument("mixed", type=Path)
    parser.add_argument("--linux", type=Path, help="Use this original Linux tree's KUnit parser")
    args = parser.parse_args()
    native, mixed = (outcomes(path, args.linux) for path in (args.native, args.mixed))
    if not native or not mixed:
        raise ValueError("Missing original KTAP result lines")
    if native != mixed:
        def rows(results):
            return [json.dumps(row, ensure_ascii=False) for row in results]
        print("\n".join(difflib.unified_diff(rows(native), rows(mixed), "native", "mixed", lineterm="")))
        return 1
    print(f"Matched {len(native)} original KUnit results, including suite and parameter summaries.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, ImportError) as error:
        sys.exit(str(error))
