//! `lorisse-voice`: a sound in, the text heard and whose voice it is out, on the person's own machine.

pub mod engine;
pub mod fake;
pub mod http;
pub mod options;
pub mod server;
pub mod tone;
pub mod voices;
pub mod wav;

#[cfg(feature = "engines")]
pub mod mic;
#[cfg(feature = "engines")]
pub mod real;
