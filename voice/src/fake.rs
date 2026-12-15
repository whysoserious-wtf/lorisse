//! A fake engine for the tests: no model, no graphics card. It reads the sound's first sample.
//!
//! 0.1 (3277 as 16 bits): anna, 0.90 · 0.2: bob, 0.80 · 0.3: a stranger, anna at 0.20 ·
//! 0.4: anna, nothing said · 0.5: anna, waits for `go` before it answers · else: anna.
//! The text is `heard <n> samples` (`<who>` named in it), so a test sees it came through.

use crate::engine::Engine;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

pub struct Fake {
    /// How many times a question was asked.
    pub asked: Arc<AtomicUsize>,
    /// For the slow sound: told when it starts, then waits for a word on `go`.
    pub started: Option<Sender<()>>,
    pub go: Option<Receiver<()>>,
}

impl Fake {
    pub fn new() -> Fake {
        Fake { asked: Arc::new(AtomicUsize::new(0)), started: None, go: None }
    }
}

impl Default for Fake {
    fn default() -> Self {
        Fake::new()
    }
}

/// The marker a test puts first in its sound.
pub fn marker(sound: &[f32]) -> u8 {
    sound.first().map_or(0, |s| (s * 10.0).round() as u8)
}

impl Engine for Fake {
    fn said(&mut self, sound: &[f32]) -> Result<String, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        match marker(sound) {
            4 => Ok(String::new()),
            5 => {
                if let Some(started) = &self.started {
                    let _ = started.send(());
                }
                if let Some(go) = &self.go {
                    let _ = go.recv();
                }
                Ok(format!("heard {} samples, slowly", sound.len()))
            }
            2 => Ok(format!("heard {} samples from bob", sound.len())),
            3 => Ok(format!("heard {} samples from a stranger", sound.len())),
            _ => Ok(format!("heard {} samples from anna", sound.len())),
        }
    }

    fn whose(&mut self, sound: &[f32]) -> Result<Option<(String, f32)>, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        Ok(Some(match marker(sound) {
            2 => ("bob".to_string(), 0.8),
            3 => ("anna".to_string(), 0.2),
            _ => ("anna".to_string(), 0.9),
        }))
    }
}
