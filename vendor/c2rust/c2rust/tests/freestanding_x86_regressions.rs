//! Native-versus-translated compiler regressions from the Linux validation work.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use regex::Regex;
use serde_json::json;
use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

const OPTIMIZED: &[&str] = &["-O2"];
const FREESTANDING: &[&str] = &["-O2", "-ffreestanding"];
const KERNEL: &[&str] = &[
    "-O2",
    "-ffreestanding",
    "-fno-pic",
    "-fno-pie",
    "-mcmodel=kernel",
];
const GNU_KERNEL: &[&str] = &[
    "-O2",
    "-std=gnu11",
    "-fno-pic",
    "-fno-pie",
    "-mcmodel=kernel",
];
const WRAPPING_KERNEL: &[&str] = &[
    "-O2",
    "-fno-strict-overflow",
    "-ffreestanding",
    "-fno-pic",
    "-fno-pie",
    "-mcmodel=kernel",
];
const DEFAULT_SOURCE: &str = "goto_immediate.c";
const CALL_BOUND_ERROR: &str = "unproven runtime pass_dynamic_object_size bound";

struct Fixture {
    source: PathBuf,
    work: TempDir,
    clang: OsString,
    rustc: OsString,
}

impl Fixture {
    fn new(name: &str) -> Self {
        Self {
            source: Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../tests/integration")
                .join(name),
            work: tempfile::tempdir().expect("create isolated compiler fixture directory"),
            clang: env::var_os("C2RUST_TEST_CLANG")
                .or_else(|| env::var_os("CLANG_PATH"))
                .unwrap_or_else(|| "clang".into()),
            rustc: env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()),
        }
    }

    fn command(&self, program: impl AsRef<OsStr>) -> Command {
        let mut command = Command::new(program);
        command.current_dir(self.work.path());
        command
    }

    fn output(&self, command: &mut Command) -> Output {
        command
            .output()
            .unwrap_or_else(|error| panic!("{}: {command:?}: {error}", self.source.display()))
    }

    fn checked(&self, command: &mut Command) -> String {
        let output = self.output(command);
        assert!(
            output.status.success(),
            "{}: {command:?} ({}):\n{}",
            self.source.display(),
            output.status,
            Self::details(&output),
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn details(output: &Output) -> String {
        format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn copy_source(&self, source: &str) -> PathBuf {
        let path = self.work.path().join(source);
        fs::copy(self.source.join(source), &path).expect("copy original C fixture");
        path
    }

    fn translate(&self, source: &Path, flags: &[&str], extra: &[&str], dest: &str) -> Output {
        self.translate_mode(source, flags, extra, dest, true)
    }

    fn translate_mode(
        &self, source: &Path, flags: &[&str], extra: &[&str], dest: &str, no_std: bool,
    ) -> Output {
        let db_path = self.work.path().join("compile_commands.json");
        let mut arguments = vec![self.clang.to_str().expect("Clang path must be UTF-8")];
        arguments.extend_from_slice(flags);
        arguments.extend_from_slice(&["-c", source.to_str().expect("C path must be UTF-8")]);
        let db = json!([{
            "directory": self.work.path(),
            "file": source,
            "arguments": arguments,
        }]);
        fs::write(&db_path, db.to_string()).expect("write fixture compilation database");
        let mut command = self.command(env!("CARGO_BIN_EXE_c2rust-transpile"));
        command.args(extra).arg("--fail-on-error");
        if no_std {
            command.arg("--emit-no-std");
        }
        self.output(command.args(["--overwrite-existing", "-o"])
            .arg(self.work.path().join(dest))
            .arg(db_path))
    }

    fn translated_source(
        &self,
        source: &Path,
        flags: &[&str],
        extra: &[&str],
        dest: &str,
    ) -> PathBuf {
        let output = self.translate(source, flags, extra, dest);
        assert!(
            output.status.success(),
            "{}: transpile: {}",
            self.source.display(),
            Self::details(&output),
        );
        self.work
            .path()
            .join(dest)
            .join("src")
            .join(source.file_name().unwrap())
            .with_extension("rs")
    }

    fn compile_rust(&self, source: &Path, emit: &str, name: &str, kernel: bool) {
        self.compile_rust_with_args(source, emit, name, kernel, &[]);
    }

    fn compile_rust_with_args(
        &self,
        source: &Path,
        emit: &str,
        name: &str,
        kernel: bool,
        extra: &[&str],
    ) {
        let mut command = self.command(&self.rustc);
        command.env("RUSTC_BOOTSTRAP", "1").args([
            "--edition=2021",
            "--crate-type=lib",
            "-Awarnings",
            "-Copt-level=2",
            "--emit",
            emit,
        ]);
        if kernel {
            command.args(["-Crelocation-model=static", "-Ccode-model=kernel"]);
        }
        self.checked(command.args(extra).arg(source).args(["-o", name]));
    }

    fn run(&self, executable: &str) {
        self.checked(&mut self.command(self.work.path().join(executable)));
    }

    fn native_and_object(&self, source: &Path, flags: &[&str], extra: &[&str]) -> PathBuf {
        self.native_and_object_with_rust_args(source, flags, extra, &[])
    }

    fn native_and_object_with_rust_args(
        &self,
        source: &Path,
        flags: &[&str],
        extra: &[&str],
        rust_args: &[&str],
    ) -> PathBuf {
        self.checked(
            self.command(&self.clang)
                .args(flags)
                .arg("-no-pie")
                .arg(source)
                .arg(self.source.join("check.c"))
                .args(["-o", "native"]),
        );
        self.run("native");
        let translated = self.translated_source(source, flags, extra, "generated");
        self.compile_rust_with_args(
            &translated,
            "obj",
            "translated.o",
            flags.contains(&"-mcmodel=kernel"),
            rust_args,
        );
        translated
    }

    fn build_asm_casts(&self) {
        let asm_casts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../c2rust-asm-casts/src/lib.rs");
        self.checked(
            self.command(&self.rustc)
                .args(["--edition=2021", "--crate-type=rlib", "--crate-name", "c2rust_asm_casts"])
                .arg(asm_casts)
                .args(["-o", "libc2rust_asm_casts.rlib"]),
        );
    }

    fn link_and_run(&self, object: &str, executable: &str, extra: &[&str]) {
        self.checked(
            self.command(&self.clang)
                .args(extra)
                .args(["-no-pie", object])
                .arg(self.source.join("check.c"))
                .args(["-o", executable]),
        );
        self.run(executable);
    }

    fn compare(&self, source: &str, flags: &[&str], extra: &[&str]) -> PathBuf {
        let original = self.copy_source(source);
        let translated = self.native_and_object(&original, flags, extra);
        self.link_and_run("translated.o", "translated", &[]);
        translated
    }

    fn rejected_bound(&self, source: &str, diagnostic: &str) {
        let source = self.copy_source(source);
        self.checked(
            self.command(&self.clang)
                .args(KERNEL)
                .arg("-c")
                .arg(&source)
                .args(["-o", "runtime_native.o"]),
        );
        let output = self.translate(&source, FREESTANDING, &[], "rejected");
        let details = Self::details(&output);
        assert!(
            !output.status.success() && details.contains(diagnostic),
            "{}: expected rejection of {}: {details}",
            self.source.display(),
            source.display(),
        );
    }

    fn symbols(&self, flags: &[&str], object: &str) -> String {
        self.checked(self.command("nm").args(flags).arg(object))
    }
}

#[test]
fn volatile_loads_are_not_dropped() {
    let fixture = Fixture::new("x86-freestanding-volatile-load");
    let source = fixture.copy_source("read_once.c");
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(FREESTANDING)
            .args(["-S", "-emit-llvm"])
            .arg(&source)
            .args(["-o", "native.ll"]),
    );
    let translated = fixture.translated_source(&source, FREESTANDING, &[], "generated");
    fixture.compile_rust(&translated, "llvm-ir", "translated.ll", false);
    let pointers = Regex::new(r"load volatile (ptr|[[:alnum:]_]+\*)[, ]").unwrap();
    for file in ["native.ll", "translated.ll"] {
        let ir = fs::read_to_string(fixture.work.path().join(file)).unwrap();
        assert_eq!(
            ir.lines()
                .filter(|line| line.contains("load volatile i32"))
                .count(),
            3,
            "{file}"
        );
        assert_eq!(
            ir.lines().filter(|line| pointers.is_match(line)).count(),
            1,
            "{file}"
        );
    }
}

#[test]
fn weak_definitions_allow_strong_overrides() {
    let fixture = Fixture::new("x86-freestanding-weak-function");
    let source = fixture.copy_source(DEFAULT_SOURCE);
    fixture.native_and_object(&source, KERNEL, &[]);
    fixture.link_and_run("translated.o", "translated", &[]);
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(KERNEL)
            .arg("-c")
            .arg(&source)
            .args(["-o", "native.o"]),
    );
    for (object, executable) in [
        ("native.o", "native-override"),
        ("translated.o", "translated-override"),
    ] {
        assert!(
            fixture
                .symbols(&[], object)
                .lines()
                .any(|line| line.ends_with(" W architecture_hook")),
            "{object}: architecture_hook must be weak"
        );
        fixture.link_and_run(object, executable, &["-DOVERRIDE", "-DEXPECTED=21"]);
    }
}

