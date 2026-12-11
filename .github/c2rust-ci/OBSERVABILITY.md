# CI evidence and replay

The workflow builds one release C2Rust candidate and runs the harness regression tests before starting the Linux matrix. It resolves Rustup's current stable channel once and records the exact Rust release, rustc commit, Cargo and rustfmt versions. Linux jobs install that version and verify the shared C2Rust CLI, bindgen, bitfield proc macro and Linux pin pack by SHA-256. The pack carries the original commit and the Git objects missing from a job with only the shallow checkout. Each profile still compares its checkout to the original Linux tree before translation.

The generated Cargo smoke project preserves the toolchain declaration emitted by C2Rust. CI checks the project with stable Rust, builds it with the fixture's bootstrap settings and links its original C caller to the Cargo-produced archive. `generated-toolchain.json` reports the emitted declaration, selected toolchain, strict stable check, build and caller results. The kernel and freestanding fixture steps use their documented bootstrap flags for unstable interfaces.

## Read a GitHub Actions run

Open the relevant **Linux tests on C2Rust output** run and select **Summary**. Each job lists its phases, elapsed times, guest outcomes and artifact name. **C2Rust validation complete** reconciles the compiler and every profile against the checkout SHA and compiler identity. A failed, missing, cancelled or incomplete job prevents a complete verdict.

Download `evidence-compiler-<attempt>` or `evidence-<profile>-<attempt>` under **Artifacts**. Evidence bundles stay available for 14 days. The portable receipts and matrix report stay available for 30 days. A failed job uploads the evidence it reached. An interrupted or timed-out job may leave an open trace, and the aggregate reports absent or incomplete receipts.

```powershell
gh run download $RunId --repo QuasarRay/linux --name 'evidence-gcd-1' --dir '.c2rust-work/downloaded/gcd'
Get-Content -LiteralPath '.c2rust-work/downloaded/gcd/summary.md'
```

## Produce evidence in a local Linux clone

Use the installed migration checkout with the vendored compiler and a fetchable Linux pin. Ubuntu 24.04 with PowerShell 7.4 or newer and Rustup matches the intended workflow setup. The optional `-InstallDependencies` switch uses Ubuntu APT and sudo. For a prepared machine, omit that switch. Use a fresh evidence and bundle path for the compiler run, then use the same bundle for each profile at that checkout.

```powershell
$Run = Join-Path '.c2rust-work/local' ([Guid]::NewGuid().ToString('n'))
$Bundle = Join-Path $Run 'compiler-bundle'
./.github/c2rust-ci/Invoke-C2RustCI.ps1 -Task Compiler -Evidence "$Run/compiler" -Bundle $Bundle
./.github/c2rust-ci/Invoke-C2RustCI.ps1 -Task Profile -Suite gcd -Evidence "$Run/gcd" -Bundle $Bundle
Get-Content -LiteralPath "$Run/gcd/summary.md"
```

Use `-Suite` with an ID from [profiles.json](profiles.json). One profile needs a private writable Kbuild directory. The default `.c2rust-work/<profile>/kbuild` can be reused serially. Set `KBUILD_OUTPUT` to a separate directory for overlapping invocations of a profile. Failed object restoration leaves a marker that blocks reuse. Direct calls to `Run-LinuxValidation.ps1` with an existing compiler produce a new evidence directory by default and record the actual tools supplied by the caller.

On local compiler replays, Cargo's `CARGO_TARGET_DIR` can reuse compiler build and test outputs for the same checkout and toolchain. Each run still records fresh evidence and creates a fresh compiler bundle.

Run the lightweight fixtures before a kernel build when changing the validation code. The publication fixtures also need the extracted package's top-level publisher, patch and manifest.

```powershell
python3 -B -m unittest discover -s .github/c2rust-ci/tests -p 'test_*.py' -v
pwsh -NoLogo -NoProfile -File .github/c2rust-ci/tests/Test-Trace.ps1
```

## Follow an individual translation

| File | Evidence |
| --- | --- |
| `result.json`, `summary.md`, `trace.jsonl` | Terminal verdict, first failed stage, and timestamped command and phase events. A command record gives its exact argument array, working directory, log path, exit status and elapsed time. |
| `provisioned-tools.json`, `packages.log`, `candidate.json`, `build-identity.json` | Checkout, Linux pin, vendored subtree, lockfile, selected compiler and tool identities, package versions, production and original test source hashes. |
| `coverage-inventory.json` in the compiler artifact and `profile.json` in each profile | All configured profiles, their original tests and candidate production units. The inventory includes configured and unselected kselftest targets plus a lexical census of in-tree KUnit C registrations. Runtime reports give the case identities actually seen. |
| `requested.config`, `effective.config`, `kbuild-compiled.config`, `kconfig-delta.json`, `kernel-rust-target.json` | Kconfig input and activated settings, with changes made during configuration and the target specification used to generate the Rust object. |
| `selected-compile-command.json`, `generated/`, `generated-*.sha256`, `translate.log` | The single original compile command and the unedited emitted source. Hashes before compilation, after compilation and after tests detect changed inputs. |
| `rustc.jsonl`, `rustc-diagnostics.json`, `rustc.log` | Raw diagnostics, structured lint codes and primary generated-source spans, and the rendered compiler output. ABI and function-pointer identity lints remain visible even when rustc and the guests return success. |
| `*.o`, `*.dis`, `*.relocations.log`, `objtool-*.log`, `*-link-command.txt`, `*-link-input.json`, `link-verification.json` | Object bytes, disassembly, relocations, Kbuild linker inputs, Objtool results, independently inspected symbol extents and resolved or unresolved relocation counts. The link archive check records the actual object selected by Kbuild. Identical instruction encodings receive their own classification. |
| `*.ktap`, `*-kunit.json`, `*-trace-coverage.json`, `*-instructions.log` | Original serial and KTAP text, parsed cases with statuses, and QEMU TCG instruction traces scoped to linked production symbols. The logs record observed unique translated instruction addresses and symbol entries. They describe whole-boot observation and exclude instructions outside the selected ranges. |
| `sysctl-guests.json`, `sysctl-initramfs.sha256`, `original-sysctl-script.sha256` | Both userspace guest outcomes and digests for the booted initramfs and original test program. |

Use the variant-specific parser, verifier and raw guest logs together when diagnosing a discrepancy. On an unfiltered parity failure, the runner collects a second native boot and leaves the original failure visible. A reviewed KUnit inventory can be supplied for an unfiltered profile with `C2RUST_KUNIT_BASELINE`.

The catalog tests selected replacements on x86-64. The coverage inventory makes the boundary visible across Linux pins. Each job records the linked replacement and captured execution before reporting its verdict. Broader claims about all Linux tests or direct coverage of each C function require corresponding entries and observations.
