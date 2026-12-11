//! A Clang failure must fail a strict translation rather than publish partial Rust.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    env, fs,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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

#[test]
fn strict_cli_rejects_an_ast_returned_after_clang_errors() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-frontend-status-{}-{nanos}",
        std::process::id()
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch.0)
        .unwrap();

    let source = scratch.0.join("fixture.c");
    let source_json = json(source.to_str().unwrap());
    let database = scratch.0.join("compile_commands.json");
    fs::write(
        &source,
        "#error deliberate frontend failure\nint apparently_valid(void) { return 7; }\n",
    )
    .unwrap();
    fs::write(
        &database,
        format!(
            r#"[{{"directory":{},"file":{source_json},"arguments":["clang","-c",{source_json}]}}]"#,
            json(scratch.0.to_str().unwrap())
        ),
    )
    .unwrap();
    let generated = scratch.0.join("generated");
    let result = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "-o"])
        .arg(&generated)
        .arg(&database)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("deliberate frontend failure"), "{stderr}");
    assert!(
        !result.status.success(),
        "strict translation exited successfully despite Clang errors:\n{stderr}"
    );
    assert!(!generated.join("src/fixture.rs").exists());
}

#[test]
fn a_named_compilation_database_keeps_clang_arguments() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-compilation-db-{}-{nanos}",
        std::process::id()
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch.0)
        .unwrap();
    let compile_dir = scratch.0.join("compile");
    fs::create_dir(&compile_dir).unwrap();
    let source = compile_dir.join("fixture.c");
    let source_json = json(source.to_str().unwrap());
    let database = scratch.0.join("pinned-kbuild.json");
    fs::write(
        compile_dir.join("fixture-config.h"),
        "#define TEST_HEADER 1\n",
    )
    .unwrap();
    fs::write(
        &source,
        r#"
#if !defined(TEST_HEADER) || !defined(TEST_VALUE)
#error missing compilation database flags
#endif
int read_flag(void) { return TEST_VALUE; }
"#,
    )
    .unwrap();
    fs::write(
        &database,
        format!(
            r#"[{{"directory":{},"file":{source_json},"arguments":["clang","-DTEST_VALUE=91","-include","fixture-config.h","-c",{source_json}]}}]"#,
            json(compile_dir.to_str().unwrap())
        ),
    )
    .unwrap();
    let generated = scratch.0.join("generated");
    let result = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "-o"])
        .arg(&generated)
        .arg(&database)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rust = fs::read_to_string(generated.join("src/fixture.rs")).unwrap();
    assert!(rust.contains("91"), "{rust}");
}

#[test]
fn strict_cli_rejects_a_missing_source_even_if_output_already_exists() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-missing-source-{}-{nanos}",
        std::process::id()
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch.0)
        .unwrap();
    let source = scratch.0.join("fixture.c");
    let source_json = json(source.to_str().unwrap());
    let database = scratch.0.join("compile_commands.json");
    fs::write(
        &database,
        format!(
            r#"[{{"directory":{},"file":{source_json},"arguments":["clang","-c",{source_json}]}}]"#,
            json(scratch.0.to_str().unwrap())
        ),
    )
    .unwrap();
    let generated = scratch.0.join("generated");
    let existing = generated.join("src/fixture.rs");
    fs::create_dir_all(existing.parent().unwrap()).unwrap();
    fs::write(&existing, "// existing output\n").unwrap();

    let translate = || {
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "-o"])
            .arg(&generated)
            .arg(&database)
            .output()
            .unwrap()
    };
    let missing = translate();
    assert!(
        !missing.status.success(),
        "strict translation accepted a missing source:\n{}",
        String::from_utf8_lossy(&missing.stderr)
    );
    assert!(String::from_utf8_lossy(&missing.stderr).contains("does not exist"));
    assert_eq!(
        fs::read_to_string(&existing).unwrap(),
        "// existing output\n"
    );

    // Skipping an existing output is still supported for a present input.
    fs::write(source, "int fixture(void) { return 7; }\n").unwrap();
    let present = translate();
    assert!(
        present.status.success(),
        "{}",
        String::from_utf8_lossy(&present.stderr)
    );
    assert_eq!(
        fs::read_to_string(existing).unwrap(),
        "// existing output\n"
    );
}

