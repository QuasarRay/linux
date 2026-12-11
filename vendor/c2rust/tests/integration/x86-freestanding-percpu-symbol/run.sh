#!/usr/bin/env bash
# Check the absolute GS-relative object relocation against Clang output.
set -euo pipefail
test "$(uname -sm)" = 'Linux x86_64'
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
RUSTC=${RUSTC:-rustc}
cp "$fixture/percpu.c" .
flags=(-O2 -ffreestanding -fno-pic -fno-pie -mcmodel=kernel)
"$CC" "${flags[@]}" -c percpu.c -o native.o
python3 - <<'PY'
import json, os
source = os.path.abspath("percpu.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-ffreestanding",
                               "-fno-pic", "-fno-pie", "-mcmodel=kernel", "-c", source])], commands)
PY
"$transpiler" --fail-on-error --emit-no-std --overwrite-existing -o "$PWD/generated" "$PWD/compile_commands.json"
RUSTC_BOOTSTRAP=1 "$RUSTC" --edition=2021 --crate-type=lib --emit=obj -Awarnings -Copt-level=2 \
    -Crelocation-model=static -Ccode-model=kernel generated/src/percpu.rs -o translated.o
for object in native.o translated.o; do
    objdump -dr "$object" | grep -Eq 'mov[[:space:]]+%gs:0x0,%rax'
    readelf -rW "$object" | grep -Eq 'R_X86_64_32S[[:space:]].*per_cpu_example \+ 0'
done
