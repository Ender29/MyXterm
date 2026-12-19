//! The environment class AI agents are judged by (MCP-001, design 7.4 and review R2-M2): one function, used by every
//! agent check and every agent plate.
//!
//! - **PROD** when the tag is unset, empty or blank, a PROD word ([`crate::PROD_ALIASES`]), a production-like custom
//!   label, **or anything that is neither a built-in non-production word nor a defined custom label** (an undefined
//!   free-text tag such as `prod2` or `dr` is unclassified, exactly like an unset one). When the label definitions
//!   could not be read, every tag that is not a built-in non-production word is PROD too.
//! - **LAB** only when the user explicitly marked the label lab-class ([`EnvLabels::set_lab_class`]); never while the
//!   label definitions are unreadable. No label is lab-class by default, built-in `lab` included.
//! - **STG** otherwise: a built-in non-production word, or a defined custom label that is not production-like.
//!
//! The function reads no global state: the caller passes what [`crate::env_labels::installed`] and
//! [`crate::env_labels::failed_closed`] report, so a plate and a rule evaluated from the same state cannot disagree.

use crate::env_labels::{EnvLabels, NON_PROD_WORDS};

/// An environment class. Deliberately not `Ord`: compare with [`EnvClass::looser_than`], an explicit match, so a
/// reordered or added variant cannot silently invert a suspension rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnvClass {
    Lab,
    Stg,
    Prod,
}

impl EnvClass {
    /// The plate text. Kept in English in every UI language, like the PROD plate (review R2-S16).
    pub fn plate(self) -> &'static str {
        match self {
            EnvClass::Lab => "LAB",
            EnvClass::Stg => "STG",
            EnvClass::Prod => "PROD",
        }
    }

    /// Whether `self` allows more than `other` (LAB is looser than STG, STG looser than PROD).
    pub fn looser_than(self, other: EnvClass) -> bool {
        match (self, other) {
            (EnvClass::Lab, EnvClass::Stg | EnvClass::Prod) => true,
            (EnvClass::Stg, EnvClass::Prod) => true,
            (EnvClass::Lab, EnvClass::Lab)
            | (EnvClass::Stg, EnvClass::Lab | EnvClass::Stg)
            | (EnvClass::Prod, EnvClass::Lab | EnvClass::Stg | EnvClass::Prod) => false,
        }
    }

    /// The stable name in files and audit records.
    pub fn as_str(self) -> &'static str {
        self.plate()
    }

    /// Parses [`EnvClass::as_str`]; anything else is `None`.
    pub fn parse(s: &str) -> Option<EnvClass> {
        match s {
            "LAB" => Some(EnvClass::Lab),
            "STG" => Some(EnvClass::Stg),
            "PROD" => Some(EnvClass::Prod),
            _ => None,
        }
    }
}

/// The state of the label definitions, as the app holds it.
#[derive(Debug, Clone, Copy)]
pub enum LabelState<'a> {
    /// The labels file was read (or is absent: no custom labels).
    Loaded(&'a EnvLabels),
    /// The labels file could not be read: fail closed.
    Unreadable,
}

