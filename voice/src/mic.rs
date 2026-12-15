//! The machine's microphone, for `teach` only: from Enter to Enter, made 16 kHz, one channel.

use crate::wav::RATE;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub struct Mic {
    dev: cpal::Device,
    sup: cpal::SupportedStreamConfig,
}

pub fn open() -> Result<Mic, String> {
    let host = cpal::default_host();
    // Windows gives no default when no device is chosen for recording: take the first seen.
    let seen: Vec<_> = host.input_devices().map(|d| d.collect()).unwrap_or_default();
    let dev = host.default_input_device().or_else(|| seen.into_iter().next()).ok_or(
        "lorisse-voice: no microphone: the system offers no recording device (Settings > System > Sound > Input)",
    )?;
    let name = dev.description().map(|x| x.name().to_string()).unwrap_or_else(|_| "no name".into());
    let sup = dev.default_input_config().map_err(|e| format!("lorisse-voice: the microphone gives no setting: {e}"))?;
    println!("microphone: {name}, {} Hz, {} channel(s)", sup.sample_rate(), sup.channels());
    Ok(Mic { dev, sup })
}

/// From now until Enter; the sound stays in memory only.
pub fn record(mic: &Mic, lines: &mut impl Iterator<Item = io::Result<String>>) -> Result<Vec<f32>, String> {
    let buf: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    // a Bluetooth headset reports over- and underruns in a flood: counted, not printed
    let xruns = Arc::new(AtomicUsize::new(0));
    let config = mic.sup.config();
    let x = xruns.clone();
    let err = move |_e| {
        x.fetch_add(1, Ordering::Relaxed);
    };
    let stream = match mic.sup.sample_format() {
        cpal::SampleFormat::F32 => {
            let b = buf.clone();
            mic.dev.build_input_stream::<f32, _, _>(
                config,
                move |d: &[f32], _: &_| b.lock().unwrap().extend_from_slice(d),
                err,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let b = buf.clone();
            mic.dev.build_input_stream::<i16, _, _>(
                config,
                move |d: &[i16], _: &_| b.lock().unwrap().extend(d.iter().map(|&s| s as f32 / 32768.0)),
                err,
                None,
            )
        }
        other => return Err(format!("lorisse-voice: the microphone's format is not taken: {other:?}")),
    }
    .map_err(|e| format!("lorisse-voice: the microphone does not open: {e}"))?;
    stream.play().map_err(|e| format!("lorisse-voice: the microphone does not start: {e}"))?;
    print!("listening... Enter to stop > ");
    io::stdout().flush().ok();
    let _ = lines.next();
    drop(stream);
    let raw = std::mem::take(&mut *buf.lock().unwrap());
    let sound = to_16k_mono(&raw, mic.sup.sample_rate() as usize, mic.sup.channels() as usize);
    println!("{:.1} s taken, {} microphone overrun(s)", sound.len() as f32 / RATE as f32, xruns.load(Ordering::Relaxed));
    Ok(sound)
}

/// One channel by averaging, then 16 kHz by averaging each window (a crude low-pass, enough for speech).
fn to_16k_mono(raw: &[f32], rate: usize, chans: usize) -> Vec<f32> {
    let mono: Vec<f32> = raw.chunks(chans.max(1)).map(|f| f.iter().sum::<f32>() / f.len() as f32).collect();
    let target = RATE as usize;
    if rate == target || rate == 0 {
        return mono;
    }
    let n = mono.len() * target / rate;
    (0..n)
        .map(|i| {
            let a = i * rate / target;
            let b = ((i + 1) * rate / target).clamp(a + 1, mono.len());
            mono[a..b].iter().sum::<f32>() / (b - a) as f32
        })
        .collect()
}