#[test]
fn builtin_redeclaration_keeps_definition_parameters() {
    Fixture::new("x86-freestanding-builtin-redeclaration").compare(
        DEFAULT_SOURCE,
        GNU_KERNEL,
        &["--modern-x86-va-list"],
    );
}

#[test]
fn extracting_return_address_preserves_input_evaluation() {
    Fixture::new("x86-freestanding-extract-return-address").compare(DEFAULT_SOURCE, KERNEL, &[]);
}

#[test]
fn zero_depth_return_address_matches_the_native_call_continuation() {
    let fixture = Fixture::new("x86-freestanding-caller-address");
    fixture.compare("caller.c", KERNEL, &[]);

    let deeper = fixture.copy_source("deeper.c");
    let rejected = fixture.translate(&deeper, KERNEL, &[], "rejected-depth");
    assert!(!rejected.status.success());
    assert!(Fixture::details(&rejected).contains("only literal depth zero"));
}

#[test]
fn over_aligned_flexible_pointer_tail_matches_c_layout() {
    Fixture::new("x86-freestanding-aligned-tail").compare("aligned_tail.c", OPTIMIZED, &[]);
}

#[test]
fn gnu_for_step_can_jump_to_enclosing_label() {
    Fixture::new("for-step-goto").compare("for_step_goto.c", OPTIMIZED, &[]);
}

#[test]
fn compound_for_step_keeps_side_effects_and_enclosing_jump() {
    Fixture::new("x86-freestanding-for-step-compound-goto").compare("step.c", OPTIMIZED, &[]);
}

#[test]
fn extension_wrapped_for_step_preserves_the_surrounding_target() {
    Fixture::new("x86-freestanding-for-step-extension").compare("step.c", OPTIMIZED, &[]);
}

#[test]
fn bare_discarded_statement_expression_preserves_the_surrounding_target() {
    Fixture::new("x86-freestanding-bare-statement-expression")
        .compare("statement.c", OPTIMIZED, &[]);
}

#[test]
fn native_string_literal_diagnostics_and_lifetime_are_preserved() {
    let fixture = Fixture::new("x86-freestanding-c-string-policy");
    let diagnostic = "-Werror=incompatible-pointer-types-discards-qualifiers";
    fixture.compare("literal.c", &["-O2", diagnostic], &[]);
    fixture.compare("literal_type.c", &["-O2", diagnostic], &[]);
    let expanded = fixture.compare("macro.c", &["-O2", diagnostic], &[]);
    fixture.compile_rust_with_args(
        &expanded,
        "obj",
        "immutable-macro.o",
        false,
        &["-D", "const-item-mutation"],
    );

    let qualified = fixture.copy_source("qualified.c");
    let rejected = fixture.translate(&qualified, &[diagnostic], &[], "rejected-qualifier");
    assert!(!rejected.status.success());
    assert!(Fixture::details(&rejected).contains("discards qualifiers"));

    let literal = fixture.copy_source("literal.c");
    let explicit = fixture.translate(
        &literal,
        &[diagnostic, "-Wwrite-strings"],
        &[],
        "explicit-const-strings",
    );
    assert!(!explicit.status.success());
    assert!(Fixture::details(&explicit).contains("discards qualifiers"));
}

#[test]
fn object_size_distinguishes_member_and_enclosing_bounds() {
    let fixture = Fixture::new("x86-freestanding-dynamic-object-size-fixed");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    fixture.rejected_bound(
        "runtime_query.c",
        "Unimplemented builtin __builtin_dynamic_object_size",
    );
}

#[test]
fn direct_calls_carry_the_hidden_object_size() {
    let fixture = Fixture::new("x86-freestanding-pass-dynamic-bound");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    fixture.rejected_bound("runtime_call.c", CALL_BOUND_ERROR);
}

#[test]
fn bound_forwarding_preserves_the_original_mode() {
    let fixture = Fixture::new("x86-freestanding-pass-dynamic-forward");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    fixture.rejected_bound("runtime_call.c", CALL_BOUND_ERROR);
    fixture.rejected_bound("mismatched_mode.c", CALL_BOUND_ERROR);
}

