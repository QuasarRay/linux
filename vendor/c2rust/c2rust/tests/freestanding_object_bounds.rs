//! Differential test for a Clang-proven remaining character array bound.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    env, fs,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn describe(output: &Output) -> String {
    format!(
        "exit {}:\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn checked(output: Output) -> Output {
    assert!(output.status.success(), "{}", describe(&output));
    output
}

fn json(value: &str) -> String {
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

fn translate(directory: &Path, clang: &str, body: &str) -> Output {
    fs::create_dir(directory).unwrap();
    let source = directory.join("fixture.c");
    let source_json = json(source.to_str().unwrap());
    let database = directory.join("compile_commands.json");
    fs::write(&source, body).unwrap();
    fs::write(
        &database,
        format!(
            r#"[{{"directory":{},"file":{source_json},"arguments":[{},"-O2","-ffreestanding","-c",{source_json}]}}]"#,
            json(directory.to_str().unwrap()),
            json(clang),
        ),
    )
    .unwrap();

    Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "-o"])
        .arg(directory.join("generated"))
        .arg(&database)
        .output()
        .unwrap()
}

const GUARD: &str = r#"
typedef __SIZE_TYPE__ usize;
static __attribute__((noinline)) usize guarded_bound(
    usize tag,
    const char *const __attribute__((pass_dynamic_object_size(1))) p,
    usize extra)
{
    return tag + __builtin_dynamic_object_size(p, 1) + extra;
}
"#;

#[test]
fn harmless_c_arguments_keep_the_proven_array_bound() {
    let clang = env::var("C2RUST_TEST_CLANG")
        .or_else(|_| env::var("CLANG_PATH"))
        .unwrap_or_else(|_| "clang".into());
    let version = checked(Command::new(&clang).arg("--version").output().unwrap());
    let version = String::from_utf8_lossy(&version.stdout);
    let major = version
        .split("clang version ")
        .nth(1)
        .and_then(|v| v.split('.').next())
        .and_then(|n| n.parse::<u32>().ok());
    if !major.is_some_and(|major| major >= 19) {
        eprintln!(
            "not run: this test requires Clang 19 or newer ({})",
            version.trim()
        );
        return;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-array-bounds-{}-{nanos}",
        std::process::id()
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch.0)
        .unwrap();

    let positive = scratch.0.join("positive");
    let result = translate(
        &positive,
        &clang,
        &format!(
            "{GUARD}{}",
            r#"
usize remaining(usize offset, usize marker)
{
    char bytes[64];
    if (offset > sizeof bytes)
        return 0;
    return guarded_bound(marker, &bytes[offset], 3);
}
"#,
        ),
    );
    let driver = scratch.0.join("driver.c");
    fs::write(
        &driver,
        r#"
#include <stddef.h>
extern size_t remaining(size_t offset, size_t marker);
int main(void)
{
    for (size_t i = 0; i < 70; ++i)
        if (remaining(i, 200) != (i <= 64 ? 64 - i + 203 : 0))
            return 1;
    return 0;
}
"#,
    )
    .unwrap();
    let native = scratch.0.join("native");
    checked(
        Command::new(&clang)
            .args(["-O2", "-ffreestanding"])
            .arg(positive.join("fixture.c"))
            .arg(&driver)
            .arg("-o")
            .arg(&native)
            .output()
            .unwrap(),
    );
    checked(Command::new(native).output().unwrap());
    checked(result);

    let object = scratch.0.join("translated.o");
    checked(
        Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .env("RUSTC_BOOTSTRAP", "1")
            .args([
                "--edition=2021",
                "--crate-type=lib",
                "--emit=obj",
                "-Copt-level=2",
            ])
            .arg(positive.join("generated/src/fixture.rs"))
            .arg("-o")
            .arg(&object)
            .output()
            .unwrap(),
    );
    let executable = scratch.0.join("translated");
    checked(
        Command::new(&clang)
            .arg(object)
            .arg(driver)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap(),
    );
    checked(Command::new(executable).output().unwrap());

    let unknown = translate(
        &scratch.0.join("effectful"),
        &clang,
        &format!(
            "{GUARD}{}",
            r#"
extern usize marker_with_side_effect(void);
usize not_proved(usize offset)
{
    char bytes[64];
    if (offset > sizeof bytes)
        return 0;
    return guarded_bound(marker_with_side_effect(), &bytes[offset], 3);
}
"#,
        ),
    );
    assert!(!unknown.status.success(), "{}", describe(&unknown));
    assert!(
        String::from_utf8_lossy(&unknown.stderr)
            .contains("unproven runtime pass_dynamic_object_size bound"),
        "{}",
        describe(&unknown)
    );
    let diagnostic = String::from_utf8_lossy(&unknown.stderr);
    assert!(diagnostic.contains("guarded_bound argument 2, mode 1"), "{diagnostic}");
    assert!(diagnostic.contains("fixture.c:"), "{diagnostic}");

    // A cast need not move the pointer to stop Clang forwarding the
    // attribute's bound. Do not recover it through an explicit cast.
    let cast = translate(
        &scratch.0.join("explicit_cast"),
        &clang,
        r#"
typedef __SIZE_TYPE__ usize;
static __attribute__((noinline)) usize cast_bound(
    const char *const __attribute__((pass_dynamic_object_size(1))) p)
{
    return __builtin_dynamic_object_size((const void *)p, 1);
}
usize caller(void)
{
    char bytes[16];
    return cast_bound(bytes);
}
"#,
    );
    assert!(!cast.status.success(), "{}", describe(&cast));
    assert!(
        String::from_utf8_lossy(&cast.stderr).contains("unproven runtime bound"),
        "{}",
        describe(&cast)
    );
    let diagnostic = String::from_utf8_lossy(&cast.stderr);
    assert!(diagnostic.contains("mode 1: operand is not a direct pointer reference"), "{diagnostic}");
    assert!(diagnostic.contains("fixture.c:"), "{diagnostic}");
}
