//! Review M5 / design §6: after the first use of a call site, static `tr!` text allocates nothing, in English and in a
//! translation (a 60+ byte Cyrillic one, longer than any inline string capacity), and text with values allocates
//! exactly once, like the `format!` it replaces.

#[global_allocator]
static GLOBAL: myxterm_alloc_count::Counting = myxterm_alloc_count::Counting;

mod fixture;

use fixture::*;
use myxterm_l10n::{Lang, tr, trn, with_lang};
use std::hint::black_box;

fn plain() -> &'static str {
    tr!("Anything still running there stops.")
}

fn host(h: &str) -> String {
    tr!("Close \u{201c}{host}\u{201d}?", host = h)
}

fn lines(n: usize) -> String {
    trn!(n = n, one = "{n} line", other = "{n} lines")
}

#[test]
fn static_text_allocates_nothing_after_first_use() {
    let mut serial = myxterm_alloc_count::serial();
    use_fixture();
    assert!(
        PLAIN_RU.len() >= 60,
        "a long translation: {}",
        PLAIN_RU.len()
    );
    // English.
    black_box(plain());
    let n = myxterm_alloc_count::count(&mut serial, || {
        for _ in 0..1000 {
            black_box(plain());
        }
    });
    assert!(n.is_zero(), "English: {n}");
    // Russian (with_lang is the test route; the installed language takes the same lookup path).
    with_lang(Lang::Ru, || {
        assert_eq!(plain(), PLAIN_RU, "warm-up");
        let n = myxterm_alloc_count::count(&mut serial, || {
            for _ in 0..1000 {
                black_box(plain());
            }
        });
        assert!(n.is_zero(), "Russian: {n}");
    });
}

#[test]
fn text_with_values_allocates_once() {
    let mut serial = myxterm_alloc_count::serial();
    use_fixture();
    with_lang(Lang::Ru, || {
        black_box(host("db"));
        black_box(lines(3));
        let n = myxterm_alloc_count::count(&mut serial, || {
            black_box(host("db-01.example"));
        });
        assert_eq!(n.total(), 1, "formatted: {n}");
        let n = myxterm_alloc_count::count(&mut serial, || {
            black_box(lines(22));
        });
        assert_eq!(n.total(), 1, "plural: {n}");
    });
}