#[test]
fn compile_time_object_bounds_work_in_gnu_extern_inline_wrappers() {
    let fixture = Fixture::new("x86-freestanding-pass-dynamic-gnu-inline");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    assert!(
        !fixture
            .symbols(&["-g", "--defined-only"], "translated.o")
            .contains("bounded_length"),
        "GNU extern inline unexpectedly exports an out-of-line symbol"
    );
    fixture.rejected_bound("runtime_call.c", CALL_BOUND_ERROR);
}

#[test]
fn hidden_bound_tracks_remaining_local_character_array() {
    let fixture = Fixture::new("x86-freestanding-dynamic-array-bound");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    fixture.rejected_bound("runtime_call.c", CALL_BOUND_ERROR);
}

#[test]
fn clang_wrapping_mode_keeps_the_pointer_overflow_guard() {
    let fixture = Fixture::new("x86-freestanding-wrapping-pointer-arithmetic");
    let translated = fixture.compare(DEFAULT_SOURCE, WRAPPING_KERNEL, &[]);
    assert!(fs::read_to_string(translated)
        .unwrap()
        .contains(".wrapping_offset("));
    let source = fixture.work.path().join(DEFAULT_SOURCE);
    let strict = fixture.translated_source(&source, KERNEL, &[], "strict");
    let strict = fs::read_to_string(strict).unwrap();
    assert!(strict.contains(".offset(") && !strict.contains(".wrapping_offset("));
}

#[test]
fn static_integer_tables_do_not_require_hosted_constructors() {
    let fixture = Fixture::new("x86-freestanding-static-integer-table");
    fixture.compare(DEFAULT_SOURCE, KERNEL, &[]);
    assert!(
        !fixture
            .symbols(&["-a"], "translated.o")
            .contains("run_static_initializers"),
        "C static integer table incorrectly requires a runtime initializer"
    );
}

#[test]
fn nested_static_field_addresses_are_link_time_relocations() {
    let fixture = Fixture::new("x86-freestanding-nested-static-address");
    fixture.compare("nested.c", KERNEL, &[]);
    assert!(!fixture.symbols(&["-a"], "translated.o").contains("run_static_initializers"));
    let relocations = fixture.checked(fixture.command("readelf").args(["-rW", "translated.o"]));
    assert!(relocations.contains(".rela.init.data"));
    let fields = relocations.lines().filter(|line| {
        line.contains("R_X86_64_64") && line.contains("boot_state + 10")
    });
    assert_eq!(fields.count(), 2, "expected two relocations to the inner list at offset 16");
}

#[test]
#[cfg(feature = "modern-linux-varargs-tests")]
fn copy_of_borrowed_sysv_cursor_keeps_the_original_position() {
    Fixture::new("x86-freestanding-va-copy-member").compare(
        DEFAULT_SOURCE,
        GNU_KERNEL,
        &["--modern-x86-va-list"],
    );
}

#[test]
fn gnu_cleanup_runs_on_return_continue_break_and_labeled_exit() {
    // The existing AArch64 fixture's C source is also portable to x86-64.
    let fixture = Fixture::new("aarch64-cleanup-guard");
    let source = fixture.copy_source("branch_immediate.c");
    let driver = fixture.source.join("start.c");
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(KERNEL)
            .args(["-Dfixture_main=main", "-no-pie"])
            .arg(&source)
            .arg(&driver)
            .args(["-o", "native"]),
    );
    fixture.run("native");

    let generated = fixture.translated_source(&source, KERNEL, &[], "generated");
    fixture.compile_rust(&generated, "obj", "translated.o", true);
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(["-Dfixture_main=main", "-no-pie", "translated.o"])
            .arg(&driver)
            .args(["-o", "translated"]),
    );
    fixture.run("translated");
}

#[test]
fn dynamic_unsigned_division_uses_traps_without_hosted_panics() {
    let fixture = Fixture::new("x86-freestanding-dynamic-division");
    let source = fixture.copy_source("division.c");
    fixture.native_and_object(&source, KERNEL, &[]);
    let imports = fixture.symbols(&["-u"], "translated.o");
    assert!(
        !imports.contains("panic_const_div_by_zero")
            && !imports.contains("panic_const_rem_by_zero"),
        "freestanding object imports a hosted division or remainder panic:\n{imports}"
    );
    let instructions = fixture.checked(fixture.command("objdump").args(["-d", "translated.o"]));
    assert!(
        instructions.lines().any(|line| line.ends_with("ud2")),
        "{instructions}"
    );
    // Only the defined inputs in the shared C checker are executed.
    fixture.link_and_run("translated.o", "translated", &[]);
}

#[test]
fn gnu_preferred_alignment_uses_clang_values_without_evaluating_operand() {
    let fixture = Fixture::new("x86-freestanding-c-preferred-alignment");
    let source = fixture.compare("alignment.c", FREESTANDING, &[]);
    let generated = fs::read_to_string(source).unwrap();
    assert!(!generated.contains("pref_align_of"), "{generated}");
}

#[test]
fn generic_overflow_uses_the_wider_unsigned_destination_type() {
    Fixture::new("x86-freestanding-mixed-overflow").compare("overflow.c", KERNEL, &[]);
}

#[test]
fn generic_overflow_uses_exact_arithmetic_before_narrowing_to_c_result_type() {
    Fixture::new("x86-freestanding-overflow-result-type").compare("overflow.c", KERNEL, &[]);
}

#[test]
fn generic_unsigned_overflow_preserves_full_width_before_narrowing() {
    let fixture = Fixture::new("x86-freestanding-overflow-u128-narrow");
    fixture.compare("overflow.c", KERNEL, &[]);
    let undefined = fixture.symbols(&["-u"], "translated.o");
    for runtime in ["__multi3", "__muloti4", "panicking"] {
        assert!(!undefined.contains(runtime), "{undefined}");
    }
}

#[test]
fn generic_wide_overflow_preserves_signed_result_and_full_width_flags() {
    let fixture = Fixture::new("x86-freestanding-overflow-i128-mixed");
    fixture.compare("overflow.c", KERNEL, &[]);
    let undefined = fixture.symbols(&["-u"], "translated.o");
    for runtime in ["__multi3", "__muloti4", "panicking"] {
        assert!(!undefined.contains(runtime), "{undefined}");
    }
}

#[test]
fn c_alignof_retains_alignment_overrides_on_typedefs() {
    let fixture = Fixture::new("x86-freestanding-c-alignof-typedef");
    let source = fixture.compare("alignment.c", KERNEL, &[]);
    let generated = fs::read_to_string(source).unwrap();
    assert!(generated.contains("::core::mem::align_of::<::core::ffi::c_int>"), "{generated}");
}

#[test]
fn labeled_statement_expression_keeps_its_final_value_and_effects() {
    Fixture::new("x86-freestanding-labeled-stmt-result").compare("labeled.c", KERNEL, &[]);
}

