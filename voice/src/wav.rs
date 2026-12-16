//! The one plain format taken: a WAV, 16 kHz, one channel, 16-bit whole numbers.
//! A refusal names its reason; a sound read is brought to one level, and padded for the speech hearing.

use std::borrow::Cow;
use std::fmt;
use std::io::Cursor;

pub const RATE: u32 = 16_000;
/// The peak a sound is brought to, as a part of full scale, and the most it is raised.
pub const LEVEL: f32 = 0.9;
pub const MOST_GAIN: f32 = 20.0;
/// The least the speech hearing is given: 1.1 s, silence added at the end of a shorter sound.
pub const SPEECH_LEAST: usize = RATE as usize * 11 / 10;

/// Why a sound was refused: a closed list, each a few plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Empty,
    NotWav,
    NotRate,
    NotMono,
    NotBits,
    Damaged,
    TooLong,
}

impl Reason {
    pub fn words(self) -> &'static str {
        match self {
            Reason::Empty => "empty body",
            Reason::NotWav => "not a WAV",
            Reason::NotRate => "not 16 kHz",
            Reason::NotMono => "not one channel",
            Reason::NotBits => "not 16 bits",
            Reason::Damaged => "cut or damaged",
            Reason::TooLong => "too long",
        }
    }
}

/// The format a WAV's header says, and its length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Found {
    pub rate: u32,
    pub channels: u16,
    pub bits: u16,
    pub seconds: f32,
}

impl Found {
    /// A sound read in the plain format, of so many samples.
    pub fn plain(samples: usize) -> Found {
        Found { rate: RATE, channels: 1, bits: 16, seconds: samples as f32 / RATE as f32 }
    }
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} Hz, {} channel(s), {} bits, {:.1} s", self.rate, self.channels, self.bits, self.seconds)
    }
}

#[derive(Debug, PartialEq)]
pub struct Refusal {
    pub reason: Reason,
    /// None when the header could not be read.
    pub found: Option<Found>,
}

impl Refusal {
    /// The one line to the caller, its reason first.
    pub fn answer(&self, most_seconds: u64) -> String {
        let why = match (self.reason, self.found) {
            (Reason::Empty, _) => "no sound was sent.".to_string(),
            (Reason::NotWav, _) => "this is not a WAV sound.".to_string(),
            (Reason::Damaged, _) => "this WAV is cut or damaged.".to_string(),
            (Reason::TooLong, _) => format!("this sound is longer than {most_seconds} seconds."),
            (_, Some(f)) => format!(
                "a WAV of 16000 Hz, one channel, 16 bits is taken, not {} Hz, {} channel(s), {} bits.",
                f.rate, f.channels, f.bits
            ),
            (_, None) => "a WAV of 16000 Hz, one channel, 16 bits is taken.".to_string(),
        };
        format!("Refused, {}: {why}", self.reason.words())
    }
}

/// The sound as numbers from -1 to 1; nothing is read past the time set.
pub fn read(bytes: &[u8], most_seconds: u64) -> Result<Vec<f32>, Refusal> {
    if bytes.is_empty() {
        return Err(Refusal { reason: Reason::Empty, found: None });
    }
    let reader = hound::WavReader::new(Cursor::new(bytes))
        .map_err(|_| Refusal { reason: Reason::NotWav, found: None })?;
    let spec = reader.spec();
    let seconds = if spec.sample_rate == 0 { 0.0 } else { reader.duration() as f32 / spec.sample_rate as f32 };
    let found = Some(Found { rate: spec.sample_rate, channels: spec.channels, bits: spec.bits_per_sample, seconds });
    let wrong = if spec.sample_rate != RATE {
        Some(Reason::NotRate)
    } else if spec.channels != 1 {
        Some(Reason::NotMono)
    } else if spec.bits_per_sample != 16 || spec.sample_format != hound::SampleFormat::Int {
        Some(Reason::NotBits)
    } else {
        None
    };
    if let Some(reason) = wrong {
        return Err(Refusal { reason, found });
    }
    if u64::from(reader.duration()) > most_seconds * u64::from(RATE) {
        return Err(Refusal { reason: Reason::TooLong, found });
    }
    reader
        .into_samples::<i16>()
        .map(|s| s.map(|s| f32::from(s) / 32768.0))
        .collect::<Result<Vec<f32>, _>>()
        .map_err(|_| Refusal { reason: Reason::Damaged, found })
}

/// The largest sample, as a part of full scale.
pub fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0f32, |m, s| m.max(s.abs()))
}

/// Nothing said: under 0.3 s, or never louder than 1 % of the full scale.
pub fn is_silent(sound: &[f32]) -> bool {
    sound.len() < (RATE as usize * 3) / 10 || peak(sound) < 0.01
}

/// Brings the peak to `LEVEL`, raised at most `MOST_GAIN` times; silence is left as it is.
/// Returns the gain applied.
pub fn level(sound: &mut [f32]) -> f32 {
    if is_silent(sound) {
        return 1.0;
    }
    let gain = (LEVEL / peak(sound)).min(MOST_GAIN);
    sound.iter_mut().for_each(|s| *s *= gain);
    gain
}

