# Linux migration coverage index

Pinned upstream source: Linux v7.3.8, `5c986616994475d0e5f56f22dfddd2fadcd2c07b`. This is an evidence index, not a declaration of full coverage.

The first string-to-number, red-black tree and interval-tree runs linked the Rust objects and completed the original initcalls, but were not verified assertion passes. Their archived configurations disabled `CONFIG_BUG`, which suppresses these tests' original warning-based failures. See the [defect ledger and corrected replay criteria](linux-c2rust-defect-history.md).

## Native comparison integrity

`C2R-CI-002` found that a reused local Kbuild directory could retain the last
Rust-linked `vmlinux.o` after the original object was copied back. This does not
undo evidence of unchanged Linux test execution or a verified Rust body in the
mixed image. It does mean that a historical native/mixed comparison from such a
cache is not independently trusted until revalidated. The matrix below is an
inventory of original observed outcomes, not an assertion that all historical
native images have been revalidated after the cache fix.

The corrected runner rejects legacy caches and interrupted swaps; both native and
Rust-linked phases must relink `vmlinux.o`. The associated bundle's
`native-relink-revalidation` evidence lists the profiles freshly revalidated by
this gate. Other profiles are tracked separately and do not count as corrected
parity evidence. A native Kbuild pass is never direct transformed-code coverage. A relink also does
not prove the requested settings were compiled. After C2R-CI-003 the
runner verifies the generated Kconfig assignments and archives them with
the requested configuration; older copied-profile results with mismatched
compiled settings are not credited for the requested settings.

## Booting the translated x86-64 kernel entry object

With compiler `428d746a8`, untouched Rust from `init/main.c` compiled
for the kernel target and replaced only `init/main.o`, with the
freestanding C2Rust bitfield support included. Kernel boot reached the
original KUnit `exec` case on both images and it passed 1/1. This is
boot evidence for the translated entry code, not coverage of Rust `exec`
logic, which was not transplanted. The linked Rust `start_kernel` matches
its object outside 88 relocation fields; the native C entry is distinct.

A subsequent x86-64 image using the same exact compiler simultaneously
replaced `init/main.o`, `lib/base64.o`, and `lib/glob.o`. Separate boots
of this one image passed the unchanged original `exec` 1/1, Base64 4/4,
and glob 64/64 KUnit checks. The exact compiled configuration and original
test objects were preserved. All four Rust bodies (`start_kernel`,
`base64_encode`, `base64_decode`, `glob_match`) were verified in the final
linked image. This is a three-object integration checkpoint only.

The next image also replaced `lib/vsprintf.o` with Rust from that same
compiler. Original `printf` (28/28) and `scanf` (22/22) passed in the same
four-object kernel as the original entry/exec, Base64 and glob checks.
Fresh native proofs and linked instructions for all seven required Rust
functions were verified. This is still a mixed kernel.

The `kernel-entry` and `alloc-format` profiles are now wired into the
PowerShell matrix and ran locally. In the latter independent profile,
the original `printf` suite passed 28/28 on both kernels with Rust
`lib/kasprintf.o`; the unchanged test object imports `kvasprintf`, and
that linked body was verified. No hosted Actions run is credited.

## Two replacements in one x86-64 kernel image

With compiler `9f293b089`, one mixed `bzImage` simultaneously contains
unchanged generated Rust for `lib/base64.o` and `lib/glob.o`. The original
Base64 suite passed **4/4** and the original glob suite passed **64/64**
when run in separate QEMU boots of that same mixed image and of one
native comparison image. Both images were freshly linked from the same
compiled Kconfig (four configured CPU slots); the original test object
bytes were unchanged. The final image contains the Rust instructions
for `base64_encode`, `base64_decode`, and `glob_match`.

The original Kbuild native archive supplied 966 pinned C compilation
entries (including tests) and 31 pinned assembly entries recognized by
its compilation database tool for this configuration. Only the two
named production objects were replaced in this experiment. This is
composition evidence, not a fully translated kernel or a new count of
unique suites. The local PowerShell replay and exact evidence are
included in the checkpoint; this combined profile is not yet a hosted
Actions job.

## Library object compilation audit

