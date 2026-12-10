# Linux v7.3.8 C2Rust migration status

**Status: partial migration, not ready to merge.** This report describes locally verified results, not GitHub Actions results.

- The strongest verified run built and booted a mixed x86-64 kernel with 48 unedited C2Rust-generated objects linked in. In the same configuration, the native and mixed builds each reported 1,310 KUnit passes and 105 skips, with 1,575 matching KTAP result lines.
- The latest local compiler gate passed **92 tests**. In a separate x86-64 build, native and mixed kernels each passed **all three original Curve25519 KUnit cases**, including the benchmark, with no skips. Only the production Curve25519 object was replaced. The linked instructions matched the unchanged generated Rust, and the QEMU trace reached the accelerated BMI2/ADX path.
- The exact PowerShell Curve25519 job passed locally. The candidate workflow now lists 43 jobs; that is not a claim that all 43 ran. The verified source and workflow checkpoint is `e574ff74dac4e3dbea937fbf19573781954b03d2`. This status file does not publish that checkpoint or enable the workflow.
- Full kernel translation, build, and boot are not verified. The remaining suites must run against the generated kernel, not the native baseline. One x86-64 configuration does not validate other configurations, architectures, or hardware.
- The migration fixes belong in C2Rust itself, with compiler regressions and documented root causes. Do not edit the generated Rust or modify upstream Linux test files to get a pass.

## Recent compiler regressions added locally

| Defect | Change in C2Rust | Regression covers |
| --- | --- | --- |
| C2R-LNX-062 | Preserve C constant-expression behavior for a local value. | Optimized and unoptimized behavior, with negative controls. |
| C2R-LNX-063–064 | Emit GNU cleanup calls before an outgoing jump, break, or continue. | Cleanup order against native C. |
| C2R-LNX-065–066 | Respect explicit x86 operand widths and local GNU register bindings. | Fixed versus ordinary operands in native-versus-Rust fixtures. |
| C2R-LNX-067 | Preserve evaluation of inputs to empty assembly barriers. | An input with a side effect is evaluated exactly once. |
| C2R-LNX-068–069 | Stop dropping a declared x86 register clobber. Rename only proven scratch-register uses; keep an explicit error outside the supported case. | A previously rejected translation now preserves a native caller’s register; the unsupported high-byte case still fails closed. |

The complete defect history and test sources are in the unpublished checkpoint, not in this report.