#[test]
fn byte_register_immediate_asm_alternatives_preserve_results() {
    Fixture::new("x86-asm-byte-register-immediate-alternative")
        .compare("alternatives.c", OPTIMIZED, &[]);
}

#[test]
fn aligned_record_constructor_does_not_collide_with_c_value_names() {
    Fixture::new("x86-aligned-record-value-namespace").compare("aligned.c", OPTIMIZED, &[]);
}

#[test]
fn aligned_record_constructor_does_not_collide_with_c_local_names() {
    Fixture::new("x86-aligned-record-local-namespace").compare("aligned.c", OPTIMIZED, &[]);
}

#[test]
fn dependency_only_asm_memory_input_is_evaluated_once() {
    Fixture::new("x86-asm-dependency-memory").compare("dependency.c", OPTIMIZED, &[]);
}

#[test]
fn tied_asm_inputs_can_read_the_output_place_before_assembly() {
    compare_tied_assembly("tied.c");
}

#[test]
fn tied_asm_input_does_not_shift_the_next_llvm_template_operand() {
    compare_tied_assembly("tied_first.c");
}

#[test]
fn tied_asm_can_write_an_unaligned_packed_output() {
    compare_tied_assembly("packed.c");
}

#[test]
fn empty_read_write_and_tied_asm_preserve_register_values() {
    compare_tied_assembly_in("x86-asm-empty-register-tie", "barrier.c");
}

#[test]
fn tied_asm_preserves_thin_opaque_object_pointers() {
    compare_tied_assembly_in("x86-asm-tied-opaque-pointer", "opaque.c");
}

fn compare_tied_assembly(source: &str) {
    compare_tied_assembly_in("x86-asm-tied-output-place", source);
}

fn compare_tied_assembly_in(folder: &str, source: &str) {
    let fixture = Fixture::new(folder);
    let original = fixture.copy_source(source);
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(OPTIMIZED)
            .arg("-no-pie")
            .arg(&original)
            .arg(fixture.source.join("check.c"))
            .args(["-o", "native"]),
    );
    fixture.run("native");
    let asm_casts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../c2rust-asm-casts/src/lib.rs");
    fixture.checked(
        fixture
            .command(&fixture.rustc)
            .args(["--edition=2021", "--crate-type=rlib", "--crate-name", "c2rust_asm_casts"])
            .arg(asm_casts)
            .args(["-o", "libc2rust_asm_casts.rlib"]),
    );
    let translated = fixture.translated_source(&original, OPTIMIZED, &[], "generated");
    fixture.compile_rust_with_args(
        &translated,
        "obj",
        "translated.o",
        false,
        &["--extern", "c2rust_asm_casts=libc2rust_asm_casts.rlib"],
    );
    fixture.link_and_run("translated.o", "translated", &[]);
}

#[test]
fn freestanding_integral_constant_tables_keep_read_only_storage() {
    let fixture = Fixture::new("x86-freestanding-constant-tables");
    fixture.compare("tables.c", KERNEL, &[]);
    for object in ["native", "translated.o"] {
        let symbols = fixture.symbols(&[], object);
        for expected in [" R lookup_bytes", " R lookup_letters", " D adjustable"] {
            assert!(
                symbols.lines().any(|line| line.ends_with(expected)),
                "{object} is missing {expected}:\n{symbols}"
            );
        }
    }
}

#[test]
fn initialized_weak_array_uses_the_completed_definition_type() {
    Fixture::new("x86-freestanding-completed-array-definition").compare("version.c", KERNEL, &[]);
}

#[test]
fn freestanding_weak_data_remains_overridable() {
    let fixture = Fixture::new("x86-freestanding-weak-variables");
    fixture.compare("defaults.c", KERNEL, &[]);
    for name in ["fallback_counter", "fallback_label"] {
        let expected = format!(" V {name}");
        for object in ["native", "translated.o"] {
            assert!(
                fixture.symbols(&[], object).lines().any(|line| line.ends_with(&expected)),
                "{object}: {name} must be a weak object"
            );
        }
    }
    fixture.link_and_run("translated.o", "override-data", &["-DOVERRIDE"]);
}

#[test]
fn deferred_initializer_preserves_unsafe_zero_storage_for_omitted_union() {
    let fixture = Fixture::new("x86-freestanding-deferred-zero-constructor");
    fixture.compare("defaults.c", KERNEL, &[]);
    assert!(fixture.symbols(&["-a"], "translated.o").contains("run_static_initializers"));
}

#[test]
fn freestanding_zero_bitfield_initializers_need_no_constructor() {
    let fixture = Fixture::new("x86-freestanding-zero-bitfield-init");
    let source = fixture.copy_source("state.c");
    fixture.checked(
        fixture
            .command(&fixture.clang)
            .args(KERNEL)
            .arg(&source)
            .arg(fixture.source.join("check.c"))
            .args(["-no-pie", "-o", "native"]),
    );
    fixture.run("native");
    let generated = fixture.translated_source(&source, KERNEL, &[], "generated");
    let generated = fs::read_to_string(generated).unwrap();
    assert!(!generated.contains("run_static_initializers"));
    assert!(!generated.contains("init.set_ready("));
    assert!(!generated.contains("init.set_count("));

    let nonzero = fixture.copy_source("nonzero.c");
    let nonzero = fixture.translated_source(&nonzero, KERNEL, &[], "nonzero");
    let nonzero = fs::read_to_string(nonzero).unwrap();
    assert!(nonzero.contains("init.set_ready("));
    assert!(nonzero.contains("init.set_count("));
}

#[test]
fn freestanding_nested_integer_address_is_a_linker_relocation() {
    let fixture = Fixture::new("x86-freestanding-address-integer-relocation");
    fixture.compare("data.c", KERNEL, &[]);
    let symbols = fixture.symbols(&["-a"], "translated.o");
    assert!(!symbols.contains("run_static_initializers"));
    let relocations = fixture.checked(fixture.command("readelf").args(["-rW", "translated.o"]));
    let data = relocations
        .split("\n\n")
        .find(|group| group.contains(".rela.data.initial"))
        .expect("initial has no data relocation");
    assert!(
        data.lines().any(|line| {
            line.starts_with("0000000000000010")
                && line.contains("R_X86_64_64")
                && line.contains("anchor")
        }),
        "{data}"
    );
}

#[test]
fn x86_accumulator_constraints_keep_the_byte_and_word_operand_widths() {
    Fixture::new("x86-freestanding-fixed-byte-accumulator").compare("accumulator.c", KERNEL, &[]);
}

