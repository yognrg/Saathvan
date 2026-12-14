//! Runs engine processes with streamed output, cancellation and no console window.

use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::errors::{AppError, ErrorKind};

/// A command that never flashes a console window on Windows.
pub fn command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.env("PYTHONIOENCODING", "utf-8").env("PYTHONUTF8", "1");
    cmd
}

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

const KEEP_BYTES: usize = 64 * 1024;

fn push_capped(buf: &mut String, line: &str) {
    buf.push_str(line);
    buf.push('\n');
    if buf.len() > KEEP_BYTES * 2 {
        let mut cut = buf.len() - KEEP_BYTES;
        while !buf.is_char_boundary(cut) {
            cut += 1;
        }
        buf.drain(..cut);
    }
}

async fn read_lines<R: AsyncRead + Unpin>(reader: R, mut on_line: impl FnMut(&str)) -> String {
    let mut lines = BufReader::new(reader).lines();
    let mut all = String::new();
    while let Ok(Some(line)) = lines.next_line().await {
        on_line(&line);
        push_capped(&mut all, &line);
    }
    all
}

/// Runs `cmd`, calling `on_stdout` for each output line. Killed if `cancel` fires.
pub async fn run(
    mut cmd: Command,
    cancel: &CancellationToken,
    on_stdout: impl FnMut(&str),
) -> Result<Output, AppError> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::new(ErrorKind::EngineMissing, Some(e.to_string())))?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    #[cfg_attr(not(windows), allow(unused_variables))]
    let pid = child.id();

    let work = async {
        let (out, err) = tokio::join!(read_lines(stdout, on_stdout), read_lines(stderr, |_| {}));
        let status = child.wait().await;
        (out, err, status)
    };
    tokio::select! {
        (out, err, status) = work => {
            let status = status.map_err(|e| AppError::other(e.to_string()))?;
            Ok(Output { success: status.success(), stdout: out, stderr: err })
        }
        _ = cancel.cancelled() => {
            // On Windows the engines are self-extracting launchers with a child
            // process of their own, so stop the whole tree.
            #[cfg(windows)]
            if let Some(pid) = pid {
                let _ = command(Path::new("taskkill"))
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .output()
                    .await;
            }
            // The child is dropped on return, and kill_on_drop stops it elsewhere.
            Err(AppError::new(ErrorKind::Cancelled, None))
        }
    }
}
