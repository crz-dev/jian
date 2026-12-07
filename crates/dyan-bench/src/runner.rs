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

/// Compile a candidate with the real Dyan pipeline, then rustc, then run it and
/// compare stdout with the task's expected output.
pub fn run_candidate(code: &str, task: &Task, dir: &Path) -> ExecResult {
    if let Err(e) = fs::create_dir_all(dir) {
        return fail(false, format!("cannot create work dir: {e}"));
    }

    let out = match dyan_core::compile_to_rust(code) {
        Ok(out) => out,
        Err(diags) => {
            return fail(
                false,
                format!("Dyan compile error:\n{}", dyan_core::diag::render(&diags)),
            );
        }
    };
    fs::write(dir.join("program.ir"), &out.compiled.ir).ok();
    fs::write(dir.join("main.rs"), &out.rust).ok();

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
    let rustc_result = match run_proc(&mut rustc, 60_000, &rustc_out, &rustc_err) {
        Ok(r) => r,
        Err(e) => return fail(true, format!("cannot launch rustc: {e}")),
    };
    if !rustc_result.status_ok || rustc_result.timed_out {
        return ExecResult {
            compiled: true,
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
    let run_result = match run_proc(&mut run, task.timeout_ms, &run_out, &run_err) {
        Ok(r) => r,
        Err(e) => {
            return ExecResult {
                compiled: true,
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
            compiled: true,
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
            compiled: true,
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
            compiled: true,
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
        compiled: true,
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
) -> Result<ProcResult, String> {
    let stdout_file = File::create(out_path).map_err(|e| e.to_string())?;
    let stderr_file = File::create(err_path).map_err(|e| e.to_string())?;
    cmd.stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .stdin(Stdio::null());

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
