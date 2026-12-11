#!/usr/bin/env bash
# Verify GNU local labels, asm goto edges and the unsupported immediate diagnostic.
set -euo pipefail
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
for name in gnu_local_label asm_goto asm_goto_immediate; do
    mkdir "$name"
    cp "$fixture/$name.c" "$name/$name.c"
    (
        cd "$name"
        python3 - "$name" <<'PY'
import json, os, sys
name = sys.argv[1]
source = os.path.abspath(name + ".c")
args = [os.environ["CC"]]
if name == "asm_goto_immediate":
    args.append("--target=aarch64-linux-gnu")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=args + ["-c", source])], commands)
PY
        if [ "$name" = asm_goto_immediate ]; then
            "$CC" --target=aarch64-linux-gnu -c "$name.c" -o native.o
            if "$transpiler" --fail-on-error --emit-no-std --overwrite-existing \
                -o "$PWD/generated" "$PWD/compile_commands.json" >reject.log 2>&1; then
                echo 'Expected asm goto to be explicitly rejected' >&2
                exit 1
            fi
            if grep -q 'panicked at' reject.log; then cat reject.log >&2; exit 1; fi
            grep 'asm goto with immediate or relocatable symbol inputs is not supported' reject.log
        else
            "$CC" -O2 "$name.c" -o native
            ./native
            "$transpiler" --fail-on-error --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
            RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 -Awarnings -Copt-level=2 "generated/src/$name.rs" -o translated
            ./translated
        fi
    )
done