impl<'a> LabelState<'a> {
    /// The state the app installed ([`crate::env_labels::install`] / `install_fail_closed`).
    pub fn of(installed: &'a EnvLabels, failed_closed: bool) -> LabelState<'a> {
        if failed_closed {
            LabelState::Unreadable
        } else {
            LabelState::Loaded(installed)
        }
    }
}

fn is_non_prod_word(t: &str) -> bool {
    NON_PROD_WORDS
        .iter()
        .any(|w| w.chars().eq(t.chars().flat_map(char::to_lowercase)))
}

/// The class of a session whose environment tag is `tag`.
pub fn agent_class(tag: Option<&str>, labels: LabelState<'_>) -> EnvClass {
    let Some(t) = tag.map(str::trim).filter(|t| !t.is_empty()) else {
        return EnvClass::Prod;
    };
    if crate::is_prod_alias(t) {
        return EnvClass::Prod;
    }
    let labels = match labels {
        LabelState::Unreadable => {
            return if is_non_prod_word(t) {
                EnvClass::Stg
            } else {
                EnvClass::Prod
            };
        }
        LabelState::Loaded(l) => l,
    };
    if let Some(l) = labels.get(t) {
        if l.production_like {
            return EnvClass::Prod;
        }
    } else if !is_non_prod_word(t) {
        return EnvClass::Prod;
    }
    if labels.is_lab_class(t) && labels.may_be_lab_class(t) {
        EnvClass::Lab
    } else {
        EnvClass::Stg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env_labels::{EnvColour, EnvLabel};

    fn label(name: &str, production_like: bool) -> EnvLabel {
        EnvLabel {
            name: name.into(),
            colour: EnvColour::Blue,
            production_like,
        }
    }

    fn sample() -> EnvLabels {
        let mut l = EnvLabels::new(vec![
            label("QA", false),
            label("Bank", true),
            label("Sandbox", false),
        ])
        .unwrap();
        l.set_lab_class("sandbox", true).unwrap();
        l.set_lab_class("LAB", true).unwrap();
        l
    }

    /// A deterministic spread of tags: words, aliases, accents, whitespace, digits, look-alikes.
    fn corpus() -> Vec<Option<String>> {
        let mut v: Vec<Option<String>> = vec![None];
        let words = [
            "",
            " ",
            "\t",
            "prod",
            "PROD",
            " Prod ",
            "production",
            "prd",
            "live",
            "produção",
            "prod2",
            "prd-1",
            "pre-prod",
            "dr",
            "staging",
            "stage",
            "stg",
            "lab",
            "Lab",
            "dev",
            "test",
            "qa",
            "QA",
            "bank",
            "sandbox",
            "SANDBOX ",
            "ｐｒｏｄ",
            "pr0d",
            "\u{200b}lab",
            "lab\u{200b}",
            "x",
            "unknown",
            "labs",
            "tests",
        ];
        for w in words {
            v.push(Some(w.to_string()));
        }
        // Every 1–3 character string over a small alphabet.
        let alphabet = ['a', 'b', 'l', 'd', 'p', 't', ' ', '-', 'é'];
        for a in alphabet {
            v.push(Some(a.to_string()));
            for b in alphabet {
                v.push(Some(format!("{a}{b}")));
                for c in alphabet {
                    v.push(Some(format!("{a}{b}{c}")));
                }
            }
        }
        v
    }

    #[test]
    fn unset_empty_and_blank_are_always_prod() {
        let l = sample();
        for state in [LabelState::Loaded(&l), LabelState::Unreadable] {
            for t in [None, Some(""), Some(" "), Some("\t\n")] {
                assert_eq!(agent_class(t, state), EnvClass::Prod, "{t:?}");
            }
        }
    }

    #[test]
    fn classes_of_known_tags() {
        let l = sample();
        let s = LabelState::Loaded(&l);
        assert_eq!(agent_class(Some("prod"), s), EnvClass::Prod);
        assert_eq!(agent_class(Some("Bank"), s), EnvClass::Prod);
        assert_eq!(agent_class(Some("prod2"), s), EnvClass::Prod);
        assert_eq!(agent_class(Some("dr"), s), EnvClass::Prod);
        assert_eq!(agent_class(Some("staging"), s), EnvClass::Stg);
        assert_eq!(agent_class(Some("dev"), s), EnvClass::Stg);
        assert_eq!(agent_class(Some("QA"), s), EnvClass::Stg);
        assert_eq!(agent_class(Some(" qa "), s), EnvClass::Stg);
        assert_eq!(agent_class(Some("sandbox"), s), EnvClass::Lab);
        assert_eq!(agent_class(Some("lab"), s), EnvClass::Lab);
        // Not marked by default.
        let empty = EnvLabels::default();
        assert_eq!(
            agent_class(Some("lab"), LabelState::Loaded(&empty)),
            EnvClass::Stg
        );
    }

    #[test]
    fn unreadable_labels_never_give_lab_and_undefined_tags_are_prod() {
        let l = sample();
        for t in corpus() {
            let c = agent_class(t.as_deref(), LabelState::Unreadable);
            assert_ne!(c, EnvClass::Lab, "{t:?}");
            let loaded = agent_class(t.as_deref(), LabelState::Loaded(&l));
            // Unreadable is never looser than loaded.
            assert!(!c.looser_than(loaded), "{t:?}: {c:?} vs {loaded:?}");
        }
    }

    #[test]
    fn never_weaker_than_the_existing_prod_test() {
        let _g = crate::env_labels::test_lock();
        let l = sample();
        crate::env_labels::install(l.clone());
        for t in corpus() {
            if crate::is_prod_tag(t.as_deref()) {
                assert_eq!(
                    agent_class(t.as_deref(), LabelState::Loaded(&l)),
                    EnvClass::Prod,
                    "{t:?}"
                );
            }
        }
        crate::env_labels::install(EnvLabels::default());
    }

    #[test]
    fn removing_a_label_never_loosens_any_tag() {
        let l = sample();
        for name in ["QA", "Bank", "Sandbox"] {
            let mut fewer = l.clone();
            assert!(fewer.remove(name));
            for t in corpus() {
                let before = agent_class(t.as_deref(), LabelState::Loaded(&l));
                let after = agent_class(t.as_deref(), LabelState::Loaded(&fewer));
                assert!(!after.looser_than(before), "{name}: {t:?}");
            }
        }
    }

    #[test]
    fn looser_than_is_a_strict_order() {
        use EnvClass::*;
        let all = [Lab, Stg, Prod];
        for a in all {
            assert!(!a.looser_than(a));
            for b in all {
                assert!(!(a.looser_than(b) && b.looser_than(a)));
            }
        }
        assert!(Lab.looser_than(Stg) && Stg.looser_than(Prod) && Lab.looser_than(Prod));
        for c in all {
            assert_eq!(EnvClass::parse(c.as_str()), Some(c));
        }
    }

    #[test]
    fn lab_class_marks_are_validated_kept_and_pruned() {
        let mut l = sample();
        // Staging words, PROD words, production-like and undefined labels refuse the mark.
        for bad in ["staging", "stg", "prod", "live", "Bank", "nowhere"] {
            assert!(l.set_lab_class(bad, true).is_err(), "{bad}");
        }
        l.set_lab_class("test", true).unwrap();
        // Renaming keeps the mark; turning production-like drops it; removing drops it.
        l.update("Sandbox", label("Sandbox2", false)).unwrap();
        assert!(l.is_lab_class("sandbox2"));
        l.update("Sandbox2", label("Sandbox2", true)).unwrap();
        assert!(!l.is_lab_class("sandbox2"));
        l.set_lab_class("QA", true).unwrap();
        assert!(l.remove("QA"));
        assert!(!l.is_lab_class("qa"));
        // Round trip through the file.
        let back = EnvLabels::from_toml(&l.to_toml()).unwrap();
        assert_eq!(back, l);
        assert!(back.is_lab_class("lab") && back.is_lab_class("test"));
    }

    #[test]
    fn a_file_with_an_invalid_mark_is_refused_whole() {
        for bad in ["staging", "prod", "nowhere", "Bank"] {
            let text = format!(
                "version = 1\nlab_class = [\"{bad}\"]\n[[label]]\nname = \"Bank\"\ncolour = \"blue\"\nproduction_like = true\n"
            );
            assert!(EnvLabels::from_toml(&text).is_err(), "{bad}");
        }
        let ok = "version = 1\nlab_class = [\"lab\"]\n";
        assert!(EnvLabels::from_toml(ok).unwrap().is_lab_class("lab"));
        // No marks: the key is not written, so older versions still read the file.
        assert!(!EnvLabels::default().to_toml().contains("lab_class"));
    }

    #[test]
    fn imports_never_bring_marks() {
        let mut mine = EnvLabels::new(vec![label("QA", false)]).unwrap();
        let theirs = sample();
        mine.merge(&theirs).unwrap();
        assert!(mine.lab_class().is_empty());
    }
}
