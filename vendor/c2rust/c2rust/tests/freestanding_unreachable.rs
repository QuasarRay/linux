//! Check the compiler's freestanding trap lowering without executing a trap.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    env,
    fs::{self, DirBuilder},
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn checked(result: Output) -> Output {
    assert!(
        result.status.success(),
        "child exited {}:\n{}\n{}",
        result.status,
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    result
}

fn json_string(value: &str) -> String {
    let escaped: String = value
        .chars()
        .map(|ch| match ch {
            '"' | '\\' => format!("\\{ch}"),
            ch if ch.is_control() => format!("\\u{:04x}", u32::from(ch)),
            ch => ch.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

#[test]
fn kernel_style_terminal_assembly_has_no_hosted_panic() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-terminal-asm-{}-{nanos}",
        std::process::id()
    )));
    DirBuilder::new().mode(0o700).create(&scratch.0).unwrap();
    let source = scratch.0.join("terminal_asm.c");
    let db = scratch.0.join("compile_commands.json");
    let generated = scratch.0.join("generated");
    let object = scratch.0.join("translated.o");
    fs::write(
        &source,
        r#"int terminal_assembly(int value) {
    if (value == 0) {
        __asm__ __volatile__("ud2");
        __builtin_unreachable();
    }
    return value;
}"#,
    )
    .unwrap();
    let clang = env::var("C2RUST_TEST_CLANG")
        .or_else(|_| env::var("CLANG_PATH"))
        .unwrap_or_else(|_| "clang".into());
    let source_json = json_string(source.to_str().unwrap());
    fs::write(
        &db,
        format!(
            r#"[{{"directory":{},"file":{source_json},"arguments":[{},"-O2","-ffreestanding","-c",{source_json}]}}]"#,
            json_string(scratch.0.to_str().unwrap()),
            json_string(&clang),
        ),
    )
    .unwrap();
    checked(
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "-o"])
            .arg(&generated)
            .arg(&db)
            .output()
            .unwrap(),
    );
    checked(
        Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .env("RUSTC_BOOTSTRAP", "1")
            .args([
                "--edition=2021",
                "--crate-type=lib",
                "--emit=obj",
                "-Copt-level=2",
                "-Cpanic=abort",
            ])
            .arg(generated.join("src/terminal_asm.rs"))
            .arg("-o")
            .arg(&object)
            .output()
            .unwrap(),
    );
    let imports = checked(Command::new("nm").arg("-u").arg(&object).output().unwrap());
    let imports = String::from_utf8_lossy(&imports.stdout);
    assert!(
        !imports.contains("panicking"),
        "C unreachable builtin acquired a Rust panic dependency: {imports}"
    );
    let code = checked(Command::new("objdump").arg("-d").arg(&object).output().unwrap());
    assert!(String::from_utf8_lossy(&code.stdout).contains("ud2"));
}
