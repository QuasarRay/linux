use std::env::current_dir;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use c2rust_transpile::{ReplaceMode, TranspilerConfig};

// The embedded Clang tooling uses process-global state during translation.
static CLANG_LOCK: Mutex<()> = Mutex::new(());

fn config() -> TranspilerConfig {
    TranspilerConfig {
        dump_untyped_context: false,
        dump_typed_context: false,
        pretty_typed_context: false,
        dump_function_cfgs: false,
        json_function_cfgs: false,
        dump_cfg_liveness: false,
        dump_structures: false,
        verbose: false,
        debug_ast_exporter: false,
        emit_c_decl_map: false,
        incremental_relooper: true,
        fail_on_multiple: false,
        filter: None,
        debug_relooper_labels: false,
        cross_checks: false,
        cross_check_backend: Default::default(),
        cross_check_configs: Default::default(),
        prefix_function_names: None,
        translate_asm: true,
        use_c_loop_info: true,
        use_c_multiple_info: true,
        simplify_structures: true,
        panic_on_translator_failure: false,
        emit_modules: false,
        fail_on_error: true,
        replace_unsupported_decls: ReplaceMode::Extern,
        translate_valist: true,
        modern_x86_va_list: false,
        overwrite_existing: true,
        reduce_type_annotations: false,
        reorganize_definitions: false,
        enabled_warnings: Default::default(),
        emit_no_std: false,
        output_dir: None,
        translate_const_macros: Default::default(),
        translate_fn_macros: Default::default(),
        disable_rustfmt: false,
        disable_refactoring: false,
        preserve_unused_functions: false,
        log_level: log::LevelFilter::Warn,
        emit_build_files: false,
        binaries: Vec::new(),
        c2rust_dir: Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_path_buf(),
        ),
    }
}

