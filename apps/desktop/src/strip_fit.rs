//! What a terminal pane's identity strip shows at a given width (UI translations, APP-111 review M6; UI_SPEC §5).
//!
//! Every width here is the width of the string actually shown, shaped by the text system in its font and size: no
//! English pixel constants, no characters times an average (Cyrillic, Han, combining marks and font fallback all
//! change the advance). Widths are logical px: the interface size is applied by the platform decorator below GPUI
//! (`myxterm-ui-scale`), so it scales every width and the pane together and a fit decided here holds at 100 % and 200 %.
//!
//! **The order things give way**, narrowest last:
//!
//! 1. Never: the environment plate (PROD, STG, a label), LOCAL / ADMIN / TELNET / LEGACY / LAN and the connection
//!    kind. A pane too narrow for even these clips its right end, never them.
//! 2. The engine detail ("built-in SSH (verified)") shrinks with an ellipsis before anything else (BUG-081).
//! 3. The pane buttons (split, close) go.
//! 4. The note (PROD paste or Ctrl+C/V note) takes its short form: the reason on one line, the key on the next.
//! 5. The "Send saved password" and "Send BREAK" buttons go (their shortcuts still work).
//! 6. The LOG plate (and a failed log's buttons) goes.
//! 7. The EXITED / DISCONNECTED plate goes.
//! 8. The note keeps only its key ("use Ctrl+Shift+V"); the whole note stays on hover.
//! 9. The host text (who and where) is cut with an ellipsis, so no plate after it is pushed out of the pane (B45: an
//!    ADMIN strip at 150 % interface size). The shell or host goes before the account an ADMIN shell runs as; the
//!    whole text is on hover.
//! 10. The note's key goes when the plates and the least of the host text ([`MIN_HOST`]) leave it no room (a strip
//!     with PROD, LEGACY and LAN in a 700 px pane at 200 %): who and where outranks a hint.
//!
//! A note's text is never cut with an ellipsis: it shows whole in one of its forms, or not at all. A longer
//! translation can push out a convenience item; it can never push out or cut a plate.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use crate::theme::{self, size};

/// A face of the strip's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Face {
    Ui,
    Semibold,
    Bold,
    Mono,
}

/// Something that knows how wide a string is.
pub(crate) trait Measure {
    /// The width of `text` on one line, in logical px, as the layout will place it.
    fn width(&mut self, text: &str, face: Face, size: f32) -> f32;
}

/// Measures with the window's text system. Shaped widths are kept (the language is fixed per process), keyed by a
/// hash of text, face and size: a frame that shapes nothing new allocates nothing here.
pub(crate) struct Shaper<'a> {
    pub window: &'a gpui::Window,
}

thread_local! {
    static WIDTHS: RefCell<HashMap<u64, f32>> = RefCell::new(HashMap::new());
}

/// Shaped widths kept at most (a strip has a dozen strings; hosts and labels vary per pane).
const MAX_KEPT: usize = 2048;

pub(crate) fn font(face: Face) -> gpui::Font {
    match face {
        Face::Mono => gpui::font(theme::MONO_FONT),
        Face::Ui => gpui::font(theme::UI_FONT),
        Face::Semibold => gpui::Font {
            weight: gpui::FontWeight::SEMIBOLD,
            ..gpui::font(theme::UI_FONT)
        },
        Face::Bold => gpui::Font {
            weight: gpui::FontWeight::BOLD,
            ..gpui::font(theme::UI_FONT)
        },
    }
}

impl Measure for Shaper<'_> {
    fn width(&mut self, text: &str, face: Face, size: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (text, face, size.to_bits()).hash(&mut h);
        let key = h.finish();
        if let Some(w) = WIDTHS.with(|c| c.borrow().get(&key).copied()) {
            return w;
        }
        let run = gpui::TextRun {
            len: text.len(),
            font: font(face),
            color: gpui::Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = self.window.text_system().shape_line(
            text.to_string().into(),
            gpui::px(size),
            &[run],
            None,
        );
        let w = f32::from(line.width);
        WIDTHS.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= MAX_KEPT {
                c.clear();
            }
            c.insert(key, w);
        });
        w
    }
}

// ---------- What the strip is made of ----------

