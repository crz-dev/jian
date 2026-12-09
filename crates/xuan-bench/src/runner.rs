use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::tasks::Task;

#[allow(dead_code)]
pub struct ExecResult {
    pub compiled: bool,
    pub rustc_ok: bool,
    pub ran: bool,
    pub passed: bool,
    pub failure: Option<String>,
    pub stdout: String,
}

/// Compile a Xuan candidate with the real Xuan pipeline, then rustc, then run it.
pub fn run_candidate(code: &str, task: &Task, dir: &Path) -> ExecResult {
    if let Err(e) = fs::create_dir_all(dir) {
        return fail(false, format!("cannot create work dir: {e}"));
    }
    for (name, text) in &task.modules {
        if let Err(e) = fs::write(dir.join(name), text) {
            return fail(false, format!("cannot stage module {name}: {e}"));
        }
    }
    let compiled = if task.modules.is_empty() {
        xuan_core::compile_to_rust(code)
    } else {
        let entry = dir.join("candidate.xn");
        if let Err(e) = fs::write(&entry, code) {
            return fail(false, format!("cannot write entry file: {e}"));
        }
        xuan_core::compile_file(&entry)
    };
    let out = match compiled {
        Ok(out) => out,
        Err(diags) => {
            return fail(
                false,
                format!("Xuan compile error:\n{}", xuan_core::diag::render(&diags)),
            );
        }
    };
    fs::write(dir.join("program.ir"), &out.compiled.ir).ok();
    fs::write(dir.join("main.rs"), &out.rust).ok();
    execute_rust(task, dir, true)
}

/// Compile a plain-Rust baseline candidate and run it. Used for the `rust`
/// target so the benchmark can compare Xuan against the target language itself.
pub fn run_rust_candidate(code: &str, task: &Task, dir: &Path) -> ExecResult {
    if let Err(e) = fs::create_dir_all(dir) {
        return fail(false, format!("cannot create work dir: {e}"));
    }
    if let Err(e) = fs::write(dir.join("main.rs"), code) {
        return fail(false, format!("cannot write Rust source: {e}"));
    }
    execute_rust(task, dir, true)
}

fn execute_rust(task: &Task, dir: &Path, compiled: bool) -> ExecResult {
    let exe_name = if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    };
    let exe = dir.join(exe_name);
    let rustc_out = dir.join("rustc.stdout.txt");
    let rustc_err = dir.join("rustc.stderr.txt");
    let mut rustc = Command::new("rustc");
    rustc
        .arg("--edition")
        .arg("2021")
        .arg("-O")
        .arg("-o")
        .arg(exe_name)
        .arg("main.rs")
        .current_dir(dir);
    let rustc_result = match run_proc(&mut rustc, 60_000, &rustc_out, &rustc_err, None) {
        Ok(r) => r,
        Err(e) => return fail(compiled, format!("cannot launch rustc: {e}")),
    };
    if !rustc_result.status_ok || rustc_result.timed_out {
        return ExecResult {
            compiled,
            rustc_ok: false,
            ran: false,
            passed: false,
            failure: Some(format!(
                "rustc failed{}:\n{}",
                if rustc_result.timed_out {
                    " (timed out)"
                } else {
                    ""
                },
                truncate(&rustc_result.stderr, 3000)
            )),
            stdout: String::new(),
        };
    }

    let run_out = dir.join("stdout.txt");
    let run_err = dir.join("stderr.txt");
    let mut run = Command::new(&exe);
    run.current_dir(dir);
    run.args(&task.args);
    let run_result = match run_proc(
        &mut run,
        task.timeout_ms,
        &run_out,
        &run_err,
        task.stdin.as_deref(),
    ) {
        Ok(r) => r,
        Err(e) => {
            return ExecResult {
                compiled,
                rustc_ok: true,
                ran: false,
                passed: false,
                failure: Some(format!("cannot launch program: {e}")),
                stdout: String::new(),
            }
        }
    };

    let actual = normalize(&run_result.stdout);
    let expected = normalize(&task.expected_stdout());
    if run_result.timed_out {
        return ExecResult {
            compiled,
            rustc_ok: true,
            ran: false,
            passed: false,
            failure: Some(format!(
                "program timed out after {} ms\npartial stdout:\n{}",
                task.timeout_ms,
                truncate(&actual, 1500)
            )),
            stdout: actual,
        };
    }
    if !run_result.status_ok {
        return ExecResult {
            compiled,
            rustc_ok: true,
            ran: true,
            passed: false,
            failure: Some(format!(
                "program exited with code {}\nstderr:\n{}\nstdout:\n{}",
                run_result.code.unwrap_or(-1),
                truncate(&run_result.stderr, 1500),
                truncate(&actual, 1500)
            )),
            stdout: actual,
        };
    }
    if actual != expected {
        return ExecResult {
            compiled,
            rustc_ok: true,
            ran: true,
            passed: false,
            failure: Some(format!(
                "output mismatch\nexpected:\n{}\nactual:\n{}",
                truncate(&expected, 2000),
                truncate(&actual, 2000)
            )),
            stdout: actual,
        };
    }

    ExecResult {
        compiled,
        rustc_ok: true,
        ran: true,
        passed: true,
        failure: None,
        stdout: actual,
    }
}

