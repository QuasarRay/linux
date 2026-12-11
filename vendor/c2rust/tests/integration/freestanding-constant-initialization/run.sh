#!/usr/bin/env bash
# Run with a c2rust-transpile binary. Honors CC and RUSTC.
set -euo pipefail
transpiler=$(realpath -- "${1:?pass the path to c2rust-transpile}")
test "$(uname -sm)" = "Linux x86_64"
fixture=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cd "$scratch"
export CC=${CC:-clang}
export RUSTC=${RUSTC:-rustc}
export RUSTC_BOOTSTRAP=1
for name in const_conditional no_std_intrinsics; do
    mkdir "$name"
    cp "$fixture/$name.c" "$name/$name.c"
    (
        cd "$name"
        python3 - "$name" <<'PY'
import json, os, sys
source = os.path.abspath(sys.argv[1] + ".c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
        "$CC" -O2 "$name.c" "$fixture/${name}_main.c" -o native
        ./native
        "$transpiler" --fail-on-error --emit-no-std --overwrite-existing \
            -o "$PWD/generated" "$PWD/compile_commands.json"
        "$RUSTC" --edition=2021 --crate-name translated --crate-type=rlib --emit=obj,link \
            -Awarnings -Copt-level=2 "generated/src/$name.rs"
        if readelf -SW translated.o | grep '\.init_array'; then
            echo 'Unexpected runtime initialization' >&2
            exit 1
        fi
        "$RUSTC" --edition=2021 --extern translated=libtranslated.rlib \
            "$fixture/${name}_main.rs" -o check_translated
        ./check_translated
    )
done
mkdir static_object_address
cp "$fixture/static_object_address.c" static_object_address/
(
    cd static_object_address
    python3 - <<'PY'
import json, os
source = os.path.abspath("static_object_address.c")
with open("compile_commands.json", "w") as commands:
    json.dump([dict(directory=os.getcwd(), file=source,
                    arguments=[os.environ["CC"], "-O2", "-c", source])], commands)
PY
    "$CC" -O2 -c static_object_address.c -o native.o
    "$transpiler" --fail-on-error --emit-no-std --overwrite-existing \
        -o "$PWD/generated" "$PWD/compile_commands.json"
    "$RUSTC" --edition=2021 --crate-name translated --crate-type=lib --emit=obj \
        -Awarnings -Copt-level=2 generated/src/static_object_address.rs -o translated.o
    for object in native.o translated.o; do
        if readelf -SW "$object" | grep '\.init_array'; then
            echo 'Unexpected runtime initialization of a static symbol address' >&2
            exit 1
        fi
        readelf -rW "$object" | sed -n "/'.rela.discard.addressable'/,/^$/p" |
            grep -E 'R_X86_64_64[[:space:]].*[[:space:]]uuid_null \+ 0'
    done
)
