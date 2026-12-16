//! The start line: `--ask` or `--apps`, one of the two; the rest with their defaults.

use std::path::PathBuf;

pub const USAGE: &str = "usage: lorisse-page (--ask <path> [--hear <path>] | --apps <folder> [--home <app>]) \
     [--listen <address:port>] [--title <text>] [--seconds <n>] [--origin <scheme://host[:port]>]... \
     [--hear-seconds <n>]";
pub const DEFAULT_LISTEN: &str = "127.0.0.1:8787";
pub const DEFAULT_TITLE: &str = "Lorisse";
pub const DEFAULT_SECONDS: u64 = 120;
pub const DEFAULT_HEAR_SECONDS: u64 = 30;
const MOST_SECONDS: u64 = 24 * 60 * 60;

#[derive(Debug)]
pub enum Serve {
    /// `--ask`: one page in front of one script.
    One(PathBuf),
    /// `--apps`: every app of a folder, and a home that lists them.
    Apps(PathBuf),
}

#[derive(Debug)]
pub struct Options {
    pub serve: Serve,
    pub listen: String,
    pub title: String,
    pub seconds: u64,
    /// The allowed origins, written as `origin` writes them; none: the page's own.
    pub origins: Vec<String>,
    /// The script that turns a sound into text; none: no voice at all.
    pub hear: Option<PathBuf>,
    pub hear_seconds: u64,
    /// With `--apps`: the app whose view the root shows; none: the plain list.
    pub home: Option<String>,
}

/// An origin as compared: no trailing slash, capitals ignored.
pub fn origin(text: &str) -> String {
    text.trim().trim_end_matches('/').to_ascii_lowercase()
}

/// The host of an origin or of a `Host` header, without its port.
pub fn host_of(authority: &str) -> &str {
    let authority = authority.split_once("://").map_or(authority, |(_, rest)| rest);
    if authority.starts_with('[') {
        return authority.split_once(']').map_or(authority, |(host, _)| &authority[..host.len() + 1]);
    }
    authority.split(':').next().unwrap_or("")
}

fn checked_origin(given: &str) -> Result<String, String> {
    let written = origin(given);
    let rest = written.strip_prefix("https://").or_else(|| written.strip_prefix("http://"));
    match rest {
        Some(rest) if !rest.is_empty() && !rest.contains(['/', '?', '#', '@', ' ']) => Ok(written),
        _ => Err(format!("lorisse-page: --origin takes http:// or https:// and a host, an optional port, nothing more, not {given}")),
    }
}

/// Reads the start line; an error is the one line to print before stopping.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut ask = None;
    let mut apps = None;
    let mut listen = DEFAULT_LISTEN.to_string();
    let mut title = DEFAULT_TITLE.to_string();
    let mut seconds = DEFAULT_SECONDS;
    let mut origins = Vec::new();
    let mut hear = None;
    let mut hear_seconds = DEFAULT_HEAR_SECONDS;
    let mut home = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ask" => ask = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--apps" => apps = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--listen" => listen = value(&mut args, &arg)?,
            "--title" => title = value(&mut args, &arg)?,
            "--seconds" => seconds = whole_seconds(&value(&mut args, &arg)?, &arg)?,
            "--origin" => origins.push(checked_origin(&value(&mut args, &arg)?)?),
            "--hear" => hear = Some(PathBuf::from(value(&mut args, &arg)?)),
            "--hear-seconds" => hear_seconds = whole_seconds(&value(&mut args, &arg)?, &arg)?,
            "--home" => home = Some(value(&mut args, &arg)?),
            other => return Err(format!("lorisse-page: unknown option {other}. {USAGE}")),
        }
    }
    let serve = match (ask, apps) {
        (Some(_), Some(_)) => {
            return Err(format!("lorisse-page: --ask and --apps cannot go together: choose one. {USAGE}"))
        }
        (None, None) => return Err(format!("lorisse-page: --ask or --apps is required. {USAGE}")),
        (Some(ask), None) => {
            if home.is_some() {
                return Err("lorisse-page: --home goes with --apps: it names one of its apps".to_string());
            }
            if !ask.is_file() {
                return Err(format!("lorisse-page: the script is not a file: {}", ask.display()));
            }
            Serve::One(ask)
        }
        (None, Some(apps)) => {
            if !apps.is_dir() {
                return Err(format!("lorisse-page: the folder of apps is not a folder: {}", apps.display()));
            }
            if hear.is_some() {
                return Err("lorisse-page: --hear goes with --ask; with --apps, each app names its own".to_string());
            }
            Serve::Apps(apps)
        }
    };
    if let Some(hear) = &hear {
        if !hear.is_file() {
            return Err(format!("lorisse-page: the hearing script is not a file: {}", hear.display()));
        }
    }
    Ok(Options { serve, listen, title, seconds, origins, hear, hear_seconds, home })
}

