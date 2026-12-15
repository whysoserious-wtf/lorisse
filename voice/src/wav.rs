//! The one plain format taken: a WAV, 16 kHz, one channel, 16-bit whole numbers.

use std::io::Cursor;

pub const RATE: u32 = 16_000;

#[derive(Debug, PartialEq)]
pub enum Refusal {
    /// Not a WAV, or a WAV in another format: the line says which.
    Format(String),
    /// Longer than the time set.
    TooLong,
}

/// The sound as numbers from -1 to 1; nothing is read past the time set.
pub fn read(bytes: &[u8], most_seconds: u64) -> Result<Vec<f32>, Refusal> {
    let reader = hound::WavReader::new(Cursor::new(bytes))
        .map_err(|_| Refusal::Format("Refused: this is not a WAV sound.".into()))?;
    let spec = reader.spec();
    let plain = spec.sample_rate == RATE
        && spec.channels == 1
        && spec.bits_per_sample == 16
        && spec.sample_format == hound::SampleFormat::Int;
    if !plain {
        return Err(Refusal::Format(format!(
            "Refused: a WAV of 16000 Hz, one channel, 16 bits is taken, not {} Hz, {} channel(s), {} bits.",
            spec.sample_rate, spec.channels, spec.bits_per_sample
        )));
    }
    if u64::from(reader.duration()) > most_seconds * u64::from(RATE) {
        return Err(Refusal::TooLong);
    }
    reader
        .into_samples::<i16>()
        .map(|s| s.map(|s| f32::from(s) / 32768.0))
        .collect::<Result<Vec<f32>, _>>()
        .map_err(|_| Refusal::Format("Refused: this WAV is cut or damaged.".into()))
}

/// Nothing said: under 0.3 s, or never louder than 1 % of the full scale.
pub fn is_silent(sound: &[f32]) -> bool {
    let peak = sound.iter().fold(0f32, |m, s| m.max(s.abs()));
    sound.len() < (RATE as usize * 3) / 10 || peak < 0.01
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

    #[test]
    fn the_plain_format_is_read() {
        let sound = read(&wav(16_000, 1, 16, 16_000), 60).unwrap();
        assert_eq!(sound.len(), 16_000);
        assert!(sound.iter().all(|s| (-1.0..1.0).contains(s)));
    }

    #[test]
    fn another_format_is_refused_without_a_panic() {
        for bytes in [wav(8_000, 1, 16, 800), wav(16_000, 2, 16, 800), wav(16_000, 1, 8, 800), b"RIFF".to_vec(), Vec::new()] {
            assert!(matches!(read(&bytes, 60), Err(Refusal::Format(_))));
        }
        let mut cut = wav(16_000, 1, 16, 16_000);
        cut.truncate(cut.len() / 2);
        assert!(matches!(read(&cut, 60), Err(Refusal::Format(_))));
    }

    #[test]
    fn a_sound_over_the_time_is_refused() {
        assert_eq!(read(&wav(16_000, 1, 16, 32_000), 1), Err(Refusal::TooLong));
        assert!(read(&wav(16_000, 1, 16, 16_000), 1).is_ok());
    }

    #[test]
    fn silence_is_told() {
        assert!(is_silent(&[0.0; 16_000]));
        assert!(is_silent(&[0.5; 100]));
        assert!(!is_silent(&[0.5; 16_000]));
    }
}