/// The sound for the speech hearing: one under 1.1 s gets silence at its end up to 1.1 s.
pub fn for_speech(sound: &[f32]) -> Cow<'_, [f32]> {
    if sound.len() >= SPEECH_LEAST {
        return Cow::Borrowed(sound);
    }
    let mut padded = sound.to_vec();
    padded.resize(SPEECH_LEAST, 0.0);
    Cow::Owned(padded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(rate: u32, channels: u16, bits: u16, samples: usize) -> Vec<u8> {
        let spec = hound::WavSpec { channels, sample_rate: rate, bits_per_sample: bits, sample_format: hound::SampleFormat::Int };
        let mut out = Cursor::new(Vec::new());
        let mut w = hound::WavWriter::new(&mut out, spec).unwrap();
        for i in 0..samples * channels as usize {
            match bits {
                8 => w.write_sample((i % 100) as i8).unwrap(),
                _ => w.write_sample((i % 1000) as i16).unwrap(),
            }
        }
        w.finalize().unwrap();
        out.into_inner()
    }

    fn reason(bytes: &[u8]) -> Reason {
        read(bytes, 60).unwrap_err().reason
    }

    #[test]
    fn the_plain_format_is_read() {
        let sound = read(&wav(16_000, 1, 16, 16_000), 60).unwrap();
        assert_eq!(sound.len(), 16_000);
        assert!(sound.iter().all(|s| (-1.0..1.0).contains(s)));
    }

    #[test]
    fn another_format_is_refused_without_a_panic() {
        assert_eq!(reason(&wav(8_000, 1, 16, 800)), Reason::NotRate);
        assert_eq!(reason(&wav(16_000, 2, 16, 800)), Reason::NotMono);
        assert_eq!(reason(&wav(16_000, 1, 8, 800)), Reason::NotBits);
        assert_eq!(reason(b"RIFF"), Reason::NotWav);
        assert_eq!(reason(&[]), Reason::Empty);
        let mut cut = wav(16_000, 1, 16, 16_000);
        cut.truncate(cut.len() / 2);
        assert_eq!(reason(&cut), Reason::Damaged);
    }

    #[test]
    fn a_refusal_carries_the_format_found_when_the_header_was_read() {
        let found = read(&wav(8_000, 2, 16, 4_000), 60).unwrap_err().found.unwrap();
        assert_eq!(found.to_string(), "8000 Hz, 2 channel(s), 16 bits, 0.5 s");
        assert_eq!(read(b"RIFF", 60).unwrap_err().found, None);
        let answer = read(&wav(8_000, 1, 16, 800), 60).unwrap_err().answer(60);
        assert_eq!(answer, "Refused, not 16 kHz: a WAV of 16000 Hz, one channel, 16 bits is taken, not 8000 Hz, 1 channel(s), 16 bits.");
    }

    #[test]
    fn a_sound_over_the_time_is_refused() {
        let refusal = read(&wav(16_000, 1, 16, 32_000), 1).unwrap_err();
        assert_eq!(refusal.reason, Reason::TooLong);
        assert!(refusal.answer(1).contains("longer than 1 seconds"));
        assert!(read(&wav(16_000, 1, 16, 16_000), 1).is_ok());
    }

    #[test]
    fn silence_is_told() {
        assert!(is_silent(&[0.0; 16_000]));
        assert!(is_silent(&[0.5; 100]));
        assert!(!is_silent(&[0.5; 16_000]));
    }

    #[test]
    fn a_sound_is_brought_to_one_level_and_silence_is_left_alone() {
        for loud in [0.05f32, 0.5, 1.0] {
            let mut sound = vec![loud; 16_000];
            let gain = level(&mut sound);
            assert!((peak(&sound) - LEVEL).abs() < 1e-5, "{loud}: {}", peak(&sound));
            assert!((gain - LEVEL / loud).abs() < 1e-4);
        }
        let mut quiet = vec![0.02f32; 16_000];
        assert_eq!(level(&mut quiet), MOST_GAIN);
        assert!((peak(&quiet) - 0.4).abs() < 1e-5);
        let mut silence = vec![0.005f32; 16_000];
        assert_eq!(level(&mut silence), 1.0);
        assert_eq!(silence, vec![0.005f32; 16_000]);
    }

    #[test]
    fn a_short_sound_is_padded_for_the_speech_hearing_only_to_one_second_and_a_tenth() {
        let short = vec![0.5f32; 8_000];
        let padded = for_speech(&short);
        assert_eq!(padded.len(), SPEECH_LEAST);
        assert_eq!(&padded[..8_000], &short[..]);
        assert!(padded[8_000..].iter().all(|s| *s == 0.0));
        assert!(matches!(for_speech(&[0.5; 20_000]), Cow::Borrowed(_)));
    }
}