#[test]
fn freestanding_static_pointer_choice_keeps_null_and_symbol_relocation() {
    let fixture = Fixture::new("x86-freestanding-static-pointer-choice");
    fixture.compare("choice.c", KERNEL, &[]);
    let symbols = fixture.symbols(&["-a"], "translated.o");
    assert!(!symbols.contains("run_static_initializers"));
    let relocations = fixture.checked(fixture.command("readelf").args(["-rW", "translated.o"]));
    assert!(relocations.contains(".rela.data.present"));
    assert!(!relocations.contains(".rela.data.absent"));
}

#[test]
fn repeated_block_scope_prototypes_preserve_each_lexical_binding() {
    Fixture::new("x86-repeated-block-function-prototype").compare("calls.c", KERNEL, &[]);
}

#[test]
fn nested_runtime_offsetof_uses_clang_layout_and_evaluates_indices_once() {
    Fixture::new("x86-freestanding-runtime-offset").compare("offset.c", KERNEL, &[]);
}

#[test]
fn gnu_omitted_conditional_uses_original_test_and_converts_selected_value() {
    Fixture::new("x86-freestanding-omitted-choice").compare("choice.c", KERNEL, &[]);
}

#[test]
fn constant_p_keeps_a_proven_local_integer_comparison_unevaluated() {
    Fixture::new("x86-freestanding-constant-p-local").compare("constant.c", KERNEL, &[]);
}

#[test]
fn constant_p_does_not_assume_optimized_c_values_at_o0() {
    Fixture::new("x86-freestanding-constant-p-noopt")
        .compare("local.c", &["-O0", "-ffreestanding"], &[]);
}

#[test]
fn outward_c_goto_drops_each_exited_cleanup_scope_once() {
    Fixture::new("x86-freestanding-cleanup-outward-goto").compare("cleanup.c", KERNEL, &[]);
}

#[test]
fn outward_loop_control_drops_each_cleanup_scope_before_dispatch() {
    Fixture::new("x86-freestanding-cleanup-loop-exit").compare("cleanup.c", KERNEL, &[]);
}

#[test]
fn x86_templates_spell_fixed_integer_registers_at_the_c_operand_width() {
    Fixture::new("x86-freestanding-fixed-register-template").compare("fixed.c", KERNEL, &[]);
}

#[test]
fn x86_inline_asm_honors_local_register_variable_bindings() {
    Fixture::new("x86-freestanding-local-register-binding").compare("bound.c", KERNEL, &[]);
}


#[test]
fn x86_hosted_asm_register_bindings_use_literal_templates_and_byte_registers() {
    let fixture = Fixture::new("x86-freestanding-local-register-binding");
    let source = fixture.copy_source("bound.c");
    let output = fixture.translate_mode(&source, OPTIMIZED, &[], "hosted", false);
    assert!(output.status.success(), "{}", Fixture::details(&output));
    let generated = fs::read_to_string(fixture.work.path().join("hosted/src/bound.rs")).unwrap();
    assert!(generated.contains("movl {0:e}, %edx"), "{generated}");
    assert!(generated.contains("lateout(\"dl\")"), "{generated}");
}

#[test]
fn empty_x86_input_barrier_preserves_operand_evaluation() {
    Fixture::new("x86-freestanding-asm-input-barrier").compare("barrier.c", KERNEL, &[]);
}

#[test]
fn x86_renamed_reserved_clobber_preserves_optimized_c_caller() {
    let fixture = Fixture::new("x86-freestanding-reserved-clobber");
    let source = fixture.copy_source("change.c");
    let translated = fixture.native_and_object(&source, KERNEL, &[]);
    let emitted = fs::read_to_string(translated).expect("read unchanged generated Rust");
    assert!(emitted.contains(r#"out("r9")"#) && emitted.contains("xor %r9d, %r9d"));
    fixture.link_and_run("translated.o", "translated", OPTIMIZED);
}

#[test]
fn x86_reserved_clobber_is_not_silently_discarded() {
    let fixture = Fixture::new("x86-freestanding-reserved-clobber");
    let source = fixture.copy_source("unsupported.c");
    fixture.checked(
        fixture.command(&fixture.clang)
            .args(KERNEL)
            .arg("-no-pie")
            .arg(&source)
            .arg(fixture.source.join("check.c"))
            .args(["-o", "native"]),
    );
    fixture.run("native");

    let output = fixture.translate(&source, KERNEL, &[], "generated");
    let diagnostic = Fixture::details(&output);
    assert!(
        !output.status.success()
            && diagnostic.contains("cannot translate inline assembly with a reserved x86 register clobber"),
        "expected the reserved clobber to block translation: {diagnostic}",
    );
}

#[test]
fn direct_dynamic_object_size_uses_the_proven_array_extent() {
    Fixture::new("x86-freestanding-dynamic-direct-array-bound").compare("bound.c", KERNEL, &[]);
}

#[test]
fn direct_dynamic_object_size_does_not_evaluate_unsupported_operands() {
    let fixture = Fixture::new("x86-freestanding-dynamic-direct-array-bound");
    let source = fixture.copy_source("effectful.c");
    let output = fixture.translate(&source, KERNEL, &[], "generated");
    let diagnostic = Fixture::details(&output);
    assert!(
        !output.status.success() && diagnostic.contains("unproven runtime bound"),
        "expected the unproved object-size diagnostic: {diagnostic}",
    );
}

#[test]
fn dynamic_object_size_preserves_clangs_compatible_hidden_modes() {
    Fixture::new("x86-freestanding-dynamic-compatible-modes").compare("compatible.c", KERNEL, &[]);
}

#[test]
fn dynamic_object_size_does_not_reverse_a_hidden_mode_conversion() {
    let fixture = Fixture::new("x86-freestanding-dynamic-compatible-modes");
    fixture.rejected_bound("incompatible.c", "pointer `p` carries an incoming bound for mode 1");
}

#[test]
fn dynamic_object_size_preserves_proven_array_addition() {
    Fixture::new("x86-freestanding-dynamic-array-add").compare("bound.c", KERNEL, &[]);
}

#[test]
fn dynamic_object_size_does_not_guess_addition_provenance() {
    let fixture = Fixture::new("x86-freestanding-dynamic-array-add");
    for source in ["alias.c", "signed.c"] {
        fixture.rejected_bound(source, "unproven runtime bound");
    }
}

#[test]
fn dynamic_object_size_preserves_proven_inline_wrapper_call_sites() {
    Fixture::new("x86-freestanding-dynamic-inline-wrapper").compare("bound.c", KERNEL, &[]);
}

#[test]
fn dynamic_object_size_does_not_specialize_unproved_wrapper_calls() {
    let fixture = Fixture::new("x86-freestanding-dynamic-inline-wrapper");
    for source in ["side_effect.c", "member_mode.c", "indirect.c"] {
        fixture.rejected_bound(source, "unproven runtime bound");
    }
}

#[test]
fn dynamic_object_size_preserves_proven_inline_wrapper_chains() {
    Fixture::new("x86-freestanding-dynamic-inline-chain").compare("bound.c", KERNEL, &[]);
}

#[test]
fn dynamic_object_size_does_not_skip_pointer_changes_inside_wrappers() {
    Fixture::new("x86-freestanding-dynamic-inline-chain").rejected_bound(
        "changes_pointer.c",
        "unproven runtime bound",
    );
}

#[test]
fn dynamic_object_size_does_not_remove_instrumented_wrapper_calls() {
    let fixture = Fixture::new("x86-freestanding-dynamic-inline-wrapper");
    let source = fixture.copy_source("bound.c");
    let mut flags = KERNEL.to_vec();
    flags.push("-finstrument-functions");
    fixture.checked(
        fixture.command(&fixture.clang)
            .args(&flags)
            .args(["-S", "-emit-llvm", "-o", "native.ll"])
            .arg(&source),
    );
    let ir = fs::read_to_string(fixture.work.path().join("native.ll")).expect("read native IR");
    assert!(ir.contains("@__cyg_profile_func_enter(ptr nonnull @measure_whole"));
    let out = fixture.translate(&source, &flags, &[], "generated");
    let diagnostic = Fixture::details(&out);
    assert!(
        !out.status.success() && diagnostic.contains("unproven runtime bound"),
        "expected the instrumentation boundary to reject specialization: {diagnostic}",
    );
}

#[test]
fn dynamic_object_size_preserves_the_selected_pointer_through_wrapper_arguments() {
    Fixture::new("x86-freestanding-dynamic-inline-arguments").compare("bound.c", KERNEL, &[]);
}

#[test]
fn dynamic_object_size_does_not_discard_effects_of_unselected_arguments() {
    Fixture::new("x86-freestanding-dynamic-inline-arguments").rejected_bound(
        "effect.c",
        "unproven runtime bound",
    );
}

#[test]
fn dynamic_object_size_preserves_unsigned_word_array_byte_strides() {
    Fixture::new("x86-freestanding-dynamic-word-array").compare("bound.c", KERNEL, &[]);
    let mut size_optimized = KERNEL.to_vec();
    size_optimized[0] = "-Os";
    Fixture::new("x86-freestanding-dynamic-word-array")
        .compare("bound.c", &size_optimized, &[]);
}

#[test]
fn dynamic_object_size_rejects_an_unproved_word_byte_offset() {
    Fixture::new("x86-freestanding-dynamic-word-array")
        .rejected_bound("wide.c", "unproven runtime bound");
}

fn compare_dynamic_array_choice(source: &str) {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new("x86-freestanding-dynamic-array-choice").compare(source, &flags, &[]);
    }
}

#[test]
fn dynamic_object_size_preserves_a_runtime_choice_for_direct_queries() {
    compare_dynamic_array_choice("direct.c");
}

#[test]
fn dynamic_object_size_preserves_a_runtime_choice_for_hidden_bounds() {
    compare_dynamic_array_choice("hidden.c");
}

#[test]
fn dynamic_object_size_still_rejects_an_unproved_volatile_selector() {
    Fixture::new("x86-freestanding-dynamic-array-choice")
        .rejected_bound("volatile.c", "unproven runtime bound");
}

fn compare_dynamic_min_object(fixture: &str, source: &str) {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new(fixture).compare(source, &flags, &[]);
    }
}

