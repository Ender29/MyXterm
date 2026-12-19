//! Head-and-tail capture of a command's stdout and stderr (design 6.1, review R2-M7, R2-S6).
//!
//! The remote command is never stalled: every byte is drained; the first `cap` raw bytes of each stream are kept as
//! the head and the last `cap` raw bytes as the tail, the middle is counted and dropped. A hard [`DRAIN_CEILING`] across
//! both streams tells the caller to close the channel. At the end the kept bytes are sanitised and the **sanitised**
//! text is cut to the shared cap: each stream is guaranteed half of it when both overflow, the rest goes to the larger
//! one; within a stream half goes to the head, the rest to the tail. Truncation is reported in fields, never as marker
//! text inside the output.

use crate::text;
use std::collections::VecDeque;

/// Bytes drained from one command (both streams) before the channel is closed.
pub const DRAIN_CEILING: u64 = 256 * 1024 * 1024;

/// Which stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug, Default)]
struct Raw {
    head: Vec<u8>,
    tail: VecDeque<u8>,
    total: u64,
}

impl Raw {
    fn push(&mut self, cap: usize, mut data: &[u8]) {
        self.total += data.len() as u64;
        let room = cap.saturating_sub(self.head.len());
        if room > 0 {
            let n = room.min(data.len());
            self.head.extend_from_slice(&data[..n]);
            data = &data[n..];
        }
        if data.is_empty() {
            return;
        }
        if data.len() >= cap {
            self.tail.clear();
            self.tail.extend(&data[data.len() - cap..]);
        } else {
            let over = (self.tail.len() + data.len()).saturating_sub(cap);
            self.tail.drain(..over);
            self.tail.extend(data);
        }
    }

    /// Whether head and tail are contiguous (nothing dropped between them).
    fn contiguous(&self) -> bool {
        self.total == (self.head.len() + self.tail.len()) as u64
    }
}

/// What was kept of one stream, sanitised.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamText {
    /// The beginning of the output (all of it when nothing was omitted).
    pub head: String,
    /// The end of the output; empty when nothing was omitted.
    pub tail: String,
    /// Raw bytes between head and tail that are not shown.
    pub omitted_bytes: u64,
    /// Raw bytes the stream carried in total.
    pub total_bytes: u64,
    /// Invalid UTF-8 sequences replaced in what is shown.
    pub invalid_utf8: usize,
}

impl StreamText {
    pub fn truncated(&self) -> bool {
        self.omitted_bytes > 0
    }

    /// Sanitised bytes shown.
    pub fn shown_len(&self) -> usize {
        self.head.len() + self.tail.len()
    }
}

/// Both streams of one command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Captured {
    pub stdout: StreamText,
    pub stderr: StreamText,
    /// The drain ceiling was reached and the channel should have been closed.
    pub ceiling_reached: bool,
}

/// Whether to keep draining.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drain {
    Continue,
    /// [`DRAIN_CEILING`] reached: close the channel.
    Close,
}

/// The capture of one command.
#[derive(Debug)]
pub struct Capture {
    cap: usize,
    out: Raw,
    err: Raw,
    ceiling: u64,
    ceiling_reached: bool,
}

impl Capture {
    /// `cap`: the sanitised bytes shown in total (stdout and stderr together), `max_output_bytes` of the request.
    pub fn new(cap: usize) -> Capture {
        Capture::with_ceiling(cap, DRAIN_CEILING)
    }

    pub fn with_ceiling(cap: usize, ceiling: u64) -> Capture {
        Capture {
            cap,
            out: Raw::default(),
            err: Raw::default(),
            ceiling,
            ceiling_reached: false,
        }
    }

    pub fn push(&mut self, stream: Stream, data: &[u8]) -> Drain {
        if self.ceiling_reached {
            return Drain::Close;
        }
        let cap = self.cap;
        match stream {
            Stream::Stdout => self.out.push(cap, data),
            Stream::Stderr => self.err.push(cap, data),
        }
        if self.out.total + self.err.total >= self.ceiling {
            self.ceiling_reached = true;
            return Drain::Close;
        }
        Drain::Continue
    }

    /// Raw bytes received so far, both streams.
    pub fn total(&self) -> u64 {
        self.out.total + self.err.total
    }

    pub fn finish(self) -> Captured {
        let lo = full_len(&self.out);
        let le = full_len(&self.err);
        let (so, se) = shares(self.cap, lo, le);
        Captured {
            stdout: render(&self.out, so),
            stderr: render(&self.err, se),
            ceiling_reached: self.ceiling_reached,
        }
    }
}

/// Sanitised length of everything kept.
fn full_len(r: &Raw) -> usize {
    let (a, b) = r.tail.as_slices();
    if a.is_empty() && b.is_empty() {
        return text::sanitised_len(&r.head, 0);
    }
    let tail: Vec<u8> = r.tail.iter().copied().collect();
    if r.contiguous() {
        let mut all = r.head.clone();
        all.extend_from_slice(&tail);
        text::sanitised_len(&all, 0)
    } else {
        text::sanitised_len(&r.head, 0) + text::sanitised_len(&tail, tail_start(&tail))
    }
}

/// A tail cut out of the middle may start inside a UTF-8 character: skip up to three continuation bytes.
fn tail_start(tail: &[u8]) -> usize {
    tail.iter()
        .take(3)
        .take_while(|b| (0x80..=0xBF).contains(*b))
        .count()
}

