//! Bounded, cancellable CLI adapter. No shell interpolation and no repository workspace.
use super::{Provider, Reply};
use anyhow::{Context, Result, bail, ensure};
#[cfg(test)]
use std::path::PathBuf;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
const OUTPUT_LIMIT: usize = 1_048_576;
#[cfg(test)]
pub fn executable(provider: Provider) -> Option<PathBuf> {
    super::setup::detect(provider, &super::setup::Config::default())
        .path()
        .map(Path::to_path_buf)
}
fn command(provider: Provider, executable: &Path, workspace: &Path) -> Command {
    let mut c = Command::new(executable);
    c.current_dir(workspace)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match provider {
        Provider::Codex => {
            c.args([
                "-a",
                "never",
                "exec",
                "--ignore-user-config",
                "--ephemeral",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--color",
                "never",
                "-c",
                "features.shell_tool=false",
                "-c",
                "web_search=\"disabled\"",
                "-c",
                "tools.view_image=false",
                "-c",
                "features.multi_agent=false",
                "--output-schema",
            ])
            .arg(workspace.join("schema.json"))
            .arg("--output-last-message")
            .arg(workspace.join("reply.json"))
            .arg("-");
        }
        Provider::Claude => {
            c.args([
                "--print",
                "--safe-mode",
                "--tools",
                "",
                "--strict-mcp-config",
                "--mcp-config",
                "{\"mcpServers\":{}}",
                "--disable-slash-commands",
                "--no-session-persistence",
                "--permission-mode",
                "dontAsk",
                "--output-format",
                "json",
                "--json-schema",
            ])
            .arg(super::schema().to_string());
        }
    }
    // Existing provider authentication is used; no tokens are copied into Verse storage.
    c.env_remove("CLAUDECODE");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    c
}
struct Running(Child);
impl Running {
    fn stop(&mut self) {
        #[cfg(unix)]
        unsafe {
            libc::kill(-(self.0.id() as i32), libc::SIGKILL);
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            self.stop();
        }
    }
}
fn drain(
    mut input: impl Read + Send + 'static,
    overflow: Arc<AtomicBool>,
) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        while let Ok(n) = input.read(&mut buf) {
            if n == 0 {
                break;
            }
            if out.len() + n > OUTPUT_LIMIT {
                overflow.store(true, Ordering::Relaxed);
                break;
            }
            out.extend_from_slice(&buf[..n]);
        }
        out
    })
}
fn provider_failure(provider: Provider, diagnostic: &str, status: Option<i32>) -> String {
    let text = diagnostic.to_lowercase();
    let has = |patterns: &[&str]| patterns.iter().any(|pattern| text.contains(pattern));
    if has(&[
        "not logged in",
        "authentication_error",
        "authentication failed",
        "unauthorized",
        "login required",
        "please log in",
        "invalid_api_key",
        "authentication required",
    ]) {
        let command = if provider == Provider::Codex {
            "codex login"
        } else {
            "claude auth login"
        };
        return format!(
            "{} needs sign-in. Run {command} in your terminal, then Test connection again.",
            provider.label()
        );
    }
    if has(&[
        "rate_limit_error",
        "usage limit",
        "quota exceeded",
        "insufficient credits",
        "hit your limit",
        "429 too many requests",
    ]) {
        return format!(
            "{} reached an account usage limit. Check your account or wait, then Test connection again.",
            provider.label()
        );
    }
    if has(&[
        "unexpected argument",
        "unknown option",
        "unrecognized option",
    ]) {
        return format!(
            "This {} CLI version is not compatible. Update the CLI, then Test connection again.",
            provider.label()
        );
    }
    if has(&[
        "could not resolve",
        "connection refused",
        "connection error",
        "connect error",
        "network error",
        "connection timed out",
    ]) {
        return format!(
            "Could not connect through {}. Check your network and CLI connection, then try again.",
            provider.label()
        );
    }
    format!(
        "{} could not complete the request (exit {}). Check its CLI in your terminal, then try again.",
        provider.label(),
        status
            .map(|c| c.to_string())
            .unwrap_or_else(|| "unknown".into())
    )
}
fn unwrap_claude(output: &str) -> Result<String> {
    let value: serde_json::Value = serde_json::from_str(output)
        .context("Claude Code returned an invalid response envelope")?;
    if value.get("is_error").and_then(|v| v.as_bool()) == Some(true) {
        bail!(
            "{}",
            provider_failure(
                Provider::Claude,
                value.get("result").and_then(|v| v.as_str()).unwrap_or(""),
                None
            )
        );
    }
    if let Some(v) = value.get("structured_output") {
        return Ok(v.to_string());
    }
    value
        .get("result")
        .and_then(|v| v.as_str())
        .map(str::to_owned)
        .context("Claude Code returned no writing response")
}
#[cfg(test)]
pub fn run(provider: Provider, prompt: String, cancel: Arc<AtomicBool>) -> Result<Reply> {
    ensure!(!cancel.load(Ordering::Relaxed), "Canceled");
    let executable = executable(provider).with_context(|| {
        format!(
            "{} is not installed. Install and sign in using its CLI, then try again.",
            provider.label()
        )
    })?;
    run_process(
        provider,
        &executable,
        prompt,
        cancel,
        Duration::from_secs(180),
    )
}
pub fn run_with_program(
    provider: Provider,
    executable: &Path,
    prompt: String,
    cancel: Arc<AtomicBool>,
) -> Result<Reply> {
    ensure!(!cancel.load(Ordering::Relaxed), "Canceled");
    super::setup::validate_program(executable)?;
    run_process(
        provider,
        executable,
        prompt,
        cancel,
        Duration::from_secs(180),
    )
}
pub fn test_connection(
    provider: Provider,
    executable: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<()> {
    let marker = format!("VERSE_CONNECTION_OK_{}", uuid::Uuid::new_v4());
    let prompt = format!(
        "This is a synthetic Verse connection check. No manuscript was supplied. Do not use tools, browse, or read files. Return ONLY JSON with commentary exactly \"{marker}\" and alternatives an empty array. No other content."
    );
    let reply = run_with_program(provider, executable, prompt, cancel)?;
    ensure!(
        reply.commentary == marker && reply.alternatives.is_empty(),
        "The CLI responded but did not complete the connection check. Retry or update the CLI."
    );
    Ok(())
}
fn run_process(
    provider: Provider,
    executable: &Path,
    prompt: String,
    cancel: Arc<AtomicBool>,
    timeout: Duration,
) -> Result<Reply> {
    let workspace = tempfile::Builder::new()
        .prefix("verse-writing-task-")
        .tempdir()?;
    std::fs::write(
        workspace.path().join("schema.json"),
        super::schema().to_string(),
    )?;
    let mut child = Running(
        command(provider, executable, workspace.path())
            .spawn()
            .with_context(|| format!("Could not start {}", provider.label()))?,
    );
    let overflow = Arc::new(AtomicBool::new(false));
    let stdout = drain(child.0.stdout.take().unwrap(), overflow.clone());
    let stderr = drain(child.0.stderr.take().unwrap(), overflow.clone());
    let mut stdin = child.0.stdin.take().unwrap();
    let writer = thread::spawn(move || stdin.write_all(prompt.as_bytes()));
    let deadline = Instant::now() + timeout;
    let status = loop {
        if cancel.load(Ordering::Relaxed)
            || overflow.load(Ordering::Relaxed)
            || Instant::now() >= deadline
        {
            child.stop();
            let _ = writer.join();
            let _ = stdout.join();
            let _ = stderr.join();
            if cancel.load(Ordering::Relaxed) {
                bail!("Canceled")
            }
            if overflow.load(Ordering::Relaxed) {
                bail!("The assistant returned too much output. Choose a smaller passage.")
            }
            bail!(
                "The assistant took more than three minutes. Try a smaller passage or check the CLI in your terminal."
            )
        }
        if let Some(status) = child.0.try_wait()? {
            break status;
        }
        thread::sleep(Duration::from_millis(40));
    };
    // Kill any remaining descendants before joining pipe readers.
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.0.id() as i32), libc::SIGKILL);
    }
    let written = writer
        .join()
        .map_err(|_| anyhow::anyhow!("Assistant input failed"))?;
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    if !status.success() {
        // Return only fixed messages: provider logs may echo private prompts.
        bail!(
            "{}",
            provider_failure(provider, &String::from_utf8_lossy(&err), status.code())
        );
    }
    written.context("Could not send the task to the assistant")?;
    ensure!(
        !overflow.load(Ordering::Relaxed),
        "Assistant response exceeded the output limit"
    );
    let response = match provider {
        Provider::Claude => unwrap_claude(std::str::from_utf8(&out)?)?,
        Provider::Codex => {
            let p = workspace.path().join("reply.json");
            ensure!(
                std::fs::metadata(&p)
                    .context("Codex returned no final response")?
                    .len()
                    <= 64_000,
                "The assistant response was too large"
            );
            std::fs::read_to_string(p)?
        }
    };
    Reply::parse(&response)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    fn fake_cli(script: &str) -> (tempfile::TempDir, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake-cli");
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        (dir, path)
    }
    #[test]
    #[cfg(unix)]
    fn process_adapter_collects_structured_output_and_rejects_failure() {
        let (_dir, path) = fake_cli(
            "cat > /dev/null\nprintf '%s' '{\"structured_output\":{\"commentary\":\"A question.\",\"alternatives\":[]}}'",
        );
        let reply = run_process(
            Provider::Claude,
            &path,
            "PRIVATE WRITING".into(),
            Arc::new(AtomicBool::new(false)),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(reply.commentary, "A question.");
        let (_dir, path) = fake_cli("echo 'PRIVATE WRITING' >&2; exit 2");
        let error = run_process(
            Provider::Claude,
            &path,
            "test".into(),
            Arc::new(AtomicBool::new(false)),
            Duration::from_secs(3),
        )
        .unwrap_err()
        .to_string();
        assert!(!error.contains("PRIVATE WRITING"));
        assert!(error.contains("exit 2"));
    }
    #[test]
    #[cfg(unix)]
    fn running_process_can_be_canceled_and_times_out() {
        let (_dir, path) = fake_cli("cat > /dev/null; sleep 30");
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let setter = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            signal.store(true, Ordering::Relaxed)
        });
        let start = Instant::now();
        let error = run_process(
            Provider::Claude,
            &path,
            "test".into(),
            cancel,
            Duration::from_secs(3),
        )
        .unwrap_err()
        .to_string();
        setter.join().unwrap();
        assert_eq!(error, "Canceled");
        assert!(start.elapsed() < Duration::from_secs(2));
        let error = run_process(
            Provider::Claude,
            &path,
            "test".into(),
            Arc::new(AtomicBool::new(false)),
            Duration::from_millis(100),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("took more"));
    }
    #[test]
    fn connection_errors_are_actionable_without_echoing_diagnostics() {
        assert!(
            provider_failure(Provider::Codex, "authentication required SECRET", Some(1))
                .contains("codex login")
        );
        assert!(
            provider_failure(Provider::Claude, "rate_limit_error SECRET", Some(1))
                .contains("usage limit")
        );
        assert!(
            provider_failure(
                Provider::Claude,
                "unknown option --safe-mode SECRET",
                Some(1)
            )
            .contains("Update the CLI")
        );
        assert!(
            provider_failure(Provider::Codex, "connection refused SECRET", Some(1))
                .contains("network")
        );
        for text in [
            "authentication required SECRET",
            "quota exceeded SECRET",
            "unknown option SECRET",
            "other SECRET",
        ] {
            assert!(!provider_failure(Provider::Codex, text, Some(2)).contains("SECRET"));
        }
        assert!(
            !provider_failure(
                Provider::Codex,
                "A poem about an author and a login",
                Some(2)
            )
            .contains("needs sign-in")
        );
    }
    #[test]
    #[ignore = "requires signed-in CLIs; sends a synthetic nonce and no manuscript"]
    fn live_connection_checks() {
        for provider in [Provider::Codex, Provider::Claude] {
            let program = executable(provider).unwrap();
            test_connection(provider, &program, Arc::new(AtomicBool::new(false))).unwrap();
        }
    }
    #[test]
    fn adapters_use_explicit_restrictions_and_no_prompt_arguments() {
        for provider in [Provider::Codex, Provider::Claude] {
            let c = command(
                provider,
                Path::new("/fake/agent"),
                Path::new("/tmp/isolated"),
            );
            let args: Vec<_> = c
                .get_args()
                .map(|s| s.to_string_lossy().to_string())
                .collect();
            let all = args.join(" ");
            assert!(!all.contains("bypass"));
            assert!(!all.contains("PRIVATE WRITING"));
            assert_eq!(c.get_current_dir(), Some(Path::new("/tmp/isolated")));
            match provider {
                Provider::Codex => {
                    assert!(all.contains("read-only"));
                    assert!(all.contains("--ignore-user-config"));
                    assert!(all.contains("features.shell_tool=false"));
                }
                Provider::Claude => {
                    assert!(all.contains("--safe-mode"));
                    assert!(args.windows(2).any(|w| w == ["--tools", ""]));
                    assert!(all.contains("--no-session-persistence"));
                }
            }
        }
    }
    #[test]
    fn parses_claude_envelopes_without_accepting_error_results() {
        let text = r#"{"commentary":"Useful question.","alternatives":[]}"#;
        assert!(
            Reply::parse(
                &unwrap_claude(&format!(
                    r#"{{"structured_output":{text},"is_error":false}}"#
                ))
                .unwrap()
            )
            .is_ok()
        );
        assert!(unwrap_claude(r#"{"is_error":true,"result":"no"}"#).is_err());
        assert!(unwrap_claude("bad").is_err());
    }
    #[test]
    fn cancel_before_spawn_never_invokes_a_provider() {
        let error = run(
            Provider::Codex,
            "test".into(),
            Arc::new(AtomicBool::new(true)),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "Canceled");
    }
    #[test]
    #[ignore = "requires signed-in Codex CLI and sends synthetic text only"]
    fn live_codex_writing_task() {
        let d = crate::library::Draft::new("Synthetic", "POEM", "I recieved teh letter.");
        let p = super::super::Passage::new(&d, d.body.clone(), 0..d.body.len()).unwrap();
        let reply = run(
            Provider::Codex,
            p.prompt("Correct the two spelling mistakes. Supply one complete alternative.")
                .unwrap(),
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        assert!(!reply.alternatives.is_empty());
        assert!(
            reply
                .alternatives
                .iter()
                .any(|a| a.text.contains("received the letter"))
        );
    }
    #[test]
    #[ignore = "requires signed-in Claude Code CLI and sends synthetic text only"]
    fn live_claude_writing_task() {
        let d = crate::library::Draft::new("Synthetic", "POEM", "I recieved teh letter.");
        let p = super::super::Passage::new(&d, d.body.clone(), 0..d.body.len()).unwrap();
        let reply = run(
            Provider::Claude,
            p.prompt("Correct the two spelling mistakes. Supply one complete alternative.")
                .unwrap(),
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        assert!(!reply.alternatives.is_empty());
        assert!(
            reply
                .alternatives
                .iter()
                .any(|a| a.text.contains("received the letter"))
        );
    }
}
