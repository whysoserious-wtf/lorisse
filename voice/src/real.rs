//! The real engines, today's choice: the speech model through `whisper-rs` on the graphics card,
//! the voice print through `sherpa-rs`. Another speech model fits the same seam.

use crate::engine::Engine;
use crate::options::Models;
use crate::voices::{self, Voices};
use crate::wav::RATE;
use sherpa_rs::speaker_id::{EmbeddingExtractor, ExtractorConfig};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

/// The voice-print model alone, for `teach`.
pub fn voice_print(models: &Models) -> Result<EmbeddingExtractor, String> {
    EmbeddingExtractor::new(ExtractorConfig {
        model: models.voice.to_string_lossy().into_owned(),
        num_threads: Some(2),
        ..Default::default()
    })
    .map_err(|e| format!("lorisse-voice: the voice-print model did not load: {}: {e}", models.voice.display()))
}

pub fn print_of(extractor: &mut EmbeddingExtractor, sound: &[f32]) -> Result<Vec<f32>, String> {
    extractor.compute_speaker_embedding(sound.to_vec(), RATE).map_err(|e| e.to_string())
}

pub struct Real {
    state: WhisperState,
    extractor: EmbeddingExtractor,
    voices: Voices,
}

impl Real {
    /// Both models, loaded once.
    pub fn load(models: &Models, voices: Voices) -> Result<Real, String> {
        let context = WhisperContext::new_with_params(&models.speech, WhisperContextParameters::default())
            .map_err(|e| format!("lorisse-voice: the speech model did not load: {}: {e}", models.speech.display()))?;
        let state = context
            .create_state()
            .map_err(|e| format!("lorisse-voice: the speech model has no state: {e}"))?;
        Ok(Real { state, extractor: voice_print(models)?, voices })
    }
}

impl Engine for Real {
    fn said(&mut self, sound: &[f32]) -> Result<String, String> {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("fr"));
        params.set_n_threads(8);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        self.state.full(params, sound).map_err(|e| e.to_string())?;
        let text: String = self.state.as_iter().map(|s| s.to_string()).collect();
        Ok(text.trim().to_string())
    }

    fn whose(&mut self, sound: &[f32]) -> Result<Option<(String, f32)>, String> {
        if self.voices.is_empty() {
            return Ok(None);
        }
        let print = print_of(&mut self.extractor, sound)?;
        Ok(voices::closest(&self.voices, &print))
    }

    fn print(&mut self, sound: &[f32]) -> Result<Vec<f32>, String> {
        print_of(&mut self.extractor, sound)
    }

    fn learn(&mut self, name: &str, print: Vec<f32>) {
        self.voices.push((name.to_string(), print));
    }
}