/// The strip row's gap between items, its side padding and the keyboard-focus slot at its right end.
pub(crate) const GAP: f32 = 8.0;
const PADDING: f32 = 16.0;
const FOCUS_SLOT: f32 = 14.0;
/// A plate: 5 px each side, and a 2 px border when it is outlined (no tints: high contrast).
const PLATE_PAD: f32 = 10.0;
const PLATE_BORDER: f32 = 4.0;
/// A strip button: 8 px each side and a 1 px border.
const BUTTON_PAD: f32 = 16.0 + 2.0;
/// The icon in the BREAK and saved-password buttons, and their inner gap.
const BUTTON_ICON: f32 = 11.0;
const BUTTON_GAP: f32 = 4.0;
/// The split and close buttons with their gaps (three 20 px buttons).
pub(crate) const PANE_BUTTONS: f32 = 3.0 * 20.0 + 2.0 * 2.0 + GAP;

/// The least of the host text kept when it is cut (about three characters and the ellipsis): below that, the account
/// of an ADMIN shell gives way too.
pub(crate) const MIN_HOST: f32 = 28.0;

/// A note's text size, and what wrapping at a word break can leave unused on the first of its two lines.
pub(crate) const NOTE_TEXT: f32 = 11.0;
pub(crate) const NOTE_WRAP_SLACK: f32 = 48.0;
/// Text size of the strip's buttons.
const BUTTON_TEXT: f32 = 11.0;

/// The words on the strip besides the host, as drawn (the render takes them from here, so what is measured is what
/// is shown). The strip is a space-limited safety surface (review M7): a draft shows English, only a reviewed
/// translation shows. LOG and LOG FAILED are plates and stay English in every language (owner decision 2026-12-17).
pub(crate) mod words {
    use myxterm_l10n::tr;

    pub(crate) fn log() -> &'static str {
        "LOG" // l10n: not-ui a plate: English in every language
    }
    pub(crate) fn log_failed() -> &'static str {
        "LOG FAILED" // l10n: not-ui a plate: English in every language
    }
    pub(crate) fn input_locked() -> &'static str {
        tr!(
            safety,
            ctx = "identity strip, after LOG FAILED",
            "input locked"
        )
    }
    pub(crate) fn retry() -> &'static str {
        tr!(
            safety,
            ctx = "identity strip: try the session log again",
            "Retry"
        )
    }
    pub(crate) fn stop_logging() -> &'static str {
        tr!(safety, ctx = "identity strip", "Stop logging")
    }
    pub(crate) fn send_break() -> &'static str {
        tr!(
            safety,
            ctx = "identity strip: serial BREAK signal (keep BREAK)",
            "Send BREAK"
        )
    }
    pub(crate) fn unencrypted() -> &'static str {
        tr!(
            safety,
            ctx = "identity strip: a saved password sent over telnet or serial",
            "unencrypted"
        )
    }
    pub(crate) fn send_saved(label: &str) -> String {
        tr!(
            safety,
            ctx = "identity strip",
            "Send saved password \u{201c}{label}\u{201d}",
            label = label
        )
    }
}

/// What a strip shows, as strings.
#[derive(Clone, Debug, Default)]
pub(crate) struct Parts<'a> {
    /// The environment plate's label (`PROD`, `STG`, a custom label).
    pub env: Option<&'a str>,
    pub local: bool,
    pub admin: bool,
    /// Who and where, in the terminal font.
    pub text: &'a str,
    /// The account an ADMIN shell runs as ("  ·  as PC\user"), drawn right after the text and cut after it.
    pub account: Option<&'a str>,
    /// The connection kind as plain text ("SSH", "MOSH", "SERIAL").
    pub kind: Option<&'a str>,
    /// TELNET: the plate, a dot and its warning word.
    pub telnet: bool,
    pub legacy: Option<&'a str>,
    pub lan: Option<&'a str>,
    /// EXITED / DISCONNECTED.
    pub state: Option<&'a str>,
    /// `Some(failed, input locked)` while logging.
    pub log: Option<(bool, bool)>,
    /// The note: its whole text as drawn, its short form, and the part never cut (the key).
    pub note: Option<NoteText<'a>>,
    /// The BREAK button's key text (serial, live).
    pub serial: Option<&'a str>,
    /// The saved-password button: the credential's label and the key text.
    pub saved: Option<(&'a str, &'a str)>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct NoteText<'a> {
    pub long: &'a str,
    pub short: Option<&'a str>,
    pub key: &'a str,
}

