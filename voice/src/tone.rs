//! How a sound was said, as numbers: the rate, the pauses, the pitch and its moves, the loudness.
//! Computed from the sound as it came and the count of characters heard; no model, no name of a mood.

use crate::wav::RATE;
use std::time::Instant;

/// Ten milliseconds: the step of every frame.
const HOP: usize = RATE as usize / 100;
/// A pause: this many quiet frames in a row at least (300 ms).
const PAUSE_FRAMES: usize = 30;
/// The level of a frame of digital silence, in dB of full scale.
const FLOOR_DB: f32 = -100.0;
/// Under this spread between the quiet and the loud frames, the sound has no quiet part.
const LEAST_SPREAD_DB: f32 = 10.0;
/// The pitch: searched from 60 to 400 Hz, on the sound brought to 8 kHz, frames of 40 ms.
const PITCH_RATE: f32 = RATE as f32 / 2.0;
const PITCH_FRAME: usize = 320;
const PITCH_HOP: usize = 80;
const LOWEST_HZ: f32 = 60.0;
const HIGHEST_HZ: f32 = 400.0;
/// A frame is voiced when its normalised difference dips under this (YIN's threshold).
const VOICED_DIP: f32 = 0.15;
/// Fewer voiced frames than this, and the pitch is `-`.
const LEAST_VOICED: usize = 10;

/// The numbers of one sound; `None` is printed `-`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tone {
    /// Characters of the text per second of speech (the sound less its pauses).
    pub rate: Option<f32>,
    /// The part of the sound that is pause, from 0 to 1, and the count of pauses.
    pub pause: f32,
    pub pauses: usize,
    /// The median of the voice's fundamental in Hz, and the 10th to 90th percentile in semitones.
    pub pitch: Option<f32>,
    pub range: Option<f32>,
    /// The mean level of the speech parts, in dB of full scale.
    pub loud: Option<f32>,
    /// The time these numbers took.
    pub ms: u128,
}

impl Tone {
    /// The numbers of a sound as it came, whose text has `chars` characters.
    pub fn of(sound: &[f32], chars: usize) -> Tone {
        let started = Instant::now();
        let levels: Vec<f32> = sound.chunks_exact(HOP).map(level_db).collect();
        let threshold = quiet_level(&levels);
        let speech: Vec<bool> = levels.iter().map(|db| *db >= threshold).collect();
        let (paused, pauses) = pauses_in(&speech);
        let frames = levels.len();
        let pause = if frames == 0 { 0.0 } else { paused as f32 / frames as f32 };
        let speech_seconds = (frames - paused) as f32 * HOP as f32 / RATE as f32;
        let rate = (chars > 0 && speech_seconds > 0.0).then(|| chars as f32 / speech_seconds);
        let loud = mean_level(sound, &speech);
        let (pitch, range) = match pitch_of(sound, &speech) {
            Some((hz, st)) => (Some(hz), Some(st)),
            None => (None, None),
        };
        let ms = started.elapsed().as_millis();
        Tone { rate, pause, pauses, pitch, range, loud, ms }
    }

    /// `rate 14.2, pause 0.18 (3), pitch 118 Hz ±3.4 st, loud -27 dB`
    pub fn line(&self) -> String {
        let pitch = match (self.pitch, self.range) {
            (Some(hz), Some(st)) => format!("{hz:.0} Hz ±{st:.1} st"),
            _ => "-".to_string(),
        };
        let loud = self.loud.map_or_else(|| "-".to_string(), |db| format!("{db:.0} dB"));
        format!("rate {}, pause {:.2} ({}), pitch {pitch}, loud {loud}", bare(self.rate, 1), self.pause, self.pauses)
    }

    /// The headers of a 200, each a bare number or `-`.
    pub fn headers(&self) -> Vec<(&'static str, String)> {
        vec![
            ("X-Voice-Rate", bare(self.rate, 1)),
            ("X-Voice-Pause", format!("{:.2}", self.pause)),
            ("X-Voice-Pitch", bare(self.pitch, 0)),
            ("X-Voice-Pitch-Range", bare(self.range, 1)),
            ("X-Voice-Loud", bare(self.loud, 0)),
        ]
    }
}

fn bare(value: Option<f32>, decimals: usize) -> String {
    value.map_or_else(|| "-".to_string(), |v| format!("{v:.decimals$}"))
}

fn level_db(frame: &[f32]) -> f32 {
    let square: f32 = frame.iter().map(|s| s * s).sum::<f32>() / frame.len().max(1) as f32;
    if square <= 0.0 { FLOOR_DB } else { (10.0 * square.log10()).max(FLOOR_DB) }
}

/// The value at `q` (0 to 1) of numbers already sorted.
fn percentile(sorted: &[f32], q: f32) -> f32 {
    sorted[((sorted.len() - 1) as f32 * q).round() as usize]
}

/// The level under which a frame is quiet: 30 % of the way from the sound's quiet frames
/// (its 10th percentile) to its loud ones (its 90th); none when the two are close.
fn quiet_level(levels: &[f32]) -> f32 {
    if levels.is_empty() {
        return f32::NEG_INFINITY;
    }
    let mut sorted = levels.to_vec();
    sorted.sort_by(f32::total_cmp);
    let (quiet, loud) = (percentile(&sorted, 0.1), percentile(&sorted, 0.9));
    if loud - quiet < LEAST_SPREAD_DB { f32::NEG_INFINITY } else { quiet + 0.3 * (loud - quiet) }
}

