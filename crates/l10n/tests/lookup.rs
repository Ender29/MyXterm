//! Lookup, fallback, safety states (review M7), plurals, the pseudo-locale and per-thread test languages (M11).

mod fixture;

use fixture::*;
use myxterm_l10n::{Lang, current, english, modal, tr, trn, with_lang};

fn plain() -> &'static str {
    tr!("Anything still running there stops.")
}

fn host(h: &str) -> String {
    tr!("Close \u{201c}{host}\u{201d}?", host = h)
}

fn lines(n: usize) -> String {
    trn!(n = n, one = "{n} line", other = "{n} lines")
}

fn safe() -> &'static str {
    tr!(safety, "The host key changed.")
}

fn reviewed() -> &'static str {
    tr!(safety, "Paste anyway")
}

fn button() -> &'static str {
    tr!(button, "Disconnect")
}

#[test]
fn english_until_installed_and_english_is_format() {
    use_fixture();
    assert_eq!(current(), Lang::En);
    assert_eq!(plain(), PLAIN);
    assert_eq!(host("db"), format!("Close \u{201c}{}\u{201d}?", "db"));
    assert_eq!(lines(1), "1 line");
    assert_eq!(lines(0), "0 lines");
    assert_eq!(lines(2), "2 lines");
    assert_eq!(safe(), SAFE);
    assert_eq!(button(), BUTTON);
    // Not in the catalog: English in every language.
    with_lang(Lang::Ru, || {
        assert_eq!(tr!("Not translated"), "Not translated")
    });
}

#[test]
fn a_translation_is_used_and_values_go_in_by_name() {
    use_fixture();
    with_lang(Lang::Ru, || {
        assert_eq!(current(), Lang::Ru);
        assert_eq!(plain(), PLAIN_RU);
        assert_eq!(host("db-01"), "Закрыть «db-01»?");
        // A second call uses the call site's remembered index.
        assert_eq!(plain(), PLAIN_RU);
    });
    // Another language with no table: English.
    with_lang(Lang::De, || assert_eq!(plain(), PLAIN));
}

#[test]
fn russian_plurals_follow_cldr() {
    use_fixture();
    with_lang(Lang::Ru, || {
        for (n, want) in [
            (1, "1 строка"),
            (2, "2 строки"),
            (4, "4 строки"),
            (5, "5 строк"),
            (11, "11 строк"),
            (12, "12 строк"),
            (21, "21 строка"),
            (22, "22 строки"),
            (0, "0 строк"),
            (111, "111 строк"),
        ] {
            assert_eq!(lines(n), want, "{n}");
        }
    });
}

#[test]
fn unreviewed_safety_text_is_english_outside_a_modal_and_draft_plus_original_inside() {
    use_fixture();
    with_lang(Lang::Ru, || {
        // Space-limited surfaces: English.
        assert_eq!(safe(), SAFE);
        // Modal surfaces: the draft, with the English original.
        let m = modal(|| format!("{} {}", safe(), plain()));
        assert_eq!(m.text, format!("{SAFE_RU} {PLAIN_RU}"));
        assert_eq!(m.original.as_deref(), Some(&*format!("{SAFE} {PLAIN}")));
        // Reviewed: the translation everywhere, and no original.
        assert_eq!(reviewed(), REVIEWED_RU);
        let m = modal(|| reviewed().to_string());
        assert_eq!(m.text, REVIEWED_RU);
        assert_eq!(m.original, None);
        // Plain text alone never makes an original.
        assert_eq!(modal(plain).original, None);
        // A safety button is reviewed or English, never a draft, also inside a modal.
        assert_eq!(modal(button).text, BUTTON);
        // After the modal, safety text is English again.
        assert_eq!(safe(), SAFE);
    });
    // In English a modal never has an original.
    assert_eq!(modal(safe).original, None);
}

#[test]
fn english_forces_the_source_text() {
    use_fixture();
    with_lang(Lang::Ru, || {
        assert_eq!(english(plain), PLAIN);
        assert_eq!(plain(), PLAIN_RU);
    });
}

#[test]
fn a_test_language_stays_on_its_thread() {
    use_fixture();
    with_lang(Lang::Ru, || {
        assert_eq!(plain(), PLAIN_RU);
        let other = std::thread::spawn(|| (current(), plain()))
            .join()
            .expect("thread");
        assert_eq!(other, (Lang::En, PLAIN));
    });
}

#[test]
fn the_pseudo_locale_brackets_and_keeps_values_and_plates() {
    use_fixture();
    with_lang(Lang::Pseudo, || {
        let p = plain();
        assert!(p.starts_with('⟦') && p.ends_with('⟧'), "{p}");
        assert!(p.chars().count() > PLAIN.chars().count() * 13 / 10, "{p}");
        let h = host("db-01");
        assert!(h.contains("db-01"), "the value is untouched: {h}");
        let t = tr!("Close {n} PROD tabs over SSH?", n = 3);
        assert!(
            t.contains("PROD") && t.contains("SSH") && t.contains('3'),
            "{t}"
        );
        assert!(lines(1).contains('1') && lines(5).contains('5'));
    });
}

#[test]
fn context_separates_homonyms() {
    use_fixture();
    assert_ne!(
        myxterm_l10n::key("menu", "", "Open"),
        myxterm_l10n::key("state", "", "Open")
    );
    assert_ne!(
        myxterm_l10n::key("", "", "Open"),
        myxterm_l10n::key("", "Open", "")
    );
    assert_eq!(
        tr!(ctx = "state", note = "A tunnel's state.", "Open"),
        "Open"
    );
}

#[test]
fn render_fills_by_name_and_keeps_unknown_braces() {
    use_fixture();
    let s = myxterm_l10n::render("{b} → {a} {zzz}", &[("a", &1), ("b", &"x")]);
    assert_eq!(s, "x → 1 {zzz}");
    assert_eq!(s.capacity(), s.len(), "one exact allocation");
}