/// `platform` can be any platform-specific string.
/// It could be the `target_arch`, `target_os`, some combination, or something else.
fn transpile(platform: Option<&str>, c_path: &Path) {
    let status = Command::new("clang")
        .args([
            "-c",
            "-o",
            "/dev/null",
            "-w", // Disable warnings.
        ])
        .arg(c_path)
        .status();
    assert!(status.unwrap().success());

    let (_temp_dir, temp_path) =
        c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    c2rust_transpile::transpile(
        config(),
        &temp_path,
        &[
            "-w", // Disable warnings.
        ],
    );
    let cwd = current_dir().unwrap();
    let c_path = c_path.strip_prefix(&cwd).unwrap();
    // The crate name can't have `.`s in it, so use the file stem.
    // This is also why we set it explicitly with `--crate-name`,
    // as once we add `.{platform}`, the crate name derived from
    // the file name won't be valid anymore.
    let crate_name = c_path.file_stem().unwrap().to_str().unwrap();
    let rs_path = c_path.with_extension("rs");
    // We need to move the `.rs` file to a platform-specific name
    // so that they don't overwrite each other.
    let rs_path = match platform {
        None => rs_path,
        Some(platform) => {
            let platform_rs_path = rs_path.with_extension(format!("{platform}.rs"));
            fs::rename(&rs_path, &platform_rs_path).unwrap();
            platform_rs_path
        }
    };

    let edition = "2021";

    let rs = fs::read_to_string(&rs_path).unwrap();
    let debug_expr = format!("cat {}", rs_path.display());

    // Replace real paths with placeholders
    let rs = rs.replace(cwd.to_str().unwrap(), ".");

    let snapshot_name = match platform {
        None => "transpile".into(),
        Some(platform) => format!("transpile-{platform}"),
    };
    insta::assert_snapshot!(snapshot_name, &rs, &debug_expr);

    // Using rustc itself to build snapshots that reference libc is difficult because we don't know
    // the appropriate --extern libc=/path/to/liblibc-XXXXXXXXXXXXXXXX.rlib to pass. Skip for now,
    // as we've already compared the literal text.
    if rs.contains("libc::") {
        eprintln!(
            "warning: skipping compiling {} with rustc since it depends on libc",
            rs_path.display()
        );
        return;
    }

    // Don't need to worry about platform clashes here, as this is immediately deleted.
    let rlib_path = format!("lib{crate_name}.rlib");
    let status = Command::new("rustc")
        .args([
            "+nightly-2023-04-15",
            "--crate-type",
            "lib",
            "--edition",
            edition,
            "--crate-name",
            crate_name,
            "-o",
            &rlib_path,
            "-Awarnings", // Disable warnings.
        ])
        .arg(&rs_path)
        .status();
    assert!(status.unwrap().success());
    fs::remove_file(&rlib_path).unwrap();
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn file_scope_assembly_defines_a_linkable_symbol() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("file_scope_asm.c");
    fs::write(
        &c_path,
        r#"asm(".pushsection c2rust_asm_data,\"a\",@progbits\n"
               ".balign 4\n"
               ".globl c2rust_asm_fixture_value\n"
               "c2rust_asm_fixture_value:\n"
               ".long 37 # {literal braces}\n"
               ".popsection");"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_modules = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let harness = dir.path().join("main.rs");
    fs::write(
        &harness,
        r#"mod file_scope_asm;
extern "C" { static c2rust_asm_fixture_value: u32; }
fn main() { assert_eq!(unsafe { c2rust_asm_fixture_value }, 37); }
"#,
    )
    .unwrap();
    let binary = dir.path().join("test_asm");
    assert!(Command::new("rustc")
        .args(["--edition=2021", "-o"])
        .arg(&binary)
        .arg(&harness)
        .status()
        .unwrap()
        .success());
    assert!(Command::new(binary).status().unwrap().success());
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn static_function_address_stays_in_its_linker_section() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("function_address.c");
    fs::write(
        &c_path,
        r#"#include <stdint.h>
int exported_fixture(void) { return 11; }
__attribute__((used, section(".discard.address_fixture")))
static void *entry = (void *)(uintptr_t)&exported_fixture;
"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_no_std = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let rust_path = c_path.with_extension("rs");
    let rust = fs::read_to_string(&rust_path).unwrap();
    assert!(rust.contains(".discard.address_fixture"), "{rust}");
    assert!(!rust.contains("run_static_initializers"), "{rust}");
    assert!(Command::new("rustc")
        .args(["--edition=2021", "--crate-type=lib", "--emit=obj", "-o"])
        .arg(dir.path().join("address.o"))
        .arg(rust_path)
        .status()
        .unwrap()
        .success());
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn unmodified_x86_register_operands_use_the_c_integer_width() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("default_gpr.c");
    fs::write(
        &c_path,
        r#"int bit_scan_32(unsigned value) {
    int bit_index;
    asm("bsrl %1,%0" : "=r"(bit_index) : "r"(value));
    return bit_index;
}"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_no_std = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let rust = fs::read_to_string(c_path.with_extension("rs")).unwrap();
    assert!(rust.contains("bsrl {1:e},{0:e}"), "{rust}");
    assert!(!rust.contains("preserves_flags"), "{rust}");
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn unused_global_register_does_not_define_storage() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("named_register.c");
    fs::write(
        &c_path,
        r#"register unsigned long stack_pointer asm("rsp");
int answer(void) { return 7; }"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_no_std = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let rust = fs::read_to_string(c_path.with_extension("rs")).unwrap();
    assert!(rust.contains("fn answer"), "{rust}");
    assert!(!rust.contains("stack_pointer"), "{rust}");
}

#[test]
fn generic_selection_evaluates_only_the_chosen_association() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("generic_selection.c");
    fs::write(
        &c_path,
        r#"int generic_selection(void) {
    unsigned selector = 0;
    int selected = 5, discarded = 7;

    int result = _Generic(++selector, unsigned: ++selected, default: ++discarded);
    int *destination = &_Generic(selector, unsigned: selected, default: discarded);
    *destination = 9;
    return selector * 10000 + selected * 1000 + discarded * 10 + result;
}"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_modules = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let harness = dir.path().join("main.rs");
    fs::write(
        &harness,
        r#"mod generic_selection;
fn main() {
    assert_eq!(unsafe { generic_selection::generic_selection() }, 9076);
}
"#,
    )
    .unwrap();
    let binary = dir.path().join("test_generic");
    assert!(Command::new("rustc")
        .args(["--edition=2021", "-o"])
        .arg(&binary)
        .arg(&harness)
        .status()
        .unwrap()
        .success());
    assert!(Command::new(binary).status().unwrap().success());
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn reading_the_named_stack_register_does_not_create_storage() {
    let _clang = CLANG_LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let c_path = dir.path().join("stack_read.c");
    fs::write(
        &c_path,
        r#"register unsigned long stack_pointer asm("rsp");
int stack_read(void) {
    unsigned long sp = stack_pointer;
    return sp != 0 && !(sp & (sizeof(void *) - 1));
}"#,
    )
    .unwrap();

    let (_db_dir, db_path) = c2rust_transpile::create_temp_compile_commands(&[c_path.to_owned()]);
    let mut cfg = config();
    cfg.emit_modules = true;
    cfg.disable_rustfmt = true;
    c2rust_transpile::transpile(cfg, &db_path, &["-std=gnu11"]);

    let rust = fs::read_to_string(c_path.with_extension("rs")).unwrap();
    assert!(!rust.contains("static mut stack_pointer"), "{rust}");
    assert!(rust.contains("mov {}, rsp"), "{rust}");

    let harness = dir.path().join("main.rs");
    fs::write(
        &harness,
        r#"mod stack_read;
fn main() { assert_eq!(unsafe { stack_read::stack_read() }, 1); }
"#,
    )
    .unwrap();
    let binary = dir.path().join("test_stack_read");
    assert!(Command::new("rustc")
        .args(["--edition=2021", "-o"])
        .arg(&binary)
        .arg(&harness)
        .status()
        .unwrap()
        .success());
    assert!(Command::new(binary).status().unwrap().success());
}

#[test]
fn transpile_all() {
    let _clang = CLANG_LOCK.lock().unwrap();
    insta::glob!("snapshots/*.c", |x| transpile(None, x));

    // Some things transpile differently on Linux vs. macOS,
    // as they use `unsigned long` and `unsigned long long` differently for builtins.
    // This makes snapshot tests trickier, as the output will be OS-dependent.
    // We handle this by adding OS name to the snapshot result filename.
    #[allow(unused)]
    let os = "unknown";

    #[cfg(target_os = "linux")]
    let os = "linux";
    #[cfg(target_os = "macos")]
    let os = "macos";

    // Similarly, some things transpile differently on different architectures.
    #[allow(unused)]
    let arch = "unknown";

    #[cfg(target_arch = "x86")]
    let arch = "x86";
    #[cfg(target_arch = "x86_64")]
    let arch = "x86_64";
    #[cfg(target_arch = "arm")]
    let arch = "arm";
    #[cfg(target_arch = "aarch64")]
    let arch = "aarch64";

    let arch_os = format!("{}-{}", arch, os);

    insta::with_settings!({snapshot_suffix => os}, {
        insta::glob!("snapshots/os-specific/*.c", |path| transpile(Some(os), path));
    });

    insta::with_settings!({snapshot_suffix => arch}, {
        insta::glob!("snapshots/arch-specific/*.c", |path| transpile(Some(arch), path));
    });

    insta::with_settings!({snapshot_suffix => arch_os.as_str()}, {
        insta::glob!("snapshots/arch-os-specific/*.c", |path| transpile(Some(arch_os.as_str()), path));
    });
}