fn fail(compiled: bool, message: String) -> ExecResult {
    ExecResult {
        compiled,
        rustc_ok: false,
        ran: false,
        passed: false,
        failure: Some(message),
        stdout: String::new(),
    }
}

struct ProcResult {
    status_ok: bool,
    code: Option<i32>,
    timed_out: bool,
    stdout: String,
    stderr: String,
}

fn run_proc(
    cmd: &mut Command,
    timeout_ms: u64,
    out_path: &Path,
    err_path: &Path,
    stdin_text: Option<&str>,
) -> Result<ProcResult, String> {
    let stdout_file = File::create(out_path).map_err(|e| e.to_string())?;
    let stderr_file = File::create(err_path).map_err(|e| e.to_string())?;
    cmd.stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));
    if let Some(text) = stdin_text {
        let stdin_path = out_path.with_file_name("stdin.txt");
        fs::write(&stdin_path, text).map_err(|e| e.to_string())?;
        let stdin_file = File::open(&stdin_path).map_err(|e| e.to_string())?;
        cmd.stdin(Stdio::from(stdin_file));
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let started = Instant::now();
    let mut timed_out = false;
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(_) => break,
            None => {
                if started.elapsed() >= Duration::from_millis(timeout_ms) {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    let stdout = fs::read(out_path)
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default();
    let stderr = fs::read(err_path)
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default();
    let status = child.try_wait().map_err(|e| e.to_string())?;
    let code = status.and_then(|s| s.code());
    Ok(ProcResult {
        status_ok: !timed_out && code == Some(0),
        code,
        timed_out,
        stdout,
        stderr,
    })
}

fn normalize(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{head}…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task() -> Task {
        Task {
            id: "rust-baseline".to_string(),
            title: "Rust baseline".to_string(),
            kind: "implement".to_string(),
            suite: "core".to_string(),
            tags: Vec::new(),
            spec: "Print hi".to_string(),
            expected_lines: vec!["hi".to_string()],
            start_code: None,
            fixture: None,
            rust_start: None,
            rust_fixture: None,
            skeleton_zh: None,
            max_attempts: 1,
            timeout_ms: 5000,
            args: Vec::new(),
            stdin: None,
            modules: Vec::new(),
        }
    }

    #[test]
    fn rust_baseline_compiles_and_runs() {
        let dir = std::env::temp_dir().join(format!("xuan-rust-baseline-{}", std::process::id()));
        let result = run_rust_candidate("fn main() { println!(\"hi\"); }", &task(), &dir);
        assert!(result.passed, "{:?}", result.failure);
        let _ = fs::remove_dir_all(&dir);
    }
}
