//! How a saved session looks, never how it connects (issue #330; review FABLE_TINT_ICONS_2026-12-19 B-S10): one
//! table per session, `[session.look]`, written only when something in it is set.
//!
//! Every other table of the sessions file refuses a field it doesn't know, so an older MyXterm never drops data it
//! can't read. That also made every cosmetic field a reason for an older build to refuse the whole file. This table
//! is the exception, bounded: keys this build doesn't know (from a newer MyXterm) are kept exactly as read and written
//! back, as long as there are at most [`MAX_OTHER`] of them, each a short name holding a string (at most
//! [`MAX_VALUE`] bytes), a boolean or an integer. Anything else refuses the file, as before.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Most keys this build doesn't know, kept per table.
pub const MAX_OTHER: usize = 16;
/// Longest key name, in bytes.
pub const MAX_KEY: usize = 32;
/// Longest string value, in bytes.
pub const MAX_VALUE: usize = 256;

/// A value of a key this build doesn't know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Kept {
    Bool(bool),
    Int(i64),
    Text(String),
}

/// `[session.look]`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "LookFile", into = "LookFile")]
pub struct Look {
    /// "Background tint" (issue #330): `Some("none")` = never tint this session's terminal. Absent = follow the
    /// environment. Any other value (from a newer MyXterm, or a hand edit) is kept as written and read as absent.
    pub tint: Option<String>,
    /// Keys from a newer MyXterm, kept as read.
    pub other: BTreeMap<String, Kept>,
}

/// The word [`Look::tint`] holds for "None".
pub const TINT_NONE: &str = "none";

impl Look {
    pub fn is_empty(&self) -> bool {
        self.tint.is_none() && self.other.is_empty()
    }

    /// "Background tint: None" is set.
    pub fn tint_off(&self) -> bool {
        self.tint.as_deref() == Some(TINT_NONE)
    }

    /// Sets or clears "Background tint: None"; a word this build doesn't know is replaced only when `off` changes
    /// what it means.
    pub fn set_tint_off(&mut self, off: bool) {
        if off {
            self.tint = Some(TINT_NONE.into());
        } else if self.tint_off() {
            self.tint = None;
        }
    }
}

#[derive(Serialize, Deserialize)]
struct LookFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tint: Option<String>,
    #[serde(flatten)]
    other: BTreeMap<String, Kept>,
}

/// A short word: ASCII letters, digits, `-` and `_`, 1 to [`MAX_KEY`] bytes.
fn short_word(s: &str) -> bool {
    (1..=MAX_KEY).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl TryFrom<LookFile> for Look {
    type Error = String;

    fn try_from(f: LookFile) -> Result<Look, String> {
        if f.other.len() > MAX_OTHER {
            return Err(format!(
                "look: more than {MAX_OTHER} settings this MyXterm doesn't know"
            ));
        }
        for (k, v) in &f.other {
            if !short_word(k) {
                return Err(format!("look: `{}` isn't a setting name", k.escape_debug()));
            }
            if let Kept::Text(t) = v
                && t.len() > MAX_VALUE
            {
                return Err(format!("look: `{k}` is longer than {MAX_VALUE} bytes"));
            }
        }
        // A value this build can't use is kept and ignored (it reads as absent), never refused: a hand edit must not
        // lock the user out of every saved session. Bounded like any kept value.
        if f.tint.as_ref().is_some_and(|t| t.len() > MAX_VALUE) {
            return Err(format!("look: tint is longer than {MAX_VALUE} bytes"));
        }
        Ok(Look {
            tint: f.tint,
            other: f.other,
        })
    }
}

impl From<Look> for LookFile {
    fn from(l: Look) -> LookFile {
        LookFile {
            tint: l.tint,
            other: l.other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct Holder {
        #[serde(default, skip_serializing_if = "Look::is_empty")]
        look: Look,
    }

    #[test]
    fn an_empty_look_is_not_written() {
        let text = toml::to_string(&Holder {
            look: Look::default(),
        })
        .expect("write");
        assert!(!text.contains("look"), "{text}");
        let back: Holder = toml::from_str("").expect("read");
        assert!(back.look.is_empty());
    }

    #[test]
    fn tint_none_round_trips_and_clears() {
        let mut l = Look::default();
        l.set_tint_off(true);
        assert!(l.tint_off());
        let text = toml::to_string(&Holder { look: l.clone() }).expect("write");
        assert!(text.contains("tint = \"none\""), "{text}");
        let back: Holder = toml::from_str(&text).expect("read");
        assert_eq!(back.look, l);
        l.set_tint_off(false);
        assert!(l.is_empty());
    }

    /// A newer build's keys are kept as read, and a tint word this build doesn't know reads as "follow".
    #[test]
    fn newer_keys_are_kept_and_written_back() {
        let text = "[look]\ntint = \"blue\"\nicon = \"router\"\nbadge = true\nrank = 3\n";
        let h: Holder = toml::from_str(text).expect("read");
        assert!(!h.look.tint_off());
        assert_eq!(h.look.tint.as_deref(), Some("blue"));
        assert_eq!(h.look.other.get("icon"), Some(&Kept::Text("router".into())));
        assert_eq!(h.look.other.get("badge"), Some(&Kept::Bool(true)));
        assert_eq!(h.look.other.get("rank"), Some(&Kept::Int(3)));
        let back: Holder = toml::from_str(&toml::to_string(&h).expect("write")).expect("again");
        assert_eq!(back, h);
        // Turning the tint off and on again forgets the unknown word only when the meaning changes.
        let mut l = h.look.clone();
        l.set_tint_off(false);
        assert_eq!(l.tint.as_deref(), Some("blue"));
    }

    #[test]
    fn unbounded_or_odd_tables_are_refused() {
        let many: String = (0..=MAX_OTHER).map(|i| format!("k{i} = 1\n")).collect();
        assert!(toml::from_str::<Holder>(&format!("[look]\n{many}")).is_err());
        let long = "x".repeat(MAX_VALUE + 1);
        assert!(toml::from_str::<Holder>(&format!("[look]\nk = \"{long}\"\n")).is_err());
        for bad in [
            "[look]\nk = 1.5\n",
            "[look]\nk = [1]\n",
            "[look.k]\nx = 1\n",
            "[look]\n\"../x\" = 1\n",
        ] {
            assert!(toml::from_str::<Holder>(bad).is_err(), "{bad}");
        }
        assert!(toml::from_str::<Holder>(&format!("[look]\ntint = \"{long}\"\n")).is_err());
    }

    /// A value this build can't use is kept byte for byte and ignored, not refused (one hand edit must not lock the
    /// user out of every saved session).
    #[test]
    fn odd_tint_values_are_kept_and_ignored() {
        for odd in ["../../etc", "", "NONE", "\\u0007bell"] {
            let text = format!("[look]\ntint = \"{odd}\"\n");
            let h: Holder = toml::from_str(&text).expect("kept");
            assert!(!h.look.tint_off(), "{odd:?}");
            let back: Holder = toml::from_str(&toml::to_string(&h).expect("write")).expect("again");
            assert_eq!(back, h);
        }
    }
}
