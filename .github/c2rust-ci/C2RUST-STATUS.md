# Linux v7.3.8 C2Rust migration status

**Status: partial migration, not ready to merge.** This report describes locally verified results, not GitHub Actions results.

- The strongest verified run built and booted a mixed x86-64 kernel with 48 unedited C2Rust-generated objects linked in. In the same configuration, the native and mixed builds each reported 1,310 KUnit passes and 105 skips, with 1,575 matching KTAP result lines.
- A later local C2Rust checkpoint passed 90 compiler tests. The compiler changes, regression tests, defect history, and PowerShell-only Actions draft are in checkpoint `2c91adf9ad078793474b6712c102e619014a432a`. This status file does not publish that checkpoint or enable the workflow.
- Full kernel translation, build, and boot are not verified. The remaining suites must run against the generated kernel, not the native baseline. One x86-64 configuration does not validate other configurations, architectures, or hardware.
- The migration fixes belong in C2Rust itself, with compiler regressions and documented root causes. Do not edit the generated Rust or modify upstream Linux test files to get a pass.

## Recent compiler regressions added locally

| Defect | Change in C2Rust | Regression covers |
| --- | --- | --- |
| C2R-LNX-062 | Preserve C constant-expression behavior for a local value. | Optimized and unoptimized behavior, with negative controls. |
| C2R-LNX-063–064 | Emit GNU cleanup calls before an outgoing jump, break, or continue. | Cleanup order against native C. |
| C2R-LNX-065–066 | Respect explicit x86 operand widths and local GNU register bindings. | Fixed versus ordinary operands in native-versus-Rust fixtures. |
| C2R-LNX-067 | Preserve evaluation of inputs to empty assembly barriers. | An input with a side effect is evaluated exactly once. |

The complete defect history and test sources are in the unpublished checkpoint, not in this report.
