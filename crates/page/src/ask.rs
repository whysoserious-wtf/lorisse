//! Runs the script for one sentence: `<ask> new|continue <id>`, the sentence
//! on its input, its output read whole, stopped when the time runs out.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Ended with code 0: what it printed, as UTF-8, bytes that are not replaced.
    Answer(String),
    /// Ended on another code.
    Failed,
    /// Still running when the time ran out: stopped.
    TimedOut,
    /// Could not be started at all.
    NotStarted,
}

pub fn run(script: &Path, first: bool, id: &str, sentence: &str, limit: Duration) -> Outcome {
    let deadline = Instant::now() + limit;
    let spawned = Command::new(script)
        .arg(if first { "new" } else { "continue" })
        .arg(id)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(_) => return Outcome::NotStarted,
    };
    let (Some(mut input), Some(mut output)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Outcome::NotStarted;
    };
    let sentence = sentence.as_bytes().to_vec();
    thread::spawn(move || {
        let _ = input.write_all(&sentence);
    });
    let (sender, received) = mpsc::channel();
    thread::spawn(move || {
        let mut all = Vec::new();
        let _ = output.read_to_end(&mut all);
        let _ = sender.send(all);
    });
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let left = deadline.saturating_duration_since(Instant::now());
                return match received.recv_timeout(left) {
                    Ok(all) => Outcome::Answer(String::from_utf8_lossy(&all).into_owned()),
                    Err(_) => Outcome::TimedOut,
                };
            }
            Ok(Some(_)) => return Outcome::Failed,
            Ok(None) => {}
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Outcome::Failed;
            }
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Outcome::TimedOut;
        }
        thread::sleep(Duration::from_millis(20));
    }
}
