//! The start line: `--ask` required, the rest with their defaults.

use std::path::PathBuf;

pub const USAGE: &str =
    "usage: lorisse-page --ask <path> [--listen <address:port>] [--title <text>] [--seconds <n>]";
pub const DEFAULT_LISTEN: &str = "127.0.0.1:8787";
pub const DEFAULT_TITLE: &str = "Lorisse";
pub const DEFAULT_SECONDS: u64 = 120;
const MOST_SECONDS: u64 = 24 * 60 * 60;

#[derive(Debug)]
pub struct Options {
    pub ask: PathBuf,
    pub listen: String,
    pub title: String,
    pub seconds: u64,
}

/// Reads the start line; an error is the one line to print before stopping.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut ask = None;
    let mut listen = DEFAULT_LISTEN.to_string();
    let mut title = DEFAULT_TITLE.to_string();
    let mut seconds = DEFAULT_SECONDS;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ask" => ask = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--listen" => listen = value(&mut args, &arg)?,
            "--title" => title = value(&mut args, &arg)?,
            "--seconds" => {
                let given = value(&mut args, &arg)?;
                seconds = given
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=MOST_SECONDS).contains(n))
                    .ok_or_else(|| {
                        format!("lorisse-page: --seconds takes a whole number from 1 to {MOST_SECONDS}, not {given}")
                    })?;
            }
            other => return Err(format!("lorisse-page: unknown option {other}. {USAGE}")),
        }
    }
    let ask = ask.ok_or_else(|| format!("lorisse-page: --ask is required. {USAGE}"))?;
    if !ask.is_file() {
        return Err(format!("lorisse-page: the script is not a file: {}", ask.display()));
    }
    Ok(Options { ask, listen, title, seconds })
}

fn value(args: &mut impl Iterator<Item = String>, name: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("lorisse-page: {name} needs a value. {USAGE}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    fn a_file() -> String {
        std::env::current_exe().unwrap().display().to_string()
    }

    #[test]
    fn with_only_the_script_the_defaults_hold() {
        let options = parse(line(&["--ask", &a_file()])).unwrap();
        assert_eq!(options.listen, "127.0.0.1:8787");
        assert_eq!(options.title, "Lorisse");
        assert_eq!(options.seconds, 120);
    }

    #[test]
    fn every_option_is_taken() {
        let file = a_file();
        let given = ["--ask", &file, "--listen", "100.64.0.1:9000", "--title", "Cave", "--seconds", "5"];
        let options = parse(line(&given)).unwrap();
        assert_eq!(options.listen, "100.64.0.1:9000");
        assert_eq!(options.title, "Cave");
        assert_eq!(options.seconds, 5);
    }

    #[test]
    fn a_missing_script_is_named() {
        let error = parse(line(&["--ask", "/no/such/script"])).unwrap_err();
        assert!(error.contains("/no/such/script"), "{error}");
    }

    #[test]
    fn a_wrong_start_line_is_refused() {
        let file = a_file();
        assert!(parse(line(&[])).is_err());
        assert!(parse(line(&["--ask"])).is_err());
        assert!(parse(line(&["--ask", &file, "--seconds", "0"])).is_err());
        assert!(parse(line(&["--ask", &file, "--seconds", "many"])).is_err());
        assert!(parse(line(&["--ask", &file, "--shell"])).is_err());
    }
}