/// The widths of a strip's parts. `base` is what never goes: padding, plates, host, kind, the spacer and the focus
/// slot, with their gaps; the host text in it (`text`, the account included) is cut last. Each optional width
/// includes its gap.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Widths {
    pub base: f32,
    /// The host text whole, the account included (part of `base`).
    pub text: f32,
    /// The account of an ADMIN shell (part of `text`); 0 without one.
    pub account: f32,
    pub state: f32,
    pub log: f32,
    pub serial: f32,
    pub saved: f32,
    pub note: Option<NoteWidths>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NoteWidths {
    /// The whole note on one line.
    pub long: f32,
    pub short: Option<f32>,
    /// The part never cut; 0 for a note without one.
    pub key: f32,
}

/// A plate's width; `filled` as `workspace::plate` draws it (an outline only when not filled and without tints).
fn plate(m: &mut impl Measure, label: &str, face: Face, filled: bool) -> f32 {
    let border = if !filled && !theme::tints() {
        PLATE_BORDER
    } else {
        0.0
    };
    m.width(label, face, size::TAG) + PLATE_PAD + border
}

fn button(m: &mut impl Measure, label: &str) -> f32 {
    m.width(label, Face::Ui, BUTTON_TEXT) + BUTTON_PAD
}

/// Measures every part of a strip.
pub(crate) fn measure(m: &mut impl Measure, p: &Parts<'_>) -> Widths {
    // Padding, the focus slot, the spacer before the note (no width, one gap) and the host text.
    let account = p
        .account
        .map_or(0.0, |a| m.width(a, Face::Mono, size::UI_SECONDARY));
    let text = m.width(p.text, Face::Mono, size::UI_SECONDARY) + account;
    let mut base = PADDING + FOCUS_SLOT + GAP + text + GAP;
    let mut item = |w: f32| base += w + GAP;
    if let Some(env) = p.env {
        item(plate(m, env, Face::Semibold, true));
    }
    if p.local {
        item(plate(m, "LOCAL", Face::Semibold, false));
    }
    if p.admin {
        item(plate(m, crate::admin::TAG, Face::Bold, true));
    }
    if let Some(k) = p.kind {
        item(m.width(k, Face::Ui, 12.0));
    }
    if p.telnet {
        item(plate(m, "TELNET", Face::Semibold, true));
        item(m.width("\u{b7}", Face::Ui, size::UI_SECONDARY));
        item(m.width(words::unencrypted(), Face::Semibold, size::UI_SECONDARY));
    }
    if let Some(l) = p.legacy {
        item(plate(m, l, Face::Semibold, true));
    }
    if let Some(l) = p.lan {
        item(plate(m, l, Face::Semibold, true));
    }
    let state = p
        .state
        .map_or(0.0, |s| plate(m, s, Face::Semibold, false) + GAP);
    let log = match p.log {
        None => 0.0,
        Some((false, _)) => plate(m, words::log(), Face::Semibold, false) + GAP,
        Some((true, locked)) => {
            let mut w = plate(m, words::log_failed(), Face::Semibold, true)
                + GAP
                + button(m, words::retry())
                + GAP
                + button(m, words::stop_logging())
                + GAP;
            if locked {
                w += m.width(words::input_locked(), Face::Semibold, size::UI_SECONDARY) + GAP;
            }
            w
        }
    };
    let serial = p.serial.map_or(0.0, |key| {
        BUTTON_PAD
            + BUTTON_ICON
            + BUTTON_GAP
            + m.width(words::send_break(), Face::Ui, BUTTON_TEXT)
            + BUTTON_GAP
            + m.width(key, Face::Ui, BUTTON_TEXT)
            + GAP
    });
    let saved = p.saved.map_or(0.0, |(label, key)| {
        BUTTON_PAD
            + BUTTON_ICON
            + BUTTON_GAP
            + m.width(&words::send_saved(label), Face::Ui, BUTTON_TEXT)
            + BUTTON_GAP
            + m.width(words::unencrypted(), Face::Ui, BUTTON_TEXT)
            + BUTTON_GAP
            + m.width(key, Face::Ui, BUTTON_TEXT)
            + GAP
    });
    let note = p.note.map(|n| NoteWidths {
        long: m.width(n.long, Face::Ui, NOTE_TEXT),
        short: n.short.map(|s| m.width(s, Face::Ui, NOTE_TEXT)),
        key: m.width(n.key, Face::Ui, NOTE_TEXT),
    });
    Widths {
        base,
        text,
        account,
        state,
        log,
        serial,
        saved,
        note,
    }
}