fn whole_seconds(given: &str, name: &str) -> Result<u64, String> {
    given
        .parse::<u64>()
        .ok()
        .filter(|n| (1..=MOST_SECONDS).contains(n))
        .ok_or_else(|| format!("lorisse-page: {name} takes a whole number from 1 to {MOST_SECONDS}, not {given}"))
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
        assert!(options.origins.is_empty());
        assert!(options.hear.is_none());
        assert_eq!(options.hear_seconds, 30);
    }

    #[test]
    fn a_hearing_script_is_taken_with_its_time_and_a_missing_one_is_named() {
        let file = a_file();
        let options = parse(line(&["--ask", &file, "--hear", &file, "--hear-seconds", "7"])).unwrap();
        assert_eq!(options.hear.as_deref(), Some(std::path::Path::new(&file)));
        assert_eq!(options.hear_seconds, 7);
        let error = parse(line(&["--ask", &file, "--hear", "/no/such/hearing"])).unwrap_err();
        assert!(error.contains("/no/such/hearing"), "{error}");
        assert!(parse(line(&["--ask", &file, "--hear-seconds", "0"])).is_err());
        assert!(parse(line(&["--ask", &file, "--hear"])).is_err());
    }

    #[test]
    fn origins_are_taken_as_compared_and_a_wrong_one_is_refused() {
        let file = a_file();
        let given = ["--ask", &file, "--origin", "HTTPS://Box.Example.ts.net/", "--origin", "http://100.64.0.1:8787"];
        let options = parse(line(&given)).unwrap();
        assert_eq!(options.origins, vec!["https://box.example.ts.net", "http://100.64.0.1:8787"]);
        for wrong in ["box.example", "ftp://box", "https://", "https://box/path", "https://a@box", "https://box?x"] {
            assert!(parse(line(&["--ask", &file, "--origin", wrong])).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_host_is_read_without_its_port() {
        assert_eq!(host_of("https://box.example.ts.net"), "box.example.ts.net");
        assert_eq!(host_of("http://100.64.0.1:8787"), "100.64.0.1");
        assert_eq!(host_of("box.example.ts.net:443"), "box.example.ts.net");
        assert_eq!(host_of("[::1]:8787"), "[::1]");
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
    fn a_folder_of_apps_is_taken_alone_and_never_with_a_script() {
        let file = a_file();
        let folder = std::env::temp_dir().display().to_string();
        let options = parse(line(&["--apps", &folder, "--title", "Home"])).unwrap();
        assert!(matches!(options.serve, Serve::Apps(ref f) if f == std::path::Path::new(&folder)));
        let both = parse(line(&["--ask", &file, "--apps", &folder])).unwrap_err();
        assert!(both.contains("choose"), "{both}");
        assert!(parse(line(&["--apps", &file])).unwrap_err().contains(&file));
        assert!(parse(line(&["--apps", &folder, "--hear", &file])).is_err());
    }

    #[test]
    fn a_home_is_taken_with_a_folder_of_apps_only() {
        let file = a_file();
        let folder = std::env::temp_dir().display().to_string();
        let options = parse(line(&["--apps", &folder, "--home", "cave"])).unwrap();
        assert_eq!(options.home.as_deref(), Some("cave"));
        assert!(parse(line(&["--apps", &folder])).unwrap().home.is_none());
        assert!(parse(line(&["--ask", &file, "--home", "cave"])).unwrap_err().contains("--apps"));
        assert!(parse(line(&["--apps", &folder, "--home"])).is_err());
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
