//! The start line: three commands, each with its options and their defaults.

use std::path::{Path, PathBuf};

pub const USAGE: &str = "usage:\n  \
     lorisse-voice serve --model <speech model file> [--listen <address:port>] [--only <name>]... [--seconds <n>] [--same <score>] [--teach-next <name>]\n  \
     lorisse-voice teach <name> --model <speech model file>\n  \
     lorisse-voice hear <file.wav> --model <speech model file>\n\
     each also takes [--voice-model <file>] [--voices <file>]";
pub const DEFAULT_LISTEN: &str = "127.0.0.1:8788";
pub const DEFAULT_SECONDS: u64 = 60;
/// A WAV of 4 MiB holds a little over 130 seconds.
pub const MOST_SECONDS: u64 = 120;
pub const DEFAULT_SAME: f32 = 0.5;
/// Today's voice-print model and the voices' file, beside the speech model unless named.
pub const VOICE_MODEL: &str = "wespeaker_en_voxceleb_resnet34_LM.onnx";
pub const VOICES: &str = "voix.txt";

#[derive(Debug, Clone, PartialEq)]
pub struct Models {
    pub speech: PathBuf,
    pub voice: PathBuf,
    pub voices: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Serve {
    pub models: Models,
    pub listen: String,
    pub only: Vec<String>,
    pub seconds: u64,
    pub same: f32,
    /// The name the next sound long enough is learned under; once.
    pub teach_next: Option<String>,
}

/// The least a sound must last to be learned from, as `teach` asks.
pub const TEACH_SECONDS: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Serve(Serve),
    Teach { name: String, models: Models },
    Hear { wav: PathBuf, models: Models },
}

/// Reads the start line, without the program's name; an error is the one line to print.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let command = args.next().ok_or_else(|| format!("lorisse-voice: a command is required. {USAGE}"))?;
    let mut positional = None;
    if command == "teach" || command == "hear" {
        positional = Some(args.next().filter(|a| !a.starts_with("--")).ok_or_else(|| {
            format!("lorisse-voice: {command} needs {}. {USAGE}", if command == "teach" { "a name" } else { "a WAV file" })
        })?);
    } else if command != "serve" {
        return Err(format!("lorisse-voice: unknown command {command}. {USAGE}"));
    }
    let (mut speech, mut voice, mut voices) = (None, None, None);
    let mut listen = DEFAULT_LISTEN.to_string();
    let mut only = Vec::new();
    let mut seconds = DEFAULT_SECONDS;
    let mut same = DEFAULT_SAME;
    let mut teach_next = None;
    let serving = command == "serve";
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => speech = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--voice-model" => voice = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--voices" => voices = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--listen" if serving => listen = value(&mut args, &arg)?,
            "--only" if serving => {
                let name = value(&mut args, &arg)?;
                if !crate::voices::name_ok(&name) {
                    return Err(format!("lorisse-voice: --only takes a name a voice was taught under, not {name}"));
                }
                only.push(name);
            }
            "--seconds" if serving => {
                let given = value(&mut args, &arg)?;
                seconds = given.parse::<u64>().ok().filter(|n| (1..=MOST_SECONDS).contains(n)).ok_or_else(|| {
                    format!("lorisse-voice: --seconds takes a whole number from 1 to {MOST_SECONDS}, not {given}")
                })?;
            }
            "--same" if serving => {
                let given = value(&mut args, &arg)?;
                same = given.parse::<f32>().ok().filter(|s| (0.0..=1.0).contains(s)).ok_or_else(|| {
                    format!("lorisse-voice: --same takes a score from 0 to 1, not {given}")
                })?;
            }
            "--teach-next" if serving && teach_next.is_none() => {
                let name = value(&mut args, &arg)?;
                if !crate::voices::name_ok(&name) {
                    return Err(format!(
                        "lorisse-voice: --teach-next takes a voice's name, 1 to 40 letters, digits, - or _, not {name}"
                    ));
                }
                teach_next = Some(name);
            }
            other => return Err(format!("lorisse-voice: unknown option {other} for {command}. {USAGE}")),
        }
    }
    let speech = speech.ok_or_else(|| format!("lorisse-voice: --model is required. {USAGE}"))?;
    let beside = speech.parent().map(Path::to_path_buf).unwrap_or_default();
    let models = Models {
        voice: voice.unwrap_or_else(|| beside.join(VOICE_MODEL)),
        voices: voices.unwrap_or_else(|| beside.join(VOICES)),
        speech,
    };
    Ok(match command.as_str() {
        "serve" => Command::Serve(Serve { models, listen, only, seconds, same, teach_next }),
        "teach" => {
            let name = positional.unwrap_or_default();
            if !crate::voices::name_ok(&name) {
                return Err(format!(
                    "lorisse-voice: a voice's name is 1 to 40 letters, digits, - or _, not {name}"
                ));
            }
            Command::Teach { name, models }
        }
        _ => Command::Hear { wav: PathBuf::from(positional.unwrap_or_default()), models },
    })
}

