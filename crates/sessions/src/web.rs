//! Web sessions (issue #301, PROTO-008 first step): a saved address opened in an external browser.
//!
//! The address is checked by a real WHATWG parser (the `url` crate) under the rules of review FABLE_WEB_SESSIONS_301
//! M7, at every use: in the editor, at load (the tree) and at every open. What is launched is the parser's
//! serialisation, never the text as typed, and the host shown everywhere (tree, note, launch) is the parser's host.
//! Input the parser would silently repair (a backslash, a tab or newline, a leading or trailing space, an invisible or
//! bidi character, a missing `//`, an empty `@`) is refused instead of being fixed and saved.
//!
//! There is no password here: a web session's login is the session's `user` (or its credential's user name), copied
//! by hand. Copying a password is a later step (review M1–M6).

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The longest address accepted, as typed and as serialised.
pub const MAX_URL_LEN: usize = 2048;

/// Which browser opens the session. Fixed identities only (review M8): no user-typed program path in this step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum WebBrowser {
    /// The system's default browser.
    #[default]
    System,
    Firefox,
    Chrome,
    Edge,
}

impl WebBrowser {
    /// Every choice, in the editor's order.
    pub const ALL: [WebBrowser; 4] = [
        WebBrowser::System,
        WebBrowser::Firefox,
        WebBrowser::Chrome,
        WebBrowser::Edge,
    ];

    /// The value in `sessions.toml`.
    pub fn key(self) -> &'static str {
        match self {
            WebBrowser::System => "system",
            WebBrowser::Firefox => "firefox",
            WebBrowser::Chrome => "chrome",
            WebBrowser::Edge => "edge",
        }
    }

    /// A file value; anything unknown (a newer build's browser, a hand edit) is the system browser, never an error.
    pub fn from_key(s: &str) -> WebBrowser {
        match s.trim().to_ascii_lowercase().as_str() {
            "firefox" => WebBrowser::Firefox,
            "chrome" => WebBrowser::Chrome,
            "edge" => WebBrowser::Edge,
            _ => WebBrowser::System,
        }
    }

    pub fn is_default(&self) -> bool {
        *self == WebBrowser::System
    }
}

impl Serialize for WebBrowser {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for WebBrowser {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<WebBrowser, D::Error> {
        let s = String::deserialize(d)?;
        Ok(WebBrowser::from_key(&s))
    }
}

/// A web session's own settings, the `[session.web]` table, written only when set. Unknown keys (a newer build's)
/// are ignored on read: a file with them is a newer file version anyway and opens read-only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct WebOptions {
    /// The address as typed (checked by [`parse_url`] at every use).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(default, skip_serializing_if = "WebBrowser::is_default")]
    pub browser: WebBrowser,
}

impl WebOptions {
    pub fn is_default(&self) -> bool {
        *self == WebOptions::default()
    }
}

/// Why an address is refused. The desktop app words each one in the language shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlError {
    Empty,
    /// More than [`MAX_URL_LEN`] characters.
    TooLong,
    /// A space, tab or line break anywhere, leading and trailing ones included.
    Whitespace,
    /// A control character.
    Control,
    /// A backslash (the parser would read it as `/`).
    Backslash,
    /// An invisible or bidi character (could make one address look like another).
    Invisible,
    /// Not `http://` or `https://` (`javascript:`, `file:`, `data:`, any other scheme, or no `//`).
    Scheme,
    /// `user:password@` in the address.
    UserInfo,
    /// No host.
    NoHost,
    /// Port 0.
    PortZero,
    /// An IPv6 zone id (`[fe80::1%25en0]`).
    ZoneId,
    /// A host name with a character outside `a-z 0-9 . _ -` after the parser (and IDNA): quotes, `$`, `&`, `;` and
    /// the like are allowed by WHATWG but no device needs them, and other programs' quoting may not expect them
    /// (code review S5).
    HostChars,
    /// Anything else the parser refuses, in its own (English) words.
    Invalid(String),
}

/// A checked web address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebUrl {
    /// The parser's serialisation: what is launched. Always starts with `http://` or `https://`.
    pub url: String,
    /// The parser's host: lower case, punycode for international names, IPv4 normalised (`0x7f.1` → `127.0.0.1`),
    /// IPv6 in brackets.
    pub host: String,
    /// The host in Unicode, only when it differs from `host` (an international name).
    pub unicode_host: Option<String>,
    /// Port written in the address, when it isn't the scheme's default.
    pub port: Option<u16>,
    pub https: bool,
    /// The address has a query string (`?…`): the editor says the address is stored in plain text.
    pub has_query: bool,
    /// The address without its query string and fragment, for lists and notes: a query may hold a token, and
    /// nothing outside the editor shows it (review M7).
    pub shown: String,
}

