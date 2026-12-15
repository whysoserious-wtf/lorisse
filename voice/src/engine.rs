//! The seam: two questions on a sound. The real engines and the fake of the tests answer them.

/// A sound is 16 kHz, one channel, numbers from -1 to 1.
pub trait Engine: Send {
    /// What was said: the text, empty when nothing was.
    fn said(&mut self, sound: &[f32]) -> Result<String, String>;
    /// Whose voice: the closest voice taught and its score; none when none is taught.
    fn whose(&mut self, sound: &[f32]) -> Result<Option<(String, f32)>, String>;
}
