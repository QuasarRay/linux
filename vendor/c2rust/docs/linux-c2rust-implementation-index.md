# Linux-driven C2Rust implementation history

Oldest first; generated from the verified migration bundle. Commit titles are navigation aids, not full root causes. “No fixture in diff” does not prove that no fixture exists; runner and archived red/green evidence must be verified per entry. See the [defect ledger](linux-c2rust-defect-history.md) for confirmed records.

### `4606d3684` Export GNU C inferred types and type compatibility

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [tests/unit/builtins/src/test_types_compatible.rs](../tests/unit/builtins/src/test_types_compatible.rs); [tests/unit/builtins/src/types_compatible.c](../tests/unit/builtins/src/types_compatible.c); [tests/unit/misc/src/gnu_auto_type.c](../tests/unit/misc/src/gnu_auto_type.c); [tests/unit/misc/src/test_gnu_auto_type.rs](../tests/unit/misc/src/test_gnu_auto_type.rs)
- Test paths changed: [tests/unit/builtins/src/test_types_compatible.rs](../tests/unit/builtins/src/test_types_compatible.rs); [tests/unit/builtins/src/types_compatible.c](../tests/unit/builtins/src/types_compatible.c); [tests/unit/misc/src/gnu_auto_type.c](../tests/unit/misc/src/gnu_auto_type.c); [tests/unit/misc/src/test_gnu_auto_type.rs](../tests/unit/misc/src/test_gnu_auto_type.rs)

### `203816199` Translate file-scope C assembly without losing export symbols

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-ast-exporter/src/ast_tags.hpp](../c2rust-ast-exporter/src/ast_tags.hpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/iterators.rs](../c2rust-transpile/src/c_ast/iterators.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/c_ast/print.rs](../c2rust-transpile/src/c_ast/print.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs)

### `408941a5f` Keep static function addresses as link-time relocations

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs)

### `b9c558b2f` Reserve synthesized spans per fallback source-map thread

- Compiler files: [c2rust-transpile/src/rust_ast/mod.rs](../c2rust-transpile/src/rust_ast/mod.rs)
- Test paths changed: no fixture in this diff

### `aae853ddc` Preserve x86 assembly operand modes and file-scope register storage

- Compiler files: [c2rust-asm-casts/src/lib.rs](../c2rust-asm-casts/src/lib.rs); [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs)

### `159db92ce` Translate the selected C11 generic association

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs)

### `e01b9eaf1` Translate direct reads of the x86-64 Linux stack register

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs)

### `c29e0ecf7` Preserve x86 Linux inline assembly calls, writes, and flag results

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/asm-memory-output-x86_64-linux](../tests/integration/asm-memory-output-x86_64-linux); [tests/integration/stack-call-x86_64-linux](../tests/integration/stack-call-x86_64-linux)

### `b7bf4b3a0` Allocate the initialized tail of internal GNU C static records

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs); [c2rust-transpile/src/translator/structs.rs](../c2rust-transpile/src/translator/structs.rs)
- Test paths changed: [tests/integration/initialized-flexible-array](../tests/integration/initialized-flexible-array)

### `ee186fec3` Preserve freestanding initializers and byte copies without a libc crate

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/freestanding-constant-initialization](../tests/integration/freestanding-constant-initialization)

### `04b11017e` Keep freestanding object address round trips as link relocations

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/freestanding-constant-initialization](../tests/integration/freestanding-constant-initialization)

### `289b1f966` Use raw addresses for freestanding assembly memory operands

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/freestanding-asm-address](../tests/integration/freestanding-asm-address)

### `b31fca9a4` Preserve scoped GNU labels and report unsupported assembly branch operands

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/local-assembly-labels](../tests/integration/local-assembly-labels)

### `229a151ce` Preserve enum definition types and import freestanding bitfield derive

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/translator/structs.rs](../c2rust-transpile/src/translator/structs.rs)
- Test paths changed: [tests/integration/freestanding-type-layout](../tests/integration/freestanding-type-layout)

### `85bdb6bd1` Retain AArch64 Linux addressability as a static relocation

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: no fixture in this diff

### `67255e5c7` Preserve address relocations in function-scope static variables

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/freestanding-constant-initialization](../tests/integration/freestanding-constant-initialization)

### `c428fb9e7` Select byte registers for freestanding x86 asm operands

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/freestanding-asm-address](../tests/integration/freestanding-asm-address)

### `9321cb69d` Use ordinary registers for AArch64 rZ alternatives

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/local-assembly-labels](../tests/integration/local-assembly-labels)

### `cb94e2cef` Preserve 16-bit x86 register spellings in freestanding asm

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/freestanding-asm-address](../tests/integration/freestanding-asm-address)

### `669c5a975` Preserve assembly branch edges and referenced private ELF symbols

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/cfg/mod.rs](../c2rust-transpile/src/cfg/mod.rs); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/freestanding-asm-symbols](../tests/integration/freestanding-asm-symbols); [tests/integration/local-assembly-labels](../tests/integration/local-assembly-labels)

### `76bf7d14d` Preserve the C object-size fallback in freestanding code

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs)
- Test paths changed: [tests/integration/freestanding-object-size](../tests/integration/freestanding-object-size)

### `6bbc89e83` Preserve SysV cursor identity with the Rust 1.99 va_list API

