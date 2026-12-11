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
 "$CC" "${flags[@]}" -c goto_immediate.c -o native.o
"$CC" -no-pie native.o "$fixture/check.c" -o native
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
for mode in native translated; do
    objcopy --dump-section "__bug_table=$mode.bin" "$mode.o" "$mode.copy.o"
    readelf -rW "$mode.o" | awk '/[.]rela__bug_table/ { active=1; next } /^Relocation section/ { active=0 } active && $3=="R_X86_64_PC32" {print $1}' >"$mode.relocations"
    test "$(wc -l < "$mode.relocations")" -eq 2
done
cmp native.bin translated.bin
cmp native.relocations translated.relocations
