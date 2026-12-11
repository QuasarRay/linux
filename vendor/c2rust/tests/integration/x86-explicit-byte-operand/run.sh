#!/usr/bin/env bash
# Check that x86 byte modifiers do not discard the C operand width.
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
cp "$fixture/byte_operand.c" .
python3 - <<'PY'
import json, os
source = os.path.abspath("byte_operand.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
"$CC" -no-pie -O2 byte_operand.c "$fixture/check.c" -o native
./native
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-type=lib --emit=obj -Awarnings -Copt-level=2 \
    generated/src/byte_operand.rs -o translated.o
"$CC" -no-pie translated.o "$fixture/check.c" -o translated
./translated