- Compiler files: [c2rust-transpile/src/convert_type.rs](../c2rust-transpile/src/convert_type.rs); [c2rust-transpile/src/lib.rs](../c2rust-transpile/src/lib.rs); [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs); [c2rust-transpile/src/translator/pointers.rs](../c2rust-transpile/src/translator/pointers.rs); [c2rust-transpile/src/translator/structs.rs](../c2rust-transpile/src/translator/structs.rs); [c2rust-transpile/src/translator/variadic.rs](../c2rust-transpile/src/translator/variadic.rs); [c2rust/src/bin/c2rust-transpile.rs](../c2rust/src/bin/c2rust-transpile.rs)
- Test paths changed: [c2rust-transpile/tests/snapshots.rs](../c2rust-transpile/tests/snapshots.rs); [tests/integration/freestanding-x86-varargs](../tests/integration/freestanding-x86-varargs)

### `5f26c540c` Lower a GNU for-step goto in its enclosing control-flow graph

- Compiler files: [c2rust-transpile/src/cfg/mod.rs](../c2rust-transpile/src/cfg/mod.rs)
- Test paths changed: [tests/integration/for-step-goto](../tests/integration/for-step-goto)

### `7b778185f` Preserve constant integer operands in AArch64 asm goto

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/aarch64-asm-goto-immediate](../tests/integration/aarch64-asm-goto-immediate)

### `e795280f1` Specialize const-qualified arguments used by AArch64 asm goto

- Compiler files: [c2rust-transpile/src/translator/asm_immediates.rs](../c2rust-transpile/src/translator/asm_immediates.rs); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/aarch64-asm-goto-inline-immediate](../tests/integration/aarch64-asm-goto-inline-immediate)

### `e9077143b` Preserve constant_p for by-value AArch64 integer parameters

- Compiler files: [c2rust-transpile/src/translator/asm_immediates.rs](../c2rust-transpile/src/translator/asm_immediates.rs); [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/aarch64-constant-p-inline](../tests/integration/aarch64-constant-p-inline)

### `a4e16865a` Specialize AArch64 symbol relocations at private asm goto call sites

- Compiler files: [c2rust-transpile/src/translator/asm_immediates.rs](../c2rust-transpile/src/translator/asm_immediates.rs); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/aarch64-asm-goto-inline-symbol](../tests/integration/aarch64-asm-goto-inline-symbol); [tests/integration/aarch64-asm-goto-symbol](../tests/integration/aarch64-asm-goto-symbol)

### `41c7cf14c` Restore enclosing function state after block-scope extern declarations

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/aarch64-constant-p-inline](../tests/integration/aarch64-constant-p-inline)

### `ba4b091f5` Preserve GNU C cleanup guards within lexical Rust scopes

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/cfg/mod.rs](../c2rust-transpile/src/cfg/mod.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/aarch64-cleanup-guard](../tests/integration/aarch64-cleanup-guard)

### `a5e2277db` Check cleanup after a label reached from a GNU for step

- Compiler files: see commit
- Test paths changed: [tests/integration/aarch64-cleanup-guard](../tests/integration/aarch64-cleanup-guard)

### `cc77f618e` Preserve valid constant shifts in AArch64 constant_p checks

- Compiler files: [c2rust-transpile/src/translator/asm_immediates.rs](../c2rust-transpile/src/translator/asm_immediates.rs); [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs)
- Test paths changed: [tests/integration/aarch64-constant-p-inline](../tests/integration/aarch64-constant-p-inline)

### `9bdc93832` Preserve the x86 hweight POPCNT alternative over a stack dummy

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-hweight-alternative](../tests/integration/x86-hweight-alternative)

### `a5b66412c` Preserve objtool annotation lines in the x86 hweight alternative

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-hweight-alternative](../tests/integration/x86-hweight-alternative)

### `018442ad7` Preserve full x86-64 q-operand widths when spelling byte registers

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-explicit-byte-operand](../tests/integration/x86-explicit-byte-operand)

### `dbbbca00b` Keep synthesized x86 condition-code outputs in byte registers

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-explicit-byte-operand](../tests/integration/x86-explicit-byte-operand)

### `709164a21` Preserve freestanding x86 numeric pointer arithmetic and q-register pointers

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs); [c2rust-transpile/src/translator/pointers.rs](../c2rust-transpile/src/translator/pointers.rs)
- Test paths changed: [tests/integration/freestanding-integer-address-offset](../tests/integration/freestanding-integer-address-offset); [tests/integration/x86-explicit-byte-operand](../tests/integration/x86-explicit-byte-operand)

### `fe5efece2` Preserve freestanding x86 constant queries through inline enum helpers

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-constant-p](../tests/integration/x86-freestanding-constant-p)

### `293415075` Preserve the C layout of over-aligned flexible pointer arrays

- Compiler files: [c2rust-transpile/src/translator/structs.rs](../c2rust-transpile/src/translator/structs.rs)
- Test paths changed: [tests/integration/x86-freestanding-aligned-tail](../tests/integration/x86-freestanding-aligned-tail)

### `3ca5aaba9` Preserve x86 GS-relative immediate symbol relocations

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-freestanding-percpu-symbol](../tests/integration/x86-freestanding-percpu-symbol)

### `857329f81` Keep freestanding static C array element addresses as link-time relocations

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs); [c2rust-transpile/src/translator/pointers.rs](../c2rust-transpile/src/translator/pointers.rs)
- Test paths changed: [tests/integration/x86-freestanding-extern-array-address](../tests/integration/x86-freestanding-extern-array-address)

### `0cd6a73f6` Preserve volatile loads at freestanding x86 lvalue conversion

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-volatile-load](../tests/integration/x86-freestanding-volatile-load)

### `76c06ffec` Preserve x86 AT&T asm-goto immediate and symbol syntax

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-freestanding-asm-goto-immediate](../tests/integration/x86-freestanding-asm-goto-immediate)

