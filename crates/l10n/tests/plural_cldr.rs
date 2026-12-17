//! The plural rules against CLDR's integer samples (`common/supplemental/plurals.xml`, the `@integer` lists, with
//! their ranges written out). Transcribed by hand from CLDR's data: a language added to `plural.rs` adds its
//! samples here.

use myxterm_l10n::{Cat, Lang, category};

fn expand(spec: &str) -> Vec<u64> {
    spec.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .flat_map(|s| match s.split_once('~') {
            Some((a, b)) => (a.parse::<u64>().expect(a)..=b.parse::<u64>().expect(b)).collect(),
            None => vec![s.parse::<u64>().expect(s)],
        })
        .collect()
}

fn check(lang: Lang, cat: Cat, spec: &str) {
    for n in expand(spec) {
        assert_eq!(category(lang, n), cat, "{lang:?} {n}");
    }
}

#[test]
fn english_and_german() {
    for l in [Lang::En, Lang::De] {
        check(l, Cat::One, "1");
        check(l, Cat::Other, "0, 2~16, 100, 1000, 10000, 100000, 1000000");
    }
}

#[test]
fn spanish() {
    check(Lang::Es, Cat::One, "1");
    check(Lang::Es, Cat::Many, "1000000, 2000000, 3000000");
    check(Lang::Es, Cat::Other, "0, 2~16, 100, 1000, 10000, 100000");
}

#[test]
fn french_and_portuguese() {
    for l in [Lang::Fr, Lang::PtBr] {
        check(l, Cat::One, "0, 1");
        check(l, Cat::Many, "1000000, 2000000, 3000000");
        check(l, Cat::Other, "2~17, 100, 1000, 10000, 100000");
    }
}

#[test]
fn russian_and_ukrainian() {
    for l in [Lang::Ru, Lang::Uk] {
        check(l, Cat::One, "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001");
        check(
            l,
            Cat::Few,
            "2~4, 22~24, 32~34, 42~44, 52~54, 62, 102, 1002",
        );
        check(
            l,
            Cat::Many,
            "0, 5~19, 100, 1000, 10000, 100000, 1000000, 111, 112, 114",
        );
    }
}

#[test]
fn chinese() {
    check(
        Lang::ZhCn,
        Cat::Other,
        "0~15, 100, 1000, 10000, 100000, 1000000",
    );
}