The same 37 original `lib` and `lib/math` production C translation units
were selected from one native x86-64 Kbuild link archive. With compiler
`428d746a8`, 36 translated under their original compile commands and 31
built freestanding Rust objects. With `2bce6bdfb`, all 37 translated and
compiled to objects. The six formerly blocked objects were `cpumask`,
`generic-radix-tree`, `klist`, `objpool`, `percpu-refcount`, and `div64`.
The archived inventory records each result and unedited generated source
hash. This sample excludes original C test translation units and does not
establish that these production objects all link or execute together.

## Native-only fortified SHA-224 and SHA-256 baseline

The original Linux v7.3.8 test objects were built with
`CONFIG_CRYPTO_LIB_SHA256_KUNIT_TEST=y` and `CONFIG_FORTIFY_SOURCE=y`
in the exact x86-64 size-optimized configuration. The unchanged native
kernel passed 10 SHA-224 and 13 SHA-256 cases. One SHA-224 and two
SHA-256 benchmark cases were disabled and reported as skips. Strict
C2Rust at `e212f2003` still rejects the first destination-object-size
query in the original production object. No translated object was linked,
so these suites are deliberately absent from the direct coverage table
below. See the [defect ledger](linux-c2rust-defect-history.md) for the
Clang AST/IR comparison and the independent known/unknown control.

## Direct original tests on generated Rust

Each profile boots native and mixed x86-64 QEMU images. Exactly one production object is replaced per profile. The original C test objects stay unchanged, the Rust source remains exactly as emitted, and the linkage is checked. These are counts per image, across verified compiler revisions. They are not additive with the unfiltered results.

| Original KUnit suite | Replaced production object | Passing cases or parameter instances per image |
| --- | --- | ---: |
| `printf` | `lib/vsprintf.o` | 28 |
| `scanf` | `lib/vsprintf.o` | 22 |
| `sysctl_test` | `kernel/sysctl.o` | 10 |
| `uuid` | `lib/uuid.o` | 8 |
| `string` | `lib/string.o` | 28 |
| `base64` | `lib/base64.o` | 4 |
| `glob` | `lib/glob.o` | 64 |
| `kfifo` | `lib/kfifo.o` | 10 |
| `string_helpers` | `lib/string_helpers.o` | 4 |
| `seq_buf` | `lib/seq_buf.o` | 13 |
| `lib_sort` | `lib/sort.o` | 1 |
| `math-gcd` | `lib/math/gcd.o` | 11 |
| `math-int_pow` | `lib/math/int_pow.o` | 9 |
| `math-int_sqrt` | `lib/math/int_sqrt.o` | 21 |
| `rational` | `lib/math/rational.o` | 8 |
| `list_sort` | `lib/list_sort.o` | 1 |
| `math-int_log` | `lib/math/int_log.o` | 17 |
| `cmdline` | `lib/cmdline.o` | 9 |
| `math-polynomial` | `lib/math/polynomial.o` | 16 |
| `math-prime_numbers` | `lib/math/prime_numbers.o` | 1 |
| `linear-ranges-test` | `lib/linear_ranges.o` | 4 |
| `lib_ratelimit` | `lib/ratelimit.o` | 2 |
| `crc` | `lib/crc/crc16.o` or `lib/crc/crc32-main.o` in separate profiles | 16 in each profile |
| `cpumask` | `lib/find_bit.o` | 6 |
| `prandom` | `lib/random32.o` | 2 |
| `checksum` | `arch/x86/lib/csum-partial_64.o` | 5 (3 directly call Rust) |

The unchanged original userspace `tools/testing/selftests/sysctl/sysctl.sh` separately passed on native and mixed sysctl images: 12 case IDs, 63 repetitions per image. This was freshly revalidated with compiler `530c29d5b` after the compiled-Kconfig guard was added: 10/10 original sysctl KUnit cases and no userspace skips on either image. That profile is not fortified. Fortified sysctl has not passed: a strict object-bound proof is still missing.

The original `lib/test_hexdump.c` also ran built into both kernels with `CONFIG_TEST_HEXDUMP=y`: 1,184 checks passed per image; the mixed image replaced only `lib/hexdump.o`. This is a standalone original in-kernel initialization test, not KUnit or an original userspace module-load result.

The unchanged original `lib/test_bitmap.c` also ran built into both kernels with `CONFIG_TEST_BITMAP=y`. It reported 391,544 checks passed per image in two independent mixed-image profiles: one replaced only `lib/bitmap.o` and the other replaced only `lib/bitmap-str.o`. This is one original test repeated over two object substitutions, not twice as many unique checks. Key direct calls and linked Rust bodies were verified; not all 391,544 checks are attributed to Rust. The original bitmap kselftest module loader was not run.