### `749a53378` Specialize x86 inline asm-goto feature indices and static bytes

- Compiler files: [c2rust-transpile/src/translator/asm_immediates.rs](../c2rust-transpile/src/translator/asm_immediates.rs); [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs)
- Test paths changed: [tests/integration/x86-freestanding-asm-goto-helper](../tests/integration/x86-freestanding-asm-goto-helper)

### `912c49d8f` Keep direct x86 freestanding static field addresses relocatable

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-self-referential-static](../tests/integration/x86-freestanding-self-referential-static)

### `1eee0cc0f` Normalize parenthesized static initializer address identities

- Compiler files: [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-self-referential-static](../tests/integration/x86-freestanding-self-referential-static)

### `c60bb2dd5` Preserve x86 Linux BUG metadata constants and string relocations

- Compiler files: [c2rust-transpile/src/translator/assembly.rs](../c2rust-transpile/src/translator/assembly.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-bug-table](../tests/integration/x86-freestanding-bug-table)

### `2d246f4eb` Preserve weak linkage on freestanding x86 C function definitions

- Compiler files: [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-weak-function](../tests/integration/x86-freestanding-weak-function)

### `85ddc571e` Preserve Clang-proven fixed dynamic object bounds

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp)
- Test paths changed: [tests/integration/x86-freestanding-dynamic-object-size-fixed](../tests/integration/x86-freestanding-dynamic-object-size-fixed)

### `1f4b8485e` Carry proven Clang object bounds through private direct calls

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-pass-dynamic-bound](../tests/integration/x86-freestanding-pass-dynamic-bound)

### `fc13bdaeb` Use function-definition parameters when a C builtin is redeclared

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp)
- Test paths changed: [tests/integration/x86-freestanding-builtin-redeclaration](../tests/integration/x86-freestanding-builtin-redeclaration)

### `1cad337cd` Forward proven object bounds only between identical Clang modes

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-pass-dynamic-forward](../tests/integration/x86-freestanding-pass-dynamic-forward)

### `663187da6` Preserve proven bounds in GNU extern-inline helpers

- Compiler files: [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-pass-dynamic-gnu-inline](../tests/integration/x86-freestanding-pass-dynamic-gnu-inline)

### `49fcfe60c` Preserve va_copy from a borrowed SysV cursor stored in a record

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs); [c2rust-transpile/src/translator/structs.rs](../c2rust-transpile/src/translator/structs.rs); [c2rust-transpile/src/translator/variadic.rs](../c2rust-transpile/src/translator/variadic.rs)
- Test paths changed: [tests/integration/x86-freestanding-va-copy-member](../tests/integration/x86-freestanding-va-copy-member)

### `d379f7d05` Preserve Clang bounds for indexed local character arrays

- Compiler files: [c2rust-ast-exporter/src/AstExporter.cpp](../c2rust-ast-exporter/src/AstExporter.cpp); [c2rust-transpile/src/c_ast/conversion.rs](../c2rust-transpile/src/c_ast/conversion.rs); [c2rust-transpile/src/c_ast/mod.rs](../c2rust-transpile/src/c_ast/mod.rs); [c2rust-transpile/src/translator/mod.rs](../c2rust-transpile/src/translator/mod.rs)
- Test paths changed: [tests/integration/x86-freestanding-dynamic-array-bound](../tests/integration/x86-freestanding-dynamic-array-bound)

### `4a0802862` Preserve x86-64 Linux return-address pointer extraction

- Compiler files: [c2rust-transpile/src/translator/builtins.rs](../c2rust-transpile/src/translator/builtins.rs)
- Test paths changed: [tests/integration/x86-freestanding-extract-return-address](../tests/integration/x86-freestanding-extract-return-address)

### `ec98ced08` Preserve Clang wrapping pointer offsets under -fwrapv

- Compiler files: [AST export](../c2rust-ast-exporter/src/AstExporter.cpp), [AST wire parsing](../c2rust-ast-exporter/src/clang_ast.rs), [typed AST](../c2rust-transpile/src/c_ast/mod.rs), [conversion](../c2rust-transpile/src/c_ast/conversion.rs), [pointer lowering](../c2rust-transpile/src/translator/pointers.rs), and [operator lowering](../c2rust-transpile/src/translator/operators.rs).
- Test paths changed: [wrapping C fixture](../tests/integration/x86-freestanding-wrapping-pointer-arithmetic) and [Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs). See C2R-LNX-011.

### `1aa1818bc` Keep proven freestanding unsigned table initializers static

- Compiler files: [static initializer classification](../c2rust-transpile/src/translator/mod.rs).
- Test paths changed: [static integer table](../tests/integration/x86-freestanding-static-integer-table) and [Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs). See C2R-LNX-012.

### `25a2e78fd` Limit expanded const proofs to freestanding initializer classification

- Compiler files: [constant proof helper and caller](../c2rust-transpile/src/translator/mod.rs).
- Existing test: [static integer table](../tests/integration/x86-freestanding-static-integer-table), with full package replay.

### `10d130680` Preserve freestanding x86 C unreachable semantics after terminal assembly

- Compiler files: [builtin expression lowering](../c2rust-transpile/src/translator/builtins.rs).
- Test path: [shell-free Cargo integration regression](../c2rust/tests/freestanding_unreachable.rs). See C2R-LNX-013.

### `7c57f8cfa` Keep proven dynamic array bounds across side-effect-free C call arguments

