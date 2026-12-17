//! APP-111 review M5: translated text handed to GPUI. A static translation is borrowed by `SharedString::new_static`
//! (no allocation, every frame); `SharedString::from` would copy it (more than 23 bytes, which a Cyrillic label always
//! is), which `cargo xtask l10n check` refuses on translated text. Text with values allocates exactly once.
//!
//! Uses the Russian catalog the app ships (drafts: shown with `modal`, as on a confirmation sheet).

#[global_allocator]
static GLOBAL: myxterm_alloc_count::Counting = myxterm_alloc_count::Counting;

use gpui::SharedString;
use myxterm_l10n::{Lang, modal, tr, with_lang};
use std::hint::black_box;

fn draft() -> &'static str {
    tr!(safety, "Anything still running there stops.")
}

#[test]
fn static_translations_are_borrowed_not_copied() {
    let mut serial = myxterm_alloc_count::serial();
    with_lang(Lang::Ru, || {
        let text = modal(draft).text;
        assert_ne!(
            text, "Anything still running there stops.",
            "the Russian draft"
        );
        assert!(
            text.len() > 23,
            "longer than an inline SharedString: {}",
            text.len()
        );
        let n = myxterm_alloc_count::count(&mut serial, || {
            for _ in 0..1000 {
                black_box(SharedString::new_static(black_box(text)));
            }
        });
        assert!(n.is_zero(), "new_static: {n}");
        // The negative control: the copy this rule exists to prevent.
        let n = myxterm_alloc_count::count(&mut serial, || {
            black_box(SharedString::from(black_box(text)));
        });
        assert!(n.total() >= 1, "SharedString::from copies: {n}");
    });
}

#[test]
fn text_with_values_allocates_once() {
    let mut serial = myxterm_alloc_count::serial();
    with_lang(Lang::Ru, || {
        let list = || {
            tr!(
                ctx = "list",
                "{list} and {item}",
                list = "db-01",
                item = "db-02"
            )
        };
        assert_eq!(list(), "db-01 и db-02");
        let n = myxterm_alloc_count::count(&mut serial, || {
            black_box(list());
        });
        assert_eq!(n.total(), 1, "{n}");
    });
}