The unchanged original `lib/test-kstrtox.c` also ran built into both kernels with `CONFIG_TEST_KSTRTOX=y`. The original linked init function entered and returned its expected `-EINVAL`, in the archived boot. The 591 vectors in 24 groups are inventoried from source, not a count of passed assertions on that warning-disabled boot. The mixed image replaced only `lib/kstrtox.o`; direct calls into ten Rust functions were verified. This is a standalone original in-kernel initialization test, not a KUnit or userspace module-load result.

The unchanged built-in `lib/test_xarray.c` reported 6,782,383 of 6,782,383 checks on both the native and the mixed images; only `lib/xarray.o` was replaced. The profile does not select `CONFIG_XARRAY_MULTI`, so multi-index-only cases are not claimed. Six direct original test calls into the replacement were verified.

The unchanged built-in `lib/rbtree_test.c` completed its basic and augmented loops on both native and mixed images with only `lib/rbtree.o` replaced. The original initcall returned its intentional `-EAGAIN` in the archived boot, which suppressed assertion warnings. There is no numeric pass counter. The reported timings are not performance evidence.

A separate original XArray profile enables `CONFIG_HUGETLBFS`, which selects `CONFIG_XARRAY_MULTI`. The unmodified original test's counter reported 158,825,700 of 158,825,700 checks on each of the native and Rust-linked images. The mixed image still replaces only `lib/xarray.o`; direct calls into seven Rust functions include `xa_store_range`. Do not add these counts to the default XArray count as if they were distinct tests.

The original built-in `lib/interval_tree_test.c` also completed its default insert/remove, search and intersection loops on both archived images with only `lib/interval_tree.o` replaced. Four direct original calls into linked Rust were verified. The archived warning-disabled run is only boot and linkage evidence. The optional span iterator is outside the profile; there is no individual pass counter or timing comparison.

Both CRC profiles execute the same 16 original KUnit cases with the original benchmark option enabled. The CRC16 replacement is directly used by two cases; the CRC32-main replacement is directly used by six. Other algorithms are still native in each profile. Do not count the same suite as 32 independent cases or compare emulated benchmark throughput.

A separate CRC32 profile masks all three advertised QEMU capabilities used by the original accelerated dispatch: SSE4.2, PCLMULQDQ and VPCLMULQDQ. It substitutes the same CRC32 translation unit and runs the same original 16-case suite, now exercising the scalar CRC32 fallback. This is coverage of a different feature configuration, not 16 additional unique cases.

The original built-in pointer concatenation test `lib/test_memcat_p.c` also succeeded on both images with only `lib/memcat_p.o` replaced. Its original checks include the size of the concatenation (254 non-null entries), ordering and data integrity. The unchanged test object directly imports the verified `__memcat_p` Rust function.

The corrected string-to-number, red-black tree and interval-tree profiles passed with
`CONFIG_BUG=y`, nonempty warning tables in the unchanged test objects, and
`panic_on_warn=1`. The quiet original tests' expected initcall returns
(`-EINVAL` for string-to-number, `-EAGAIN` for both tree tests) and direct
mixed-image linkage were rechecked. The string-to-number test completed the
591 source-inventoried vectors across 24 groups without any original
assertion warning. The old warning-disabled logs are retained as boot/link
evidence only; the passing assertion evidence comes from the corrected replay.

The original object-aggregation and priority-array suites run as built-ins
with the original libraries selected. Each test's explicit success return
is verified on both images with only its production object replaced. The
priority-array test also reports its final array check succeeded. These are
independent object substitutions, not complete generated-kernel evidence.

The wide cpumask profile configures 128 CPU slots and requires the guest to
report 65 possible CPU IDs and 65 runtime mask bits. It starts only two CPUs.
The original `test_cpumask_last` expects ID 64, so this run crosses the
64-bit mask boundary. The unchanged test object imports seven out-of-line
find-bit functions whose Rust bodies are checked in the mixed image. The
unchanged `prandom` suite directly imports `prandom_u32_state` and
`prandom_warmup`; it is not evidence about the cryptographic RNG.

The x86-64 checksum profile replaces only `arch/x86/lib/csum-partial_64.o`.
The original fixed-random, all-carry and no-carry cases directly exercise
the linked Rust `csum_partial`. The separate original `ip_fast_csum` and
`csum_ipv6_magic` cases also pass but are not direct coverage of this Rust object.

