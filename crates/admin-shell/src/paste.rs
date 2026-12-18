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

/// How much of a paste the bar shows (review M3): the first lines, each cut at a width, then "+N more lines".
pub const PREVIEW_LINES: usize = 3;
pub const PREVIEW_WIDTH: usize = 80;

/// What the bar shows of a paste: the first [`PREVIEW_LINES`] lines, escaped, and how many more there are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    pub lines: Vec<String>,
    pub more: usize,
}

/// How a character appears in the preview: line breaks, tabs, controls and hidden characters as a visible name in
/// angle brackets; everything else as itself.
pub fn shown(ch: char) -> Option<String> {
    let name = match ch {
        '\n' => "<LF>".to_string(),
        '\r' => "<CR>".to_string(),
        '\t' => "<TAB>".to_string(),
        '\u{1b}' => "<ESC>".to_string(),
        '\u{7f}' => "<DEL>".to_string(),
        c if is_break(c) || is_hidden(c) => format!("<U+{:04X}>", u32::from(c)),
        _ => return None,
    };
    Some(name)
}

/// The paste as the bar shows it (review M3): what will be typed, with every break, tab, control and hidden
/// character made visible, at most [`PREVIEW_LINES`] lines of [`PREVIEW_WIDTH`] characters ("…" marks a cut line).
pub fn preview(text: &str) -> Preview {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut width = 0usize;
    let mut cut = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if is_break(ch) {
            // A line ends with its break, always shown (it is what makes the line run).
            let marker = if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
                "<CR><LF>".to_string()
            } else {
                shown(ch).unwrap_or_default()
            };
            if cut {
                cur.push('…');
            }
            cur.push_str(&marker);
            lines.push(std::mem::take(&mut cur));
            (width, cut) = (0, false);
            continue;
        }
        let piece = shown(ch).unwrap_or_else(|| ch.to_string());
        let n = piece.chars().count();
        if !cut && width + n <= PREVIEW_WIDTH {
            cur.push_str(&piece);
            width += n;
        } else {
            cut = true;
        }
    }
    if !cur.is_empty() || cut {
        if cut {
            cur.push('…');
        }
        lines.push(cur);
    }
    let more = lines.len().saturating_sub(PREVIEW_LINES);
    lines.truncate(PREVIEW_LINES);
    Preview { lines, more }
}

/// The bar's "+N more lines" note, or nothing.
pub fn more_text(more: usize) -> Option<String> {
    match more {
        0 => None,
        1 => Some("+1 more line".into()),
        n => Some(format!("+{n} more lines")),
    }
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

    /// Review M3: the bar shows the pasted text itself, every break and hidden character visible.
    #[test]
    fn the_bar_shows_the_text_escaped() {
        assert_eq!(
            preview("echo PWNED\r\n"),
            Preview {
                lines: vec!["echo PWNED<CR><LF>".into()],
                more: 0
            }
        );
        assert_eq!(
            preview("a\tb\u{1b}[31m\u{200B}c\u{7f}").lines,
            ["a<TAB>b<ESC>[31m<U+200B>c<DEL>"]
        );
        assert_eq!(
            preview("x\u{202E}y\u{2028}z").lines,
            ["x<U+202E>y<U+2028>", "z"]
        );
        assert_eq!(preview("rm -rf /\nls").lines, ["rm -rf /<LF>", "ls"]);
        assert_eq!(preview("a\rb").lines, ["a<CR>", "b"]);
        assert_eq!(preview("привет 世界\n").lines, ["привет 世界<LF>"]);
    }

    /// Review M3: capped at three lines of 80 characters, with "+N more lines".
    #[test]
    fn the_preview_is_capped() {
        let p = preview("1\n2\n3\n4\n5\n");
        assert_eq!(p.lines, ["1<LF>", "2<LF>", "3<LF>"]);
        assert_eq!(p.more, 2);
        assert_eq!(more_text(p.more).as_deref(), Some("+2 more lines"));
        assert_eq!(more_text(1).as_deref(), Some("+1 more line"));
        assert_eq!(more_text(0), None);
        let long = "x".repeat(500) + "\n";
        let p = preview(&long);
        assert_eq!(p.lines.len(), 1);
        assert_eq!(
            p.lines[0].chars().count(),
            PREVIEW_WIDTH + "…<LF>".chars().count()
        );
        assert!(p.lines[0].ends_with("…<LF>"));
        // An escape that doesn't fit isn't split: the line is cut before it.
        let edge = "y".repeat(PREVIEW_WIDTH - 2) + "\u{1b}";
        assert_eq!(
            preview(&edge).lines,
            [format!("{}…", "y".repeat(PREVIEW_WIDTH - 2))]
        );
    }
}
