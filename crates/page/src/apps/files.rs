//! The files of a view or of its data: a request's path taken segment by segment,
//! resolved, and kept only when it stays inside its folder.

use std::path::{Path, PathBuf};

/// The file `rest` names under `root`, or none. Each segment is decoded and must
/// not be empty, `.`, `..`, nor hold a separator, a drive or a control character;
/// the path resolved, links followed, must stay inside `root` resolved. A folder
/// gives its `index.html`.
pub fn resolve(root: &Path, rest: &str) -> Option<PathBuf> {
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let mut path = root.to_path_buf();
    if !rest.is_empty() {
        for segment in rest.split('/') {
            let segment = decoded(segment)?;
            let refused = segment.is_empty()
                || segment == "."
                || segment == ".."
                || segment.chars().any(|c| matches!(c, '/' | '\\' | ':') || c.is_control());
            if refused {
                return None;
            }
            path.push(segment);
        }
    }
    let inside = root.canonicalize().ok()?;
    let mut found = path.canonicalize().ok()?;
    if found.is_dir() {
        found = found.join("index.html").canonicalize().ok()?;
    }
    (found.starts_with(&inside) && found.is_file()).then_some(found)
}

/// A segment with its `%XY` decoded; none when an escape is broken or the text is not UTF-8.
pub fn decoded(segment: &str) -> Option<String> {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = segment.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The content type, from the file's extension; anything else as bytes.
pub fn kind(path: &Path) -> &'static str {
    let extension = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_is_decoded_and_a_broken_escape_refused() {
        assert_eq!(decoded("a%20b").as_deref(), Some("a b"));
        assert_eq!(decoded("%2e%2E").as_deref(), Some(".."));
        assert_eq!(decoded("%C3%A9").as_deref(), Some("é"));
        for broken in ["%", "%2", "%zz", "%ff"] {
            assert_eq!(decoded(broken), None, "{broken}");
        }
    }

    #[test]
    fn a_path_that_leaves_its_folder_is_none() {
        let root = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        for out in ["..", "%2e%2e", "a/../..", "..%2f..", "a//b", "C:%5cWindows", "%2Fetc%2Fpasswd", "x%00"] {
            assert_eq!(resolve(&root, out), None, "{out}");
        }
        let name = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert!(resolve(&root, &name).is_some());
    }

    #[test]
    fn a_kind_follows_the_extension() {
        assert_eq!(kind(Path::new("a/INDEX.HTML")), "text/html; charset=utf-8");
        assert_eq!(kind(Path::new("f.woff2")), "font/woff2");
        assert_eq!(kind(Path::new("x.exe")), "application/octet-stream");
        assert_eq!(kind(Path::new("noext")), "application/octet-stream");
    }
}