#[test]
fn dynamic_object_size_preserves_proven_mode_two_direct_extents() {
    compare_dynamic_min_object("x86-freestanding-dynamic-min-object", "direct.c");
}

#[test]
fn dynamic_object_size_preserves_proven_mode_two_hidden_extents() {
    compare_dynamic_min_object("x86-freestanding-dynamic-min-object", "hidden.c");
}

#[test]
fn dynamic_object_size_preserves_proven_mode_two_selected_extents() {
    compare_dynamic_min_object("x86-freestanding-dynamic-min-choice", "choose.c");
}

#[test]
fn dynamic_object_size_does_not_apply_mode_two_array_recipe_to_mode_three() {
    Fixture::new("x86-freestanding-dynamic-min-object")
        .rejected_bound("mode3.c", "unproven runtime bound (mode 3:");
}

#[test]
fn dynamic_object_size_preserves_effectful_inline_helper_calls() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new("x86-freestanding-dynamic-effectful-helper").compare("bound.c", &flags, &[]);
    }
}

#[test]
fn dynamic_object_size_rejects_an_opaque_effectful_helper_argument() {
    let fixture = Fixture::new("x86-freestanding-dynamic-effectful-helper");
    for source in ["opaque.c", "incoming.c"] {
        fixture.rejected_bound(source, "unproven runtime pass_dynamic_object_size bound");
    }
}

#[test]
fn dynamic_object_size_does_not_change_an_escaped_effectful_helper_abi() {
    Fixture::new("x86-freestanding-dynamic-effectful-helper")
        .rejected_bound("escape.c", "unproven runtime bound");
}

#[test]
fn dynamic_member_size_matches_clang_at_an_opaque_separate_entry() {
    for optimization in ["-O2", "-Os"] {
        for builtins in ["-ffreestanding", "-fno-builtin-wcslen"] {
            let mut flags = KERNEL.to_vec();
            flags[0] = optimization;
            flags[1] = builtins;
            Fixture::new("x86-freestanding-dynamic-opaque-entry").compare("bound.c", &flags, &[]);
        }
    }
}

#[test]
fn dynamic_member_size_does_not_make_an_unknown_assumption_across_calls_or_mutation() {
    let fixture = Fixture::new("x86-freestanding-dynamic-opaque-entry");
    for (file, native_bound) in [
        ("same_tu.c", "ret i64 17"),
        ("prior_effect.c", "ret i64 9"),
        ("allocator.c", "ret i64 %0"),
        ("used_marker.c", "ret i64 23"),
    ] {
        let source = fixture.copy_source(file);
        fixture.checked(fixture.command(&fixture.clang).args(KERNEL)
            .args(["-S", "-emit-llvm", "-o", "native.ll"]).arg(&source));
        let ir = fs::read_to_string(fixture.work.path().join("native.ll")).expect("read native IR");
        assert!(ir.contains(native_bound), "Clang must preserve the bound in {file}: {ir}");
        fixture.rejected_bound(file, CALL_BOUND_ERROR);
    }
    let source = fixture.copy_source("bound.c");
    let mut flags = KERNEL.to_vec();
    flags.push("-flto=thin");
    let output = fixture.translate(&source, &flags, &[], "generated-lto");
    let diagnostic = Fixture::details(&output);
    assert!(
        !output.status.success() && diagnostic.contains(CALL_BOUND_ERROR),
        "LTO should not use the separately compiled entry proof: {diagnostic}",
    );
}