#[test]
fn strict_cli_rejects_an_empty_selection_but_keeps_incremental_output() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("fixture.c");
    let database = dir.path().join("compile_commands.json");
    let generated = dir.path().join("generated");
    let output = generated.join("src/fixture.rs");
    fs::write(&source, "int fixture(void) { return 7; }\n").unwrap();
    let db = serde_json::json!([{
        "directory": dir.path(),
        "file": "fixture.c",
        "arguments": ["clang", "-c", "fixture.c"],
    }]);
    fs::write(&database, db.to_string()).unwrap();

    let translate = |pattern: &str, strict: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"));
        if strict {
            command.arg("--fail-on-error");
        }
        command
            .args(["--emit-no-std", "-f", pattern, "-o"])
            .arg(&generated)
            .arg(&database)
            .output()
            .unwrap()
    };

    let no_match = translate("^misspelled.c$", true);
    let diagnostics = String::from_utf8_lossy(&no_match.stderr);
    assert!(
        !no_match.status.success(),
        "strict translation succeeded with no selected C input: {diagnostics}"
    );
    assert!(
        diagnostics.contains("No C files match the requested filter"),
        "{diagnostics}"
    );
    assert!(!output.exists());
    assert!(translate("^misspelled.c$", false).status.success());

    let selected = translate("^fixture[.]c$", true);
    assert!(
        selected.status.success(),
        "{}",
        String::from_utf8_lossy(&selected.stderr)
    );
    let before = fs::read(&output).unwrap();
    let incremental = translate("^fixture[.]c$", true);
    assert!(
        incremental.status.success(),
        "{}",
        String::from_utf8_lossy(&incremental.stderr)
    );
    assert_eq!(fs::read(output).unwrap(), before);
}

#[test]
fn missing_relative_input_uses_the_same_policy_as_an_absolute_input() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let db = serde_json::json!([{
        "directory": dir.path(),
        "file": "no-source.c",
        "arguments": ["clang", "-c", "no-source.c"],
    }]);
    fs::write(&database, db.to_string()).unwrap();

    for strict in [true, false] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"));
        if strict {
            command.arg("--fail-on-error");
        }
        let translate = command
            .args(["--emit-no-std", "-o"])
            .arg(&output)
            .arg(&database)
            .output()
            .unwrap();
        let diagnostics = String::from_utf8_lossy(&translate.stderr);
        assert!(diagnostics.contains("does not exist"), "{diagnostics}");
        assert!(!diagnostics.contains("panicked"), "{diagnostics}");
        assert_eq!(translate.status.success(), !strict, "{diagnostics}");
        assert!(!output.join("src/no-source.rs").exists());
    }
}

#[test]
fn strict_cli_rejects_two_c_sources_with_the_same_rust_output() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let first = "thermal-fw.c";
    let second = "thermal_fw.c";
    fs::write(
        dir.path().join(first),
        "int dash_source(void) { return 11; }\n",
    )
    .unwrap();
    fs::write(
        dir.path().join(second),
        "int underscore_source(void) { return 22; }\n",
    )
    .unwrap();
    let entries: Vec<_> = [first, second]
        .into_iter()
        .map(|name| {
            serde_json::json!({
                "directory": dir.path(),
                "file": name,
                "arguments": ["clang", "-c", name],
            })
        })
        .collect();
    fs::write(&database, serde_json::to_string(&entries).unwrap()).unwrap();
    let result_file = output.join("src/thermal_fw.rs");
    let translate = |flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "-o"])
            .arg(&output)
            .args(flags)
            .arg(&database)
            .output()
            .unwrap()
    };

    for flags in [&[] as &[&str], &["--overwrite-existing"]] {
        let result = translate(flags);
        let diagnostics = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success(),
            "strict translation accepted a colliding output ({flags:?}): {diagnostics}"
        );
        assert!(diagnostics.contains("same Rust output"), "{diagnostics}");
        assert!(
            diagnostics.contains(first) && diagnostics.contains(second),
            "{diagnostics}"
        );
        assert!(
            !result_file.exists(),
            "strict preflight wrote a partial translation"
        );
    }
    let one = translate(&["-f", "^thermal-fw[.]c$"]);
    assert!(
        one.status.success(),
        "{}",
        String::from_utf8_lossy(&one.stderr)
    );
    let rust = fs::read_to_string(result_file).unwrap();
    assert!(rust.contains("dash_source") && !rust.contains("underscore_source"));
}

