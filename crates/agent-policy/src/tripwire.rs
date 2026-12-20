//! The known-secret tripwire (design 10, review R2-M6).
//!
//! MyXterm knows the secrets it released on an agent connection and the passwords the human typed into that
//! connection's sign-in card. In command mode none of them legitimately appears in output (stdin is closed) or in the
//! agent's command text. Any hit withholds the **whole** result (or refuses the request) and pauses the client; no
//! position, count or partial text is ever returned, so the agent learns at most one yes/no per human resume.
//!
//! - Matching is exact-byte on the **raw** stream, before sanitising and truncation, across chunk boundaries, over
//!   every byte drained (the dropped middle included).
//! - Needles shorter than [`MIN_NEEDLE`] bytes are not matched: a short password would fire on ordinary output and let
//!   the remote host pause the client at will. The sign-in card says so.
//! - Private-key headers (PEM, OpenSSH, PuTTY, SSH2) trigger the same rule.
//! - Needles and the carried-over window are held in memory that is wiped on drop. No general-purpose automaton: a
//!   handful of needles and a first-byte scan.

use zeroize::Zeroizing;

/// Shortest needle matched, in bytes.
pub const MIN_NEEDLE: usize = 8;
/// Most needles per connection (released secrets and typed passwords).
pub const MAX_NEEDLES: usize = 16;
/// Longest needle kept (a longer secret is matched on its first bytes).
pub const MAX_NEEDLE: usize = 1024;

/// Private-key markers: a hit on any of them counts as a secret. (Each is split in two so secret scanners don't take
/// this table for a key.)
const KEY_MARKERS: [&[u8]; 8] = [
    concat!("-----BEGIN ", "OPENSSH PRIVATE KEY-----").as_bytes(),
    concat!("-----BEGIN ", "RSA PRIVATE KEY-----").as_bytes(),
    concat!("-----BEGIN ", "DSA PRIVATE KEY-----").as_bytes(),
    concat!("-----BEGIN ", "EC PRIVATE KEY-----").as_bytes(),
    concat!("-----BEGIN ", "PRIVATE KEY-----").as_bytes(),
    concat!("-----BEGIN ", "ENCRYPTED PRIVATE KEY-----").as_bytes(),
    concat!("---- BEGIN ", "SSH2 ENCRYPTED PRIVATE KEY ----").as_bytes(),
    b"PuTTY-User-Key-File-",
];

/// Why a needle was not added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeedleRefused {
    TooShort,
    TooMany,
}

/// Known secrets: those MyXterm released (or the human typed) during this run of the app.
#[derive(Default, Clone)]
pub struct Needles {
    list: Vec<Zeroizing<Vec<u8>>>,
}

impl std::fmt::Debug for Needles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Needles({} kept)", self.list.len())
    }
}

impl Needles {
    pub fn new() -> Needles {
        Needles::default()
    }

