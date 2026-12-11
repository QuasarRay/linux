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
cp "$fixture/read_once.c" .
"$CC" -O2 -ffreestanding -S -emit-llvm read_once.c -o native.ll
python3 - <<'PY'
import json, os
source = os.path.abspath("read_once.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-ffreestanding", "-c", source])], commands)
PY
test "$(grep -c 'load volatile i32' native.ll)" -eq 3
test "$(grep -Ec 'load volatile (ptr|[[:alnum:]_]+\*)[, ]' native.ll)" -eq 1
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-type=lib --emit=llvm-ir -Awarnings -Copt-level=2 \
    generated/src/read_once.rs -o translated.ll
printf 'Native/generated volatile integer loads: %s/%s; pointer loads: %s/%s\n' \
 "$(grep -c 'load volatile i32' native.ll)" "$(grep -c 'load volatile i32' translated.ll)" \
 "$(grep -Ec 'load volatile (ptr|[[:alnum:]_]+\*)[, ]' native.ll)" "$(grep -Ec 'load volatile (ptr|[[:alnum:]_]+\*)[, ]' translated.ll)"
test "$(grep -c 'load volatile i32' translated.ll)" -eq 3
test "$(grep -Ec 'load volatile (ptr|[[:alnum:]_]+\*)[, ]' translated.ll)" -eq 1