#[test]
fn build_files_accept_source_names_starting_with_a_digit() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch = Scratch(env::temp_dir().join(format!(
        "c2rust-digit-module-{}-{nanos}",
        std::process::id()
    )));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch.0)
        .unwrap();

    // Linux ships lib/842/842_{compress,decompress}.c, so exercise both a
    // digit-led filename and a digit-led directory in one generated library.
    let numeric_dir = scratch.0.join("842");
    fs::create_dir(&numeric_dir).unwrap();
    let numeric = numeric_dir.join("842_example.c");
    let plain = scratch.0.join("plain.c");
    fs::write(&numeric, "int numeric_example(void) { return 42; }\n").unwrap();
    fs::write(&plain, "int plain_example(void) { return 12; }\n").unwrap();
    let database = scratch.0.join("compile_commands.json");
    let entries = [&numeric, &plain].map(|path| {
        let path = json(path.to_str().unwrap());
        format!(
            r#"{{"directory":{},"file":{path},"arguments":["clang","-c",{path}]}}"#,
            json(scratch.0.to_str().unwrap())
        )
    });
    fs::write(&database, format!("[{}]", entries.join(","))).unwrap();

    let generated = scratch.0.join("generated");
    let result = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "--emit-build-files", "-o"])
        .arg(&generated)
        .arg(&database)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let result = Command::new(rustc)
        .env("RUSTC_BOOTSTRAP", "1")
        .args(["--edition=2021", "--crate-type=lib", "--emit=metadata"])
        .arg(generated.join("lib.rs"))
        .arg("-o")
        .arg(scratch.0.join("generated.rmeta"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "generated library failed to compile: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn strict_cli_rejects_conflicting_c_compile_commands() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let source = dir.path().join("repeated.c");
    fs::write(&source, "int selected_value(void) { return BUILD_VALUE; }\n").unwrap();
    let entry = |value: &str| {
        serde_json::json!({
            "directory": dir.path(),
            "file": &source,
            "arguments": ["clang", value, "-c", source.to_str().unwrap()],
        })
    };
    let translate = |strict: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"));
        if strict {
            command.arg("--fail-on-error");
        }
        command
            .args(["--emit-no-std", "--overwrite-existing", "-o"])
            .arg(&output)
            .arg(&database)
            .output()
            .unwrap()
    };

    let first = entry("-DBUILD_VALUE=11");
    let second = entry("-DBUILD_VALUE=22");
    fs::write(&database, serde_json::json!([first.clone(), second]).to_string()).unwrap();
    let ambiguous = translate(true);
    let diagnostics = String::from_utf8_lossy(&ambiguous.stderr);
    assert!(
        !ambiguous.status.success(),
        "strict translation accepted two incompatible versions of repeated.c: {diagnostics}"
    );
    assert!(
        diagnostics.contains("conflicting compilation commands")
            && diagnostics.contains("repeated.c"),
        "{diagnostics}"
    );
    let generated = output.join("src/repeated.rs");
    assert!(!generated.exists(), "strict preflight emitted a source");

    let best_effort = translate(false);
    assert!(
        best_effort.status.success(),
        "{}",
        String::from_utf8_lossy(&best_effort.stderr)
    );
    assert!(generated.exists());

    fs::write(&database, serde_json::json!([first.clone(), first]).to_string()).unwrap();
    let repeated = translate(true);
    assert!(
        repeated.status.success(),
        "{}",
        String::from_utf8_lossy(&repeated.stderr)
    );
    assert!(fs::read_to_string(generated).unwrap().contains("11"));
}