#[test]
fn dynamic_array_bound_preserves_unsigned_offset_sums() {
    for optimization in ["-O2", "-Os"] {
        for builtins in ["-ffreestanding", "-fno-builtin-wcslen"] {
            let mut flags = KERNEL.to_vec();
            flags[0] = optimization;
            flags[1] = builtins;
            Fixture::new("x86-freestanding-dynamic-array-offset-sum").compare("bound.c", &flags, &[]);
        }
    }
}

#[test]
fn dynamic_array_bound_rejects_an_offset_sum_with_a_volatile_read() {
    Fixture::new("x86-freestanding-dynamic-array-offset-sum")
        .rejected_bound("unproved.c", "unproven runtime bound");
}

#[test]
fn dynamic_opaque_cursor_preserves_native_extent_and_memory_effects() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        flags[1] = "-fno-builtin-wcslen";
        Fixture::new("x86-freestanding-dynamic-opaque-cursor").compare("bound.c", &flags, &[]);
    }
}

#[test]
fn dynamic_opaque_cursor_keeps_same_file_and_reassigned_provenance_open() {
    let fixture = Fixture::new("x86-freestanding-dynamic-opaque-cursor");
    let mut flags = KERNEL.to_vec();
    flags[0] = "-Os";
    for (file, known) in [
        ("used_wrapper.c", "ret i64 48"),
        ("assigned.c", "usub.sat.i64(i64 64,"),
        ("comparison.c", "usub.sat.i64(i64 64,"),
        ("escaped.c", "usub.sat.i64(i64 64,"),
    ] {
        let source = fixture.copy_source(file);
        fixture.checked(
            fixture.command(&fixture.clang).args(&flags)
                .args(["-S", "-emit-llvm", "-o", "native.ll"]).arg(&source),
        );
        let ir = fs::read_to_string(fixture.work.path().join("native.ll")).expect("read native IR");
        assert!(ir.contains(known), "native Clang lost the known bound in {file}: {ir}");
        let output = fixture.translate(&source, &flags, &[], "rejected-opaque-cursor");
        let diagnostic = Fixture::details(&output);
        assert!(
            !output.status.success() && diagnostic.contains("unproven runtime bound"),
            "expected opaque-cursor proof to reject {file}: {diagnostic}",
        );
    }
    let source = fixture.copy_source("bound.c");
    let mut flags = KERNEL.to_vec();
    flags.push("-flto=thin");
    let out = fixture.translate(&source, &flags, &[], "rejected-opaque-cursor-lto");
    assert!(!out.status.success() && Fixture::details(&out).contains("unproven runtime bound"));
}

#[test]
fn freestanding_builtin_memset_preserves_byte_fill_pointer_and_argument_evaluation() {
    Fixture::new("x86-freestanding-builtin-byte-fill").compare("fill.c", KERNEL, &[]);
}

#[test]
fn dynamic_opaque_move_keeps_both_extents_and_overlap_semantics() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        flags[1] = "-fno-builtin-wcslen";
        let fixture = Fixture::new("x86-freestanding-dynamic-opaque-memmove");
        fixture.build_asm_casts();
        let original = fixture.copy_source("move.c");
        fixture.native_and_object_with_rust_args(
            &original, &flags, &[], &["--extern", "c2rust_asm_casts=libc2rust_asm_casts.rlib"],
        );
        fixture.link_and_run("translated.o", "translated", &[]);
    }
}

#[test]
fn dynamic_opaque_move_rejects_unproved_pointer_and_assembly_effects() {
    let fixture = Fixture::new("x86-freestanding-dynamic-opaque-memmove");
    let source = fixture.copy_source("known.c");
    let mut flags = KERNEL.to_vec();
    flags[0] = "-Os";
    fixture.checked(
        fixture.command(&fixture.clang).args(&flags)
            .args(["-S", "-emit-llvm", "-o", "native.ll"]).arg(&source),
    );
    let ir = fs::read_to_string(fixture.work.path().join("native.ll")).expect("read native IR");
    assert!(ir.contains("ret i64 48"), "native Clang lost the known bound: {ir}");
    for file in ["assembly.c", "escaped.c", "clobber.c", "known.c"] {
        fixture.rejected_bound(file, "unproven runtime bound");
    }
}

#[test]
fn freestanding_builtin_memcmp_preserves_native_byte_order_without_libc_crate() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = KERNEL.to_vec();
        flags[0] = optimization;
        flags[1] = "-fno-builtin-wcslen";
        let fixture = Fixture::new("x86-freestanding-builtin-byte-compare");
        let generated = fixture.compare("compare.c", &flags, &[]);
        let code = fs::read_to_string(generated).expect("read unchanged generated Rust");
        assert!(!code.contains("::libc::"));
        assert!(fixture.symbols(&["-u"], "translated.o").contains(" U memcmp"));

        let original = fixture.work.path().join("compare.c");
        let hosted = fixture.translate_mode(&original, &flags, &[], "hosted", false);
        assert!(hosted.status.success(), "{}", Fixture::details(&hosted));
        let hosted_code = fixture.work.path().join("hosted/src/compare.rs");
        assert!(fs::read_to_string(hosted_code).unwrap().contains("::libc::memcmp"));
    }
}

#[test]
fn dynamic_word_inline_helper_preserves_the_native_bound_after_inlining() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new("x86-freestanding-dynamic-word-helper").compare("known.c", &flags, &[]);
    }
}

#[test]
fn dynamic_word_inline_helper_rejects_an_opaque_call_or_escaped_address() {
    let fixture = Fixture::new("x86-freestanding-dynamic-word-helper");
    for (name, reason) in [
        ("opaque.c", CALL_BOUND_ERROR),
        ("escaped.c", "unproven runtime bound"),
        ("mutated.c", "unproven runtime bound"),
    ] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains(reason),
            "{name}: expected {reason}: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn dynamic_guarded_word_helper_carries_native_known_and_opaque_bounds() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new("x86-freestanding-dynamic-guarded-word-helper")
            .compare("clear.c", &flags, &[]);
    }
}

#[test]
fn dynamic_guarded_word_helper_rejects_changes_to_external_provenance() {
    let fixture = Fixture::new("x86-freestanding-dynamic-guarded-word-helper");
    for name in ["prior_call.c", "known_peer.c", "live_caller.c"] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains(CALL_BOUND_ERROR),
            "{name}: expected unresolved call-site provenance: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn dynamic_non_tail_word_helper_preserves_the_following_loop() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        Fixture::new("x86-freestanding-dynamic-post-clear").compare("clear.c", &flags, &[]);
    }
}

