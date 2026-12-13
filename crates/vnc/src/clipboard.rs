//! Clipboard text in a VNC tab: classic RFB cut text, Latin-1 (PROTO-004, ADR-0014 point 16). Pure and shared: the
//! helper turns the server's bytes into a [`RemoteText`], the app turns the local clipboard into a [`LocalText`] and
//! asks [`may_send`] whether an act of the user may send it.
//!
//! - Both directions keep the same characters: the text is cut at the first NUL, CR LF becomes LF, TAB and LF stay,
//!   every other C0 control, DEL and C1 (U+0080..U+009F) are removed. Nothing else is altered. An empty result is no
//!   text at all.
//! - Outgoing, a lone CR also becomes LF (classic cut text has LF line ends), and a text with any character above
//!   U+00FF is not sent at all ([`Outgoing::NotLatin1`]): no "?" in place of a character, because a silently altered
//!   command or password is worse than no paste.
//! - Neither type prints its text (`Debug` shows only the size), both wipe it on drop, and both are built with their
//!   exact size, so no copy is left behind in a grown buffer.

use myxterm_remote_display::pipe::DecodeError;
use zeroize::Zeroizing;

/// Server text the helper reads (rfbproto.rst "ServerCutText"), in wire bytes: the RFB core's cap (longer ends the
/// session).
pub const MAX_RECEIVE: usize = 1 << 20;
/// [`MAX_RECEIVE`] Latin-1 bytes as UTF-8 on the pipe: at most two bytes per character.
pub const MAX_RECEIVE_UTF8: usize = 2 * MAX_RECEIVE;
/// Text sent to the server, in wire bytes (one per character). Lower than [`MAX_RECEIVE`] because the text crosses
/// the pipe as one command and the helper reads commands of at most 20 KiB (ADR-0014 point 16).
pub const MAX_SEND: usize = 16 << 10;

/// Whether a connection carries clipboard text (Settings > Remote desktop > "Clipboard in VNC tabs", read when the
/// attempt starts). Off: the helper reads server text and drops it, and the app sends none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Off,
    #[default]
    Text,
}

impl Mode {
    pub fn code(self) -> u8 {
        match self {
            Mode::Off => 0,
            Mode::Text => 1,
        }
    }

    pub fn from_code(c: u8) -> Option<Mode> {
        match c {
            0 => Some(Mode::Off),
            1 => Some(Mode::Text),
            _ => None,
        }
    }
}

/// Characters both directions keep: everything but NUL and the other C0 controls (TAB and LF stay), DEL and C1.
fn kept(c: char) -> bool {
    !matches!(c, '\0'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

/// The cleaned characters of `chars`, in order (see the module docs). `lone_cr`: a CR not followed by LF becomes LF
/// (outgoing) instead of being removed (incoming).
fn clean(chars: impl Iterator<Item = char>, lone_cr: bool) -> impl Iterator<Item = char> {
    let mut chars = chars.take_while(|&c| c != '\0').peekable();
    std::iter::from_fn(move || {
        loop {
            let c = chars.next()?;
            if c == '\r' {
                if chars.peek() == Some(&'\n') || !lone_cr {
                    continue;
                }
                return Some('\n');
            }
            if kept(c) {
                return Some(c);
            }
        }
    })
}

/// A fingerprint of a text in its Latin-1 form, to recognise text that came from the remote when it is pasted back.
fn fingerprint(bytes: impl Iterator<Item = u8>) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for b in bytes {
        h.write_u8(b);
    }
    h.finish()
}

/// Clipboard text from the server, cleaned: non-empty, at most [`MAX_RECEIVE`] characters, each at most U+00FF, no
/// CR and nothing the filter removes. Built by the helper from the server's bytes ([`RemoteText::from_latin1`]) or
/// decoded by the app, which refuses anything else.
#[derive(Clone, PartialEq, Eq)]
pub struct RemoteText(Zeroizing<String>);

impl RemoteText {
    /// The server's bytes (one Latin-1 character each), cleaned. `None` when nothing is left.
    pub fn from_latin1(bytes: &[u8]) -> Option<RemoteText> {
        if bytes.len() > MAX_RECEIVE {
            return None;
        }
        let chars = || clean(bytes.iter().copied().map(char::from), false);
        let len: usize = chars().map(char::len_utf8).sum();
        if len == 0 {
            return None;
        }
        let mut s = Zeroizing::new(String::with_capacity(len));
        s.extend(chars());
        Some(RemoteText(s))
    }

    /// The app's decoder: the helper's UTF-8 payload, refused unless it is exactly what [`RemoteText::from_latin1`]
    /// can produce.
    pub fn decode(p: &[u8]) -> Result<RemoteText, DecodeError> {
        if p.is_empty() || p.len() > MAX_RECEIVE_UTF8 {
            return Err(DecodeError("clipboard text size"));
        }
        let s = std::str::from_utf8(p).map_err(|_| DecodeError("clipboard text not UTF-8"))?;
        if s.chars().count() > MAX_RECEIVE
            || s.chars()
                .any(|c| u32::from(c) > 0xFF || c == '\r' || !kept(c))
        {
            return Err(DecodeError("clipboard text not clean"));
        }
        let mut z = Zeroizing::new(String::with_capacity(s.len()));
        z.push_str(s);
        Ok(RemoteText(z))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// See [`LocalText::fingerprint`]: equal when this text, copied and pasted back unchanged, would be sent.
    pub fn fingerprint(&self) -> u64 {
        fingerprint(
            self.0
                .chars()
                .map(|c| u8::try_from(u32::from(c)).unwrap_or(0)),
        )
    }
}

impl std::fmt::Debug for RemoteText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RemoteText({} bytes)", self.0.len())
    }
}