#[test]
fn filter_cannot_hide_a_conflicting_command_for_the_selected_source() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let source = dir.path().join("repeated.c");
    fs::write(&source, "int selected_value(void) { return BUILD_VALUE; }\n").unwrap();
    fs::write(dir.path().join("only.c"), "int single_value(void) { return 7; }\n").unwrap();
    let entries = serde_json::json!([
        {"directory": dir.path(), "file": "repeated.c", "command": "clang -DBUILD_VALUE=11 -c repeated.c"},
        {"directory": dir.path(), "file": source, "command": "clang -DBUILD_VALUE=22 -c repeated.c"},
        {"directory": dir.path(), "file": "only.c", "command": "clang -c only.c"},
    ]);
    fs::write(&database, entries.to_string()).unwrap();

    let translate = |pattern: &str| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "-f", pattern, "-o"])
            .arg(&output)
            .arg(&database)
            .output()
            .unwrap()
    };
    let conflict = translate("^repeated[.]c$");
    let diagnostics = String::from_utf8_lossy(&conflict.stderr);
    assert!(!conflict.status.success(), "{diagnostics}");
    assert!(diagnostics.contains("conflicting compilation commands"), "{diagnostics}");
    assert!(!output.join("src/repeated.rs").exists());

    let unrelated = translate("^only[.]c$");
    assert!(
        unrelated.status.success(),
        "{}",
        String::from_utf8_lossy(&unrelated.stderr)
    );
    assert!(output.join("src/only.rs").is_file());
}

