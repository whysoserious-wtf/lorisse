//! A fake engine for the tests: no model, no graphics card. It reads the sound's first sample,
//! against a tone of `TONE` for the rest, so a sound brought to another level keeps its marker.
//! 0.1: anna, 0.90 · 0.2: bob, 0.80 · 0.3: a stranger, anna at 0.20 · 0.4: anna, nothing said ·
//! 0.5: anna, waits for `go` · 0.6: the voice of the prints learned · 0.7: no print · else: anna.
//! The text is `heard <n> samples` (`<who>` named in it); `given` keeps the peak and length of each sound.

use crate::engine::Engine;
use crate::voices::{self, Voices};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

/// The print the fake "draws" from any sound it can draw one from.
pub const PRINT: [f32; 3] = [1.0, 0.0, 0.0];
/// The peak of the tone a test's sound carries after its marker.
pub const TONE: f32 = 0.25;

/// One sound given to a question: which question, the sound's peak, its length in samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Given {
    pub question: &'static str,
    pub peak: f32,
    pub samples: usize,
}

pub struct Fake {
    /// Every sound given to a question, in order.
    pub given: Arc<Mutex<Vec<Given>>>,
    /// How many times a question was asked.
    pub asked: Arc<AtomicUsize>,
    /// For the slow sound: told when it starts, then waits for a word on `go`.
    pub started: Option<Sender<()>>,
    pub go: Option<Receiver<()>>,
    /// The score to give in place of the marker's, when set.
    pub score: Option<f32>,
    /// The prints learned while it runs.
    pub learned: Arc<Mutex<Voices>>,
}

impl Fake {
    pub fn new() -> Fake {
        Fake {
            given: Arc::default(),
            asked: Arc::new(AtomicUsize::new(0)),
            started: None,
            go: None,
            score: None,
            learned: Arc::default(),
        }
    }

    fn keep(&self, question: &'static str, sound: &[f32]) {
        let peak = sound.iter().fold(0f32, |m, s| m.max(s.abs()));
        self.given.lock().unwrap().push(Given { question, peak, samples: sound.len() });
    }
}

impl Default for Fake {
    fn default() -> Self {
        Fake::new()
    }
}

/// The marker a test puts first in its sound.
pub fn marker(sound: &[f32]) -> u8 {
    let Some(first) = sound.first() else { return 0 };
    let rest = sound[1..].iter().fold(0f32, |m, s| m.max(s.abs()));
    let scale = if rest > 0.0 { TONE / rest } else { 1.0 };
    (first * scale * 10.0).round() as u8
}

impl Engine for Fake {
    fn said(&mut self, sound: &[f32]) -> Result<String, String> {
        self.keep("said", sound);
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
            6 => Ok(format!("heard {} samples from the voice learned", sound.len())),
            _ => Ok(format!("heard {} samples from anna", sound.len())),
        }
    }

    fn whose(&mut self, sound: &[f32]) -> Result<Option<(String, f32)>, String> {
        self.keep("whose", sound);
        self.asked.fetch_add(1, Ordering::SeqCst);
        let found = match marker(sound) {
            2 => Some(("bob".to_string(), 0.8)),
            3 => Some(("anna".to_string(), 0.2)),
            6 => voices::closest(&self.learned.lock().unwrap(), &PRINT),
            7 => return Err("no print can be drawn".into()),
            _ => Some(("anna".to_string(), 0.9)),
        };
        Ok(found.map(|(name, score)| (name, self.score.unwrap_or(score))))
    }

    fn print(&mut self, sound: &[f32]) -> Result<Vec<f32>, String> {
        self.keep("print", sound);
        match marker(sound) {
            7 => Err("no print can be drawn".into()),
            _ => Ok(PRINT.to_vec()),
        }
    }

    fn learn(&mut self, name: &str, print: Vec<f32>) {
        self.learned.lock().unwrap().push((name.to_string(), print));
    }
}