// ---------- The fit ----------

/// How the note is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoteForm {
    /// The whole note, on one line or wrapped onto two inside the strip.
    Long,
    /// The short form on the first line, the key on the second.
    Short,
    /// The key alone.
    Key,
    /// Not drawn: the plates and the least of the host text leave no room for the key.
    Hidden,
}

/// How the host text is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextForm {
    /// Whole, never shrunk.
    Whole,
    /// The shell or host cut with an ellipsis; the account (if any) whole.
    Cut,
    /// The account cut too (the shell or host first).
    CutAll,
}

/// What a strip shows at a width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fit {
    pub buttons: bool,
    pub saved: bool,
    pub serial: bool,
    pub log: bool,
    pub state: bool,
    pub note: NoteForm,
    pub text: TextForm,
}

impl Fit {
    const ALL: Fit = Fit {
        buttons: true,
        saved: true,
        serial: true,
        log: true,
        state: true,
        note: NoteForm::Long,
        text: TextForm::Whole,
    };

    /// What the chosen parts take; a cut host text counts nothing (it takes what is left, [`Fit::text_room`]).
    fn used(&self, w: &Widths) -> f32 {
        let on = |b: bool, x: f32| if b { x } else { 0.0 };
        w.base - on(self.text != TextForm::Whole, w.text)
            + on(self.buttons, PANE_BUTTONS)
            + on(self.saved, w.saved)
            + on(self.serial, w.serial)
            + on(self.log, w.log)
            + on(self.state, w.state)
    }

    /// Whether everything chosen fits in `width`, the note in its form.
    fn fits(&self, width: f32, w: &Widths) -> bool {
        let used = self.used(w);
        let Some(n) = w.note else {
            return used <= width;
        };
        // The note is one more item (one more gap) and takes the room left.
        let room = width - used - GAP;
        match self.note {
            NoteForm::Long => n.long <= room || n.long + NOTE_WRAP_SLACK <= 2.0 * room,
            NoteForm::Short => n.short.is_some_and(|s| s.max(n.key) <= room),
            NoteForm::Key => n.key <= room,
            NoteForm::Hidden => used <= width,
        }
    }

    /// The width the host text is drawn in at `width`: whole, or what the plates, the kind and the note leave it.
    pub(crate) fn text_room(&self, width: f32, w: &Widths) -> f32 {
        if self.text == TextForm::Whole {
            return w.text;
        }
        let note = w.note.map_or(0.0, |n| match self.note {
            NoteForm::Long => GAP + n.long,
            NoteForm::Short => GAP + n.short.unwrap_or(n.long).max(n.key),
            NoteForm::Key => GAP + n.key,
            NoteForm::Hidden => 0.0,
        });
        (width - self.used(w) - note).clamp(0.0, w.text)
    }
}

/// The steps of the order in the module notes, from everything shown to the least.
fn steps(w: &Widths) -> impl Iterator<Item = Fit> + '_ {
    let short = w.note.is_some_and(|n| n.short.is_some());
    let key = w.note.is_some_and(|n| n.key > 0.0);
    let mut f = Fit::ALL;
    let mut out = vec![f];
    let mut step = |f: &mut Fit, change: fn(&mut Fit)| {
        change(f);
        out.push(*f);
    };
    step(&mut f, |f| f.buttons = false);
    if short {
        step(&mut f, |f| f.note = NoteForm::Short);
    }
    step(&mut f, |f| f.saved = false);
    step(&mut f, |f| f.serial = false);
    step(&mut f, |f| f.log = false);
    step(&mut f, |f| f.state = false);
    if key {
        step(&mut f, |f| f.note = NoteForm::Key);
    }
    step(&mut f, |f| f.text = TextForm::Cut);
    out.into_iter()
}

