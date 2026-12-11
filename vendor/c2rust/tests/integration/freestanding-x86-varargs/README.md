# Modern Rust variadic arguments on x86-64 System V

Use `c2rust-transpile --modern-x86-va-list` when targeting Rust 1.99 or newer.
The flag only affects targets for which Clang identifies an x86-64 System V
`va_list`; the previous translation is the default.

C array-to-pointer decay forwards the original cursor, so Rust uses a raw pointer
at those calls, not `VaList::clone`. Only C `va_copy` and initialization from
Rust's own variadic argument create an independent Rust cursor. Record fields and
implicitly initialized cursors are not supported by this mode.

Run `./run.sh /path/to/c2rust-transpile` on x86-64 Linux. The native baseline and
mixed executable check that forwarding preserves cursor identity, explicit copying
retains separate offsets, and vararg reads interoperate across the two compilers.