/// The frames in pauses and the count of pauses: runs of quiet frames of 300 ms or more,
/// at the sound's edges too.
fn pauses_in(speech: &[bool]) -> (usize, usize) {
    let (mut paused, mut pauses, mut run) = (0, 0, 0);
    for quiet in speech.iter().map(|s| !s).chain(std::iter::once(false)) {
        if quiet {
            run += 1;
            continue;
        }
        if run >= PAUSE_FRAMES {
            paused += run;
            pauses += 1;
        }
        run = 0;
    }
    (paused, pauses)
}

fn mean_level(sound: &[f32], speech: &[bool]) -> Option<f32> {
    let frames = sound.chunks_exact(HOP).zip(speech).filter(|(_, s)| **s);
    let (square, count) = frames.fold((0f64, 0usize), |(sum, n), (frame, _)| {
        (sum + frame.iter().map(|s| f64::from(*s) * f64::from(*s)).sum::<f64>(), n + frame.len())
    });
    (count > 0 && square > 0.0).then(|| (10.0 * (square / count as f64).log10()) as f32)
}

/// The median fundamental and its spread in semitones over the voiced frames whose middle is speech.
fn pitch_of(sound: &[f32], speech: &[bool]) -> Option<(f32, f32)> {
    let low: Vec<f32> = sound.chunks_exact(2).map(|p| (p[0] + p[1]) / 2.0).collect();
    let mut found = Vec::new();
    let mut start = 0;
    while start + PITCH_FRAME <= low.len() {
        let middle = (start + PITCH_FRAME / 2) * 2 / HOP;
        if speech.get(middle).copied().unwrap_or(false) {
            found.extend(yin(&low[start..start + PITCH_FRAME]));
        }
        start += PITCH_HOP;
    }
    if found.len() < LEAST_VOICED {
        return None;
    }
    found.sort_by(f32::total_cmp);
    let semitones = 12.0 * (percentile(&found, 0.9) / percentile(&found, 0.1)).log2();
    Some((percentile(&found, 0.5), semitones))
}

/// One frame's fundamental by YIN: the difference of the frame with itself shifted, normalised,
/// its first dip under the threshold, refined between its neighbours; none when unvoiced.
fn yin(frame: &[f32]) -> Option<f32> {
    let longest = (PITCH_RATE / LOWEST_HZ).ceil() as usize;
    let shortest = (PITCH_RATE / HIGHEST_HZ).floor() as usize;
    let window = frame.len() - longest - 1;
    let mut normalised = vec![1f32; longest + 2];
    let mut running = 0f32;
    for tau in 1..=longest + 1 {
        let d: f32 = (0..window).map(|j| frame[j] - frame[j + tau]).map(|x| x * x).sum();
        running += d;
        normalised[tau] = if running > 0.0 { d * tau as f32 / running } else { 1.0 };
    }
    let mut tau = (shortest..=longest).find(|t| normalised[*t] < VOICED_DIP)?;
    while tau < longest && normalised[tau + 1] < normalised[tau] {
        tau += 1;
    }
    let (a, b, c) = (normalised[tau - 1], normalised[tau], normalised[tau + 1]);
    let bend = a - 2.0 * b + c;
    let shift = if bend.abs() > f32::EPSILON { (a - c) / (2.0 * bend) } else { 0.0 };
    let hz = PITCH_RATE / (tau as f32 + shift.clamp(-0.5, 0.5));
    (LOWEST_HZ..=HIGHEST_HZ).contains(&hz).then_some(hz)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(hz: f32, seconds: f32, peak: f32) -> Vec<f32> {
        let n = (seconds * RATE as f32) as usize;
        (0..n).map(|i| peak * (std::f32::consts::TAU * hz * i as f32 / RATE as f32).sin()).collect()
    }

    #[test]
    fn a_steady_tone_has_its_pitch_no_pause_and_its_level() {
        let tone = Tone::of(&sine(150.0, 2.0, 0.5), 30);
        assert!((tone.pitch.unwrap() - 150.0).abs() < 3.0, "{tone:?}");
        assert!(tone.range.unwrap() < 0.2, "{tone:?}");
        assert_eq!((tone.pause, tone.pauses), (0.0, 0));
        assert_eq!(tone.rate, Some(15.0));
        assert!((tone.loud.unwrap() + 9.03).abs() < 0.1, "{tone:?}");
    }

    #[test]
    fn a_pause_is_300_ms_or_more_and_a_shorter_gap_is_not_one() {
        let mut sound = sine(200.0, 1.0, 0.3);
        sound.extend(vec![0.0; 3_200]);
        sound.extend(sine(200.0, 1.0, 0.3));
        sound.extend(vec![0.0; 6_400]);
        sound.extend(sine(200.0, 1.0, 0.3));
        let tone = Tone::of(&sound, 0);
        assert_eq!(tone.pauses, 1, "{tone:?}");
        assert!((tone.pause - 0.4 / 3.6).abs() < 0.01, "{tone:?}");
        assert_eq!(tone.rate, None);
    }

    #[test]
    fn nothing_gives_dashes() {
        let tone = Tone::of(&[], 5);
        assert_eq!(tone.line(), "rate -, pause 0.00 (0), pitch -, loud -");
        assert!(tone.headers().iter().all(|(_, v)| v == "-" || v == "0.00"));
    }

    #[test]
    fn the_line_and_the_headers_are_bare_numbers() {
        let tone = Tone { rate: Some(14.24), pause: 0.183, pauses: 3, pitch: Some(117.8), range: Some(3.42), loud: Some(-27.4), ms: 12 };
        assert_eq!(tone.line(), "rate 14.2, pause 0.18 (3), pitch 118 Hz ±3.4 st, loud -27 dB");
        let values: Vec<String> = tone.headers().into_iter().map(|(_, v)| v).collect();
        assert_eq!(values, ["14.2", "0.18", "118", "3.4", "-27"]);
    }
}