/// Every name of `--only` is taught, or is the one the next sound will teach.
pub fn only_taught(s: &Serve, taught: &[String]) -> Result<(), String> {
    match s.only.iter().find(|n| !taught.contains(n) && s.teach_next.as_ref() != Some(n)) {
        Some(missing) => Err(format!("lorisse-voice: --only {missing}: no voice was taught under that name")),
        None => Ok(()),
    }
}

fn value(args: &mut impl Iterator<Item = String>, name: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("lorisse-voice: {name} needs a value. {USAGE}"))
}

/// The models the command needs, each a file: the first missing one is named.
pub fn check(models: &Models, speech_too: bool) -> Result<(), String> {
    let mut needed = vec![&models.voice];
    if speech_too {
        needed.insert(0, &models.speech);
    }
    for file in needed {
        if !file.is_file() {
            return Err(format!("lorisse-voice: the model is not there: {}", file.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn with_only_the_model_the_defaults_hold() {
        let Command::Serve(s) = parse(line(&["serve", "--model", "m/ggml.bin"])).unwrap() else { panic!() };
        assert_eq!(s.listen, "127.0.0.1:8788");
        assert!(s.only.is_empty());
        assert_eq!(s.seconds, 60);
        assert_eq!(s.same, 0.5);
        assert_eq!(s.models.voice, Path::new("m").join(VOICE_MODEL));
        assert_eq!(s.models.voices, Path::new("m").join(VOICES));
    }

    #[test]
    fn every_option_is_taken() {
        let given = [
            "serve", "--model", "a.bin", "--listen", "100.64.0.1:9000", "--only", "anna", "--only", "bob",
            "--seconds", "5", "--same", "0.6", "--voice-model", "v.onnx", "--voices", "w.txt",
        ];
        let Command::Serve(s) = parse(line(&given)).unwrap() else { panic!() };
        assert_eq!(s.listen, "100.64.0.1:9000");
        assert_eq!(s.only, vec!["anna", "bob"]);
        assert_eq!((s.seconds, s.same), (5, 0.6));
        assert_eq!(s.models.voice, PathBuf::from("v.onnx"));
        assert_eq!(s.models.voices, PathBuf::from("w.txt"));
        assert_eq!(s.teach_next, None);
        let Command::Serve(s) = parse(line(&["serve", "--model", "a.bin", "--teach-next", "cecile"])).unwrap() else {
            panic!()
        };
        assert_eq!(s.teach_next.as_deref(), Some("cecile"));
    }

    #[test]
    fn only_takes_the_names_taught_and_the_one_to_learn() {
        let given = ["serve", "--model", "a.bin", "--only", "anna", "--only", "cecile"];
        let Command::Serve(mut s) = parse(line(&given)).unwrap() else { panic!() };
        let taught = vec!["anna".to_string()];
        assert!(only_taught(&s, &taught).unwrap_err().contains("cecile"));
        s.teach_next = Some("cecile".into());
        assert!(only_taught(&s, &taught).is_ok());
    }

    #[test]
    fn teach_and_hear_are_read() {
        let teach = parse(line(&["teach", "anna", "--model", "a.bin"])).unwrap();
        assert!(matches!(teach, Command::Teach { ref name, .. } if name == "anna"));
        let hear = parse(line(&["hear", "x.wav", "--model", "a.bin"])).unwrap();
        assert!(matches!(hear, Command::Hear { ref wav, .. } if wav == Path::new("x.wav")));
    }

    #[test]
    fn a_wrong_start_line_is_refused() {
        for wrong in [
            &[][..],
            &["serve"],
            &["listen", "--model", "a"],
            &["serve", "--model"],
            &["serve", "--model", "a", "--seconds", "0"],
            &["serve", "--model", "a", "--seconds", "121"],
            &["serve", "--model", "a", "--same", "2"],
            &["serve", "--model", "a", "--same", "many"],
            &["serve", "--model", "a", "--only", "a b"],
            &["serve", "--model", "a", "--shell"],
            &["serve", "--model", "a", "--teach-next"],
            &["serve", "--model", "a", "--teach-next", "a b"],
            &["serve", "--model", "a", "--teach-next", "anna", "--teach-next", "bob"],
            &["teach", "anna", "--model", "a", "--teach-next", "anna"],
            &["teach", "--model", "a"],
            &["teach", "a b", "--model", "a"],
            &["teach", "anna", "--model", "a", "--listen", "0.0.0.0:1"],
            &["hear", "--model", "a"],
        ] {
            assert!(parse(line(wrong)).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_missing_model_is_named() {
        let here = std::env::current_exe().unwrap();
        let models = Models { speech: here.clone(), voice: PathBuf::from("/no/such/voice.onnx"), voices: here.clone() };
        assert!(check(&models, true).unwrap_err().contains("/no/such/voice.onnx"));
        let models = Models { speech: PathBuf::from("/no/such/speech.bin"), voice: here.clone(), voices: here };
        assert!(check(&models, true).unwrap_err().contains("/no/such/speech.bin"));
        assert!(check(&models, false).is_ok());
    }
}
