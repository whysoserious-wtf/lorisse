//! Remote — git run for the sync of a memory folder with the person's own remotes.
//!
//! One `git` process a call, in one repository's folder, as `git.rs` runs it, with three more
//! guards: git is told never to ask at a terminal (`GIT_TERMINAL_PROMPT=0`, no standard input,
//! no editor), and a call past the time limit is stopped. The store opens no connection itself.
//! Flow: a folder and git's arguments → `git_in` → its output, or why it failed.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::git;

// =============================================================================
// Interface
// =============================================================================

/// The longest one git call may run before it is stopped.
pub const TIME_LIMIT: Duration = Duration::from_secs(20);

/// Who signs the commits a call makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signed {
    /// Lorisse, whatever the folder's identity.
    Lorisse,
    /// The folder's own identity.
    Folder,
}

/// Why a git call gave nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// Git could not be started on this machine.
    NotStarted(String),
    /// Git ran and said no: its own words.
    Refused(String),
    /// Git ran past the time limit and was stopped.
    TimedOut,
}

/// Run `git <args>` in `dir`, within [`TIME_LIMIT`]; its standard output.
///
/// # Errors
/// [`Failed`] when git cannot start, ends with an error, or runs too long.
pub fn git_in(dir: &Path, args: &[&str], signed: Signed) -> Result<String, Failed> {
    let mut command = command(dir, args, signed);
    let child = command.spawn().map_err(|e| Failed::NotStarted(e.to_string()))?;
    finish(child, TIME_LIMIT)
}

// =============================================================================
// Implementation
// =============================================================================

/// The call, set up: the repository's folder, the signature, nothing asked at a terminal.
fn command(dir: &Path, args: &[&str], signed: Signed) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(["-c", "core.quotepath=false"]);
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        command.env_remove(name);
    }
    if signed == Signed::Lorisse {
        git::sign(&mut command, git::LORISSE_NAME, git::LORISSE_EMAIL);
    }
    command.env("GIT_TERMINAL_PROMPT", "0");
    command.env("GIT_EDITOR", ":");
    command.env("GIT_MERGE_AUTOEDIT", "no");
    git::hide_window(&mut command);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

/// Wait for the call, read while it runs; stopped past `limit`.
fn finish(mut child: Child, limit: Duration) -> Result<String, Failed> {
    let mut out = child.stdout.take();
    let mut err = child.stderr.take();
    let read_out = thread::spawn(move || drain(out.as_mut()));
    let read_err = thread::spawn(move || drain(err.as_mut()));
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Failed::TimedOut);
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(Failed::NotStarted(e.to_string())),
        }
    };
    let stdout = read_out.join().unwrap_or_default();
    let stderr = read_err.join().unwrap_or_default();
    if !status.success() {
        return Err(Failed::Refused(String::from_utf8_lossy(&stderr).trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&stdout).into_owned())
}

/// Every byte of a pipe, until it closes.
fn drain<R: Read>(pipe: Option<&mut R>) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(pipe) = pipe {
        let _ = pipe.read_to_end(&mut bytes);
    }
    bytes
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_never_asks_at_a_terminal() {
        let command = command(Path::new("."), &["fetch"], Signed::Folder);
        let envs: Vec<(String, Option<String>)> = command
            .get_envs()
            .map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned())))
            .collect();
        assert!(envs.contains(&("GIT_TERMINAL_PROMPT".into(), Some("0".into()))), "{envs:?}");
        assert!(!envs.iter().any(|(k, _)| k == "GIT_AUTHOR_NAME"), "the folder's own signature");
        let signed = command_names(&super::command(Path::new("."), &["commit"], Signed::Lorisse));
        assert!(signed.contains(&"GIT_AUTHOR_NAME".to_string()), "{signed:?}");
    }

    fn command_names(command: &Command) -> Vec<String> {
        command.get_envs().map(|(k, _)| k.to_string_lossy().into_owned()).collect()
    }
}
