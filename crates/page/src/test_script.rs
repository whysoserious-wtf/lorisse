//! The stand-in script the tests give `lorisse-page`, by what the sentence says:
//! `sleep <n>` sleeps, `fail` prints and ends on code 3, `bytes` prints bytes
//! that are not UTF-8; anything else is echoed with the arguments. Started with
//! no argument, it is the hearing script instead (see `hear`).
//! With `PAGE_TEST_RUNS` set to a folder, each run leaves a mark there.

use std::io::{Read, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input);
    if let Some(folder) = std::env::var_os("PAGE_TEST_RUNS") {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let mark = std::path::Path::new(&folder).join(format!("run-{}-{now}", std::process::id()));
        let _ = std::fs::write(mark, b"");
    }
    let mut out = std::io::stdout();
    if args.is_empty() {
        hear(&input, &mut out);
        return;
    }
    let text = String::from_utf8_lossy(&input).into_owned();
    if let Some(seconds) = text.strip_prefix("sleep ") {
        std::thread::sleep(Duration::from_secs(seconds.trim().parse().unwrap_or(30)));
        let _ = out.write_all(b"slept");
    } else if text == "fail" {
        let _ = out.write_all(b"SECRET-OUTPUT");
        let _ = out.flush();
        std::process::exit(3);
    } else if text == "bytes" {
        let _ = out.write_all(b"ok \xff\xfe end");
    } else {
        let mut echo = format!("argc:{}\n", args.len());
        for arg in &args {
            echo.push_str(&format!("arg:{arg}\n"));
        }
        echo.push_str("input:");
        let _ = out.write_all(echo.as_bytes());
        let _ = out.write_all(&input);
    }
    let _ = out.flush();
}

/// Without arguments it hears: `VOICE-OTHER` ends on code 3, `VOICE-FAIL` on 1,
/// `VOICE-SLEEP` sleeps 3 seconds; any other sound gives its size and its hash.
fn hear(sound: &[u8], out: &mut std::io::Stdout) {
    if sound.starts_with(b"VOICE-OTHER") || sound.starts_with(b"VOICE-FAIL") {
        let _ = out.write_all(b"SECRET-HEARD");
        let _ = out.flush();
        std::process::exit(if sound.starts_with(b"VOICE-OTHER") { 3 } else { 1 });
    }
    if sound.starts_with(b"VOICE-SLEEP") {
        std::thread::sleep(Duration::from_secs(3));
    }
    let _ = write!(out, "heard {} bytes {:016x}", sound.len(), fnv(sound));
    let _ = out.flush();
}

/// FNV-1a, 64 bits: the tests compute it on their side to see the sound unchanged.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, b| (hash ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}