/// Text for the server: Latin-1 bytes, cleaned, 1..=[`MAX_SEND`] of them. Built only by [`to_latin1`] (the app) or
/// decoded by the helper, which refuses anything else.
#[derive(Clone, PartialEq, Eq)]
pub struct LocalText(Zeroizing<Vec<u8>>);

impl LocalText {
    /// The helper's decoder: refused unless it is exactly what [`to_latin1`] can produce.
    pub fn decode(p: &[u8]) -> Result<LocalText, DecodeError> {
        if p.is_empty() || p.len() > MAX_SEND {
            return Err(DecodeError("clipboard text size"));
        }
        if p.iter().any(|&b| b == b'\r' || !kept(char::from(b))) {
            return Err(DecodeError("clipboard text not clean"));
        }
        let mut z = Zeroizing::new(Vec::with_capacity(p.len()));
        z.extend_from_slice(p);
        Ok(LocalText(z))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Lines, ignoring trailing white space (a PROD host asks again for more than one).
    pub fn lines(&self) -> usize {
        let end = self
            .0
            .iter()
            .rposition(|&b| !char::from(b).is_whitespace())
            .map_or(0, |i| i + 1);
        self.0.get(..end).map_or(0, |t| {
            t.iter().filter(|&&b| b == b'\n').count() + usize::from(!t.is_empty())
        })
    }

    /// A fingerprint of the text, to tell the same paste again (PROD confirmation, no resend) and text that came
    /// from the remote ([`RemoteText::fingerprint`]).
    pub fn fingerprint(&self) -> u64 {
        fingerprint(self.0.iter().copied())
    }
}

impl std::fmt::Debug for LocalText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LocalText({} bytes)", self.0.len())
    }
}

/// The local clipboard's text, for the server.
#[derive(Debug, PartialEq, Eq)]
pub enum Outgoing {
    Send(LocalText),
    /// A character above U+00FF: nothing is sent.
    NotLatin1,
    /// More than [`MAX_SEND`] bytes after cleaning: nothing is sent.
    TooLarge,
    /// Nothing left after cleaning (only control characters, or a NUL first).
    Empty,
}

/// The local clipboard's text as the server gets it (see the module docs).
pub fn to_latin1(text: &str) -> Outgoing {
    if text.chars().any(|c| u32::from(c) > 0xFF) {
        return Outgoing::NotLatin1;
    }
    let chars = || clean(text.chars(), true);
    let mut n = 0usize;
    for _ in chars() {
        n += 1;
        if n > MAX_SEND {
            return Outgoing::TooLarge;
        }
    }
    if n == 0 {
        return Outgoing::Empty;
    }
    let mut v = Zeroizing::new(Vec::with_capacity(n));
    v.extend(chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(0)));
    Outgoing::Send(LocalText(v))
}

/// What the user did to send the clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// A paste chord in the tab (Ctrl+V, Ctrl+Shift+V, Shift+Insert; on macOS ⌘V): it reaches the tab only while
    /// the keyboard is captured there.
    PasteChord,
    /// "Send clipboard text" in the tab's own menu (opening the menu releases the keyboard, so the click is the act).
    MenuItem,
}