Unchanged source for the original host build probe `test-compile.c`, Kbuild helper `fixdep.c`, and x86 floating-point selftest `test_FISTTP.c` also served as hosted executable controls for the compiler driver and hosted entry-point regressions. None of those host-only comparisons count as a suite executed on a generated kernel.

## Unfiltered reference boot

The verified x86-64 replay using compiler `38e75001c` compared a native image with one containing Rust `lib/vsprintf.o`. Both reports show 1,310 passes and 105 skips (1,575 matching KTAP result lines, and 119 top-level suites). A suite on this list is not proof its own production object was translated or that its individual cases did not skip. See the [defect ledger](linux-c2rust-defect-history.md) for prior native variability and the exact replay.

26 of those 119 suites also have a direct focused proof above. The other 93 are observed on the unfiltered boot, not directly attributed to translated production objects:

`example_init`, `miscdev_init`, `printk-ringbuffer`, `irq_test_cases`, `refcount_interrupt`, `time_test_cases`, `hw_breakpoint`, `resource`, `exec`, `rust_kernel_fmt`, `rust_spinlock_irq_condvar`, `rust_doctests_kernel`, `kunit_executor_test`, `kunit-try-catch-test`, `kunit-resource-test`, `kunit-log-test`, `kunit_status`, `kunit_current`, `kunit_device`, `kunit_fault`, `kunit_stub`, `kunit_platform_device`, `kunit_platform_driver`, `backtrace-suppression-test`, `string-stream-test`, `kunit-assert`, `example`, `example_skip_suite`, `blake2s`, `sha224`, `sha256`, `bitops`, `bitfields`, `bits-test`, `ffs`, `fortify`, `hashtable`, `hash`, `iov_iter`, `is_signed_type`, `list-kunit-test`, `hlist`, `klist`, `list-private-kunit-test`, `memcpy`, `min_heap`, `overflow`, `randstruct`, `siphash`, `stackinit`, `util_macros.h`, `clk_assigned_rates`, `clk_assigned_sscs`, `clk_hw_get_dev_of_node_test_suite`, `clk-leaf-mux-set-rate-parent`, `clk-test`, `clk-multiple-parents-mux-test`, `clk-mux-no-reparent`, `clk-mux-notifier`, `clk-orphan-transparent-multiple-parent-mux-test`, `clk-orphan-transparent-single-parent-test`, `clk-orphan-two-level-root-last-test`, `clk-range-test`, `clk-range-maximize-test`, `clk-range-minimize-test`, `clk_register_clk_parent_data_of`, `clk_register_clk_parent_data_device`, `clk-single-parent-mux-test`, `clk-uncached-test`, `clk_divider_bestdiv`, `clk_fixed_rate`, `clk_fixed_rate_of`, `clk_fixed_rate_parent`, `clk-gate-register-test`, `clk-gate-test`, `clk-gate-invert-test`, `clk-gate-hiword-test`, `clk-gate-is_enabled-test`, `clk-fd-approximation`, `miscdev`, `gpu_buddy`, `qos-kunit-test`, `root-device-devm`, `platform-device-devm`, `platform-device-match`, `platform-device-swnode`, `property-entry`, `software-node-links`, `dma-buf-fence`, `dma-buf-fence-chain`, `dma-buf-fence-unwrap`, `dma-buf-resv`, `input_core`.

Focused suites not present in the reference boot: none.

The compiled original min-heap test object does not import the out-of-line production heap APIs: this configuration uses the original header-inline operations. It remains a broad-only observation and is not direct coverage of a separately translated `lib/min_heap.o`.

## Original kselftest target declarations

The pinned upstream `tools/testing/selftests/Makefile` declares 146 target names through `TARGETS +=`. This is a source inventory before build/architecture filtering, not the number of applicable runnable targets. Of these, only the targeted sysctl path has a Rust-linked comparison recorded here. No other target on this list is credited as fully tested.

