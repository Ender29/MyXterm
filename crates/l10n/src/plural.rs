//! CLDR plural categories for whole numbers (the UI counts things; it never picks a plural form for a fraction).
//! The rules are CLDR's integer rules for the eight languages, tested against CLDR's own sample numbers
//! (`tests/plural_cldr.rs`). Adding a language means adding its rule here, its categories in `shared::categories`,
//! and its samples to the test.

use crate::Lang;

/// A CLDR plural category (the ones the shipped languages use for integers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cat {
    One = 0,
    Few = 1,
    Many = 2,
    Other = 3,
}

impl Cat {
    /// The CLDR name (`one`, `few`, `many`, `other`), as the catalogs write it (`tgt_one` …).
    pub const fn name(self) -> &'static str {
        match self {
            Cat::One => "one",
            Cat::Few => "few",
            Cat::Many => "many",
            Cat::Other => "other",
        }
    }
}

/// The category of the whole number `n` in `lang`.
pub fn category(lang: Lang, n: u64) -> Cat {
    match lang {
        // English and German (and the pseudo-locale, which is English): one = 1.
        Lang::En | Lang::De | Lang::Pseudo => {
            if n == 1 {
                Cat::One
            } else {
                Cat::Other
            }
        }
        // Spanish: one = 1; many = a non-zero multiple of a million.
        Lang::Es => {
            if n == 1 {
                Cat::One
            } else if n != 0 && n.is_multiple_of(1_000_000) {
                Cat::Many
            } else {
                Cat::Other
            }
        }
        // French and Portuguese (CLDR `pt`, which is Brazil's): one = 0 or 1; many as Spanish.
        Lang::Fr | Lang::PtBr => {
            if n <= 1 {
                Cat::One
            } else if n.is_multiple_of(1_000_000) {
                Cat::Many
            } else {
                Cat::Other
            }
        }
        // Russian and Ukrainian.
        Lang::Ru | Lang::Uk => {
            let (d, h) = (n % 10, n % 100);
            if d == 1 && h != 11 {
                Cat::One
            } else if (2..=4).contains(&d) && !(12..=14).contains(&h) {
                Cat::Few
            } else {
                Cat::Many
            }
        }
        Lang::ZhCn => Cat::Other,
    }
}
