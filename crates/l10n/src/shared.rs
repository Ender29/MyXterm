// Rules shared by the runtime, its build script and `cargo xtask l10n` (included by path in the last two, so the
// three can never disagree on a key, a plural category or a forbidden character). No dependencies, std only.

/// The message key: 64-bit FNV-1a over `ctx \0 one \0 other` (`one` is empty for a message without plural forms).
/// The catalogs carry the same 64 bits as 16 hex digits, and the build recomputes them from `src`, so a key in a
/// catalog is a label that is checked, never trusted (review M3).
pub const fn key(ctx: &str, one: &str, other: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    h = fnv(h, ctx.as_bytes());
    h = fnv(h, &[0]);
    h = fnv(h, one.as_bytes());
    h = fnv(h, &[0]);
    fnv(h, other.as_bytes())
}

const fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    h
}

/// The catalog form of a key.
#[allow(dead_code)]
pub fn key_hex(k: u64) -> String {
    format!("{k:016x}")
}

/// The UI languages, English first, in the order of the runtime's `Lang` (BCP 47 tags as the website uses them).
#[allow(dead_code)]
pub const CODES: [&str; 8] = ["en", "de", "es", "fr", "pt-BR", "ru", "uk", "zh-CN"];

/// The CLDR plural categories a language's whole numbers use: exactly these forms, no more, no fewer, in every plural
/// entry of its catalog (design §5.4; CLDR `plurals.xml`, integer rules only).
#[allow(dead_code)]
pub fn categories(code: &str) -> &'static [&'static str] {
    match code {
        "en" | "de" => &["one", "other"],
        "es" | "fr" | "pt-BR" => &["one", "many", "other"],
        "ru" | "uk" => &["one", "few", "many"],
        "zh-CN" => &["other"],
        _ => &[],
    }
}

/// Words that stay as they are in every language (design §3.3, §7): the plates, product and protocol names. A
/// translation of a message that contains one must contain it too, unchanged; the pseudo-locale leaves them alone.
#[allow(dead_code)]
pub const PROTECTED: [&str; 24] = [
    "PROD",
    "STG",
    "LAB",
    "ADMIN",
    "LOCAL",
    "LEGACY",
    "LAN",
    "TELNET",
    "MyXterm",
    "SSH",
    "SFTP",
    "RDP",
    "VNC",
    "Telnet",
    "mosh",
    "X11",
    "WSL",
    "PowerShell",
    "Bitwarden",
    "1Password",
    "KeePassXC",
    "Commander",
    "SOCKS",
    "OpenSSH",
];

/// A character no translation may contain: control characters (C0, C1, DEL), bidirectional controls and
/// zero-width or invisible characters. They could hide or reorder a host name (design §7 rule 7).
#[allow(dead_code)]
pub const fn bad_char(c: char) -> bool {
    matches!(c,
        '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}'
        | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}'
        | '\u{061c}' | '\u{feff}' | '\u{00ad}' | '\u{180e}')
}

/// The `{name}` placeholders of a template, in order of first use, without repeats. `Err` for a template that is not
/// in the one allowed shape: `{` lower-case identifier `}`, no `{{`, no format specs, no stray brace.
#[allow(dead_code)]
pub fn placeholders(t: &str) -> Result<Vec<&str>, String> {
    let mut out: Vec<&str> = Vec::new();
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'{' => {
                let start = i + 1;
                let Some(len) = t[start..].find('}') else {
                    return Err(format!("unclosed {{ in {t:?}"));
                };
                let name = &t[start..start + len];
                if !ident(name) {
                    return Err(format!("{{{name}}} is not a placeholder name in {t:?}"));
                }
                if !out.contains(&name) {
                    out.push(name);
                }
                i = start + len + 1;
            }
            b'}' => return Err(format!("stray }} in {t:?}")),
            _ => i += 1,
        }
    }
    Ok(out)
}

/// A placeholder name: a lower-case ASCII identifier.
#[allow(dead_code)]
pub const fn ident(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !(b[0].is_ascii_lowercase() || b[0] == b'_') {
        return false;
    }
    let mut i = 1;
    while i < b.len() {
        if !(b[i].is_ascii_lowercase() || b[i].is_ascii_digit() || b[i] == b'_') {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `w` occurs in `t` as a whole word (not inside a longer word: "LAN" is not in "LANGUAGE").
#[allow(dead_code)]
pub fn has_word(t: &str, w: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    t.match_indices(w)
        .any(|(i, _)| !word(t[..i].chars().next_back()) && !word(t[i + w.len()..].chars().next()))
}

/// A translation keeps every protected word of its English (review M8, owner decision 2026-12-17: plates and names
/// that logic depends on stay English in every language). `Err` names the first one missing.
#[allow(dead_code)]
pub fn protected_kept(src: &str, tgt: &str) -> Result<(), String> {
    match PROTECTED
        .iter()
        .find(|w| has_word(src, w) && !has_word(tgt, w))
    {
        Some(w) => Err(format!(
            "the translation drops or changes {w:?}, which stays as it is"
        )),
        None => Ok(()),
    }
}
