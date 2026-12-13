use std::path::Path;
use std::process::Command;

pub const GIT_TIMEOUT_SECS: u64 = 60;

pub struct Output {
    pub code: i32,
    pub status_ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl Output {
    pub fn stdout_str(&self) -> String {
        String::from_utf8_lossy(&self.stdout).to_string()
    }
}

pub fn run(dir: &Path, args: &[&str]) -> Result<Output, String> {
    run_env(dir, args, &[])
}

pub fn run_env(dir: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> Result<Output, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir);
    for a in args {
        cmd.arg(a);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    cmd.env("GIT_OPTIONAL_LOCKS", "0");
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    run_with_timeout(cmd)
}

pub fn run_with_timeout(cmd: Command) -> Result<Output, String> {
    run_command(cmd, GIT_TIMEOUT_SECS)
}

pub fn run_command(mut cmd: Command, timeout_secs: u64) -> Result<Output, String> {
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("could not run git: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("command timed out after {timeout_secs}s"));
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("could not read git output: {e}"))?;
    Ok(Output {
        code: out.status.code().unwrap_or(-1),
        status_ok: out.status.success(),
        stdout: out.stdout,
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = run(dir, args)?;
    if out.status_ok {
        Ok(out.stdout_str())
    } else {
        Err(failure_message(&out.stderr))
    }
}

pub fn failure_message(stderr: &str) -> String {
    stderr
        .lines()
        .map(str::trim)
        .find(|l| l.to_ascii_lowercase().starts_with("fatal"))
        .or_else(|| stderr.lines().next())
        .unwrap_or("git failed")
        .to_string()
}

pub fn git_common_dir(dir: &Path) -> Option<String> {
    let raw = git(dir, &["rev-parse", "--git-common-dir"]).ok()?;
    let rel = raw.trim();
    if rel.is_empty() {
        return None;
    }
    let p = if Path::new(rel).is_absolute() {
        std::path::PathBuf::from(rel)
    } else {
        dir.join(rel)
    };
    p.canonicalize()
        .ok()
        .map(|c| c.to_string_lossy().to_string())
}