#[test]
fn in_place_build_files_use_the_actual_paths_of_normalized_modules() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let relative = "842/842_example.c";
    fs::create_dir(dir.path().join("842")).unwrap();
    fs::write(
        dir.path().join(relative),
        "int numeric_example(void) { return 42; }\n",
    )
    .unwrap();
    let entries = serde_json::json!([{
        "directory": dir.path(),
        "file": relative,
        "arguments": ["clang", "-c", relative],
    }]);
    fs::write(&database, entries.to_string()).unwrap();

    let translate = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "--emit-build-files"])
        .arg(&database)
        .output()
        .unwrap();
    assert!(
        translate.status.success(),
        "{}",
        String::from_utf8_lossy(&translate.stderr)
    );
    assert!(dir.path().join("842/842_example.rs").is_file());
    assert!(!dir.path().join("_842").exists());

    let result = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .env("RUSTC_BOOTSTRAP", "1")
        .args(["--edition=2021", "--crate-type=lib", "--emit=metadata"])
        .arg(dir.path().join("c2rust-lib.rs"))
        .arg("-o")
        .arg(dir.path().join("generated.rmeta"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "generated library failed to compile: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn distinct_in_place_paths_cannot_silently_share_a_rust_module_name() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    fs::create_dir(dir.path().join("842")).unwrap();
    fs::create_dir(dir.path().join("_842")).unwrap();
    let sources = [
        ("842/first.c", "int first(void) { return 1; }\n"),
        ("_842/second.c", "int second(void) { return 2; }\n"),
    ];
    let entries = sources.map(|(source, body)| {
        fs::write(dir.path().join(source), body).unwrap();
        serde_json::json!({
            "directory": dir.path(),
            "file": source,
            "arguments": ["clang", "-c", source],
        })
    });
    fs::write(&database, serde_json::json!(entries).to_string()).unwrap();

    let translate = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--emit-no-std", "--emit-build-files"])
        .arg(&database)
        .output()
        .unwrap();
    let diagnostics = String::from_utf8_lossy(&translate.stderr);
    assert!(!translate.status.success(), "module path collision was accepted: {diagnostics}");
    assert!(diagnostics.contains("same Rust module"), "{diagnostics}");
    assert!(!dir.path().join("c2rust-lib.rs").exists());
    assert!(!dir.path().join("842/first.rs").exists());
    assert!(!dir.path().join("_842/second.rs").exists());
}

#[test]
fn strict_build_file_emission_cannot_skip_a_cached_translation_unit() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    for name in ["first.c", "second.c"] {
        let body = format!("int {}(void) {{ return 42; }}\n", name.trim_end_matches(".c"));
        fs::write(dir.path().join(name), body).unwrap();
    }
    let entries = ["first.c", "second.c"].map(|file| {
        serde_json::json!({
            "directory": dir.path(),
            "file": file,
            "arguments": ["clang", "-c", file],
        })
    });
    fs::write(&database, serde_json::json!(entries).to_string()).unwrap();

    let translate = |flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "-o"])
            .arg(&output)
            .args(flags)
            .arg(&database)
            .output()
            .unwrap()
    };
    assert!(translate(&["-f", "^first[.]c$"]).status.success());
    let first = output.join("src/first.rs");
    let second = output.join("src/second.rs");
    let original = fs::read(&first).unwrap();

    let incomplete = translate(&["--emit-build-files"]);
    let diagnostics = String::from_utf8_lossy(&incomplete.stderr);
    assert!(!incomplete.status.success(), "incomplete build reported success: {diagnostics}");
    assert!(diagnostics.contains("cannot emit build files") && diagnostics.contains("--overwrite-existing"), "{diagnostics}");
    assert_eq!(fs::read(&first).unwrap(), original);
    assert!(!second.exists());
    assert!(!output.join("Cargo.toml").exists());

    let complete = translate(&["--emit-build-files", "--overwrite-existing"]);
    assert!(
        complete.status.success(),
        "{}",
        String::from_utf8_lossy(&complete.stderr)
    );
    assert!(first.is_file() && second.is_file() && output.join("Cargo.toml").is_file());
    let lib = fs::read_to_string(output.join("lib.rs")).unwrap();
    assert!(lib.contains("mod first") && lib.contains("mod second"), "{lib}");
}

#[test]
fn strict_in_place_build_script_cannot_overwrite_translated_c() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    fs::write(dir.path().join("build.c"), "int original_c_function(void) { return 7; }\n").unwrap();
    let entries = serde_json::json!([{
        "directory": dir.path(),
        "file": "build.c",
        "arguments": ["clang", "-c", "build.c"],
    }]);
    fs::write(&database, entries.to_string()).unwrap();

    let translate = |flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--emit-no-std", "--emit-build-files"])
            .args(flags)
            .arg(&database)
            .output()
            .unwrap()
    };
    for flags in [&[] as &[&str], &["--overwrite-existing"]] {
        let rejected = translate(flags);
        let diagnostics = String::from_utf8_lossy(&rejected.stderr);
        assert!(!rejected.status.success(), "in-place build.rs collision reported success: {diagnostics}");
        assert!(diagnostics.contains("build metadata") && diagnostics.contains("build.rs"), "{diagnostics}");
        assert!(!dir.path().join("build.rs").exists());
    }
    let output = dir.path().join("generated");
    let moved = translate(&["-o", output.to_str().unwrap()]);
    assert!(
        moved.status.success(),
        "{}",
        String::from_utf8_lossy(&moved.stderr)
    );
    let translated = fs::read_to_string(output.join("src/build.rs")).unwrap();
    assert!(translated.contains("original_c_function"));
    assert!(output.join("build.rs").is_file());
}

