//! The pseudo-locale `en-XA`, for tests: every message becomes `⟦Ŝéţţîñĝš·····⟧`, accented, about 40 % longer and
//! bracketed. Text on screen without brackets was missed by extraction; a missing end bracket means clipped text.
//! Placeholders, plates, product and protocol names stay as they are (review M10), so a test in `en-XA` still sees
//! the values and the plates it must see.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use crate::shared::PROTECTED;

/// Each pseudo text is made once per (message, form) and kept for the process (tests only: it allocates).
static CACHE: Mutex<Option<HashMap<(u64, u8), &'static str>>> = Mutex::new(None);

pub(crate) fn cached(key: u64, form: u8, en: &str) -> &'static str {
    let mut g = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    g.get_or_insert_with(HashMap::new)
        .entry((key, form))
        .or_insert_with(|| Box::leak(transform(en).into_boxed_str()))
}

/// The pseudo text of `en`.
pub fn transform(en: &str) -> String {
    let mut out = String::with_capacity(en.len() * 2 + 8);
    out.push('⟦');
    let mut letters = 0usize;
    let mut i = 0;
    while i < en.len() {
        let rest = &en[i..];
        // A placeholder: as is.
        if rest.starts_with('{')
            && let Some(close) = rest.find('}')
        {
            out.push_str(&rest[..=close]);
            i += close + 1;
            continue;
        }
        // A protected word at a word start: as is.
        let at_start = i == 0
            || !en[..i]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        if at_start
            && let Some(w) = PROTECTED.iter().find(|w| {
                rest.starts_with(**w)
                    && !rest[w.len()..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
            })
        {
            out.push_str(w);
            i += w.len();
            continue;
        }
        let c = rest.chars().next().unwrap_or(' ');
        if c.is_alphabetic() {
            letters += 1;
        }
        out.push(accent(c));
        i += c.len_utf8();
    }
    for _ in 0..(letters * 2).div_ceil(5) {
        out.push('·');
    }
    out.push('⟧');
    out
}

fn accent(c: char) -> char {
    match c {
        'a' => 'á',
        'c' => 'ç',
        'd' => 'ď',
        'e' => 'é',
        'g' => 'ĝ',
        'h' => 'ĥ',
        'i' => 'î',
        'k' => 'ķ',
        'l' => 'ļ',
        'n' => 'ñ',
        'o' => 'ö',
        'r' => 'ŕ',
        's' => 'š',
        't' => 'ţ',
        'u' => 'ü',
        'w' => 'ŵ',
        'y' => 'ý',
        'z' => 'ž',
        'A' => 'Å',
        'C' => 'Ç',
        'E' => 'É',
        'I' => 'Î',
        'N' => 'Ñ',
        'O' => 'Ö',
        'S' => 'Š',
        'U' => 'Ü',
        'Y' => 'Ý',
        'Z' => 'Ž',
        other => other,
    }
}
