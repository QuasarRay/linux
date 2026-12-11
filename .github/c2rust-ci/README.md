# Linux tests against C2Rust output

The workflow checks pushes and pull requests for `c2rust-v7.3.8`. It
runs on Ubuntu 24.04 x86-64 with PowerShell and the pinned Linux source.
A shared release C2Rust build selects current stable Rust and Cargo. Each
profile verifies and uses the same compiler bundle. The aggregate
**C2Rust validation complete** check requires evidence from every profile.

See [CI evidence and replay](OBSERVABILITY.md) for the Actions summary,
downloadable artifacts and one-profile reproduction on a local clone.
[profiles.json](profiles.json) supplies both the Actions matrix and the
profile contracts used by the local runner.

| Job | Unchanged original test | Production object replaced by C2Rust output |
| --- | --- | --- |
| printf | Original KUnit `printf` (28 cases) and `scanf` (22 cases), then unfiltered KUnit on the same images | `lib/vsprintf.o` |
| alloc-format | Original KUnit `printf` suite (28 cases); unchanged test object imports `kvasprintf` | `lib/kasprintf.o` |
| kernel-entry | Boot to the original KUnit `exec` case (1 result); verifies translated `start_kernel`, not Rust exec logic | `init/main.o` |
| kernel-init-task | Original `exec` boot sentinel (1 case); verifies initialized task bytes and the original stack-address relocation in both linked kernels, not Rust exec logic | `init/init_task.o` |
| sysctl | Original in-kernel KUnit `sysctl_test` suite (10 cases), then the original userspace `sysctl.sh` (12 case IDs, 63 repetitions) | `kernel/sysctl.o` |
| uuid | Original KUnit `uuid` suite (8 cases) | `lib/uuid.o` |
| uuid-fortified | Same original KUnit `uuid` suite (8 cases), with fortification | `lib/uuid.o` |
| string | Original KUnit `string` suite (28 cases, including all four original benchmarks enabled in this dedicated configuration) | `lib/string.o` |
| base64 | Original KUnit `base64` suite (4 cases including the original performance case) | `lib/base64.o` |
| base64-fortified | Same four original Base64 KUnit cases with compiled `CONFIG_FORTIFY_SOURCE=y`; verifies both linked encoder and decoder symbols | `lib/base64.o` |
| glob | Original KUnit `glob` suite (64 parameter instances in one test) | `lib/glob.o` |
| kfifo | Original KUnit `kfifo` suite (10 cases) | `lib/kfifo.o` |
| string-helpers | Original KUnit `string_helpers` suite (4 cases) | `lib/string_helpers.o` |
| seq-buf | Original KUnit `seq_buf` suite (13 cases) | `lib/seq_buf.o` |
| sort | Original KUnit `lib_sort` suite (one case sorts 1,000 then 999 elements) | `lib/sort.o` |
| gcd | Original KUnit `math-gcd` suite (11 parameter instances) | `lib/math/gcd.o` |
| int-pow | Original KUnit `math-int_pow` suite (9 parameter instances) | `lib/math/int_pow.o` |
| int-sqrt | Original KUnit `math-int_sqrt` suite (21 parameter instances) | `lib/math/int_sqrt.o` |
| rational | Original KUnit `rational` suite (8 parameter instances) | `lib/math/rational.o` |
| list-sort | Original KUnit `list_sort` suite (1 case) | `lib/list_sort.o` |
| int-log | Original KUnit `math-int_log` suite (17 parameter instances in two cases) | `lib/math/int_log.o` |
| cmdline | Original KUnit `cmdline` suite (9 cases) | `lib/cmdline.o` |
| polynomial | Original KUnit `math-polynomial` suite (16 parameter instances) | `lib/math/polynomial.o` |
| prime-numbers | Original KUnit `math-prime_numbers` suite (one case comparing candidates from 2 through 65,535) | `lib/math/prime_numbers.o` |
| linear-ranges | Original KUnit `linear-ranges-test` suite (4 cases) | `lib/linear_ranges.o` |
| ratelimit | Original KUnit `lib_ratelimit` suite (2 slow cases, including stress) | `lib/ratelimit.o` |
| hexdump-builtin | Original built-in `lib/test_hexdump.c` (1,184 checks); KUnit `exec` is only the reboot sentinel | `lib/hexdump.o` |
| hexdump-builtin-fortified | Same 1,184 unchanged checks with compiled `CONFIG_FORTIFY_SOURCE=y`; rejects absent original test imports or an unverified Rust object link | `lib/hexdump.o` |
| bitmap-builtin | Original built-in `lib/test_bitmap.c` (391,544 checks); KUnit `exec` is only the reboot sentinel | `lib/bitmap.o` |
| bitmap-str-builtin | Same original bitmap test on separate images, not additional unique checks | `lib/bitmap-str.o` |
| kstrtox-builtin | Original built-in `lib/test-kstrtox.c` (591 vectors in 24 groups); test completion is verified from the original initcall without assertion warnings | `lib/kstrtox.o` |
| xarray-builtin | Original built-in `lib/test_xarray.c` (6,782,383 assertions in this configuration; multi-index support is off) | `lib/xarray.o` |
| rbtree-builtin | Original built-in `lib/rbtree_test.c` basic and augmented checks, including original benchmark loops | `lib/rbtree.o` |
| xarray-multi-builtin | Original built-in XArray with HugeTLBFS selecting multi-index support (158,825,700 checks under the original suite counter) | `lib/xarray.o` |
| interval-tree-builtin | Original built-in `lib/interval_tree_test.c` default checks; optional span iterator is not enabled | `lib/interval_tree.o` |
| crc16 | Full original `crc` KUnit suite, including its enabled benchmarks; two cases directly use the replaced CRC16 API | `lib/crc/crc16.o` |
| crc32 | Same original `crc` suite on separate images; six cases directly use replaced CRC32, CRC32-BE or CRC32C APIs | `lib/crc/crc32-main.o` |
| crc32-scalar | The same original `crc` suite with QEMU CRC32 and carry-less multiply acceleration disabled; verifies the software fallback in the CRC32 object | `lib/crc/crc32-main.o` |
| memcat-p-builtin | Original built-in `lib/test_memcat_p.c` checks the resulting pointer array, including order and 254 non-null entries | `lib/memcat_p.o` |
| objagg-builtin | Original built-in `lib/test_objagg.c`: no-delta, delta and hints routines | `lib/objagg.o` |
| parman-builtin | Original built-in `lib/test_parman.c`: priority insert/remove and final array check | `lib/parman.o` |
| cpumask-wide | Original `cpumask` KUnit suite (6 cases), crossing one 64-bit mask word with 65 runtime CPU IDs | `lib/find_bit.o` |
| prandom | Original non-cryptographic `prandom` KUnit suite (2 cases) | `lib/random32.o` |
| checksum | Original x86-64 `checksum` KUnit suite (5 cases; 3 directly call the Rust `csum_partial`) | `arch/x86/lib/csum-partial_64.o` |
| workqueue | Original `exec` boot sentinel and configured unfiltered KUnit on a kernel with the linked Rust workqueue object; not proof every suite calls it | `kernel/workqueue.o` |
| workqueue-ww-mutex | Original built-in wound/wait mutex selftests with an `exec` boot sentinel; CI lane has not been validated on GitHub | `kernel/workqueue.o` |
| curve25519 | Original x86-64 `curve25519` KUnit suite (3 cases, including its enabled benchmark) | `lib/crypto/curve25519.o` |