#[test]
fn binary_selection_uses_the_same_normalization_as_the_output_path() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let file = "842-tool.c";
    fs::write(dir.path().join(file), "int main(void) { return 7; }\n").unwrap();
    let entries = serde_json::json!([{
        "directory": dir.path(),
        "file": file,
        "arguments": ["clang", "-c", file],
    }]);
    fs::write(&database, entries.to_string()).unwrap();

    for selector in ["842-tool", "_842_tool"] {
        let output = dir.path().join(format!("generated-{selector}"));
        let translate = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
            .args(["--fail-on-error", "--binary", selector, "-o"])
            .arg(&output)
            .arg(&database)
            .output()
            .unwrap();
        assert!(
            translate.status.success(),
            "{}",
            String::from_utf8_lossy(&translate.stderr)
        );
        let cargo = fs::read_to_string(output.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("[[bin]]"), "{selector}: {cargo}");
        assert!(cargo.contains("path = \"src/_842_tool.rs\""), "{cargo}");
        assert!(cargo.contains("name = \"_842_tool\""), "{cargo}");
        let library = fs::read_to_string(output.join("lib.rs")).unwrap();
        assert!(!library.contains("mod _842_tool"), "{library}");
    }
}

#[test]
fn strict_binary_selection_requires_exactly_one_selected_c_source() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let inputs = ["demo.c", "other.c"];
    let rows = inputs.map(|file| {
        fs::write(dir.path().join(file), "int main(void) { return 0; }\n").unwrap();
        serde_json::json!({
            "directory": dir.path(),
            "file": file,
            "arguments": ["clang", "-c", file],
        })
    });
    fs::write(&database, serde_json::json!(rows).to_string()).unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--binary", "demo", "-f", "^other[.]c$", "-o"])
        .arg(&output)
        .arg(&database)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success(), "filtered binary request silently passed: {stderr}");
    assert!(stderr.contains("binary selector") && stderr.contains("demo"), "{stderr}");
    assert!(!output.join("Cargo.toml").exists());
    assert!(!output.join("src/other.rs").exists());

    let new_dir = dir.path().join("second");
    fs::create_dir(&new_dir).unwrap();
    fs::write(new_dir.join("demo.c"), "int main(void) { return 0; }\n").unwrap();
    let second = serde_json::json!({
        "directory": new_dir,
        "file": "demo.c",
        "arguments": ["clang", "-c", "demo.c"],
    });
    fs::write(&database, serde_json::json!([rows[0].clone(), second]).to_string()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--binary", "demo", "-o"])
        .arg(&output)
        .arg(&database)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success(), "ambiguous binary request silently passed: {stderr}");
    assert!(stderr.contains("binary selector") && stderr.contains("matches multiple"), "{stderr}");
    assert!(!output.join("Cargo.toml").exists());
}

fn compare_main_with_native(source: &str, run: impl Fn(&std::path::Path) -> std::process::Output) {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let c = dir.path().join("fixture.c");
    fs::write(&c, source).unwrap();
    let db = serde_json::json!([{
        "directory": dir.path(),
        "file": "fixture.c",
        "arguments": ["clang", "-c", "fixture.c"],
    }]);
    fs::write(&database, db.to_string()).unwrap();

    let translate = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"))
        .args(["--fail-on-error", "--binary", "fixture", "-o"])
        .arg(&output)
        .arg(&database)
        .output()
        .unwrap();
    assert!(
        translate.status.success(),
        "{}",
        String::from_utf8_lossy(&translate.stderr)
    );

    let native = dir.path().join("native");
    let build_native = Command::new(env::var_os("CLANG_PATH").unwrap_or_else(|| "clang".into()))
        .arg(&c)
        .arg("-o")
        .arg(&native)
        .output()
        .unwrap();
    assert!(
        build_native.status.success(),
        "{}",
        String::from_utf8_lossy(&build_native.stderr)
    );
    let native = run(&native);
    assert_eq!(native.status.code(), Some(0), "{native:?}");

    let target = dir.path().join("target");
    let build_rust = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&output)
        .env("RUSTC_BOOTSTRAP", "1")
        .args(["build", "--offline", "--bin", "fixture", "--target-dir"])
        .arg(&target)
        .output()
        .unwrap();
    assert!(
        build_rust.status.success(),
        "{}",
        String::from_utf8_lossy(&build_rust.stderr)
    );
    let translated = target.join("debug/fixture");
    let translated = run(&translated);
    assert_eq!(
        translated.status.code(),
        native.status.code(),
        "{translated:?}"
    );
    assert_eq!(translated.stdout, native.stdout);
    assert_eq!(translated.stderr, native.stderr);
}

