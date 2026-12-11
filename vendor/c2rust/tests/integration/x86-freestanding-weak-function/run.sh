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
"$CC" "${flags[@]}" -c goto_immediate.c -o native.o
for mode in native translated; do printf "%s: " "$mode"; nm "$mode.o" | grep " architecture_hook$"; done
nm native.o | grep -Eq ' W architecture_hook$'
nm translated.o | grep -Eq ' W architecture_hook$'
for mode in native translated; do
    "$CC" -DOVERRIDE -DEXPECTED=21 -no-pie "$mode.o" "$fixture/check.c" -o "$mode-override"
    "./$mode-override"
done
