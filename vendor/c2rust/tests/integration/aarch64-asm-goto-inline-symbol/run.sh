#!/usr/bin/env bash
# Native-vs-generated check, running both AArch64 ELF programs on QEMU.
set -euo pipefail
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
shift
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
RUSTC=${RUSTC:-rustc}
LD_LLD=${LD_LLD:-ld.lld}
QEMU=${QEMU:-qemu-system-aarch64}
cp "$fixture/branch_immediate.c" .
flags=(--target=aarch64-linux-gnu -O2 -ffreestanding -fno-stack-protector -fno-pic)
"$CC" "${flags[@]}" -c branch_immediate.c -o native.o
"$CC" "${flags[@]}" -c "$fixture/start.c" -o start.o
"$CC" "${flags[@]}" -c "$fixture/../aarch64-asm-goto-immediate/start.S" -o boot.o
test "$(readelf -rW native.o | grep -c 'R_AARCH64_PREL64')" -eq 2
readelf -rW native.o | grep -E 'R_AARCH64_PREL64[[:space:]]+[0-9a-f]+[[:space:]]+anchor \+ 7$'
readelf -rW native.o | grep -E 'R_AARCH64_PREL64[[:space:]]+[0-9a-f]+[[:space:]]+other_anchor \+ 5$'
"$LD_LLD" -static -Ttext=0x40080000 -e _start -o native.elf boot.o start.o native.o
timeout 15 "$QEMU" -nodefaults -M virt -cpu max -nographic -monitor none -serial none -semihosting -kernel native.elf
python3 - <<'PY'
import json, os
source = os.path.abspath("branch_immediate.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "--target=aarch64-linux-gnu",
                               "-ffreestanding", "-O2", "-c", source])], commands)
PY
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --target aarch64-unknown-none-softfloat --crate-type lib --emit=obj \
   -Cpanic=abort -Copt-level=2 -Awarnings generated/src/branch_immediate.rs -o translated.o "$@"
test "$(readelf -rW translated.o | grep -c 'R_AARCH64_PREL64')" -eq 2
readelf -rW translated.o | grep -E 'R_AARCH64_PREL64[[:space:]]+[0-9a-f]+[[:space:]]+anchor \+ 7$'
readelf -rW translated.o | grep -E 'R_AARCH64_PREL64[[:space:]]+[0-9a-f]+[[:space:]]+other_anchor \+ 5$'
"$LD_LLD" -static -Ttext=0x40080000 -e _start -o translated.elf boot.o start.o translated.o
timeout 15 "$QEMU" -nodefaults -M virt -cpu max -nographic -monitor none -serial none -semihosting -kernel translated.elf