#[test]
fn translated_main_preserves_non_utf8_unix_arguments() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    compare_main_with_native(
        r#"
int main(int argc, char **argv) {
    if (argc != 2 || argv[2] != 0) return 1;
    unsigned char *arg = (unsigned char *)argv[1];
    if (arg[0] != 'x' || arg[1] != 255 || arg[2] != 'y' || arg[3] != 0) return 2;
    arg[0] = 'z';
    return arg[0] == 'z' ? 0 : 3;
}
"#,
        |path| {
            Command::new(path)
                .arg(OsStr::from_bytes(b"x\xffy"))
                .output()
                .unwrap()
        },
    );
}

#[test]
fn translated_main_preserves_non_utf8_unix_environment() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    compare_main_with_native(
        r#"
int main(int argc, char **argv, char **envp) {
    if (argc != 1 || argv[1] != 0 || !envp[0] || envp[1] != 0) return 1;
    unsigned char *entry = (unsigned char *)envp[0];
    const unsigned char expected[] = {'n', 254, '=', 'v', 255, '=', 'x', 0};
    for (unsigned int i = 0; i < sizeof(expected); ++i) {
        if (entry[i] != expected[i]) return 2;
    }
    entry[3] = 'z';
    return entry[3] == 'z' ? 0 : 3;
}
"#,
        |path| {
            Command::new(path)
                .env_clear()
                .env(OsStr::from_bytes(b"n\xfe"), OsStr::from_bytes(b"v\xff=x"))
                .output()
                .unwrap()
        },
    );
}

#[test]
fn strict_binary_selection_requires_a_defined_c_main() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("compile_commands.json");
    let output = dir.path().join("generated");
    let c = dir.path().join("entry.c");
    let db = serde_json::json!([{
        "directory": dir.path(),
        "file": "entry.c",
        "arguments": ["clang", "-c", "entry.c"],
    }]);
    fs::write(&database, db.to_string()).unwrap();

    let translate = |binary: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_c2rust-transpile"));
        command.args(["--fail-on-error", "--overwrite-existing"]);
        if binary {
            command.args(["--binary", "entry"]);
        } else {
            command.arg("--emit-build-files");
        }
        command
            .arg("-o")
            .arg(&output)
            .arg(&database)
            .output()
            .unwrap()
    };

    for c_source in [
        "int helper(void) { return 7; }",
        "int main(void); int helper(void) { return main(); }",
    ] {
        fs::write(&c, c_source).unwrap();
        let failed = translate(true);
        let diagnostic = String::from_utf8_lossy(&failed.stderr);
        assert_eq!(failed.status.code(), Some(1), "{diagnostic}");
        assert!(
            diagnostic.contains("entry.c") && diagnostic.contains("no definition of C main"),
            "{diagnostic}"
        );
        assert!(!output.join("src/entry.rs").exists());
        assert!(!output.join("Cargo.toml").exists());
    }

    fs::write(&c, "int helper(void) { return 7; }").unwrap();
    let library = translate(false);
    assert!(library.status.success(), "{library:?}");
    assert!(!fs::read_to_string(output.join("Cargo.toml"))
        .unwrap()
        .contains("[[bin]]"));

    fs::write(
        &c,
        "int main(void); int main(void) { return 0; } int main(void);",
    )
    .unwrap();
    let binary = translate(true);
    assert!(binary.status.success(), "{binary:?}");
    assert!(fs::read_to_string(output.join("Cargo.toml"))
        .unwrap()
        .contains("[[bin]]"));
}
