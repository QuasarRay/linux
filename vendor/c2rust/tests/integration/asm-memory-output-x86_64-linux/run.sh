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
for name in asm_memory_output asm_register_alternatives asm_flag_output; do
    mkdir "$name"
    cp "$fixture/$name.c" "$name/$name.c"
    (
        cd "$name"
        python3 - "$name" <<'PY'
import json, os, sys
source = os.path.abspath(sys.argv[1] + ".c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
        "$CC" -O2 "$name.c" -o native
        ./native
        "$transpiler" --fail-on-error --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
        RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 -Awarnings -Copt-level=2 \
            "generated/src/$name.rs" -o translated
        ./translated
    )
done