/// Everything [`may_send`] decides from.
#[derive(Clone, Copy, Debug)]
pub struct SendCheck {
    pub act: Act,
    /// The tab is connected.
    pub connected: bool,
    /// Input goes to the remote: not view-only, shown, the picture up to date.
    pub input_on: bool,
    /// The keyboard is captured by this tab (a paste chord).
    pub captured: bool,
    /// The tab has the focus (a paste chord).
    pub focused: bool,
    /// The connection's clipboard mode.
    pub mode: Mode,
    pub prod: bool,
    /// The route has an unencrypted leg (no TLS, and not a tunnel to the VNC server's own loopback).
    pub plain_leg: bool,
    /// The text has more than one line.
    pub multi_line: bool,
    /// A second paste press of the same text came in time (the tab's PROD confirmation window).
    pub confirmed: bool,
}

/// Whether the clipboard's text may go to the server now (ADR-0014 point 16). Never by itself: only on an explicit
/// act, while connected and taking input, with the clipboard on; a paste chord only while captured and focused;
/// PROD only on a route without an unencrypted leg, and multi-line text only once confirmed.
pub fn may_send(c: &SendCheck) -> bool {
    let act = match c.act {
        Act::PasteChord => c.captured && c.focused,
        Act::MenuItem => true,
    };
    act && c.connected
        && c.input_on
        && c.mode == Mode::Text
        && !(c.prod && c.plain_leg)
        && !(c.prod && c.multi_line && !c.confirmed)
}

