//! End-to-end tests: every program in tests/programs/ok is compiled to LLVM IR,
//! built into a static binary with llc and clang, run, and checked against the
//! `// expect-exit:` and `// expect-stdout:` comments at its top. Every program
//! in tests/programs/err must be rejected with the `// expect-error:` message,
//! as an `error:` line and exit code 1 rather than a crash. Programs marked
//! `// stage: parse` are exempt from that, since the lexer and parser still
//! report errors by panicking.
//!
//! The ok programs need `llc` and `clang` on PATH and an x86-64 Linux host.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const COMPILER: &str = env!("CARGO_BIN_EXE_aegis-compiler");

fn programs(dir: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs").join(dir);
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {}", dir.display(), e))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "aeg"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no programs in {}", dir.display());
    files
}

/// Value of a `// key: value` comment in the source, if present.
fn directive(source: &str, key: &str) -> Option<String> {
    let prefix = format!("// {}:", key);
    source
        .lines()
        .find_map(|line| line.trim().strip_prefix(&prefix))
        .map(|value| value.trim().to_string())
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

fn compile(source: &Path, out_ll: &Path) -> std::process::Output {
    Command::new(COMPILER)
        .arg(source)
        .arg("-o")
        .arg(out_ll)
        .output()
        .expect("failed to run aegis-compiler")
}

fn run_tool(cmd: &mut Command, what: &str) {
    let output = cmd
        .output()
        .unwrap_or_else(|e| panic!("failed to run {} ({}); is it installed?", what, e));
    assert!(
        output.status.success(),
        "{} failed:\n{}",
        what,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn ok_programs_compile_and_run() {
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ok");
    fs::create_dir_all(&work_dir).unwrap();

    let mut failures = Vec::new();
    for program in programs("ok") {
        let name = program.file_stem().unwrap().to_string_lossy().to_string();
        let source = fs::read_to_string(&program).unwrap();
        let expected_exit: i32 = directive(&source, "expect-exit")
            .unwrap_or_else(|| panic!("{} has no `// expect-exit:` line", name))
            .parse()
            .unwrap();

        let ll = work_dir.join(format!("{}.ll", name));
        let obj = work_dir.join(format!("{}.o", name));
        let bin = work_dir.join(&name);

        let compiled = compile(&program, &ll);
        if !compiled.status.success() {
            failures.push(format!(
                "{}: compiler failed:\n{}",
                name,
                String::from_utf8_lossy(&compiled.stderr)
            ));
            continue;
        }
        run_tool(
            Command::new("llc").arg("-filetype=obj").arg(&ll).arg("-o").arg(&obj),
            &format!("llc on {}", name),
        );
        run_tool(
            Command::new("clang")
                .args(["-nostdlib", "-static"])
                .arg(&obj)
                .arg("-o")
                .arg(&bin),
            &format!("clang on {}", name),
        );

        let run = Command::new(&bin).output().expect("failed to run program");
        let exit = run.status.code();
        if exit != Some(expected_exit) {
            failures.push(format!(
                "{}: expected exit code {}, got {:?}",
                name, expected_exit, exit
            ));
        }
        if let Some(expected_stdout) = directive(&source, "expect-stdout") {
            let stdout = String::from_utf8_lossy(&run.stdout);
            if stdout != unescape(&expected_stdout) {
                failures.push(format!(
                    "{}: expected stdout {:?}, got {:?}",
                    name,
                    unescape(&expected_stdout),
                    stdout
                ));
            }
        }
    }

    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn err_programs_are_rejected() {
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("err");
    fs::create_dir_all(&work_dir).unwrap();

    let mut failures = Vec::new();
    for program in programs("err") {
        let name = program.file_stem().unwrap().to_string_lossy().to_string();
        let source = fs::read_to_string(&program).unwrap();
        let expected_error = directive(&source, "expect-error")
            .unwrap_or_else(|| panic!("{} has no `// expect-error:` line", name));

        let parse_stage = directive(&source, "stage").is_some_and(|stage| stage.starts_with("parse"));

        let compiled = compile(&program, &work_dir.join(format!("{}.ll", name)));
        let stderr = String::from_utf8_lossy(&compiled.stderr);
        if compiled.status.success() {
            failures.push(format!("{}: compiled, but should have failed", name));
        } else if !stderr.contains(&expected_error) {
            failures.push(format!(
                "{}: expected error containing {:?}, got:\n{}",
                name, expected_error, stderr
            ));
        } else if !parse_stage
            && (compiled.status.code() != Some(1) || !stderr.starts_with("error: "))
        {
            failures.push(format!(
                "{}: expected an `error:` line and exit code 1, got {:?}:\n{}",
                name,
                compiled.status.code(),
                stderr
            ));
        }
    }

    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
