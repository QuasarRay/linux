#!/usr/bin/env bash
# Compare freestanding generated code with native C on x86-64 Linux.
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
derive=$(realpath -- "${2:?pass the built c2rust-bitfields-derive shared library}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
export RUSTC_BOOTSTRAP=1
"$CC" -O2 "$fixture/forward_enum.c" "$fixture/bitfield_probe.c" "$fixture/native.c" -o native
./native
cp "$derive" libc2rust_bitfields_derive.so
"$RUSTC" --edition=2021 --crate-name c2rust_bitfields --crate-type=rlib --cfg 'feature="no_std"' \
    --extern "c2rust_bitfields_derive=$PWD/libc2rust_bitfields_derive.so" "$fixture/../../../c2rust-bitfields/src/lib.rs"
for name in forward_enum bitfield_probe; do
    cp "$fixture/$name.c" .
    python3 - "$name" <<'PY'
import json, os, sys
source = os.path.abspath(sys.argv[1] + ".c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
    "$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
    "$RUSTC" --edition=2021 --crate-name "$name" --crate-type=rlib -Awarnings -Copt-level=2 \
        -L "dependency=$PWD" --extern "c2rust_bitfields=$PWD/libc2rust_bitfields.rlib" "generated/src/$name.rs"
done
"$RUSTC" --edition=2021 -L "dependency=$PWD" --extern "forward_enum=$PWD/libforward_enum.rlib" \
    --extern "bitfield_probe=$PWD/libbitfield_probe.rlib" "$fixture/check.rs" -o verify
./verify
