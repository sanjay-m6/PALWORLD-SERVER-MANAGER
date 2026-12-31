//! Asynchronous owned child-process runner that drains stdout and stderr concurrently,
//! splits `\r` and `\n` without blocking pipes, caps line lengths, supports clean
//! cancellation, and never touches unrelated OS processes.

use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::sync::{mpsc, oneshot};

use crate::installation_engine::buffer::MAX_LINE_BYTES;

#[derive(Debug, Clone)]
pub struct ProcessStreamLine {
    pub is_stderr: bool,
    pub is_cr_update: bool,
    pub text: String,
}

#[derive(Debug)]
pub struct ProcessOutcome {
    pub exit_code: Option<i32>,
    pub cancelled: bool,
    pub timed_out: bool,
}

/// Runs `cmd` while concurrently streaming stdout and stderr over a bounded channel.
/// Kills ONLY the spawned child process if `cancel_rx` fires or `stall_timeout` elapses.
pub async fn run_owned_process<F>(
    mut cmd: tokio::process::Command,
    mut cancel_rx: oneshot::Receiver<()>,
    stall_timeout: Duration,
    mut on_line: F,
) -> anyhow::Result<ProcessOutcome>
where
    F: FnMut(ProcessStreamLine) + Send,
{
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = cmd.spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("Child stdout pipe unavailable"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| anyhow::anyhow!("Child stderr pipe unavailable"))?;

    let (tx, mut rx) = mpsc::channel::<ProcessStreamLine>(128);
    let tx_out = tx.clone();
    let stdout_task = tokio::spawn(async move {
        pump_stream(stdout, false, tx_out).await;
    });
    let stderr_task = tokio::spawn(async move {
        pump_stream(stderr, true, tx).await;
    });

    let mut last_output = tokio::time::Instant::now();
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    let mut cancelled = false;
    let mut timed_out = false;
    let mut exit_code: Option<i32> = None;
    let mut rx_closed = false;

    loop {
        tokio::select! {
            _ = &mut cancel_rx, if !cancelled => {
                cancelled = true;
                let _ = child.start_kill();
                break;
            }
            maybe = rx.recv(), if !rx_closed => {
                match maybe {
                    Some(line) => {
                        last_output = tokio::time::Instant::now();
                        on_line(line);
                    }
                    None => {
                        rx_closed = true;
                    }
                }
            }
            _ = tick.tick() => {
                if let Some(status) = child.try_wait()? {
                    exit_code = status.code();
                    break;
                }
                if last_output.elapsed() >= stall_timeout {
                    timed_out = true;
                    let _ = child.start_kill();
                    break;
                }
            }
        }
    }

    // Confirm owned child exited within bounded deadline (never leaves zombie handles).
    if exit_code.is_none() {
        let wait_res = tokio::time::timeout(Duration::from_secs(5), child.wait()).await;
        if let Ok(Ok(status)) = wait_res {
            exit_code = status.code();
        }
    }

    // Wait briefly for pipe readers to flush remaining lines.
    let _ = tokio::time::timeout(Duration::from_secs(2), stdout_task).await;
    let _ = tokio::time::timeout(Duration::from_secs(2), stderr_task).await;
    while let Ok(line) = rx.try_recv() {
        on_line(line);
    }

    Ok(ProcessOutcome {
        exit_code,
        cancelled,
        timed_out,
    })
}

async fn pump_stream<R: AsyncReadExt + Unpin>(
    mut reader: R,
    is_stderr: bool,
    tx: mpsc::Sender<ProcessStreamLine>,
) {
    let mut buf = [0u8; 2048];
    let mut acc: Vec<u8> = Vec::with_capacity(256);

    while let Ok(n) = reader.read(&mut buf).await {
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                if !acc.is_empty() {
                    let text = String::from_utf8_lossy(&acc).into_owned();
                    let _ = tx
                        .send(ProcessStreamLine {
                            is_stderr,
                            is_cr_update: b == b'\r',
                            text,
                        })
                        .await;
                    acc.clear();
                }
            } else if acc.len() < MAX_LINE_BYTES {
                acc.push(b);
            }
        }
    }
    if !acc.is_empty() {
        let text = String::from_utf8_lossy(&acc).into_owned();
        let _ = tx
            .send(ProcessStreamLine {
                is_stderr,
                is_cr_update: false,
                text,
            })
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_echo_command(script: &str) -> tokio::process::Command {
        #[cfg(target_os = "windows")]
        {
            let mut c = tokio::process::Command::new("powershell");
            c.args(["-NoProfile", "-Command", script]);
            c
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut c = tokio::process::Command::new("sh");
            c.args(["-c", script]);
            c
        }
    }

    #[tokio::test]
    async fn drains_stdout_and_stderr_concurrently_and_supports_cancellation() {
        #[cfg(target_os = "windows")]
        let script = r#"Write-Output 'line-out-1'; [Console]::Error.WriteLine('line-err-1'); Write-Output 'line-out-2'; exit 0"#;
        #[cfg(not(target_os = "windows"))]
        let script = r#"echo line-out-1; echo line-err-1 >&2; echo line-out-2; exit 0"#;

        let (_tx, rx) = oneshot::channel();
        let mut lines = Vec::new();
        let out = run_owned_process(
            synthetic_echo_command(script),
            rx,
            Duration::from_secs(15),
            |l| lines.push(l),
        )
        .await
        .unwrap();

        assert_eq!(out.exit_code, Some(0));
        assert!(!out.cancelled);
        assert!(lines
            .iter()
            .any(|l| !l.is_stderr && l.text.contains("line-out-1")));
        assert!(lines
            .iter()
            .any(|l| l.is_stderr && l.text.contains("line-err-1")));

        // Cancellation test: spawns synthetic sleeping child and cancels cleanly.
        #[cfg(target_os = "windows")]
        let sleep_script = r#"Write-Output 'started'; Start-Sleep -Seconds 30"#;
        #[cfg(not(target_os = "windows"))]
        let sleep_script = r#"echo started; sleep 30"#;

        let (cancel_tx, cancel_rx) = oneshot::channel();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ = cancel_tx.send(());
        });
        let cancelled_out = run_owned_process(
            synthetic_echo_command(sleep_script),
            cancel_rx,
            Duration::from_secs(15),
            |_| {},
        )
        .await
        .unwrap();
        assert!(cancelled_out.cancelled);
    }
}
