#!/usr/bin/env bash
# Run with a c2rust-transpile binary. Honors CC and RUSTC.
set -euo pipefail
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
cp "$fixture/initialized_flexible_array.c" .
python3 - <<'PY'
import json, os
source = os.path.abspath("initialized_flexible_array.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
"$CC" -O2 initialized_flexible_array.c -o native
./native
"$transpiler" --fail-on-error --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 -Awarnings -Copt-level=2 \
    generated/src/initialized_flexible_array.rs -o translated
./translated