/// Divides `cap` between two streams wanting `a` and `b` sanitised bytes.
fn shares(cap: usize, a: usize, b: usize) -> (usize, usize) {
    if a + b <= cap {
        return (a, b);
    }
    let half = cap / 2;
    let sa = a.min(half);
    let sb = b.min(cap - half);
    let rest = cap - sa - sb;
    if a > sa {
        (sa + rest.min(a - sa), sb)
    } else {
        (sa, sb + rest.min(b - sb))
    }
}

fn render(r: &Raw, share: usize) -> StreamText {
    let tail: Vec<u8> = r.tail.iter().copied().collect();
    let (buf, split): (Vec<u8>, Option<usize>) = if r.contiguous() {
        let mut all = r.head.clone();
        all.extend_from_slice(&tail);
        (all, None)
    } else {
        (r.head.clone(), Some(r.head.len()))
    };
    let mut out = StreamText {
        total_bytes: r.total,
        ..StreamText::default()
    };
    match split {
        None => {
            let all_len = text::sanitised_len(&buf, 0);
            if all_len <= share {
                let s = text::sanitise(&buf);
                out.head = s.text;
                out.invalid_utf8 = s.invalid;
                return out;
            }
            let h = text::sanitise_prefix(&buf, share / 2);
            let t = text::sanitise_suffix(&buf, h.raw_bytes, share - h.text.len());
            out.omitted_bytes = r.total - (h.raw_bytes + t.raw_bytes) as u64;
            out.invalid_utf8 = h.invalid + t.invalid;
            out.head = h.text;
            out.tail = t.text;
        }
        Some(_) => {
            let skip = tail_start(&tail);
            let hl = text::sanitised_len(&buf, 0);
            let tl = text::sanitised_len(&tail, skip);
            let (hs, ts) = if hl + tl <= share {
                (hl, tl)
            } else {
                let hs = hl.min(share / 2);
                (hs, share - hs)
            };
            let h = text::sanitise_prefix(&buf, hs);
            let t = text::sanitise_suffix(&tail, skip, ts);
            out.omitted_bytes = r.total - (h.raw_bytes + t.raw_bytes) as u64;
            out.invalid_utf8 = h.invalid + t.invalid;
            out.head = h.text;
            out.tail = t.text;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_output_is_kept_whole() {
        let mut c = Capture::new(1024);
        c.push(Stream::Stdout, b"hello\n");
        c.push(Stream::Stderr, b"warn\n");
        let r = c.finish();
        assert_eq!(r.stdout.head, "hello\n");
        assert_eq!(r.stdout.tail, "");
        assert!(!r.stdout.truncated());
        assert_eq!(r.stderr.head, "warn\n");
        assert_eq!(r.stdout.total_bytes, 6);
    }

    #[test]
    fn long_output_keeps_head_and_tail_and_counts_the_middle() {
        let mut c = Capture::new(100);
        for i in 0..10_000u32 {
            c.push(Stream::Stdout, format!("{i:05}\n").as_bytes());
        }
        let r = c.finish();
        assert!(r.stdout.head.starts_with("00000\n"));
        assert!(r.stdout.tail.ends_with("09999\n"));
        assert!(r.stdout.shown_len() <= 100);
        assert_eq!(
            r.stdout.omitted_bytes + r.stdout.shown_len() as u64,
            r.stdout.total_bytes
        );
    }

    #[test]
    fn stderr_keeps_a_share_against_chatty_stdout() {
        let mut c = Capture::new(1000);
        c.push(Stream::Stdout, &vec![b'x'; 100_000]);
        c.push(Stream::Stderr, b"fatal: the reason\n");
        let r = c.finish();
        assert_eq!(r.stderr.head, "fatal: the reason\n");
        assert!(r.stdout.shown_len() + r.stderr.shown_len() <= 1000);
        assert!(r.stdout.shown_len() >= 900);
    }

    #[test]
    fn the_cap_applies_to_sanitised_text() {
        let cap = 32 * 1024;
        for raw in [
            vec![0x01u8; 1 << 20],
            "\u{202e}".repeat(1 << 18).into_bytes(),
            vec![0xffu8; 1 << 20],
        ] {
            let mut c = Capture::new(cap);
            for chunk in raw.chunks(4096) {
                c.push(Stream::Stdout, chunk);
                c.push(Stream::Stderr, chunk);
            }
            let r = c.finish();
            assert!(r.stdout.shown_len() + r.stderr.shown_len() <= cap);
        }
    }

    #[test]
    fn small_raw_that_grows_when_sanitised_is_cut_too() {
        let mut c = Capture::new(40);
        c.push(Stream::Stdout, &[0x01u8; 30]);
        let r = c.finish();
        assert!(r.stdout.shown_len() <= 40);
        assert!(r.stdout.truncated());
        assert!(r.stdout.head.starts_with("\\x01"));
        assert!(r.stdout.tail.ends_with("\\x01"));
    }

    #[test]
    fn the_drain_ceiling_closes() {
        let mut c = Capture::with_ceiling(64, 1000);
        assert_eq!(c.push(Stream::Stdout, &[b'a'; 600]), Drain::Continue);
        assert_eq!(c.push(Stream::Stderr, &[b'b'; 600]), Drain::Close);
        assert_eq!(c.push(Stream::Stdout, b"more"), Drain::Close);
        let r = c.finish();
        assert!(r.ceiling_reached);
    }

    #[test]
    fn a_tail_cut_inside_a_character_does_not_show_garbage() {
        let mut c = Capture::new(10);
        c.push(Stream::Stdout, "é".repeat(100).as_bytes());
        let r = c.finish();
        assert!(!r.stdout.tail.contains('\u{FFFD}'));
        assert_eq!(r.stdout.invalid_utf8, 0);
    }
}