Each profile translates the selected original Kbuild compile command,
compiles the unchanged Rust output and relinks it into the original C
kernel. The runner records the original and Rust object identities,
Kbuild archive members, linked symbol and relocation evidence, settings
used by Kbuild, and SHA-256 manifests for the generated source. It locks
its Kbuild output directory and restores the C object after the relink.

The original test objects stay unchanged. Named imports are verified for
the profiles that declare them. QEMU captures scoped instruction traces
of selected production symbols and original serial output for both
variants. The runner verifies the original KUnit case identities and
normal guest restart. Each boot's result and its raw log are retained.

The string-to-number, red-black tree, interval-tree and mutex profiles
require `CONFIG_BUG=y`, `CONFIG_GENERIC_BUG=y` and a populated original
warning table. Sysctl's userspace guest runs the original
`tools/testing/selftests/sysctl/sysctl.sh` through its unchanged
shebang. The archive digest, script digest and both guest outcomes are
available in CI.

The compiler job runs the library tests, CLI regressions, token
integration test and six focused translation tests. The snapshot
driver that requests a legacy nightly is excluded from this stable
gate. The emitted modern-varargs Cargo project has a separate test that
records its requested channel, builds with the selected stable toolchain
and runs its original C caller. The compiler source and original Linux
test sources remain the baseline supplied by the package.

The printf and workqueue profiles include an unfiltered KUnit pair.
Exact case parity includes skip status and reason. A divergence
triggers another boot of the same native image for attribution. The
original comparison remains in the verdict and the artifacts.

The `string-fortified` lane runs the unchanged original string KUnit suite, including its enabled benchmarks, on native and mixed images with `CONFIG_FORTIFY_SOURCE=y`. It asserts that the compiled original tests still reference fortification and the production string functions. It does not imply fortified coverage for any other subsystem.

The `uuid-fortified` lane keeps the original eight UUID KUnit cases unchanged and requires `CONFIG_FORTIFY_SOURCE=y` in the compiled configuration. It checks that the original test object imports all six checked production UUID/GUID functions and that the mixed image links them from the unchanged C2Rust output. It does not claim coverage of the separate upstream fortification tests.

## Publishing

Use the extracted package's `PUBLISH.md` for the vendor prerequisite,
preview and staging instructions. The review branch produces the
**C2Rust validation complete** check on a pull request targeting the
migration branch. Its GitHub job summaries and evidence bundles give
reviewers the complete run record.

## Inline assembly and Objtool

The compiler job builds Objtool from the pinned kernel. It translates a
GNU inline-assembly fixture, checks for Rust assembly and ADC in the
objects, and runs an original C caller against the Clang and Rust
outputs. A GCC-built fixture also runs through Objtool and the caller as
an independent native control. Every profile verifies its staged
production objects and support objects using Kbuild's Objtool with
warnings treated as errors.