    /// Adds a secret (released by MyXterm or typed by the human on this connection).
    pub fn add(&mut self, secret: &[u8]) -> Result<(), NeedleRefused> {
        if secret.len() < MIN_NEEDLE {
            return Err(NeedleRefused::TooShort);
        }
        let s = &secret[..secret.len().min(MAX_NEEDLE)];
        if self.list.iter().any(|n| n.as_slice() == s) {
            return Ok(());
        }
        if self.list.len() >= MAX_NEEDLES {
            return Err(NeedleRefused::TooMany);
        }
        self.list.push(Zeroizing::new(s.to_vec()));
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Adds every needle of `other` (bounded like [`Needles::add`]).
    pub fn merge(&mut self, other: &Needles) {
        for n in &other.list {
            let _ = self.add(n);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn longest(&self) -> usize {
        self.list
            .iter()
            .map(|n| n.len())
            .chain(KEY_MARKERS.iter().map(|m| m.len()))
            .max()
            .unwrap_or(0)
    }

    /// Whether `text` (a command, or any complete buffer) contains a needle or a key marker.
    pub fn hit_in(&self, text: &[u8]) -> bool {
        self.list
            .iter()
            .map(|n| n.as_slice())
            .chain(KEY_MARKERS.iter().copied())
            .any(|n| contains(text, n))
    }

    /// A scanner for one stream.
    pub fn scanner(&self) -> Scanner<'_> {
        Scanner {
            needles: self,
            carry: Zeroizing::new(Vec::new()),
            keep: self.longest().saturating_sub(1),
            hit: false,
        }
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    let first = needle[0];
    let last_start = hay.len() - needle.len();
    let mut i = 0;
    while i <= last_start {
        match hay[i..=last_start].iter().position(|&b| b == first) {
            None => return false,
            Some(p) => {
                let at = i + p;
                if &hay[at..at + needle.len()] == needle {
                    return true;
                }
                i = at + 1;
            }
        }
    }
    false
}

/// Scans one stream chunk by chunk; a needle split across chunks is found.
pub struct Scanner<'a> {
    needles: &'a Needles,
    carry: Zeroizing<Vec<u8>>,
    keep: usize,
    hit: bool,
}

impl Scanner<'_> {
    /// Feeds a chunk; returns whether any needle has been seen so far (sticky).
    pub fn feed(&mut self, chunk: &[u8]) -> bool {
        if self.hit {
            return true;
        }
        let mut window = Zeroizing::new(Vec::with_capacity(self.carry.len() + chunk.len()));
        window.extend_from_slice(&self.carry);
        window.extend_from_slice(chunk);
        if self.needles.hit_in(&window) {
            self.hit = true;
            self.carry.clear();
            return true;
        }
        let from = window.len().saturating_sub(self.keep);
        self.carry.clear();
        self.carry.extend_from_slice(&window[from..]);
        false
    }

    pub fn hit(&self) -> bool {
        self.hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_needles_are_refused() {
        let mut n = Needles::new();
        assert_eq!(n.add(b"1234567"), Err(NeedleRefused::TooShort));
        assert!(n.add(b"12345678").is_ok());
        assert_eq!(n.len(), 1);
    }

    #[test]
    fn a_needle_split_across_chunks_is_found() {
        let mut n = Needles::new();
        n.add(b"correct horse battery").unwrap();
        let text = b"some output ... correct horse battery staple ... more";
        for cut in 0..text.len() {
            let mut s = n.scanner();
            let a = s.feed(&text[..cut]);
            let b = s.feed(&text[cut..]);
            assert!(a || b, "cut {cut}");
        }
        // One byte at a time.
        let mut s = n.scanner();
        let mut seen = false;
        for b in text {
            seen |= s.feed(std::slice::from_ref(b));
        }
        assert!(seen);
    }

    #[test]
    fn no_false_hit_and_hits_are_sticky() {
        let mut n = Needles::new();
        n.add(b"s3cr3t-pass").unwrap();
        let mut s = n.scanner();
        assert!(!s.feed(b"s3cr3t-pas"));
        assert!(!s.feed(b"x s3cr3t-"));
        assert!(s.feed(b"pass"));
        assert!(s.feed(b"anything"));
    }

    #[test]
    fn private_key_headers_count_without_needles() {
        let n = Needles::new();
        assert!(n.hit_in(concat!("x\n-----BEGIN ", "OPENSSH PRIVATE KEY-----\nb3Bl").as_bytes()));
        assert!(n.hit_in(b"PuTTY-User-Key-File-3: ssh-ed25519"));
        assert!(!n.hit_in(b"-----BEGIN PUBLIC KEY-----"));
        let mut s = n.scanner();
        assert!(!s.feed(b"-----BEGIN RSA PRIV"));
        assert!(s.feed(b"ATE KEY-----"));
    }

    #[test]
    fn command_text_is_checked_too() {
        let mut n = Needles::new();
        n.add(b"hunter2hunter2").unwrap();
        assert!(n.hit_in(b"echo hunter2hunter2 | grep x"));
        assert!(!n.hit_in(b"echo hunter2"));
    }

    #[test]
    fn needle_cap() {
        let mut n = Needles::new();
        for i in 0..MAX_NEEDLES {
            n.add(format!("secret-number-{i:04}").as_bytes()).unwrap();
        }
        assert_eq!(n.add(b"one-too-many-secret"), Err(NeedleRefused::TooMany));
        assert!(format!("{n:?}").contains("16 kept"));
    }
}