- Compiler files: [Clang AST export](../c2rust-ast-exporter/src/AstExporter.cpp).
- Test path: [shell-free Cargo object-bounds regression](../c2rust/tests/freestanding_object_bounds.rs). See C2R-LNX-014.

### `b7397aa9d` Propagate Clang frontend failures through strict C2Rust translation

- Compiler files: [C++ exporter status](../c2rust-ast-exporter/src/AstExporter.cpp), [Rust exporter bridge](../c2rust-ast-exporter/src/lib.rs), [strict translation driver](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo frontend regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-015.

### `c86d79a18` Pass custom-named compilation databases to Clang without dropping flags

- Compiler files: [translation driver](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo frontend regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-016.

### `3a6674b50` Reject a missing C source in strict mode before considering cached Rust output

- Compiler files: [translation driver](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo frontend regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-017.

### `386464ca8` Locate and explain unproved freestanding object bounds

- Compiler files: [bound provenance and hidden call arguments](../c2rust-transpile/src/translator/mod.rs), [dynamic object-size builtin reporting](../c2rust-transpile/src/translator/builtins.rs).
- Test path: [shell-free Cargo object-bounds regression](../c2rust/tests/freestanding_object_bounds.rs). See C2R-LNX-018. This change does not add a proof or weaken FORTIFY.

### `0eaf0a36f` Run all 13 migration compiler regressions from Cargo without Bash

- Test path: [shell-free Cargo integration runner](../c2rust/tests/freestanding_x86_regressions.rs). It directly invokes native Clang, C2Rust, rustc, native and mixed fixture binaries, and nm as needed. The C fixture files and expected results are unchanged.
- Verification: the former runner failed when a Bash invocation on PATH could not succeed; the new runner passes all 13 individually under the same restriction. The PowerShell CI regression command runs these 13 plus five other shell-free integration tests, with 12 transpiler unit tests in the separate library command.

### `d187f673f` Reject empty strict selections and diagnose missing relative inputs

- Compiler files: [compilation-database path resolution](../c2rust-transpile/src/compile_cmds/mod.rs), [driver selection](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free strict driver regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-019 and C2R-LNX-020.

### `4273f49ae` Reject strict C-to-Rust output name collisions before writing

- Compiler files: [driver output planning](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free strict driver regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-021.

### `38e75001c` Trap a zero divisor in freestanding x86-64 unsigned runtime operations

- Compiler files: [operator and compound-assignment lowering](../c2rust-transpile/src/translator/operators.rs).
- Test path: [shell-free Cargo integration runner](../c2rust/tests/freestanding_x86_regressions.rs) and [C differential fixture](../tests/integration/x86-freestanding-dynamic-division). See C2R-LNX-022.

### `25489247a` Emit valid Rust module paths for digit-led C names

- Compiler files: [driver output and identifier normalization](../c2rust-transpile/src/lib.rs), consumed by the existing [module declaration emitter](../c2rust-transpile/src/build_files/mod.rs).
- Test path: [shell-free Cargo driver regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-023.

### `352eb3d41` Reject incompatible configurations for one C source in strict mode

- Compiler files: [compilation-database decoding and configuration validation](../c2rust-transpile/src/compile_cmds/mod.rs), [strict driver error propagation](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo driver regressions](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-024.

### `1b9475c82` Preserve physical paths when emitting in-place Rust module declarations

- Compiler files: [module path resolution](../c2rust-transpile/src/build_files/mod.rs), [Rust library template](../c2rust-transpile/src/build_files/lib.rs.hbs), [strict output preflight](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo driver regressions](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-025.

### `1c095719d` Preflight strict build metadata paths and cached translation units

- Compiler files: [strict output plan](../c2rust-transpile/src/lib.rs), [reserved build metadata names](../c2rust-transpile/src/build_files/mod.rs).
- Test path: [shell-free Cargo driver regressions](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-026 and C2R-LNX-027.

### `fb336ea5c` Resolve strict binary selectors against the normalized C input plan

- Compiler files: [binary-name normalization and selected-input validation](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free Cargo driver regressions](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-028.

### `523980060` Preserve Unix command-line argument bytes in generated entry points

- Compiler files: [hosted main wrapper generation](../c2rust-transpile/src/translator/main_function.rs).
- Test path: [native-versus-translated Cargo regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-029.

### `a8bd6e753` Preserve Unix environment bytes in generated entry points

- Compiler files: [hosted main wrapper generation](../c2rust-transpile/src/translator/main_function.rs).
- Test path: [native-versus-translated Cargo regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-030.

### `388a5a598` Require a defined C main for strict binary targets

- Compiler files: [driver validation after typed AST conversion](../c2rust-transpile/src/lib.rs).
- Test path: [shell-free strict binary Cargo regression](../c2rust/tests/frontend_error_status.rs). See C2R-LNX-031.

### `071d10e0a` Preserve preferred C alignment and checked unsigned widening

- Compiler files: [Clang preferred-alignment export](../c2rust-ast-exporter/src/AstExporter.cpp), [arithmetic overflow lowering](../c2rust-transpile/src/translator/builtins.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [preferred-alignment fixture](../tests/integration/x86-freestanding-c-preferred-alignment), [mixed-width overflow fixture](../tests/integration/x86-freestanding-mixed-overflow). See C2R-LNX-032 and C2R-LNX-033.

### `35cb60426` Compute generic overflow exactly before converting to the C result type

- Compiler files: [generic overflow arithmetic lowering](../c2rust-transpile/src/translator/builtins.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [exact-result C fixture](../tests/integration/x86-freestanding-overflow-result-type). See C2R-LNX-034.

### `ad8fd1f99` Preserve unsigned 128-bit overflow when storing a narrower integer

- Compiler files: [unsigned overflow result-domain planning](../c2rust-transpile/src/translator/builtins.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [unsigned 128-bit narrowing C fixture](../tests/integration/x86-freestanding-overflow-u128-narrow). See C2R-LNX-035.

### `16eb0d474` Retain sign and 128-bit magnitude for generic checked arithmetic

- Compiler files: [full-width sign/magnitude lowering](../c2rust-transpile/src/translator/builtins.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [mixed signed 128-bit C fixture](../tests/integration/x86-freestanding-overflow-i128-mixed). See C2R-LNX-036.

### `a7aa7ad63` Retain explicit typedef alignment for ordinary C `_Alignof`

- Compiler files: [Clang trait-expression export](../c2rust-ast-exporter/src/AstExporter.cpp).
- Test path: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), `c_alignof_retains_alignment_overrides_on_typedefs`. See C2R-LNX-037.

### `5d6589e9f` Retain the value of a labeled GNU C statement-expression tail

- Compiler files: [statement-expression result recognition](../c2rust-transpile/src/translator/mod.rs) and [typed CFG exits](../c2rust-transpile/src/cfg/mod.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [labeled statement-expression fixture](../tests/integration/x86-freestanding-labeled-stmt-result). See C2R-LNX-038.

### `ee4d5e4be` Preserve GNU inline assembly operand identity and evaluation

- Compiler files: [assembly operand conversion and template rewriting](../c2rust-transpile/src/translator/assembly.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [memory dependency fixture](../tests/integration/x86-asm-dependency-memory), and [tied-place and order fixtures](../tests/integration/x86-asm-tied-output-place). See C2R-LNX-039 through C2R-LNX-041.

### `971f269d1` Preserve packed C asm outputs without forming Rust references

- Compiler files: [raw output-place code generation](../c2rust-transpile/src/translator/assembly.rs), [raw tied-cast helper](../c2rust-asm-casts/src/lib.rs).
- Test path: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), `tied_asm_can_write_an_unaligned_packed_output`. See C2R-LNX-040.

### `530c29d5b` Retain conditional jumps and side effects in compound GNU for steps

- Compiler files: [for-step control-flow lowering](../c2rust-transpile/src/cfg/mod.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs) and [compound-step fixture](../tests/integration/x86-freestanding-for-step-compound-goto). See C2R-LNX-042.

### `9f293b089` Lower discarded GNU blocks through transparent wrappers in the enclosing CFG

- Compiler files: [discarded GNU expression recognition and control-flow lowering](../c2rust-transpile/src/cfg/mod.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs), [nested extension step](../tests/integration/x86-freestanding-for-step-extension), and [bare discarded expression](../tests/integration/x86-freestanding-bare-statement-expression). See C2R-LNX-043.

### `e5b0304ac` Retain native C string literal types and static storage

- Compiler files: [Clang argument augmentation](../c2rust-ast-exporter/src/AstExporter.cpp), [literal address and pointer decay](../c2rust-transpile/src/translator/pointers.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs) and [C string diagnostic, type, macro and storage fixtures](../tests/integration/x86-freestanding-c-string-policy). See C2R-LNX-044.

### `428d746a8` Keep nested static field addresses as checked linker relocations

- Compiler files: [static initializer classification and direct field-chain recognition](../c2rust-transpile/src/translator/mod.rs).
- Test paths: [shell-free Cargo runner](../c2rust/tests/freestanding_x86_regressions.rs) and [nested static address fixture](../tests/integration/x86-freestanding-nested-static-address). See C2R-LNX-045.

### `f95db80dc` Normalize x86 `qi` and `iq` assembly alternatives

- Compiler files: [assembly constraint parsing](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [byte register versus immediate](../tests/integration/x86-asm-byte-register-immediate-alternative). See C2R-LNX-046.

### `2f6dce248` Keep opaque C object pointers thin through tied register conversion

- Compiler files: [tied assembly pointer lowering](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [tied opaque object pointer](../tests/integration/x86-asm-tied-opaque-pointer). See C2R-LNX-047.

### `0e87c1bac` Reserve aligned record tuple-constructor names in value scope

- Compiler files: [top-level naming](../c2rust-transpile/src/translator/mod.rs) and [root reservation](../c2rust-transpile/src/renamer.rs).
- Test paths: [global C ABI](../tests/integration/x86-aligned-record-value-namespace), [parameter and local bindings](../tests/integration/x86-aligned-record-local-namespace). See C2R-LNX-048.

### `cc7f1db7e` Keep empty GNU assembly register barriers

- Compiler files: [assembly lowering](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [empty tied and read-write register](../tests/integration/x86-asm-empty-register-tie). See C2R-LNX-049.

### `2bce6bdfb` Lower the supported x86-64 freestanding caller-address builtin

- Compiler files: [builtin conversion](../c2rust-transpile/src/translator/builtins.rs).
- Test path: [local caller-address ABI control](../tests/integration/x86-freestanding-caller-address). See C2R-LNX-050.

### `2f71072e5` Preserve read-only storage for freestanding C integer tables

- Compiler files: [static-definition lowering](../c2rust-transpile/src/translator/mod.rs).
- Test path: [native storage-class and ABI controls](../tests/integration/x86-freestanding-constant-tables). See C2R-LNX-051.

### `1fb59bee2` Pair C variable types and initializers with the initialized definition

- Compiler files: [AST exporter variable declarations](../c2rust-ast-exporter/src/AstExporter.cpp).
- Test path: [extern/tentative/initialized array chain](../tests/integration/x86-freestanding-completed-array-definition). See C2R-LNX-052.

### `6d3ffdad6` Preserve freestanding weak data storage and link-time lookup

- Compiler files: [static bindings and linkage](../c2rust-transpile/src/translator/mod.rs).
- Test path: [independent strong C override](../tests/integration/x86-freestanding-weak-variables). See C2R-LNX-053.

### `0fe648aea` Preserve the unsafe context of compiler-generated static zero storage

- Compiler files: [deferred static initializer emission](../c2rust-transpile/src/translator/mod.rs).
- Test path: [omitted union and deferred address](../tests/integration/x86-freestanding-deferred-zero-constructor). See C2R-LNX-054.

### `5d60d48d5` Keep known-zero C bitfield initializers in freestanding statics

- Compiler files: [static scan](../c2rust-transpile/src/translator/mod.rs) and [record literal emission](../c2rust-transpile/src/translator/structs.rs).
- Test path: [zero and nonzero bitfield inputs](../tests/integration/x86-freestanding-zero-bitfield-init). See C2R-LNX-055.

### `e8f392efb` Emit direct symbolic relocations for static pointer-width integer slots

- Compiler files: [static scan, placeholder and storage emission](../c2rust-transpile/src/translator/mod.rs).
- Test path: [nested static address and original C consumer](../tests/integration/x86-freestanding-address-integer-relocation). See C2R-LNX-056.

### `a3efa723b` Preserve byte width for fixed x86 accumulator operands

- Compiler files: [post-pairing register selection](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [fixed byte and word accumulator controls](../tests/integration/x86-freestanding-fixed-byte-accumulator). See C2R-LNX-057.

### `9235ac271` Keep constant pointer choices in static storage

- Compiler files: [static scan and pointer-arm recognition](../c2rust-transpile/src/translator/mod.rs).
- Test path: [symbol, nested null casts, and a native consumer](../tests/integration/x86-freestanding-static-pointer-choice). See C2R-LNX-058.

### `17eb41330` Preserve lexical extern function redeclarations

- Compiler files: [AST exporter declaration statements](../c2rust-ast-exporter/src/AstExporter.cpp) and [Rust declaration statement conversion](../c2rust-transpile/src/translator/mod.rs).
- Test path: [two scopes and same-scope repeats](../tests/integration/x86-repeated-block-function-prototype). See C2R-LNX-059.

### `12d946d3b` Preserve Clang byte layout and runtime index evaluation for offsetof

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), [typed offset conversion](../c2rust-transpile/src/c_ast/conversion.rs), [expression traversal](../c2rust-transpile/src/c_ast/iterators.rs), [Rust expression lowering](../c2rust-transpile/src/translator/mod.rs).
- Test path: [packed layout with two indices and a discarded value](../tests/integration/x86-freestanding-runtime-offset). See C2R-LNX-060.

### `06284cbd0` Preserve evaluation and type conversions for GNU omitted conditionals

- Compiler files: [AST traversal](../c2rust-ast-exporter/src/AstExporter.cpp) and [Rust expression lowering](../c2rust-transpile/src/translator/mod.rs).
- Test path: [mixed-width selection with side effects and discarded result](../tests/integration/x86-freestanding-omitted-choice). See C2R-LNX-061.

### `050e748b4` Recover a provably constant comparison over a C automatic integer

- Compiler files: [Clang AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp).
- Test paths: [optimized proof and negative controls](../tests/integration/x86-freestanding-constant-p-local), [unoptimized behavior](../tests/integration/x86-freestanding-constant-p-noopt). See C2R-LNX-062.

### `9d4a779b7` Dispatch a C goto after the lexical cleanup boundary

- Compiler files: [CFG construction and incremental lowering](../c2rust-transpile/src/cfg/mod.rs).
- Test path: [outward goto and cleanup order](../tests/integration/x86-freestanding-cleanup-outward-goto). See C2R-LNX-063.

### `dc1d06796` Route break and continue after the lexical cleanup boundary

- Compiler files: [outward target classification and propagation](../c2rust-transpile/src/cfg/mod.rs).
- Test path: [loop-control cleanup order](../tests/integration/x86-freestanding-cleanup-loop-exit). See C2R-LNX-064.

### `aaa6733ea` Preserve the widths and names of fixed x86 integer template operands

- Compiler files: [GNU constraint parsing and inline assembly template lowering](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [native-versus-Rust nonprivileged arithmetic with fixed operands](../tests/integration/x86-freestanding-fixed-register-template). See C2R-LNX-065.

### `84711ded7` / `b8791435d` Retain C local register bindings

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp) and [hosted/freestanding inline assembly lowering](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [fixed register versus ordinary C operand bindings](../tests/integration/x86-freestanding-local-register-binding). See C2R-LNX-066.

### `706c7f784` Retain the input of an empty register barrier

- Compiler files: [inline assembly lowering](../c2rust-transpile/src/translator/assembly.rs).
- Test path: [empty barrier with a once-only side effect](../tests/integration/x86-freestanding-asm-input-barrier). See C2R-LNX-067.

### C2R-LNX-068 Reject an unrepresentable x86 reserved clobber

- Compiler file: [inline assembly lowering](../c2rust-transpile/src/translator/assembly.rs), `convert_asm_inner`.
- Test path: [native caller and unsupported clobber](../tests/integration/x86-freestanding-reserved-clobber), part of the standard Cargo test runner. This entry prevents invalid code generation; support for translating this case is still open.

### C2R-LNX-069 Rename an isolated RBX-family scratch clobber

- Compiler file: [AT&T inline assembly lowering](../c2rust-transpile/src/translator/assembly.rs), `rename_linux_x86_64_att_rbx_clobber` and `convert_asm_inner`.
- Test path: [native caller, reserved candidate and width modifier](../tests/integration/x86-freestanding-reserved-clobber), with a retained high-byte rejection. Linux evidence: unchanged Curve25519 KUnit, three passes in each image with benchmarks enabled.

### C2R-LNX-070 Retain a runtime extent for direct object-size queries

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), [builtin lowering](../c2rust-transpile/src/translator/builtins.rs), and [ordinary call lowering](../c2rust-transpile/src/translator/mod.rs).
- Test path: [local array and rejected effectful query](../tests/integration/x86-freestanding-dynamic-direct-array-bound). The earlier fixed bound fixture continues to guard an unproved runtime struct member.

### C2R-LNX-071 Honor Clang's directed compatibility for hidden bounds

- Compiler files: [builtin lookup](../c2rust-transpile/src/translator/builtins.rs) and [incoming object-size metadata](../c2rust-transpile/src/translator/mod.rs).
- Test path: [two permitted builtin directions and a rejected reversal](../tests/integration/x86-freestanding-dynamic-compatible-modes). Cross-call bound forwarding retains its previous exact-mode rule.

### C2R-LNX-072 Recover a local character-array extent through C pointer addition

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `dynamicCharArrayIndex`.
- Test path: [direct and commuted pointer additions](../tests/integration/x86-freestanding-dynamic-array-add), including explicit alias and signed-offset rejection.

### C2R-LNX-073 Preserve caller bounds through a query-only inline wrapper

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inlineWholeObjectSizeQuery` and `VisitCallExpr`.
- Test path: [fixed and runtime enclosing-object queries through a private C wrapper](../tests/integration/x86-freestanding-dynamic-inline-wrapper), with retained indirect-call, mode-1 and side-effect rejections.

### C2R-LNX-074 Preserve a query through a bounded private C wrapper chain

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inlineObjectSizeForwardingStep` and `inlineWholeObjectSizeQuery`.
- Test path: [fixed and runtime bounds through three wrappers](../tests/integration/x86-freestanding-dynamic-inline-chain), with a negative control for pointer changes.

### C2R-LNX-075 Keep instrumented wrappers out of object-size query expansion

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), code-generation flags threaded through `TranslateConsumer`.
- Test path: [the same inline wrapper](../tests/integration/x86-freestanding-dynamic-inline-wrapper), with a standard Cargo test that proves native function-entry instrumentation before checking strict rejection.

### C2R-LNX-076 Track selected pointer identity across argument permutations

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `forwardedArgument` and `inlineWholeObjectSizeQuery`.
- Test path: [two pointers and a scalar forwarded out of order](../tests/integration/x86-freestanding-dynamic-inline-arguments), including an ignored argument with a side effect.


### C2R-LNX-077 Carry fixed unsigned-word array byte strides through dynamic bounds

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `dynamicArrayIndex`; [AST decoder](../c2rust-transpile/src/c_ast/conversion.rs); [Rust lowering](../c2rust-transpile/src/translator/mod.rs), `lower_array_remaining`.
- Test path: [mode-0 and mode-1 word bounds, including the hidden parameter](../tests/integration/x86-freestanding-dynamic-word-array); unproved wide offsets remain rejected.


### C2R-LNX-078 Select the proved size of the selected array

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `conditionalArrayBounds`; [AST decoder](../c2rust-transpile/src/c_ast/conversion.rs); [Rust lowering](../c2rust-transpile/src/translator/mod.rs), `lower_conditional_exact`.
- Test path: [conditional fixed object sizes](../tests/integration/x86-freestanding-dynamic-array-choice), including direct mode 0, hidden mode 1, and continued rejection of a volatile selector.


### C2R-LNX-079 Carry proved minimum whole-object bounds

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `supportsProvedDynamicArrayMode`, `conditionalArrayBounds`, and `VisitCallExpr`.
- Test paths: [mode-2 direct and hidden word arrays](../tests/integration/x86-freestanding-dynamic-min-object) and [mode-2 array selection](../tests/integration/x86-freestanding-dynamic-min-choice). The word-array fixture includes the distinct mode-3 negative control.


### C2R-LNX-080 Preserve a real inline helper body while carrying a proved size

- Compiler files: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inferPrivateInlineBound`, declaration and call metadata; [AST decoder](../c2rust-transpile/src/c_ast/conversion.rs); [Rust lowering](../c2rust-transpile/src/translator/mod.rs), private inline object-size parameter and rejection.
- Test path: [effectful private inline helper](../tests/integration/x86-freestanding-dynamic-effectful-helper), including fixed and runtime cases, opaque calls, mere inherited size, and an escaped helper.

### C2R-LNX-081 Distinguish an audited opaque mode-1 entry from a failed bound proof

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `firstEvaluationEntry`, `isSeparatelyCompiledEntry`, `isNativeOpaqueEntryMemberBound`, and the ordinary Clang hidden argument in `VisitCallExpr`.
- Test path: [separately compiled opaque entry](../tests/integration/x86-freestanding-dynamic-opaque-entry), with an exact local member, same-file caller, live export marker, reassignment, runtime allocation and ThinLTO controls.

### C2R-LNX-082 Carry an unsigned computed index into a known array bound

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `isOptimizedKernelArrayProfile`, `isProvedArrayIndexSum`, and `dynamicArrayIndex`; the unchanged [Rust emission](../c2rust-transpile/src/translator/mod.rs) applies `lower_array_remaining` to the original C-width expression.
- Test path: [mode-0 and mode-2 direct sizes and a hidden mode-1 bound from a computed subscript](../tests/integration/x86-freestanding-dynamic-array-offset-sum), including overflow rollover and a volatile control.

### C2R-LNX-083 Emit a freestanding byte fill without Rust libc

- Compiler file: [Rust builtin lowering](../c2rust-transpile/src/translator/builtins.rs), `__builtin_memset` when `emit_no_std` is set.
- Test path: [native-versus-unmodified-generated byte fills](../tests/integration/x86-freestanding-builtin-byte-fill), including used and discarded outputs, argument effects, zero length and byte truncation.

### C2R-LNX-084 Preserve the native unknown extent of an audited external word cursor

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `isUncalledInlineReference`, `isSeparatelyCompiledEntry`, `isOpaqueCursorUse`, `isNativeOpaqueWordCursor`, and the ordinary mode-0/mode-1 query lowering.
- Test path: [externally supplied word cursor](../tests/integration/x86-freestanding-dynamic-opaque-cursor), with compared original memory effects, a dead header chain, live callers, assignment, comparison, address escape and ThinLTO exclusions.

### C2R-LNX-085 Prove an opaque cursor in a discarded-result overlapping move

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `isOpaqueCursorUse` and `isTiedLocalIntegerIdentity`. [The existing no-std Rust emitter](../c2rust-transpile/src/translator/builtins.rs) continues to use overlap-preserving `core::ptr::copy`.
- Test path: [native-versus-unchanged-generated opaque overlapping moves](../tests/integration/x86-freestanding-dynamic-opaque-memmove), including both directions, escaping result, same-file known extent and unsupported assembly.

### C2R-LNX-086 Call the target's existing memcmp ABI from freestanding x86-64 Linux Rust

- Compiler file: [Rust builtin lowering](../c2rust-transpile/src/translator/builtins.rs), the scoped no-std `__builtin_memcmp` branch. The hosted `convert_libc_fns` path and fortification bound logic are unchanged.
- Test path: [native-versus-unchanged-generated byte comparison](../tests/integration/x86-freestanding-builtin-byte-compare), with a test-supplied C-runtime symbol, unsigned-byte order, equality, zero count, discarded-result effects and hosted output control.

### C2R-LNX-087 Preserve the native enclosing extent across an audited private word helper

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inferPrivateInlineBound`, `isPrivateInlineWordPointer` and `isPrivateInlineWordActual`. The existing mode-0 private Rust slot supplies the native common value to both direct queries; no change to explicit C hidden ABI.
- Test path: [branching word helper](../tests/integration/x86-freestanding-dynamic-word-helper), with distinct direct-member and through-helper results, effects of both branches, and opaque argument, changed-pointer and address-escape controls.

### C2R-LNX-088 Preserve scalar fortification checks and a proved opaque inline-word tail call

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inferPrivateInlineBound`, `isScalarWordBoundConsumer`, `plainWordParameter` and `isGuardedOpaqueInlineWordActual`. Keep the checker and write in the original order; no blanket substitution for unknown provenance or out-of-scope callers.
- Test path: [guarded inline word call](../tests/integration/x86-freestanding-dynamic-guarded-word-helper), with known enclosing extent, native opaque sentinel, early exit without effects, and prior-effect, known-peer, live-caller and non-tail controls.

### C2R-LNX-089 Separate the prefix provenance proof from safe trailing work

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `isGuardedOpaqueInlineWordActual` and its checked suffix walk. Preserve the existing prefix and incoming pointer rules.
- Test path: [non-tail word helper](../tests/integration/x86-freestanding-dynamic-post-clear), with validated loop writes, early exit, both bounds and rejected labels, assumptions, escape and reassignment.

### C2R-LNX-090 Distinguish unrelated kernel export metadata from private helper references

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `inferPrivateInlineBound`, `isUnrelatedKernelExport` and existing `isTiedLocalIntegerIdentity`. Preserve the exact relocation and the direct-call-only contract.
- Test path: [private word helper with unrelated assembly](../tests/integration/x86-freestanding-private-word-export), with retained ELF relocation and strict textual-reference, collision and unrecognized-code controls.

### C2R-LNX-091 Distinguish dormant header assembly from live ABI references

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `indexFunctionReferences`, `isUncalledInlineFunction` and the private signature audit. The file-scope exporter restrictions apply through the full dormant inline chain.
- Test path: [dormant inline assembly](../tests/integration/x86-freestanding-dormant-inline-asm), with native versus unchanged generated output, linked symbol checks and live, retained, escaped and exported negatives.

### C2R-LNX-092 Separate live x86 assembly effects from private symbol binding

- Compiler file: [AST exporter](../c2rust-ast-exporter/src/AstExporter.cpp), `isAsmUnrelatedToPrivateWordHelper` and `CallAudit`. Keep typed reference checks and the original semantics of emitted code; reject unproved textual binding.
- Test path: [inline assembly and private bounds](../tests/integration/x86-freestanding-dormant-inline-asm), with native versus unchanged Rust for word-straddling atomics, bound preservation and symbol/directive/splicing controls.

### C2R-LNX-093 Preserve fixed x86 naked register names in inline assembly

- Compiler file: [Rust inline assembly lowering](../c2rust-transpile/src/translator/assembly.rs), `rewrite_asm` and the x86 fixed-register callback. Do not silently drop `%V` when the physical name cannot be proved.
- Test path: [bare-register assembly operands](../tests/integration/x86-freestanding-bare-register), with exact native/Rust object bytes and a fail-closed allocator-selected control.
