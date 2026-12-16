//! Reads the start line, checks the models are there, then serves, teaches or hears once.

use lorisse_voice::options::{self, Command};

fn main() {
    let command = match options::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(line) => stop(2, &line),
    };
    let checked = match &command {
        Command::Serve(s) => options::check(&s.models, true),
        Command::Teach { models, .. } => options::check(models, false),
        Command::Hear { models, .. } => options::check(models, true),
    };
    if let Err(line) = checked {
        stop(1, &line);
    }
    if let Err(line) = start(command) {
        stop(1, &line);
    }
}

fn stop(code: i32, line: &str) -> ! {
    eprintln!("{line}");
    std::process::exit(code)
}

#[cfg(not(feature = "engines"))]
fn start(_command: Command) -> Result<(), String> {
    Err("lorisse-voice: this build has no engines (the feature `engines` was left out); it cannot hear.".into())
}

#[cfg(feature = "engines")]
fn start(command: Command) -> Result<(), String> {
    match command {
        Command::Serve(s) => run::serve(s),
        Command::Teach { name, models } => run::teach(&name, &models),
        Command::Hear { wav, models } => run::hear(&wav, &models),
    }
}

#[cfg(feature = "engines")]
mod run {
    use lorisse_voice::engine::Engine;
    use lorisse_voice::options::{self, Models, Serve, MOST_SECONDS, TEACH_SECONDS};
    use lorisse_voice::real::{self, Real};
    use lorisse_voice::server::{self, Learn, Log, Settings};
    use lorisse_voice::tone::Tone;
    use lorisse_voice::{mic, voices, wav};
    use std::io::{self, BufRead, Write};
    use std::path::Path;
    use std::sync::Arc;

    fn print_line(line: &str) {
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }

    fn known(voices: &voices::Voices) -> String {
        let names = voices::names(voices);
        if names.is_empty() { "none".into() } else { names.join(", ") }
    }

    pub fn serve(s: Serve) -> Result<(), String> {
        let taught = voices::load(&s.models.voices);
        options::only_taught(&s, &voices::names(&taught))?;
        let voices_known = known(&taught);
        let engine = Real::load(&s.models, taught)?;
        let listener = server::bind(&s.listen)?;
        let address = listener.local_addr().map_err(|e| format!("lorisse-voice: {e}"))?;
        print_line(&format!("listening on http://{address}"));
        print_line(&format!("known voices: {voices_known}"));
        if s.teach_next.is_some() {
            print_line(&format!(
                "waiting to learn a voice: the next sound of {TEACH_SECONDS} seconds or more becomes its print"
            ));
        }
        let log: Log = Arc::new(print_line);
        let file = s.models.voices.clone();
        let learn = s.teach_next.map(|name| Learn { name, file });
        let settings = Settings { only: s.only, seconds: s.seconds, same: s.same, learn };
        server::run(listener, Box::new(engine), settings, log);
        Ok(())
    }

    pub fn teach(name: &str, models: &Models) -> Result<(), String> {
        let mut extractor = real::voice_print(models)?;
        let mut taught = voices::load(&models.voices);
        println!("known voices: {}", known(&taught));
        let mic = mic::open()?;
        let stdin = io::stdin();
        let mut lines = stdin.lock().lines();
        println!("\nSpeak freely for twenty seconds or so, in a normal voice.");
        print!("Enter to start > ");
        io::stdout().flush().ok();
        let _ = lines.next();
        let mut sound = mic::record(&mic, &mut lines)?;
        if sound.len() < TEACH_SECONDS * wav::RATE as usize || wav::is_silent(&sound) {
            return Err("lorisse-voice: too short or too quiet: at least 8 seconds of speech, try again".into());
        }
        let gain = wav::level(&mut sound);
        println!("brought to one level: gain x{gain:.1}");
        let print = real::print_of(&mut extractor, &sound).map_err(|e| format!("lorisse-voice: no voice print: {e}"))?;
        drop(sound);
        taught.push((name.to_string(), print));
        voices::save(&models.voices, &taught).map_err(|e| format!("lorisse-voice: {e}"))?;
        println!("{name}'s voice kept as numbers in {} ({} voice prints)", models.voices.display(), taught.len());
        Ok(())
    }

    pub fn hear(file: &Path, models: &Models) -> Result<(), String> {
        let bytes = std::fs::read(file).map_err(|e| format!("lorisse-voice: cannot read {}: {e}", file.display()))?;
        let mut sound = wav::read(&bytes, MOST_SECONDS).map_err(|refusal| refusal.answer(MOST_SECONDS))?;
        let taught = voices::load(&models.voices);
        println!("known voices: {}", known(&taught));
        let mut engine = Real::load(models, taught)?;
        if wav::is_silent(&sound) {
            println!("nothing said");
            return Ok(());
        }
        let came = sound.clone();
        let gain = wav::level(&mut sound);
        println!("brought to one level: gain x{gain:.1}");
        match engine.whose(&sound)? {
            Some((name, score)) => println!("voice: closest {name}, {score:.2}"),
            None => println!("voice: none taught"),
        }
        let text = engine.said(&wav::for_speech(&sound))?;
        println!("text: {text}");
        let tone = Tone::of(&came, text.trim().chars().count());
        println!("said: {}, tone {} ms", tone.line(), tone.ms);
        Ok(())
    }
}
