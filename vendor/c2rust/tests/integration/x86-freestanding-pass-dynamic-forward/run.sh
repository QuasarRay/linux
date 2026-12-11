#!/usr/bin/env bash
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
RUSTC=${RUSTC:-rustc}
cp "$fixture/goto_immediate.c" .
flags=(-O2 -ffreestanding -fno-pic -fno-pie -mcmodel=kernel)
"$CC" "${flags[@]}" -no-pie goto_immediate.c "$fixture/check.c" -o native
./native
python3 - <<'PY'
import json, os
source = os.path.abspath("goto_immediate.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-ffreestanding",
                               "-fno-pic", "-fno-pie", "-mcmodel=kernel", "-c", source])], commands)
PY
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-type=lib --emit=obj -Awarnings -Copt-level=2 \
    -Crelocation-model=static -Ccode-model=kernel generated/src/goto_immediate.rs -o translated.o
"$CC" -no-pie translated.o "$fixture/check.c" -o translated
./translated
cp "$fixture/runtime_call.c" .
"$CC" "${flags[@]}" -c runtime_call.c -o runtime_native.o
python3 - <<'PY'
import json, os
source = os.path.abspath("runtime_call.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-ffreestanding", "-c", source])], commands)
PY
if "$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/runtime" "$PWD/compile_commands.json" >runtime-query.log 2>&1; then
    echo "An unproven attributed call-site bound was accepted" >&2
    exit 1
fi
grep -q 'unproven runtime pass_dynamic_object_size bound' runtime-query.log
# A whole-object bound may not be forwarded as a member bound.
cp "$fixture/mismatched_mode.c" .
"$CC" "${flags[@]}" -c mismatched_mode.c -o mismatched_native.o
python3 - <<'PY'
import json, os
source = os.path.abspath("mismatched_mode.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-ffreestanding", "-c", source])], commands)
PY
if "$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/mismatched" "$PWD/compile_commands.json" >mismatched-query.log 2>&1; then
    echo "An unlike object-size mode was accepted" >&2
    exit 1
fi
grep -q 'unproven runtime pass_dynamic_object_size bound' mismatched-query.log