impl WebUrl {
    /// The host as shown: punycode first, then the Unicode form in parentheses when they differ (a homograph guard).
    pub fn host_label(&self) -> String {
        match &self.unicode_host {
            Some(u) => format!("{} ({u})", self.host),
            None => self.host.clone(),
        }
    }

    /// `HTTP` or `HTTPS`.
    pub fn scheme_label(&self) -> &'static str {
        if self.https { "HTTPS" } else { "HTTP" }
    }
}

/// Invisible and bidi characters that could make an address look like another one (the same set as the remote
/// desktop user-name check, plus the other format characters a browser would drop or reorder).
pub fn invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{17B4}'
            | '\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            // Unicode tag characters: drawn as nothing.
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Checks a web address (review M7) and returns what to show and launch.
pub fn parse_url(text: &str) -> Result<WebUrl, UrlError> {
    if text.is_empty() {
        return Err(UrlError::Empty);
    }
    if text.chars().count() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }
    // Checked on the text as typed, before the parser can strip or rewrite any of it.
    for c in text.chars() {
        if c == '\\' {
            return Err(UrlError::Backslash);
        }
        if c.is_whitespace() {
            return Err(UrlError::Whitespace);
        }
        if c.is_control() {
            return Err(UrlError::Control);
        }
        if invisible(c) {
            return Err(UrlError::Invisible);
        }
    }
    let lower = text.get(..8).unwrap_or(text).to_ascii_lowercase();
    let https = if lower.starts_with("https://") {
        true
    } else if lower.starts_with("http://") {
        false
    } else {
        return Err(UrlError::Scheme);
    };
    let rest = &text[if https { 8 } else { 7 }..];
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err(UrlError::UserInfo);
    }
    if authority.starts_with('[') && authority.contains('%') {
        return Err(UrlError::ZoneId);
    }
    if authority.is_empty() {
        return Err(UrlError::NoHost);
    }
    let parsed = url::Url::parse(text).map_err(|e| match e {
        url::ParseError::EmptyHost => UrlError::NoHost,
        other => UrlError::Invalid(other.to_string()),
    })?;
    // The parser agrees on the scheme (it can't differ after the prefix check; kept as the launch's own guard).
    match (parsed.scheme(), https) {
        ("https", true) | ("http", false) => {}
        _ => return Err(UrlError::Scheme),
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(UrlError::UserInfo);
    }
    let host = match parsed.host() {
        Some(url::Host::Domain(d))
            if !d.is_empty()
                && !d.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
                }) =>
        {
            return Err(UrlError::HostChars);
        }
        Some(url::Host::Domain(d)) if !d.is_empty() => d.to_string(),
        Some(url::Host::Ipv4(a)) => a.to_string(),
        // The serialised form (the launch's), not std's display, which writes a mapped IPv4 differently.
        Some(url::Host::Ipv6(_)) => parsed.host_str().unwrap_or_default().to_string(),
        _ => return Err(UrlError::NoHost),
    };
    if parsed.port() == Some(0) {
        return Err(UrlError::PortZero);
    }
    let url = parsed.to_string();
    if url.chars().count() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(UrlError::Scheme);
    }
    let unicode_host = match parsed.host() {
        Some(url::Host::Domain(d)) if d.split('.').any(|l| l.starts_with("xn--")) => {
            let (u, r) = idna::domain_to_unicode(d);
            (r.is_ok() && u != d).then_some(u)
        }
        _ => None,
    };
    let mut bare = parsed.clone();
    bare.set_query(None);
    bare.set_fragment(None);
    Ok(WebUrl {
        shown: bare.to_string(),
        url,
        host,
        unicode_host,
        port: parsed.port(),
        https,
        has_query: parsed.query().is_some_and(|q| !q.is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> WebUrl {
        parse_url(s).unwrap_or_else(|e| panic!("{s:?} refused: {e:?}"))
    }

    #[test]
    fn accepted_addresses_and_what_is_launched() {
        let cases: &[(&str, &str, &str)] = &[
            ("https://example.com", "https://example.com/", "example.com"),
            (
                "http://192.0.2.10:8080/admin",
                "http://192.0.2.10:8080/admin",
                "192.0.2.10",
            ),
            ("HTTPS://Router.LAN/", "https://router.lan/", "router.lan"),
            (
                "http://localhost:3000",
                "http://localhost:3000/",
                "localhost",
            ),
            // Odd IPv4 forms are shown and launched as the parser normalises them.
            ("http://0x7f.1/", "http://127.0.0.1/", "127.0.0.1"),
            ("http://2130706433/", "http://127.0.0.1/", "127.0.0.1"),
            ("http://127.1/", "http://127.0.0.1/", "127.0.0.1"),
            ("http://[::1]:8443/x", "http://[::1]:8443/x", "[::1]"),
            (
                "https://h.example/a?b=1&c=%20d#frag",
                "https://h.example/a?b=1&c=%20d#frag",
                "h.example",
            ),
            // The default port is dropped by the parser; 65535 is the last one.
            ("https://h.example:443/", "https://h.example/", "h.example"),
            (
                "http://h.example:65535/",
                "http://h.example:65535/",
                "h.example",
            ),
            // Code review S6: pinned parser behaviour.
            ("http://h.example:/", "http://h.example/", "h.example"),
            ("http://%31%32%37.0.0.1/", "http://127.0.0.1/", "127.0.0.1"),
            ("http://1.2.3/", "http://1.2.0.3/", "1.2.0.3"),
            (
                "http://[::ffff:192.0.2.1]/",
                "http://[::ffff:c000:201]/",
                "[::ffff:c000:201]",
            ),
            ("http://h.example./", "http://h.example./", "h.example."),
            (
                "http://\u{FF25}\u{FF38}\u{FF21}\u{FF2D}\u{FF30}\u{FF2C}\u{FF25}.com/",
                "http://example.com/",
                "example.com",
            ),
            (
                "http://under_score.lan/",
                "http://under_score.lan/",
                "under_score.lan",
            ),
        ];
        for (input, launched, host) in cases {
            let u = ok(input);
            assert_eq!(u.url, *launched, "{input}");
            assert_eq!(u.host, *host, "{input}");
            assert!(u.url.starts_with("http://") || u.url.starts_with("https://"));
            // One source: the host shown is the one in what is launched.
            assert!(u.url.contains(u.host.as_str()), "{input}");
        }
        assert!(ok("https://h.example/").https);
        assert!(!ok("http://h.example/").https);
        assert_eq!(ok("http://h.example:8080/").port, Some(8080));
        assert!(ok("https://h/?a=1").has_query);
        assert!(!ok("https://h/?").has_query);
        assert!(!ok("https://h/path").has_query);
        assert_eq!(ok("https://h/p?token=s3cret#x").shown, "https://h/p");
    }

    #[test]
    fn international_hosts_show_punycode_first() {
        let u = ok("https://bücher.example/");
        assert_eq!(u.host, "xn--bcher-kva.example");
        assert_eq!(u.unicode_host.as_deref(), Some("bücher.example"));
        assert_eq!(u.host_label(), "xn--bcher-kva.example (bücher.example)");
        assert_eq!(u.url, "https://xn--bcher-kva.example/");
        // Typed as punycode: the same host, the Unicode form beside it.
        let p = ok("https://xn--bcher-kva.example/");
        assert_eq!(p.host_label(), "xn--bcher-kva.example (bücher.example)");
        // A plain ASCII host has no second form.
        assert_eq!(ok("https://example.com/").host_label(), "example.com");
    }

    #[test]
    fn refused_addresses() {
        let long = format!("https://h.example/{}", "a".repeat(MAX_URL_LEN));
        let cases: &[(&str, UrlError)] = &[
            ("", UrlError::Empty),
            ("javascript:alert(1)", UrlError::Scheme),
            ("file:///etc/passwd", UrlError::Scheme),
            ("data:text/html,hi", UrlError::Scheme),
            ("ftp://h.example/", UrlError::Scheme),
            ("ssh://h.example/", UrlError::Scheme),
            ("h.example", UrlError::Scheme),
            // The parser would add the missing slashes: refused, not repaired.
            ("http:h.example", UrlError::Scheme),
            ("http:/h.example", UrlError::Scheme),
            ("http://user:pw@h.example/", UrlError::UserInfo),
            ("http://user@h.example/", UrlError::UserInfo),
            ("http://@h.example/", UrlError::UserInfo),
            ("http://h.example\\@evil.example/", UrlError::Backslash),
            ("http:\\\\h.example", UrlError::Backslash),
            ("http://h.ex\tample/", UrlError::Whitespace),
            ("http://h.example/\n", UrlError::Whitespace),
            ("http://h.example/\r", UrlError::Whitespace),
            (" http://h.example/", UrlError::Whitespace),
            ("http://h.example/ ", UrlError::Whitespace),
            ("http://h.example/a b", UrlError::Whitespace),
            ("http://h.example/\u{0}", UrlError::Control),
            ("http://h.example/\u{7f}", UrlError::Control),
            ("http://h.example/\u{202E}gpj", UrlError::Invisible),
            ("http://h\u{200B}.example/", UrlError::Invisible),
            ("http://h.example/\u{2066}", UrlError::Invisible),
            ("http://h.example/\u{FEFF}", UrlError::Invisible),
            ("http://h.example:0/", UrlError::PortZero),
            ("http:///path", UrlError::NoHost),
            ("http://", UrlError::NoHost),
            ("http://[fe80::1%25en0]/", UrlError::ZoneId),
            ("http://[fe80::1%en0]/", UrlError::ZoneId),
            // Code review S5: a host name is a-z 0-9 . _ - only, after the parser.
            ("http://a\"b/", UrlError::HostChars),
            ("http://a'b/", UrlError::HostChars),
            ("http://a`b/", UrlError::HostChars),
            ("http://a$b/", UrlError::HostChars),
            ("http://a&b/", UrlError::HostChars),
            ("http://a;b/", UrlError::HostChars),
            ("http://a!b/", UrlError::HostChars),
            ("http://a(b)/", UrlError::HostChars),
            ("http://a*b/", UrlError::HostChars),
            ("http://a,b/", UrlError::HostChars),
            ("http://a=b/", UrlError::HostChars),
            ("http://a{b}/", UrlError::HostChars),
            ("http://a+b/", UrlError::HostChars),
            ("http://a~b/", UrlError::HostChars),
            ("http://%22quoted%22/", UrlError::HostChars),
            // Code review S6.
            ("https:///h.example", UrlError::NoHost),
            ("http://h.example/\u{E0041}", UrlError::Invisible),
            ("http://h.example/\u{A0}", UrlError::Whitespace),
            ("http://h.example/\u{3000}", UrlError::Whitespace),
        ];
        for (input, want) in cases {
            assert_eq!(parse_url(input).as_ref().err(), Some(want), "{input:?}");
        }
        assert_eq!(parse_url(&long), Err(UrlError::TooLong));
        // Above 65535 and other parser refusals.
        assert!(matches!(
            parse_url("http://h.example:65536/"),
            Err(UrlError::Invalid(_))
        ));
        assert!(matches!(
            parse_url("http://h exa/"),
            Err(UrlError::Whitespace)
        ));
        assert!(matches!(
            parse_url("http://[::1/"),
            Err(UrlError::Invalid(_))
        ));
        // A percent-encoded `@` in the host is decoded by the parser into a forbidden host character: refused.
        assert!(matches!(
            parse_url("http://user%40h.example/"),
            Err(UrlError::Invalid(_)) | Err(UrlError::HostChars)
        ));
        // 2048 characters exactly is fine.
        let max = format!("https://h.example/{}", "a".repeat(MAX_URL_LEN - 18));
        assert_eq!(max.chars().count(), MAX_URL_LEN);
        assert!(parse_url(&max).is_ok());
        let over = format!("{max}a");
        assert_eq!(parse_url(&over), Err(UrlError::TooLong));
    }

    /// Whatever is accepted re-parses to the same value and keeps its `http(s)://` prefix (a small exhaustive
    /// stand-in for a property test: every pairing of the pieces below).
    #[test]
    fn accepted_addresses_are_stable() {
        let schemes = ["http://", "https://", "HTTP://"];
        let hosts = [
            "h.example",
            "127.1",
            "[::1]",
            "bücher.example",
            "xn--bcher-kva.example",
            "Router.LAN",
        ];
        let ports = ["", ":1", ":8080", ":443"];
        let tails = ["", "/", "/a/../b", "/%41?x=%26&y='#f", "?q", "#", "/ä"];
        for s in schemes {
            for h in hosts {
                for p in ports {
                    for t in tails {
                        let input = format!("{s}{h}{p}{t}");
                        let Ok(u) = parse_url(&input) else {
                            panic!("{input} refused")
                        };
                        let again = parse_url(&u.url).expect("re-parse");
                        assert_eq!(again.url, u.url, "{input}");
                        assert_eq!(again.host, u.host, "{input}");
                        assert!(u.url.starts_with("http://") || u.url.starts_with("https://"));
                    }
                }
            }
        }
    }

    #[test]
    fn unknown_browser_reads_as_system() {
        #[derive(Deserialize)]
        struct T {
            web: WebOptions,
        }
        let t: T =
            toml::from_str("[web]\nurl = \"https://h/\"\nbrowser = \"opera\"\n").expect("parse");
        assert_eq!(t.web.browser, WebBrowser::System);
        let t: T = toml::from_str("[web]\nbrowser = \"Firefox\"\n").expect("parse");
        assert_eq!(t.web.browser, WebBrowser::Firefox);
        for b in WebBrowser::ALL {
            assert_eq!(WebBrowser::from_key(b.key()), b);
        }
    }
}