/// What the strip shows at `width`: the first step of the order that fits, else the last (the plates, the kind and
/// the note's key whole, the host text cut with an ellipsis in what they leave; a pane narrower than the plates
/// clips its right end).
pub(crate) fn fit(width: f32, w: &Widths) -> Fit {
    let mut last = Fit::ALL;
    for f in steps(w) {
        if f.text == TextForm::Whole && f.fits(width, w) {
            return f;
        }
        last = f;
    }
    // The host text is cut. The note's key goes rather than leave the host less than its least.
    if w.note.is_some() && last.text_room(width, w) < MIN_HOST.min(w.text) {
        last.note = NoteForm::Hidden;
    }
    // The account stays whole while the shell or host keeps its least beside it.
    if w.account > 0.0 && last.text_room(width, w) < w.account + MIN_HOST {
        last.text = TextForm::CutAll;
    }
    last
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A fixed-advance face, for tests of the order (not of any language): `per` px per character at 12 px.
    pub(crate) struct Fixed;

    impl Measure for Fixed {
        fn width(&mut self, text: &str, face: Face, size: f32) -> f32 {
            let per = match face {
                Face::Mono => 0.6,
                Face::Ui => 0.56,
                Face::Semibold | Face::Bold => 0.6,
            };
            (text.chars().count() as f32 * per * size).ceil() + 1.0
        }
    }

    fn prod_ssh<'a>(host: &'a str, note: Option<NoteText<'a>>) -> Parts<'a> {
        Parts {
            env: Some("PROD"),
            text: host,
            kind: Some("SSH"),
            note,
            ..Parts::default()
        }
    }

    const NOTE: NoteText<'static> = NoteText {
        long: "Mouse paste is off in PROD sessions: use\u{a0}Ctrl+Shift+V",
        short: Some("Mouse paste off in PROD:"),
        key: "use Ctrl+Shift+V",
    };

    #[test]
    fn the_order_gives_way_from_the_buttons_to_the_note_key_and_the_host() {
        let w = measure(
            &mut Fixed,
            &Parts {
                state: None,
                log: Some((true, true)),
                saved: Some(("ops", "Ctrl+Shift+F8")),
                ..prod_ssh("ops@db-01", Some(NOTE))
            },
        );
        let mut seen = Vec::new();
        for width in (100..2400).rev() {
            let f = fit(width as f32, &w);
            if seen.last() != Some(&f) {
                seen.push(f);
            }
        }
        let forms: Vec<(bool, NoteForm, bool, bool, TextForm)> = seen
            .iter()
            .map(|f| (f.buttons, f.note, f.saved, f.log, f.text))
            .collect();
        assert_eq!(
            forms,
            [
                (true, NoteForm::Long, true, true, TextForm::Whole),
                (false, NoteForm::Long, true, true, TextForm::Whole),
                (false, NoteForm::Short, true, true, TextForm::Whole),
                (false, NoteForm::Short, false, true, TextForm::Whole),
                (false, NoteForm::Short, false, false, TextForm::Whole),
                (false, NoteForm::Key, false, false, TextForm::Whole),
                (false, NoteForm::Key, false, false, TextForm::Cut),
                (false, NoteForm::Hidden, false, false, TextForm::Cut),
            ]
        );
    }

    /// B45: the host text is the last to give way, cut with an ellipsis in what the plates, the kind and the note's
    /// key leave it, so a plate after it is never pushed out; an ADMIN shell's account goes after the shell or host.
    #[test]
    fn the_host_text_is_cut_last_and_the_account_after_the_shell() {
        let p = Parts {
            local: true,
            admin: true,
            text: "powershell on this PC",
            account: Some("  \u{b7}  as WIN10-1809\\Administrator"),
            ..Parts::default()
        };
        let w = measure(&mut Fixed, &p);
        assert!(w.account > 0.0 && w.text > w.account);
        let whole = (100..2000)
            .map(|x| x as f32)
            .find(|x| fit(*x, &w).text == TextForm::Whole)
            .expect("whole somewhere");
        // Just narrower: everything else has gone already, and the text takes all that is left.
        let f = fit(whole - 1.0, &w);
        assert_eq!(f.text, TextForm::Cut);
        assert!(!f.buttons);
        let room = f.text_room(whole - 1.0, &w);
        assert!(room < w.text && room >= w.text - 1.5, "{room}");
        // Narrower still: the account is cut too once the shell keeps less than its least beside it.
        let plates = w.base - w.text;
        assert_eq!(
            fit(plates + w.account + MIN_HOST + 1.0, &w).text,
            TextForm::Cut
        );
        assert_eq!(
            fit(plates + w.account + MIN_HOST - 1.0, &w).text,
            TextForm::CutAll
        );
        // A plate after the text (LEGACY, LAN, a telnet warning) is counted in what never goes: the text makes room.
        let legacy = measure(
            &mut Fixed,
            &Parts {
                env: Some("PROD"),
                text: "admin@fw-edge-01.dc2.example.net",
                kind: Some("SSH"),
                legacy: Some("LEGACY IN USE"),
                lan: Some("LAN :8080"),
                ..Parts::default()
            },
        );
        let x = legacy.base - legacy.text + 40.0;
        let f = fit(x, &legacy);
        assert_eq!(f.text, TextForm::Cut);
        assert!((f.text_room(x, &legacy) - 40.0).abs() < 0.01);
    }

    #[test]
    fn without_a_note_only_what_does_not_fit_goes() {
        let w = measure(&mut Fixed, &prod_ssh("ops@db-01", None));
        assert_eq!(fit(2000.0, &w), Fit::ALL);
        let f = fit(w.base + 1.0, &w);
        assert!(!f.buttons && f.note == NoteForm::Long);
        // Narrower than plate and host: nothing more to give; they are drawn and clipped, never dropped.
        assert_eq!(fit(10.0, &w), fit(w.base - 1.0, &w));
    }

    /// Measures with the platform's own text system: real fonts (the app's JetBrains Mono added as the app adds it),
    /// real shaping and fallback. Widths at `scale` × the size, in logical px (what the interface size does).
    #[cfg(target_os = "macos")]
    struct Real {
        ts: std::sync::Arc<dyn gpui::PlatformTextSystem>,
        ids: HashMap<Face, gpui::FontId>,
        scale: f32,
    }

    #[cfg(target_os = "macos")]
    impl Measure for Real {
        fn width(&mut self, text: &str, face: Face, size: f32) -> f32 {
            let ts = &self.ts;
            let id = *self
                .ids
                .entry(face)
                .or_insert_with(|| ts.font_id(&font(face)).expect("the font resolves"));
            let line = self.ts.layout_line(
                text,
                gpui::px(size * self.scale),
                &[gpui::FontRun {
                    len: text.len(),
                    font_id: id,
                }],
            );
            f32::from(line.width) / self.scale
        }
    }

    /// The pane width a strip needs to show its note whole in some form other than the key alone.
    #[cfg(target_os = "macos")]
    fn needs(m: &mut Real, p: &Parts<'_>) -> f32 {
        let w = measure(m, p);
        (100..4000)
            .map(|w| w as f32)
            .find(|x| !matches!(fit(*x, &w).note, NoteForm::Key | NoteForm::Hidden))
            .expect("fits somewhere")
    }

    /// B45 (QA, Windows 10 at 1024 × 768): the pane a 1024 px window leaves the terminal, in OS px.
    #[cfg(target_os = "macos")]
    const NARROW_PANE: f32 = 700.0;

    /// B45: every strip kind (an ADMIN shell with its account; PROD SSH with LEGACY, LAN and the paste note; PROD
    /// Telnet with its saved-password button; a PROD serial console with BREAK, a failed log and the Ctrl+C/V note), in
    /// every shipped language and the pseudo-locale, in a [`NARROW_PANE`] at 100 %, 125 %, 150 % and 200 % interface
    /// size, shaped by the platform's real text system: every plate and the kind stay whole, the host text keeps at least
    /// [`MIN_HOST`] and the note, in the form chosen, fits beside them (its key at least, up to 125 %). An ADMIN shell's account stays whole too up to 125 % in
    /// every language and up to 150 % in English (longer translations of "as" cut it there; it is whole on hover).
    #[cfg(target_os = "macos")]
    #[test]
    fn every_plate_stays_whole_in_a_narrow_pane_at_every_interface_size() {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_apple::AppleTextSystem::new());
        ts.add_fonts(crate::assets::fonts())
            .expect("the app's fonts");
        let mut langs: Vec<myxterm_l10n::Lang> = myxterm_l10n::Lang::SHIPPED.to_vec();
        langs.push(myxterm_l10n::Lang::Pseudo);
        let mut least = (f32::MAX, String::new());
        let mut hidden = Vec::new();
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let width = NARROW_PANE / scale;
            let mut m = Real {
                ts: ts.clone(),
                ids: HashMap::new(),
                scale,
            };
            for lang in &langs {
                // As the strip of an elevated PowerShell on Windows shows it (the strip's words are drawn in the
                // pane's language; the account is the longest a Windows 10 QA box showed).
                let (paste, ctrl, local_text, account) = myxterm_l10n::with_lang(*lang, || {
                    myxterm_l10n::modal(|| {
                        (
                            crate::terminal_view::prod_paste_note(false),
                            crate::terminal_view::prod_ctrl_note(true),
                            format!(
                                "powershell on {}",
                                myxterm_l10n::tr!(ctx = "this machine", "this PC")
                            ),
                            crate::terminal_view::admin_account("WIN10-1809\\Administrator"),
                        )
                    })
                    .text
                });
                let (paste_long, ctrl_long) = (paste.display(), ctrl.display());
                let paste_note = Some(NoteText {
                    long: &paste_long,
                    short: paste.short.as_deref(),
                    key: paste.parts().1,
                });
                let ctrl_note = Some(NoteText {
                    long: &ctrl_long,
                    short: ctrl.short.as_deref(),
                    key: ctrl.parts().1,
                });
                for (kind, p) in [
                    (
                        "admin",
                        Parts {
                            local: true,
                            admin: true,
                            text: &local_text,
                            account: Some(&account),
                            ..Parts::default()
                        },
                    ),
                    (
                        "ssh",
                        Parts {
                            env: Some("PROD"),
                            text: "admin@fw-edge-01.dc2.example.net  \u{b7}  via bastion-01.dc2",
                            kind: Some("SSH"),
                            legacy: Some("LEGACY IN USE"),
                            lan: Some("LAN :8080"),
                            note: paste_note,
                            ..Parts::default()
                        },
                    ),
                    (
                        "telnet",
                        Parts {
                            env: Some("PROD"),
                            text: "core-sw-01.dc2.example.net:2323",
                            telnet: true,
                            saved: Some(("console", "Ctrl+Shift+F8")),
                            note: paste_note,
                            ..Parts::default()
                        },
                    ),
                    (
                        "serial",
                        Parts {
                            env: Some("PROD"),
                            text: "/dev/ttyUSB0  9600 8N1",
                            kind: Some("SERIAL"),
                            serial: Some("Ctrl+Shift+F9"),
                            saved: Some(("console", "Ctrl+Shift+F8")),
                            log: Some((true, true)),
                            state: None,
                            note: ctrl_note,
                            ..Parts::default()
                        },
                    ),
                ] {
                    let w = measure(&mut m, &p);
                    let f = fit(width, &w);
                    let room = f.text_room(width, &w);
                    let what = format!("{lang:?} {kind} {scale}x in {width} px: {f:?}");
                    // Every plate and the kind are whole: what never goes fits beside the least of the host, and the
                    // note (in the form chosen) beside them, so nothing is clipped at the right end.
                    assert!(w.base - w.text + MIN_HOST <= width, "{what}: the plates");
                    assert!(
                        room >= MIN_HOST.min(w.text),
                        "{what}: the host keeps {room} px"
                    );
                    assert!(
                        w.note.is_none()
                            || matches!(f.note, NoteForm::Key | NoteForm::Hidden)
                            || f.text == TextForm::Whole,
                        "{what}: the host is cut only after the note is down to its key"
                    );
                    // Up to 125 % the note keeps at least its key on every strip (at 150 % and 200 % a strip loaded
                    // with PROD, LEGACY and LAN can leave it no room: the host comes first).
                    if scale <= 1.25 {
                        assert_ne!(f.note, NoteForm::Hidden, "{what}: the note's key");
                    }
                    if f.note == NoteForm::Hidden {
                        hidden.push(what.clone());
                    }
                    if kind == "admin"
                        && (scale <= 1.25 || *lang == myxterm_l10n::Lang::En && scale <= 1.5)
                    {
                        assert_ne!(f.text, TextForm::CutAll, "{what}: the account stays whole");
                    }
                    if room < least.0 {
                        least = (room, what);
                    }
                }
            }
        }
        eprintln!("least host room: {} px for {}", least.0, least.1);
        eprintln!(
            "the note's key gives way in {} strips: {hidden:#?}",
            hidden.len()
        );
    }

    /// The pane width in which every language's PROD note must show whole (long, or short over its key), for each
    /// strip that can carry one. APP-111 review M6.4: a translation that needs more fails here. Measured on macOS
    /// 2026-12-17: English needs at most 531 px (a PROD Telnet strip, "use Ctrl+Shift+V"), the pseudo-locale 561.
    #[cfg(target_os = "macos")]
    const NOTE_PANE: f32 = 600.0;

    /// Review M6.4 (macOS: the platform text system there is CoreText, made here without the Mac platform, which
    /// needs the main thread; the Windows and Linux shapers are not measured by this test): every shipped language and the pseudo-locale, every strip kind that shows a PROD note (SSH,
    /// Telnet, serial with its buttons), the paste and Ctrl+C/V notes on both platforms' keys, at 100 %, 125 %, 150 %
    /// and 200 % interface size, shaped by the platform's real text system: the note fits whole in [`NOTE_PANE`]. A draft
    /// translation is measured too (it shows once reviewed). Below that width the note keeps its key, whole; the
    /// plate and host never give way at any width (they are not in the fit at all).
    #[cfg(target_os = "macos")]
    #[test]
    fn every_language_s_prod_note_fits_whole_with_real_shaping() {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_apple::AppleTextSystem::new());
        ts.add_fonts(crate::assets::fonts())
            .expect("the app's fonts");
        let mut langs: Vec<myxterm_l10n::Lang> = myxterm_l10n::Lang::SHIPPED.to_vec();
        langs.push(myxterm_l10n::Lang::Pseudo);
        let mut worst = (0.0_f32, String::new());
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let mut m = Real {
                ts: ts.clone(),
                ids: HashMap::new(),
                scale,
            };
            for lang in &langs {
                let notes = myxterm_l10n::with_lang(*lang, || {
                    myxterm_l10n::modal(|| {
                        let mut v = Vec::new();
                        for mac in [false, true] {
                            v.push(crate::terminal_view::prod_paste_note(mac));
                        }
                        for paste in [false, true] {
                            v.push(crate::terminal_view::prod_ctrl_note(paste));
                        }
                        v
                    })
                    .text
                });
                for n in &notes {
                    let long = n.display();
                    let note = Some(NoteText {
                        long: &long,
                        short: n.short.as_deref(),
                        key: n.parts().1,
                    });
                    for (kind, p) in [
                        (
                            "ssh",
                            Parts {
                                env: Some("PROD"),
                                text: "admin@fw-edge-01.dc2",
                                kind: Some("SSH"),
                                note,
                                ..Parts::default()
                            },
                        ),
                        (
                            "telnet",
                            Parts {
                                env: Some("PROD"),
                                text: "core-sw-01.dc2:2323",
                                telnet: true,
                                note,
                                ..Parts::default()
                            },
                        ),
                        (
                            "serial",
                            Parts {
                                env: Some("PROD"),
                                text: "/dev/ttyUSB0  9600 8N1",
                                kind: Some("SERIAL"),
                                serial: Some("Ctrl+Shift+F9"),
                                saved: Some(("console", "Ctrl+Shift+F8")),
                                note,
                                ..Parts::default()
                            },
                        ),
                    ] {
                        let w = needs(&mut m, &p);
                        let what = format!("{lang:?} {kind} {scale}x {:?}", n.text);
                        assert!(w <= NOTE_PANE, "{what}: needs {w} px");
                        // At the splits' minimum pane width: the key alone, or nothing once the host is down to its
                        // least; never cut by the fit's own choice.
                        assert!(
                            matches!(
                                fit(160.0, &measure(&mut m, &p)).note,
                                NoteForm::Key | NoteForm::Hidden
                            ),
                            "{what}"
                        );
                        if w > worst.0 {
                            worst = (w, what);
                        }
                    }
                }
            }
        }
        eprintln!("widest: {} px for {}", worst.0, worst.1);
    }

    #[test]
    fn a_note_is_never_cut_while_a_form_of_it_fits() {
        let w = measure(
            &mut Fixed,
            &prod_ssh("admin@fw-edge-01.dc2.example.net", Some(NOTE)),
        );
        let n = w.note.expect("note");
        for width in 200..1600 {
            let width = width as f32;
            let f = fit(width, &w);
            let room = width - f.used(&w) - GAP;
            match f.note {
                NoteForm::Long => assert!(n.long + NOTE_WRAP_SLACK <= 2.0 * room || n.long <= room),
                NoteForm::Short => assert!(n.short.expect("short").max(n.key) <= room),
                // The last steps: the key alone, or nothing once the host is down to its least.
                NoteForm::Key | NoteForm::Hidden => {}
            }
        }
    }
}