#[test]
fn dynamic_non_tail_word_helper_rejects_reentry_or_unproved_later_effects() {
    let fixture = Fixture::new("x86-freestanding-dynamic-post-clear");
    for name in ["label.c", "assume.c", "escape.c", "changed.c"] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains(CALL_BOUND_ERROR),
            "{name}: expected unresolved call-site provenance: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn private_word_bound_survives_an_unrelated_linux_export_and_integer_marker() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        let fixture = Fixture::new("x86-freestanding-private-word-export");
        fixture.build_asm_casts();
        let original = fixture.copy_source("clear.c");
        fixture.native_and_object_with_rust_args(
            &original, &flags, &[], &["--extern", "c2rust_asm_casts=libc2rust_asm_casts.rlib"],
        );
        let records = fixture.checked(
            fixture.command("readelf").args(["-Wr", "translated.o"]),
        );
        assert!(records.contains(".rela.export_symbol"), "{records}");
        assert!(records.lines().any(|line| line.contains("R_X86_64_64") &&
                                     line.contains("clear_external")), "{records}");
        fixture.link_and_run("translated.o", "translated", &[]);
    }
}

#[test]
fn private_word_bound_rejects_textual_references_and_unproved_assembly() {
    let fixture = Fixture::new("x86-freestanding-private-word-export");
    for name in ["direct.c", "wrong_label.c", "directive.c", "collision.c", "instructions.c"] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains("unproven runtime bound"),
            "{name}: expected unresolved helper bound: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn private_word_bound_ignores_a_proved_dormant_inline_assembly_chain() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        let fixture = Fixture::new("x86-freestanding-dormant-inline-asm");
        fixture.compare("clear.c", &flags, &[]);
        let symbols = fixture.symbols(&["-a"], "translated.o");
        assert!(!symbols.contains("unused_header_asm"), "{symbols}");
        assert!(!symbols.contains("unused_header_parent"), "{symbols}");
    }
}

#[test]
fn private_word_bound_rejects_live_inline_assembly_and_assembly_exports() {
    let fixture = Fixture::new("x86-freestanding-dormant-inline-asm");
    for name in ["live.c", "retained.c", "escaped.c", "exported.c"] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains("unproven runtime bound"),
            "{name}: expected unresolved helper bound: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn private_word_bound_ignores_proved_operand_only_x86_assembly() {
    for optimization in ["-O2", "-Os"] {
        let mut flags = GNU_KERNEL.to_vec();
        flags[0] = optimization;
        let fixture = Fixture::new("x86-freestanding-dormant-inline-asm");
        fixture.build_asm_casts();
        fixture.copy_source("clear.c");
        let original = fixture.copy_source("operand_only.c");
        fixture.native_and_object_with_rust_args(
            &original, &flags, &[], &["--extern", "c2rust_asm_casts=libc2rust_asm_casts.rlib"],
        );
        let harness = fixture.source.join("check_operands.c");
        fixture.checked(fixture.command(&fixture.clang).args(&flags).arg("-no-pie")
            .arg(&original).arg(&harness).args(["-o", "native-operands"]));
        fixture.run("native-operands");
        fixture.checked(fixture.command(&fixture.clang).args(["-no-pie", "translated.o"])
            .arg(&harness).args(["-o", "translated-operands"]));
        fixture.run("translated-operands");
    }
}

#[test]
fn private_word_bound_rejects_text_hidden_in_an_apparent_x86_operand() {
    let fixture = Fixture::new("x86-freestanding-dormant-inline-asm");
    fixture.copy_source("clear.c");
    for name in ["operand_directive.c", "operand_symbol.c", "operand_splice.c", "operand_alias.c"] {
        let original = fixture.copy_source(name);
        let output = fixture.translate(&original, GNU_KERNEL, &[], "rejected");
        assert!(
            !output.status.success() && Fixture::details(&output).contains("unproven runtime bound"),
            "{name}: expected unresolved helper bound: {}", Fixture::details(&output),
        );
    }
}

#[test]
fn private_word_bound_checks_the_alternative_metadata_not_only_instructions() {
    let fixture = Fixture::new("x86-freestanding-dormant-inline-asm");
    fixture.copy_source("clear.c");
    let original = fixture.copy_source("operand_hweight.c");
    fixture.checked(fixture.command(&fixture.clang).args(GNU_KERNEL)
        .arg(&original).args(["-c", "-o", "native-alt.o"]));
    let native_relocs = fixture.checked(fixture.command("readelf").args(["-Wr", "native-alt.o"]));
    assert!(native_relocs.contains("__sw_hweight64") && native_relocs.contains(".rela.altinstructions"),
            "{native_relocs}");
    let translated = fixture.translated_source(&original, GNU_KERNEL, &[], "generated-alt");
    let generated = fs::read_to_string(translated).unwrap();
    assert!(generated.contains("__sw_hweight64") && generated.contains(".altinstructions"),
            "translation dropped the alternative declarations");
    let mut changed = GNU_KERNEL.to_vec();
    changed.push("-DFIRST_ALT_REFERENCE=\"clear_inline\"");
    let output = fixture.translate(&original, &changed, &[], "rejected-alt");
    assert!(
        !output.status.success() && Fixture::details(&output).contains("unproven runtime bound"),
        "expected the extra text reference to invalidate the private signature: {}", Fixture::details(&output),
    );
}

#[test]
fn x86_fixed_bare_register_operand_keeps_its_literal_spelling() {
    use std::fs;
    let fixture = Fixture::new("x86-freestanding-bare-register");
    let source = fixture.copy_source("fixed.c");
    fixture.checked(fixture.command(&fixture.clang).args(KERNEL)
        .arg(&source).args(["-c", "-o", "native.o"]));
    let generated = fixture.translated_source(&source, KERNEL, &[], "generated");
    fixture.compile_rust(&generated, "obj", "rust.o", true);
    for (object, marker) in [("native.o", "native.marker"), ("rust.o", "rust.marker")] {
        fixture.checked(fixture.command("objcopy")
            .args(["--dump-section", &format!(".c2rust_marker={marker}"), object]));
        assert_eq!(fs::read(fixture.work.path().join(marker)).unwrap(), b"rax\0");
    }
}

#[test]
fn x86_unassigned_bare_register_operand_fails_closed() {
    let fixture = Fixture::new("x86-freestanding-bare-register");
    let source = fixture.copy_source("allocated.c");
    fixture.checked(fixture.command(&fixture.clang).args(KERNEL)
        .arg(&source).args(["-c", "-o", "native.o"]));
    let output = fixture.translate(&source, KERNEL, &[], "rejected");
    assert!(!output.status.success() &&
            Fixture::details(&output).contains("bare x86 register modifier"),
            "allocator-selected register must not be put into a literal symbol: {}",
            Fixture::details(&output));
}