`acct`, `alloc_tag`, `alsa`, `amd-pstate`, `arm64`, `bpf`, `breakpoints`, `cachestat`, `capabilities`, `cgroup`, `clone3`, `connector`, `core`, `cpufreq`, `cpu-hotplug`, `damon`, `dax`, `devices/error_logs`, `devices/probe`, `dmabuf-heaps`, `drivers/dma-buf`, `drivers/ntsync`, `drivers/s390x/uvdevice`, `drivers/net`, `drivers/net/bonding`, `drivers/net/netconsole`, `drivers/net/team`, `drivers/net/virtio_net`, `drivers/platform/x86/intel/ifs`, `dt`, `efivarfs`, `exec`, `fchmodat2`, `filesystems`, `filesystems/binderfs`, `filesystems/epoll`, `filesystems/eventfd`, `filesystems/failfs`, `filesystems/fat`, `filesystems/openat2`, `filesystems/open_tree_ns`, `filesystems/overlayfs`, `filesystems/statmount`, `filesystems/mount-notify`, `filesystems/mount_cycle`, `filesystems/nsfs`, `filesystems/fuse`, `filesystems/move_mount`, `filesystems/empty_mntns`, `filesystems/fsmount_ns`, `filesystems/fscontext_ns`, `filesystems/xattr`, `filesystems/mntns_unbindable`, `filesystems/umount_propagation`, `firmware`, `fpu`, `ftrace`, `futex`, `gpio`, `hid`, `intel_pstate`, `iommu`, `ipc`, `ir`, `kcmp`, `kexec`, `kselftest_harness`, `kvm`, `landlock`, `lib`, `livepatch`, `liveupdate`, `lkdtm`, `lsm`, `membarrier`, `memfd`, `memory-hotplug`, `mincore`, `mount`, `mount_setattr`, `move_mount_set_group`, `mqueue`, `mseal_system_mappings`, `nci`, `net`, `net/af_unix`, `net/can`, `net/forwarding`, `net/hsr`, `net/mptcp`, `net/netfilter`, `net/openvswitch`, `net/ovpn`, `net/packetdrill`, `net/ppp`, `net/rds`, `net/tcp_ao`, `nolibc`, `pci_endpoint`, `pcie_bwctrl`, `perf_events`, `pidfd`, `pid_namespace`, `pipe`, `power_supply`, `powerpc`, `prctl`, `proc`, `pstore`, `ptrace`, `rdma`, `resctrl`, `riscv`, `rlimits`, `rseq`, `rtc`, `rust`, `sched_ext`, `seccomp`, `sgx`, `signal`, `size`, `sparc64`, `splice`, `static_keys`, `sync`, `syscall_user_dispatch`, `sysctl`, `tc-testing`, `tdx`, `thermal/intel/power_floor`, `thermal/intel/workload_hint`, `timens`, `timers`, `tmpfs`, `tpm2`, `tty`, `ublk`, `uevent`, `user_events`, `vDSO`, `mm`, `vfio`, `x86`, `x86/bugs`, `zram`.

## Same-image replay with five translated objects

With exact compiler `2bce6bdfbc454517883c864abe0a126abd9b0dee`,
one x86-64 kernel image linked the unedited C2Rust output for
`init/main.o`, `lib/base64.o`, `lib/glob.o`, `lib/vsprintf.o`, and
`lib/kasprintf.o`. The original exec (1), Base64 (4), glob (64), printf
(28), and scanf (22) KUnit cases all passed in separate boots of that
same image. Their original test objects and compiled Kconfig matched the
native reference. Eight linked functions matched the Rust object bytes
after masking relocations, including `start_kernel` and `kvasprintf`.
The original exec suite is a boot sentinel, not proof of translated exec logic.
Image SHA-256: `bb7564c1165b7b57d708134da5bcdba92c316bec4c719f4f6da815d331db3c26`.

## One x86-64 kernel image with 40 translated production objects

An exploratory **local** PowerShell run linked the five objects above plus
35 additional unchanged C2Rust outputs from the 37-library-object sample,
all using compiler `2bce6bdfbc454517883c864abe0a126abd9b0dee`. The two
excluded objects, `lib/bitrev.o` and `lib/hexdump.o`, were flagged by the
symbol preflight because constant C arrays had been emitted into writable
Rust storage; excluding those units is not a pass for them. The 35 retained
objects preserved their original export name, license, and namespace tuples.
The artifact includes the object list, Kbuild logs, Kconfig comparisons,
and function-level link verification. The BCD Rust and C encoders emitted
identical instructions; replacement of the actual Kbuild object, not byte
differences, establishes provenance for that object.

