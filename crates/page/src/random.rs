//! Numbers nobody can guess, for the token and the conversations' identifiers.
//! Linux: `/dev/urandom`. Elsewhere, or if it cannot be read: the standard
//! library's randomly keyed hasher over a counter and the time.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn bytes16() -> [u8; 16] {
    from_os().unwrap_or_else(from_hasher)
}

#[cfg(target_os = "linux")]
fn from_os() -> Option<[u8; 16]> {
    use std::io::Read;
    let mut out = [0u8; 16];
    std::fs::File::open("/dev/urandom").ok()?.read_exact(&mut out).ok()?;
    Some(out)
}

#[cfg(not(target_os = "linux"))]
fn from_os() -> Option<[u8; 16]> {
    None
}

fn from_hasher() -> [u8; 16] {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut out = [0u8; 16];
    for (half, chunk) in out.chunks_mut(8).enumerate() {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64(count);
        hasher.write_u128(now);
        hasher.write_usize(half);
        chunk.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The page's token: 256 bits, in hexadecimal.
pub fn token() -> String {
    format!("{}{}", hex(&bytes16()), hex(&bytes16()))
}

/// A conversation's identifier: a version 4 UUID.
pub fn uuid() -> String {
    let mut b = bytes16();
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = hex(&b);
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn an_identifier_has_the_shape_of_a_uuid() {
        let id = uuid();
        assert_eq!(id.len(), 36);
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(parts.iter().map(|p| p.len()).collect::<Vec<_>>(), vec![8, 4, 4, 4, 12]);
        assert!(parts[2].starts_with('4'));
        assert!(id.chars().all(|c| c == '-' || c.is_ascii_hexdigit()));
    }

    #[test]
    fn no_two_draws_are_the_same() {
        let tokens: HashSet<String> = (0..500).map(|_| token()).collect();
        assert_eq!(tokens.len(), 500);
        let hashed: HashSet<[u8; 16]> = (0..500).map(|_| from_hasher()).collect();
        assert_eq!(hashed.len(), 500);
        assert_eq!(token().len(), 64);
    }
}
