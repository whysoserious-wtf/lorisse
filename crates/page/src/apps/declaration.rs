//! The folder of apps, read once at the start: each direct subfolder holding
//! `app.yaml` is an app, its name the folder's; a declaration that cannot be read
//! leaves its app out, with the reason.

use std::path::{Path, PathBuf};

/// The file that makes a folder an app.
pub const DECLARATION: &str = "app.yaml";
const MOST_SECONDS: u64 = 24 * 60 * 60;
/// Keys an owner may write for other readers: taken, never read here.
const READ_BY_OTHERS: [&str; 3] = ["see", "write", "modules"];

#[derive(Debug)]
pub struct App {
    pub name: String,
    pub title: String,
    pub folder: PathBuf,
    /// The script a sentence goes to; none: no line.
    pub ask: Option<PathBuf>,
    /// The script a sound goes to; none: no button.
    pub hear: Option<PathBuf>,
    pub seconds: u64,
    pub hear_seconds: u64,
}

#[derive(Debug)]
pub enum Found {
    Served(App),
    LeftOut { name: String, why: String },
}

/// Every app of `folder`, in the order of their names; a folder without its
/// declaration is not an app and is not named.
pub fn load(folder: &Path, seconds: u64, hear_seconds: u64) -> Result<Vec<Found>, String> {
    let entries = std::fs::read_dir(folder)
        .map_err(|e| format!("lorisse-page: the folder of apps cannot be read: {}: {e}", folder.display()))?;
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    let mut found = Vec::new();
    for path in paths {
        if !path.is_dir() || !path.join(DECLARATION).is_file() {
            continue;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !is_a_name(&name) {
            found.push(Found::LeftOut { name, why: "a name is 1 to 40 of a-z, 0-9 and -".to_string() });
            continue;
        }
        let read = std::fs::read_to_string(path.join(DECLARATION))
            .map_err(|e| format!("{DECLARATION} cannot be read as text: {e}"))
            .and_then(|text| declared(&text, &path, seconds, hear_seconds));
        found.push(match read {
            Ok((title, ask, hear, seconds, hear_seconds)) => {
                Found::Served(App { name, title, folder: path, ask, hear, seconds, hear_seconds })
            }
            Err(why) => Found::LeftOut { name, why },
        });
    }
    Ok(found)
}

pub fn is_a_name(name: &str) -> bool {
    (1..=40).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

type Declared = (String, Option<PathBuf>, Option<PathBuf>, u64, u64);

/// One `key: value` a line, `#` comments and blank lines; a value may be quoted.
fn declared(text: &str, folder: &Path, seconds: u64, hear_seconds: u64) -> Result<Declared, String> {
    let (mut title, mut ask, mut hear) = (None, None, None);
    let (mut seconds, mut hear_seconds) = (seconds, hear_seconds);
    let mut seen: Vec<String> = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let n = at + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err(format!("line {n} is not `key: value`"));
        };
        let key = key.trim();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
            return Err(format!("line {n} is not `key: value`"));
        }
        if seen.iter().any(|k| k == key) {
            return Err(format!("line {n}: {key} is given twice"));
        }
        seen.push(key.to_string());
        let value = unquoted(value.trim());
        match key {
            "title" if value.is_empty() => return Err(format!("line {n}: the title is empty")),
            "title" => title = Some(value.to_string()),
            "ask" => ask = Some(script(value, folder, key)?),
            "hear" => hear = Some(script(value, folder, key)?),
            "seconds" => seconds = whole_seconds(value, key, n)?,
            "hear_seconds" => hear_seconds = whole_seconds(value, key, n)?,
            other if READ_BY_OTHERS.contains(&other) => {}
            other => return Err(format!("line {n}: unknown key {other}")),
        }
    }
    let title = title.ok_or_else(|| "no title".to_string())?;
    Ok((title, ask, hear, seconds, hear_seconds))
}

fn unquoted(value: &str) -> &str {
    for quote in ['"', '\''] {
        if value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote) {
            return &value[1..value.len() - 1];
        }
    }
    value
}

/// A script's path, a relative one taken from the app's folder; it must be a file.
fn script(value: &str, folder: &Path, key: &str) -> Result<PathBuf, String> {
    if value.is_empty() {
        return Err(format!("{key} names no script"));
    }
    let given = Path::new(value);
    let path = if given.is_absolute() { given.to_path_buf() } else { folder.join(given) };
    if !path.is_file() {
        return Err(format!("the script named by {key} is not a file: {}", path.display()));
    }
    Ok(path)
}

fn whole_seconds(value: &str, key: &str, n: usize) -> Result<u64, String> {
    value
        .parse::<u64>()
        .ok()
        .filter(|s| (1..=MOST_SECONDS).contains(s))
        .ok_or_else(|| format!("line {n}: {key} takes a whole number from 1 to {MOST_SECONDS}, not {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> PathBuf {
        std::env::current_exe().unwrap().parent().unwrap().to_path_buf()
    }

    fn exe() -> String {
        std::env::current_exe().unwrap().display().to_string()
    }

    #[test]
    fn a_declaration_is_read_with_its_comments_quotes_and_the_keys_of_others() {
        let text = format!(
            "# the cellar\n\ntitle: \"La cave: rouge\"\nask: {}\nseconds: 7\nsee: wines\nwrite: data\nmodules: x\n",
            exe()
        );
        let (title, ask, hear, seconds, hear_seconds) = declared(&text, &here(), 120, 30).unwrap();
        assert_eq!(title, "La cave: rouge");
        assert_eq!(ask.unwrap(), PathBuf::from(exe()));
        assert!(hear.is_none());
        assert_eq!((seconds, hear_seconds), (7, 30));
    }

    #[test]
    fn a_relative_script_is_taken_from_the_app_folder() {
        let name = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        let (_, _, hear, _, _) = declared(&format!("title: t\nhear: {name}"), &here(), 1, 1).unwrap();
        assert_eq!(hear.unwrap(), here().join(name));
    }

    #[test]
    fn a_wrong_declaration_says_why() {
        for (text, why) in [
            ("see: x", "no title"),
            ("title: t\ncolour: red", "unknown key colour"),
            ("title: t\n- a list", "line 2 is not `key: value`"),
            ("title: t\ntitle: u", "given twice"),
            ("title:", "the title is empty"),
            ("title: t\nseconds: 0", "seconds takes"),
            ("title: t\nask: no/such/script", "no/such/script"),
            ("title: t\nhear:", "hear names no script"),
        ] {
            let error = declared(text, &here(), 1, 1).unwrap_err();
            assert!(error.contains(why), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_name_is_short_lowercase_digits_and_dashes() {
        for good in ["cave", "a", "wine-2", &"x".repeat(40)] {
            assert!(is_a_name(good), "{good}");
        }
        for bad in ["", "Cave", "a_b", "a.b", "é", "_lorisse", &"x".repeat(41)] {
            assert!(!is_a_name(bad), "{bad}");
        }
    }
}