The original exec (1), Base64 (4), glob (64), printf (28), scanf (22),
kfifo (10), math-gcd (11), and math-prime_numbers (1) suites passed all
141 checks against the same compressed image and matched the original
native results. These eight suites do not directly exercise all 40
objects. The image was not fully translated: all other production
objects remained original. No generated Rust or existing Linux test
file was modified. Mixed image SHA-256:
`1a50d939c912ca92e65a1a691e51a7e6badc7dc15aaf81918be42809429faa40`.

The same 40-object image and the native reference also completed the
unfiltered run for this x86-64 KUnit configuration. The upstream parser
reported 1,310 passes and 105 skips (1,415 total) for each, and 1,575
KTAP result lines matched across 119 top-level suites. The 141 focused
checks above are not an additional 141 unique cases. Neither run
substitutes for the other original Linux suites or architecture matrix.

The subsequent `2f71072e5` compiler restored read-only storage for the
two excluded objects (C2R-LNX-051). A separate profile, not the
40-object image, used its `lib/hexdump.o` and passed all 1,184 checks in
the original built-in hexdump test on both native and mixed images.
The test imports `hex_dump_to_buffer`; its linked mixed body
matched the generated Rust object.

## Replaying with both repaired read-only table objects

The exact `2f71072e5` compiler regenerated all 42 production objects in
one x86-64 image: the original 40 plus `lib/bitrev.o` and
`lib/hexdump.o`. Its eight focused original KUnit suites passed 141
checks, with unchanged test objects, matched effective Kconfig, and
native parity. The boot configuration of this combined image is not the
separate built-in hexdump profile. The native and Rust relocatable table
objects are read-only, and the final linked data for `byte_rev_table`,
`hex_asc` and `hex_asc_upper` agrees byte-for-byte with the native
image; neither final image's output section flags are claimed to be
different. Combined image SHA-256:
`f8ea25c25984815dd580034809881982a3ea9ef4fc6e4ca429ea146db89fa8af`.
The same image also passed the full run for this x86-64 KUnit
configuration: both kernels reported 1,310 passes and 105 skips, and
all 1,575 original KTAP result lines matched. These are configuration-
specific results, not full-kernel migration.

In a separate single-object image, compiler `6d3ffdad6` regenerated
`init/version.o` with weak data symbols. The normal Kbuild final link
retained the original C strong timestamp definitions. The original exec
boot sentinel passed 1/1 against the matching native results. The
`early_hostname` body linked from Rust; no claim is made that the exec
test exercises the hostname function.


## Booting with the translated x86-64 initial task data

The PowerShell `kernel-init-task` profile regenerates Rust using the
original Kbuild command and replaces only `init/init_task.o`. The
generated object provides initialized data and has no startup
constructor. Native and Rust data have identical sizes and relocation
slots for `init_task` (2,176 bytes and 42 slots) and
`init_task_exec_state` (32 bytes and one slot). After masking those
slots, native and Rust data match byte-for-byte before and after the
link. Both images resolve `__top_init_kernel_stack` at offset `0x7d0`.
The original `exec` KUnit boot sentinel passed once in each image; its
object and the compiled kernel configuration were unchanged. It does
not mean the original exec implementation was translated.

## Combined x86-64 initial task and library validation

The verified 43-object image used one compiler
(`7fa9a92f655e81792eaac87406c15c818387d7d1900c00b18575fe7698d34688`):
41 translated library objects plus `init/main.o` and `init/init_task.o`.
The original focused `exec` sentinel passed and matched the native boot.
In the original unfiltered KUnit run, **both** images had 1,310 passes
and 105 skips, and their 1,575 KTAP result lines matched. The unchanged
generated file hashes and exact object inputs are recorded separately.
Image SHA-256:
`575a51e2b7c418e715d662cb91b3281eafbd290c1dad01694a17c4e938769327`.

In a separate mixed image, the later compiler
(`9235ac271`) linked all three translated objects `init/main.o`,
`init/init_task.o`, and `init/version.o` with no hosted constructors.
The original `exec` sentinel passed. Link evidence confirms the
generated entry, initialized task data and hostname option handler, and
that the original strong C timestamp object still supplies the final
version banner. It does not imply the original exec implementation was
translated, and the trio run did not run every configured suite.
Trio image SHA-256:
`b1cc353543511e93efafa0ee0f821450eb1411dd675cb4bcfa3cbf7588e1bfc6`.

## Additional object and blocker evidence

