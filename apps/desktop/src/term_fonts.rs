//! Settings → Terminal → Font (TERM-126): which installed families are fixed-width, and whether a chosen family is
//! there. The scan is lazy (first open of the picker, never at start-up), runs once per process off the UI thread,
//! and is bounded; its result is kept for the process (review M4).

use myxterm_l10n::tr;
use std::sync::Arc;

/// At most this many family names are measured (a machine with more fonts lists the first ones, A–Z).
pub const SCAN_MAX: usize = 4000;

/// Families offered first on Windows, when installed: tuned for ClearType at small sizes (the Pikabu report).
pub const WINDOWS_SUGGESTED: [&str; 2] = ["Consolas", "Cascadia Mono"]; // l10n: not-ui font family names

/// A name worth measuring: not a hidden system face (`.SF NS` on macOS), not a vertical-text variant (`@MS Gothic`
/// on Windows), not empty or absurdly long.
pub fn is_candidate_name(name: &str) -> bool {
    let n = name.trim();
    !n.is_empty() && n.len() <= 200 && !n.starts_with('.') && !n.starts_with('@')
}

/// Whether advances (in any one unit) describe a fixed-width face: every probe glyph present and as wide as the
/// first, within half a percent. Symbol fonts that map letters to one blank glyph pass the width test, so a face
/// must also have distinct glyphs for the letters (checked by the caller through `distinct`).
pub fn fixed_width(advances: &[Option<f32>], distinct: bool) -> bool {
    let Some(Some(first)) = advances.first().copied() else {
        return false;
    };
    distinct
        && first > 0.0
        && advances
            .iter()
            .all(|a| a.is_some_and(|w| (w - first).abs() <= first * 0.005))
}

/// The characters measured: narrow, wide, a capital, a digit and punctuation.
const PROBE: [char; 6] = ['i', 'm', 'W', '0', '.', 'A'];

/// The installed state of `family` in `ts`: `None` = not installed (GPUI fell back to another face), else whether it
/// is fixed-width. Loads the face into GPUI's font cache (that is what drawing it would do anyway).
pub fn measure(ts: &gpui::TextSystem, family: &str) -> Option<bool> {
    let font = gpui::font(family.to_string());
    let id = ts.resolve_font(&font);
    let loaded = ts.get_font_for_id(id)?;
    if !loaded.family.eq_ignore_ascii_case(family) {
        return None;
    }
    let size = gpui::px(16.0);
    let advances: Vec<Option<f32>> = PROBE
        .iter()
        .map(|&ch| ts.advance(id, size, ch).ok().map(|s| f32::from(s.width)))
        .collect();
    // Distinct letters: a symbol or "blank" face maps them all to one glyph, whose bounds then agree too.
    let bounds = |ch| ts.typographic_bounds(id, size, ch).ok();
    // Linux's text system answers a glyph's advance box for its bounds, the same for every letter of a fixed-width
    // face (RC-0.1.5: no fixed-width family was listed there at all). Real letters then show as a face with an x-height
    // under its cap height; a one-glyph symbol face has neither.
    let (x, cap) = (ts.x_height(id, size), ts.cap_height(id, size));
    let distinct = match (bounds('i'), bounds('W')) {
        (Some(a), Some(b)) => a != b || (x > gpui::px(0.0) && cap > x),
        _ => false,
    };
    Some(fixed_width(&advances, distinct))
}

/// Every installed fixed-width family, sorted A–Z ignoring case, without duplicates. Blocking: run it on a background
/// thread.
pub fn scan(ts: Arc<gpui::TextSystem>) -> Vec<String> {
    let mut names: Vec<String> = ts
        .all_font_names()
        .into_iter()
        .filter(|n| is_candidate_name(n))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names.truncate(SCAN_MAX);
    names
        .into_iter()
        .filter(|n| measure(&ts, n) == Some(true))
        .collect()
}

/// One row of the font picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontRow {
    /// `None` = the bundled face.
    pub family: Option<String>,
    pub label: String,
    /// "Suggested on Windows", "Bundled, default".
    pub detail: Option<&'static str>,
}

