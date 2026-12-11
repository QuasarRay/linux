#!/usr/bin/env bash
# Run with a c2rust-transpile binary on x86-64 Linux. Honors CC and RUSTC.
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
for name in stack-call-probe stack-call-invalid; do
    mkdir "$name"
    cp "$fixture/$name.c" "$name/$name.c"
    (
        cd "$name"
        python3 - "$name" <<'PY'
import json, os, sys
source = os.path.abspath(sys.argv[1] + ".c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-mno-red-zone",
                               "-fno-omit-frame-pointer", "-c", source])], commands)
PY
        if [ "$name" = stack-call-invalid ]; then
            if "$transpiler" --fail-on-error --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json" >reject.log 2>&1; then
                echo 'Expected C2Rust to reject an explicit write to the stack register' >&2
                exit 1
            fi
            grep -q 'only a value read of the x86-64 Linux stack register is supported' reject.log
        else
            "$CC" -O2 -mno-red-zone -fno-omit-frame-pointer "$name.c" -o native
            ./native
            "$transpiler" --fail-on-error --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
            rust_source=$(find generated -name "${name//-/_}.rs" -print -quit)
            test -f "$rust_source"
            if grep -Eq 'static (mut )?stack_pointer|inlateout\(reg\) stack_pointer' "$rust_source"; then
                echo 'C2Rust invented storage for the fixed stack register' >&2
                exit 1
            fi
            RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-name stack_call_probe -Awarnings -Copt-level=2 \
                -Cno-redzone=yes -Cforce-frame-pointers=yes "$rust_source" -o translated
            ./translated
        fi
    )
done
