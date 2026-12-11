#!/usr/bin/env bash
# Check link-time element addresses into an extern C array.
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
cp "$fixture/linked_head.c" .
python3 - <<'PY'
import json, os
source = os.path.abspath("linked_head.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
"$CC" -no-pie -O2 linked_head.c "$fixture/check.c" -o native
./native
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-type=lib --emit=obj -Awarnings -Copt-level=2 \
    generated/src/linked_head.rs -o translated.o
if readelf -SW translated.o | grep -q "\.init_array"; then
    echo "generated static initializer requires a runtime constructor" >&2
    exit 1
fi
"$CC" -no-pie translated.o "$fixture/check.c" -o translated
./translated