/// The picker's rows: the bundled face first, then (on Windows) the suggested ClearType faces that are installed,
/// then every other fixed-width family A–Z. The bundled family itself is not listed twice.
pub fn rows(found: &[String], windows: bool) -> Vec<FontRow> {
    let bundled = crate::theme::MONO_FONT;
    let mut out = vec![FontRow {
        family: None,
        label: bundled.to_string(),
        detail: Some(tr!("Bundled, default")),
    }];
    let has = |f: &str| found.iter().any(|n| n.eq_ignore_ascii_case(f));
    let suggested: Vec<&str> = if windows {
        WINDOWS_SUGGESTED
            .iter()
            .copied()
            .filter(|f| has(f))
            .collect()
    } else {
        Vec::new()
    };
    for f in &suggested {
        out.push(FontRow {
            family: Some(f.to_string()),
            label: f.to_string(),
            detail: Some(tr!("Suggested on Windows")),
        });
    }
    for f in found {
        if f.eq_ignore_ascii_case(bundled) || suggested.iter().any(|s| s.eq_ignore_ascii_case(f)) {
            continue;
        }
        out.push(FontRow {
            family: Some(f.clone()),
            label: f.clone(),
            detail: None,
        });
    }
    out
}

/// What the Font row says under the control about the stored family, if anything.
pub fn note(family: Option<&str>, state: Option<Option<bool>>) -> Option<String> {
    let family = family?;
    match state? {
        None => Some(tr!(
            "{family} isn’t installed on this computer; using {fallback}.",
            family = family,
            fallback = crate::theme::MONO_FONT
        )),
        Some(false) => Some(tr!(
            "{family} isn’t a fixed-width font; spacing may look uneven.",
            family = family
        )),
        Some(true) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_and_vertical_faces_are_skipped() {
        assert!(is_candidate_name("Consolas"));
        assert!(is_candidate_name("DejaVu Sans Mono"));
        assert!(!is_candidate_name(".SF NS Mono"));
        assert!(!is_candidate_name("@MS Gothic"));
        assert!(!is_candidate_name("  "));
        assert!(!is_candidate_name(&"x".repeat(201)));
    }

    #[test]
    fn fixed_width_needs_every_glyph_equally_wide_and_distinct_letters() {
        let mono = [
            Some(9.6),
            Some(9.6),
            Some(9.6),
            Some(9.6),
            Some(9.6),
            Some(9.6),
        ];
        assert!(fixed_width(&mono, true));
        assert!(!fixed_width(&mono, false), "one glyph for every letter");
        let prop = [
            Some(3.5),
            Some(13.3),
            Some(14.0),
            Some(8.9),
            Some(4.0),
            Some(10.7),
        ];
        assert!(!fixed_width(&prop, true));
        let missing = [Some(9.6), None, Some(9.6), Some(9.6), Some(9.6), Some(9.6)];
        assert!(!fixed_width(&missing, true));
        assert!(!fixed_width(&[], true));
        // Rounding noise in a real fixed-width face is tolerated.
        let noisy = [
            Some(9.6),
            Some(9.62),
            Some(9.59),
            Some(9.6),
            Some(9.6),
            Some(9.6),
        ];
        assert!(fixed_width(&noisy, true));
    }

    #[test]
    fn rows_put_the_bundled_face_first_then_windows_suggestions() {
        let found: Vec<String> = ["Cascadia Mono", "Consolas", "Courier New", "JetBrains Mono"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let r = rows(&found, true);
        let labels: Vec<&str> = r.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            ["JetBrains Mono", "Consolas", "Cascadia Mono", "Courier New"]
        );
        assert_eq!(r[0].family, None);
        assert_eq!(r[1].detail, Some("Suggested on Windows"));
        // Elsewhere, or when they aren't installed, nothing is suggested.
        let r = rows(&found, false);
        assert!(r.iter().all(|r| r.detail != Some("Suggested on Windows")));
        let r = rows(&["Lucida Console".to_string()], true);
        assert_eq!(r.len(), 2);
        // No fonts found besides the bundled one: just the bundled row.
        assert_eq!(rows(&[], true).len(), 1);
    }

    #[test]
    fn the_row_note_names_a_missing_or_proportional_font() {
        assert_eq!(note(None, Some(None)), None);
        assert_eq!(note(Some("Consolas"), None), None, "not measured yet");
        assert_eq!(note(Some("Consolas"), Some(Some(true))), None);
        assert!(
            note(Some("Consolas"), Some(None))
                .unwrap()
                .contains("isn\u{2019}t installed")
        );
        assert!(
            note(Some("Arial"), Some(Some(false)))
                .unwrap()
                .contains("fixed-width")
        );
    }
}