Original `lib/is_single_threaded.c` and `lib/logic_pio.c` now translate and
compile without dropping the original compile-time assertions (C2R-LNX-059).
Original `kernel/events/callchain.c` now yields a freestanding Rust object
with its original callchain exports (C2R-LNX-060). Original
`kernel/events/core.c` advances past the runtime offsetof panic but is still
blocked by the distinct cleanup-scope diagnostic. These proofs do not add to
the prior mixed-kernel boot or Linux suite counts.

At the C2R-LNX-061 checkpoint, original `kernel/workqueue.c` passed AST
export and compiled to an ELF object but could not yet link. Its separate
unresolved compile-time assertion was repaired by C2R-LNX-062 below.

Clang 19's native optimizer distinguishes an object-size query at the
caller from the same query inside a plain always-inline helper. A controlled
member-array case returns 13 for a direct mode-1 query and 37 after passing the
same pointer through the unannotated always-inline helper at `-O2`. Merely
passing the caller's mode-1 bound as a hidden argument would not reproduce
the original C behavior. Fortified sysctl remains fail-closed while this
distinction is unresolved. The original source and tests remain unchanged.

## Original test boot with the translated production workqueue

C2R-LNX-062 removes the separate unresolved signedness assertion left in
the previous translated workqueue object. The new `kernel/workqueue.o`
was substituted in a fresh pinned x86-64 Kbuild link. After comparing
original and generated ELF export metadata, the link check verified that
`queue_work_on` and `__flush_workqueue` came from the generated Rust object.
The unchanged configured unfiltered KUnit results were 1,310 passed and
105 skipped on both images, with 1,575 matching KTAP result lines. Only
the workqueue production object was substituted in this pair. This is
separate from, and is not additive to, the earlier 43-object image.

The `workqueue` GitHub Actions matrix entry now runs that comparison with
the same PowerShell runner used by the other profiles. Local verification of
the exact profile rebuilt both images and matched the original exec sentinel
plus the 1,415-case configured unfiltered run. A separate local runner
selector, `workqueue-ww-mutex`, enables the original built-in mutex selftest
and rejects worker failures even when the final banner says success. It is
not in the automatic matrix because the native worker failure below has not
been resolved. No hosted Actions run is claimed.

The unchanged built-in wait/wound mutex selftest is a separate diagnostic.
Its production imports resolve to the mixed image's generated workqueue
functions. The mixed image ran both original classes, but the native
reference logged a stress error despite the original success banner.
See C2R-CI-004. Do not count this as an independently matched suite.

Original `lib/iomap.c` now produces an object with the correct fixed
x86 register widths (C2R-LNX-065). The disassembly check is not hardware
coverage. The compiler-owned execution fixture uses ordinary integer
arithmetic rather than accessing physical I/O ports.

## One x86-64 image with 48 translated production objects

One exact C2Rust executable (SHA-256
`7d58a5f924f901b9b054650e73662d3ad5db7595c950a906f76b52f6a13a2278`)
regenerated all 48 original C units using their saved Kbuild descriptions.
Compared with the archived 43-object image, this adds `kernel/workqueue.o`,
`kernel/events/callchain.o`, `lib/is_single_threaded.o`,
`lib/logic_pio.o`, and `lib/iomap.o` in the same image. All 48 staged
objects were confirmed in the final archive. The fresh native and mixed
links matched assembly provenance for Rust kernel entry, workqueue and
callchain bodies, and checked the initial-task data and stack relocation.
Original configured unfiltered KUnit reported 1,310 passes and 105 skips
on both images; 1,575 original KTAP result lines matched across the pair.
Do not add this count to earlier runs or infer that each substituted
object has a dedicated exercised test. Nothing was run on hosted Actions.

## Still open

- A complete kernel built from unmodified C2Rust output and verified using all applicable original suites.
- Directly linked coverage for other relevant original suites and standalone selftests, including configuration-, architecture-, and hardware-dependent targets.
- A complete applicability matrix for non-x86 architectures, alternate configurations, external laboratory testing, and tests requiring hardware. The original source has QEMU descriptors under `tools/testing/kunit/qemu_configs/`, including Arm64, RISC-V, PowerPC and s390. A descriptor is not evidence that the cross-compiler, Rust kernel, or translated object builds or runs. This workflow has only booted x86-64 so far. Do not equate omission from the x86-64 reference boot with inapplicability.
- Hosted GitHub Actions results; these are all local validations.

The [PowerShell workflow notes](../../../.github/c2rust-ci/README.md) identify how each verified profile is run.
