//! The voices taught: one line a voice print, the name, a tab, the numbers. Never a sound.

use std::path::Path;

pub type Voices = Vec<(String, Vec<f32>)>;

/// A name a voice may be taught under: letters, digits, `-` and `_`, 1 to 40 of them.
pub fn name_ok(name: &str) -> bool {
    (1..=40).contains(&name.chars().count()) && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// The voices of the file; none when there is no file.
pub fn load(path: &Path) -> Voices {
    std::fs::read_to_string(path).map(|text| parse(&text)).unwrap_or_default()
}

pub fn parse(text: &str) -> Voices {
    text.lines()
        .filter_map(|l| {
            let (n, v) = l.split_once('\t')?;
            let v: Vec<f32> = v.split(' ').filter_map(|x| x.parse().ok()).collect();
            (!n.is_empty() && !v.is_empty()).then(|| (n.to_string(), v))
        })
        .collect()
}

pub fn write(voices: &[(String, Vec<f32>)]) -> String {
    voices
        .iter()
        .map(|(n, v)| format!("{n}\t{}\n", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")))
        .collect()
}

pub fn save(path: &Path, voices: &[(String, Vec<f32>)]) -> Result<(), String> {
    std::fs::write(path, write(voices)).map_err(|e| format!("the voices' file cannot be written: {}: {e}", path.display()))
}

/// The names known, each once, in their order.
pub fn names(voices: &[(String, Vec<f32>)]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for (n, _) in voices {
        if !seen.contains(n) {
            seen.push(n.clone());
        }
    }
    seen
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 || a.len() != b.len() { 0.0 } else { dot / (na * nb) }
}

/// The closest voice taught to a print, and its score; none when none is taught.
pub fn closest(voices: &[(String, Vec<f32>)], print: &[f32]) -> Option<(String, f32)> {
    voices
        .iter()
        .map(|(n, v)| (n.clone(), cosine(print, v)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_is_kept_as_numbers_and_read_back() {
        let voices = vec![("anna".to_string(), vec![0.25, -1.5, 3.0]), ("bob".to_string(), vec![1.0, 0.0, 0.0])];
        let text = write(&voices);
        assert_eq!(text, "anna\t0.25 -1.5 3\nbob\t1 0 0\n");
        assert_eq!(parse(&text), voices);
        for line in text.lines() {
            let (_, numbers) = line.split_once('\t').unwrap();
            assert!(numbers.split(' ').all(|x| x.parse::<f32>().is_ok()), "{line}");
        }
    }

    #[test]
    fn a_damaged_line_is_left_aside() {
        assert_eq!(parse("no tab here\n\t1 2\nanna\tx y\nbob\t1 2\n"), vec![("bob".to_string(), vec![1.0, 2.0])]);
    }

    #[test]
    fn the_names_a_voice_may_take() {
        assert!(name_ok("anna") && name_ok("Cécile") && name_ok("bob_2-b"));
        assert!(!name_ok("") && !name_ok("a b") && !name_ok("a\tb") && !name_ok(&"x".repeat(41)));
    }

    #[test]
    fn the_closest_voice_wins() {
        let voices = vec![("anna".to_string(), vec![1.0, 0.0]), ("bob".to_string(), vec![0.0, 1.0])];
        let (name, score) = closest(&voices, &[0.9, 0.1]).unwrap();
        assert_eq!(name, "anna");
        assert!(score > 0.9);
        assert_eq!(closest(&[], &[1.0]), None);
        assert_eq!(names(&[voices[0].clone(), voices[1].clone(), voices[0].clone()]), vec!["anna", "bob"]);
    }
}
