//! Paste into the administrator shell: the strict rule of PROD and ADMIN (ADR-0015 Amendment 1, review M1). A paste
//! with any line break, a trailing one included, or any hidden character waits for Enter; anything else is typed.
//! The text that was checked is the text that is sent (read from the clipboard once, held while the bar asks).
//! Mouse paste does not exist in this window (the right button copies a selection, nothing else).

/// Line breaks a shell may act on: LF, CR, VT, FF, NEL, LINE SEPARATOR, PARAGRAPH SEPARATOR (the same set as the
/// app's paste guard, `apps/desktop/src/paste_guard.rs`).
pub fn is_break(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// Characters a paste never carries silently: C0/C1 controls except tab/CR/LF, zero-width characters and
/// bidirectional overrides (the app's paste guard set).
pub fn is_hidden(ch: char) -> bool {
    (ch.is_control() && !matches!(ch, '\t' | '\n' | '\r'))
        || matches!(ch, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// What a paste holds, for the decision and the confirmation bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Check {
    /// Line breaks (CR LF counts once).
    pub breaks: usize,
    pub hidden: usize,
}

impl Check {
    pub fn of(text: &str) -> Check {
        let mut c = Check::default();
        let mut after_cr = false;
        for ch in text.chars() {
            if is_hidden(ch) {
                c.hidden += 1;
            }
            if is_break(ch) {
                if !(ch == '\n' && after_cr) {
                    c.breaks += 1;
                }
                after_cr = ch == '\r';
            } else {
                after_cr = false;
            }
        }
        c
    }

    /// The strict rule: any break or hidden character asks first.
    pub fn needs_confirm(self) -> bool {
        self.breaks > 0 || self.hidden > 0
    }

    /// Lines as a reader counts them: breaks at the very end don't start a new line.
    pub fn lines(text: &str) -> usize {
        let trimmed = text.trim_end_matches(is_break);
        if trimmed.is_empty() {
            return usize::from(!text.is_empty());
        }
        1 + Check::of(trimmed).breaks
    }
}

/// The confirmation bar's text (English: the administrator window has no translations in 0.1.4).
pub fn confirm_text(text: &str) -> String {
    let c = Check::of(text);
    let lines = Check::lines(text);
    let mut s = if lines == 1 {
        "ADMIN: paste 1 line that ends in a line break (it would run at once)?".to_string()
    } else {
        format!("ADMIN: paste {lines} lines into the administrator shell?")
    };
    if c.hidden > 0 {
        s.push_str(&format!(
            " It contains {} hidden or control character{}.",
            c.hidden,
            if c.hidden == 1 { "" } else { "s" }
        ));
    }
    s.push_str(" Enter pastes, Esc cancels.");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T2 (ADMIN paste guard): every break character alone at the end of one line asks; plain text doesn't; hidden
    /// and bidi characters ask.
    #[test]
    fn every_break_and_hidden_character_asks() {
        for t in [
            "ls\n",
            "ls\r",
            "ls\r\n",
            "ls\u{0B}",
            "ls\u{0C}",
            "ls\u{85}",
            "ls\u{2028}",
            "ls\u{2029}",
            "a\nb",
        ] {
            assert!(Check::of(t).needs_confirm(), "{t:?}");
        }
        for t in [
            "rm\u{200B}x",
            "a\u{202E}b",
            "\u{1b}[31m",
            "x\u{7f}",
            "\u{FEFF}dir",
        ] {
            assert!(Check::of(t).needs_confirm(), "{t:?}");
        }
        for t in [
            "",
            "dir",
            "Get-Process | Select -First 5",
            "a\tb",
            "привет 世界",
        ] {
            assert!(!Check::of(t).needs_confirm(), "{t:?}");
        }
    }

    #[test]
    fn lines_are_counted_like_a_reader_would() {
        assert_eq!(Check::lines("ls\n"), 1);
        assert_eq!(Check::lines("a\r\nb\r\n"), 2);
        assert_eq!(Check::lines("a\n\nb"), 3);
        assert_eq!(Check::lines("\n\n"), 1);
        assert_eq!(Check::of("a\r\nb").breaks, 1);
    }

    #[test]
    fn the_bar_says_what_would_happen() {
        assert!(confirm_text("del x\n").contains("1 line"));
        assert!(confirm_text("a\nb\nc").contains("3 lines"));
        assert!(confirm_text("a\u{200B}\n").contains("1 hidden or control character."));
        assert!(confirm_text("x\n").starts_with("ADMIN"));
    }
}