/// The text would go with a confirming second press (PROD, multi-line, not yet confirmed): the first press sends
/// neither the text nor the key.
pub fn needs_confirm(c: &SendCheck) -> bool {
    !c.confirmed
        && c.prod
        && c.multi_line
        && may_send(&SendCheck {
            confirmed: true,
            ..*c
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(t: &str) -> Vec<u8> {
        match to_latin1(t) {
            Outgoing::Send(l) => l.bytes().to_vec(),
            o => panic!("{t:?}: {o:?}"),
        }
    }

    fn recv(b: &[u8]) -> Option<String> {
        RemoteText::from_latin1(b).map(|r| r.as_str().to_string())
    }

    /// Blocking test 6: U+00FF passes, U+0100 and Cyrillic refuse the whole text.
    #[test]
    fn latin1_or_nothing() {
        assert_eq!(send("caf\u{e9} \u{ff}"), b"caf\xe9 \xff");
        assert_eq!(to_latin1("a\u{100}"), Outgoing::NotLatin1);
        assert_eq!(to_latin1("Привет"), Outgoing::NotLatin1);
        assert_eq!(
            to_latin1("ok\nПривет"),
            Outgoing::NotLatin1,
            "the whole text"
        );
        assert_eq!(to_latin1("\u{1F600}"), Outgoing::NotLatin1);
        // A character above U+00FF after a NUL still refuses: the check is on the clipboard as it is.
        assert_eq!(to_latin1("a\0\u{100}"), Outgoing::NotLatin1);
    }

    /// Blocking test 6: CR LF and a lone CR become LF going out; a received CR LF becomes LF and a lone CR (forbidden
    /// in classic cut text) is removed.
    #[test]
    fn line_ends() {
        assert_eq!(send("a\r\nb\rc\nd\r"), b"a\nb\nc\nd\n");
        assert_eq!(send("\r\r\n"), b"\n\n");
        assert_eq!(recv(b"a\r\nb\rc\n").as_deref(), Some("a\nbc\n"));
    }

    /// Blocking test 6: NUL cuts, C0 (but TAB and LF), DEL and C1 are removed, both ways; nothing else changes.
    #[test]
    fn controls_are_filtered_both_ways() {
        let dirty = "a\tb\u{1b}[2J\u{7f}c\u{85}d\u{9f}\u{a0}e\u{8}\0after";
        assert_eq!(send(dirty), b"a\tb[2Jcd\xa0e");
        let bytes = b"a\tb\x1b[2J\x7fc\x85d\x9f\xa0e\x08\0after";
        assert_eq!(recv(bytes).as_deref(), Some("a\tb[2Jcd\u{a0}e"));
        // Every byte value: what is kept is exactly TAB, LF and the printable Latin-1 range.
        for b in 0..=255u8 {
            let want = matches!(b, 9 | 10 | 0x20..=0x7e | 0xa0..=0xff);
            assert_eq!(
                recv(&[b'x', b]).map(|s| s.chars().count()),
                Some(1 + usize::from(want)),
                "{b}"
            );
            let mut s = String::from("x");
            s.push(char::from(b));
            let lone_cr = b == b'\r';
            assert_eq!(
                send(&s).len(),
                if b == 0 {
                    1
                } else {
                    1 + usize::from(want || lone_cr)
                },
                "{b}"
            );
        }
    }

    #[test]
    fn empty_results_are_no_text() {
        assert_eq!(to_latin1(""), Outgoing::Empty);
        assert_eq!(to_latin1("\0abc"), Outgoing::Empty);
        assert_eq!(to_latin1("\u{1b}\u{7f}"), Outgoing::Empty);
        assert!(RemoteText::from_latin1(b"").is_none());
        assert!(RemoteText::from_latin1(b"\0abc").is_none());
        assert!(RemoteText::from_latin1(b"\r\x1b").is_none());
    }

    #[test]
    fn caps() {
        assert_eq!(send(&"x".repeat(MAX_SEND)).len(), MAX_SEND);
        assert_eq!(to_latin1(&"x".repeat(MAX_SEND + 1)), Outgoing::TooLarge);
        // Counted after cleaning: CR LF is one byte on the wire.
        assert_eq!(send(&"\r\n".repeat(MAX_SEND)).len(), MAX_SEND);
        let big = vec![0xe9u8; MAX_RECEIVE];
        let r = RemoteText::from_latin1(&big).unwrap();
        assert_eq!(r.as_str().len(), MAX_RECEIVE_UTF8);
        assert_eq!(
            r.0.capacity(),
            MAX_RECEIVE_UTF8,
            "built with its exact size"
        );
        assert!(RemoteText::from_latin1(&vec![b'a'; MAX_RECEIVE + 1]).is_none());
    }

    /// The decoders on both ends take exactly what the other end can build.
    #[test]
    fn decoders_refuse_what_the_filter_would_have_removed() {
        assert!(LocalText::decode(b"a\tb\n\xe9").is_ok());
        for bad in [&b""[..], b"a\rb", b"a\0", b"\x1b", b"\x7f", b"\x85"] {
            assert!(LocalText::decode(bad).is_err(), "{bad:?}");
        }
        assert!(LocalText::decode(&vec![b'a'; MAX_SEND + 1]).is_err());
        assert!(RemoteText::decode("caf\u{e9}\n".as_bytes()).is_ok());
        for bad in ["", "a\r\n", "\u{1b}", "\u{85}", "\u{100}", "П"] {
            assert!(RemoteText::decode(bad.as_bytes()).is_err(), "{bad:?}");
        }
        assert!(RemoteText::decode(b"\xff\xfe").is_err(), "not UTF-8");
        assert!(RemoteText::decode(&vec![b'a'; MAX_RECEIVE_UTF8 + 1]).is_err());
        assert!(
            RemoteText::decode(&vec![b'a'; MAX_RECEIVE + 1]).is_err(),
            "too many characters"
        );
    }

    #[test]
    fn never_printed() {
        let Outgoing::Send(l) = to_latin1("hunter2") else {
            panic!()
        };
        assert_eq!(format!("{l:?}"), "LocalText(7 bytes)");
        let r = RemoteText::from_latin1(b"hunter2").unwrap();
        assert_eq!(format!("{r:?}"), "RemoteText(7 bytes)");
        assert_eq!(
            format!("{:?}", to_latin1("hunter2")),
            "Send(LocalText(7 bytes))"
        );
    }

    #[test]
    fn lines_and_fingerprints() {
        let l = |t: &str| match to_latin1(t) {
            Outgoing::Send(l) => l,
            o => panic!("{o:?}"),
        };
        assert_eq!(l("one").lines(), 1);
        assert_eq!(l("one\n").lines(), 1, "a trailing line end");
        assert_eq!(l("one\r\ntwo\n\n  ").lines(), 2);
        assert_eq!(l("a\nb\nc").lines(), 3);
        assert_eq!(l("\n\n").lines(), 0);
        // Remote text pasted back is recognised whatever line ends the local clipboard gave it.
        let r = RemoteText::from_latin1(b"caf\xe9\nline").unwrap();
        assert_eq!(l("caf\u{e9}\r\nline").fingerprint(), r.fingerprint());
        assert_ne!(l("cafe\nline").fingerprint(), r.fingerprint());
    }

    fn all_true(act: Act) -> SendCheck {
        SendCheck {
            act,
            connected: true,
            input_on: true,
            captured: true,
            focused: true,
            mode: Mode::Text,
            prod: false,
            plain_leg: false,
            multi_line: false,
            confirmed: false,
        }
    }

    /// Blocking test 7: every condition that must hold, false on its own, gives no send.
    #[test]
    fn may_send_truth_table() {
        let ok = all_true(Act::PasteChord);
        assert!(may_send(&ok));
        let off = [
            (
                "not captured",
                SendCheck {
                    captured: false,
                    ..ok
                },
            ),
            (
                "unfocused",
                SendCheck {
                    focused: false,
                    ..ok
                },
            ),
            (
                "view-only or refreshing",
                SendCheck {
                    input_on: false,
                    ..ok
                },
            ),
            (
                "not connected",
                SendCheck {
                    connected: false,
                    ..ok
                },
            ),
            (
                "clipboard off",
                SendCheck {
                    mode: Mode::Off,
                    ..ok
                },
            ),
            (
                "PROD multi-line unconfirmed",
                SendCheck {
                    prod: true,
                    multi_line: true,
                    ..ok
                },
            ),
            (
                "PROD on an unencrypted leg",
                SendCheck {
                    prod: true,
                    plain_leg: true,
                    ..ok
                },
            ),
            (
                "PROD on an unencrypted leg, confirmed",
                SendCheck {
                    prod: true,
                    plain_leg: true,
                    multi_line: true,
                    confirmed: true,
                    ..ok
                },
            ),
        ];
        for (why, c) in off {
            assert!(!may_send(&c), "{why}");
        }
        // Every combination of the eight inputs: a send needs all of them.
        for bits in 0..(1u32 << 8) {
            let b = |i: u32| bits & (1 << i) != 0;
            let c = SendCheck {
                act: Act::PasteChord,
                connected: b(0),
                input_on: b(1),
                captured: b(2),
                focused: b(3),
                mode: if b(4) { Mode::Text } else { Mode::Off },
                prod: b(5),
                plain_leg: b(6),
                multi_line: b(7),
                confirmed: false,
            };
            let want = (0..5).all(b) && !(b(5) && (b(6) || b(7)));
            assert_eq!(may_send(&c), want, "{c:?}");
        }
        // Allowed: an unencrypted leg outside PROD (A9), PROD multi-line once confirmed, single-line PROD.
        assert!(may_send(&SendCheck {
            plain_leg: true,
            ..ok
        }));
        assert!(may_send(&SendCheck {
            prod: true,
            multi_line: true,
            confirmed: true,
            ..ok
        }));
        assert!(may_send(&SendCheck { prod: true, ..ok }));
    }

    /// The menu item is the act itself: opening the menu releases the keyboard. Everything else still holds.
    #[test]
    fn the_menu_item_follows_the_same_rule_but_capture() {
        let ok = all_true(Act::MenuItem);
        assert!(may_send(&SendCheck {
            captured: false,
            focused: false,
            ..ok
        }));
        assert!(
            !may_send(&SendCheck {
                input_on: false,
                ..ok
            }),
            "view-only"
        );
        assert!(!may_send(&SendCheck {
            mode: Mode::Off,
            ..ok
        }));
        assert!(!may_send(&SendCheck {
            connected: false,
            ..ok
        }));
        assert!(!may_send(&SendCheck {
            prod: true,
            multi_line: true,
            ..ok
        }));
    }

    #[test]
    fn a_confirmation_is_asked_only_where_it_would_then_send() {
        let ok = all_true(Act::PasteChord);
        assert!(needs_confirm(&SendCheck {
            prod: true,
            multi_line: true,
            ..ok
        }));
        assert!(!needs_confirm(&SendCheck {
            prod: true,
            multi_line: true,
            confirmed: true,
            ..ok
        }));
        assert!(!needs_confirm(&SendCheck { prod: true, ..ok }), "one line");
        assert!(
            !needs_confirm(&SendCheck {
                multi_line: true,
                ..ok
            }),
            "not PROD"
        );
        assert!(
            !needs_confirm(&SendCheck {
                prod: true,
                multi_line: true,
                mode: Mode::Off,
                ..ok
            }),
            "the clipboard is off: the key just goes"
        );
        assert!(
            !needs_confirm(&SendCheck {
                prod: true,
                multi_line: true,
                plain_leg: true,
                ..ok
            }),
            "PROD on an unencrypted leg never sends"
        );
    }

    #[test]
    fn mode_codes_round_trip() {
        for m in [Mode::Off, Mode::Text] {
            assert_eq!(Mode::from_code(m.code()), Some(m));
        }
        assert_eq!(Mode::from_code(2), None);
        assert_eq!(Mode::default(), Mode::Text);
    }
}
