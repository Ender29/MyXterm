//! Minimal localisation for application chrome. English source strings are the keys; missing translations fall back
//! to English. Remote terminal output, protocol values, ids and user data must never pass through this module.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

mod zh;

/// Settings → Appearance → Language. `System` resolves once from the OS locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LanguageChoice {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en")]
    En,
}

impl LanguageChoice {
    /// The order of the Settings picker.
    pub const ALL: [LanguageChoice; 3] = [
        LanguageChoice::System,
        LanguageChoice::ZhCn,
        LanguageChoice::En,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveLanguage {
    En,
    ZhCn,
}

/// 0 = system, 1 = English, 2 = Chinese. Kept in memory: translating a frame never touches disk.
static CHOICE: AtomicU8 = AtomicU8::new(0);
static SYSTEM: OnceLock<ActiveLanguage> = OnceLock::new();
static ZH_TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

pub fn set_choice(choice: LanguageChoice) {
    let value = match choice {
        LanguageChoice::System => 0,
        LanguageChoice::En => 1,
        LanguageChoice::ZhCn => 2,
    };
    CHOICE.store(value, Ordering::Relaxed);
}

fn system_language() -> ActiveLanguage {
    *SYSTEM.get_or_init(|| {
        // Unit tests construct English UI assertions and must not depend on the CI machine's locale. The system
        // detection itself is tested separately with `parse_locale`.
        if cfg!(test) {
            return ActiveLanguage::En;
        }
        sys_locale::get_locale()
            .as_deref()
            .and_then(parse_locale)
            .unwrap_or(ActiveLanguage::En)
    })
}

fn active_language() -> ActiveLanguage {
    match CHOICE.load(Ordering::Relaxed) {
        1 => ActiveLanguage::En,
        2 => ActiveLanguage::ZhCn,
        _ => system_language(),
    }
}

fn zh_table() -> &'static HashMap<&'static str, &'static str> {
    ZH_TABLE.get_or_init(|| zh::ENTRIES.iter().copied().collect())
}

/// Translate a static English UI string. The returned text lives as long as the key because English keys are
/// usually string literals; dynamic callers can pass their own `&str` and get a similarly borrowed result.
pub fn tr<'a>(key: &'a str) -> &'a str {
    if active_language() == ActiveLanguage::ZhCn {
        zh_table().get(key).copied().unwrap_or(key)
    } else {
        key
    }
}

/// Fill named placeholders in a translated template, for example `{name}`. Translation-table tests compare the
/// placeholder names with the English key, so a broken translation cannot silently drop a dynamic value.
pub fn format(key: &str, args: &[(&str, String)]) -> String {
    let mut text = tr(key).to_string();
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// Translate a literal or expression. Use `tf!` when the English text contains `{named}` placeholders.
#[macro_export]
macro_rules! t {
    ($text:expr $(,)?) => {
        $crate::i18n::tr($text)
    };
}

/// `tf!("Delete {name}?", name = name)` → a translated, formatted `String`.
#[macro_export]
macro_rules! tf {
    ($text:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let args: Vec<(&str, String)> = vec![$(
            (stringify!($name), ::std::string::ToString::to_string(&$value))
        ),+];
        $crate::i18n::format($text, &args)
    }};
}

fn parse_locale(locale: &str) -> Option<ActiveLanguage> {
    let normalized = locale.trim().replace('_', "-");
    let language = normalized
        .split('-')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match language.as_str() {
        "zh" => Some(ActiveLanguage::ZhCn),
        "en" => Some(ActiveLanguage::En),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The language is process-wide: tests that change it take this lock, so they never interleave.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn locale_detection_understands_common_names() {
        assert_eq!(parse_locale("zh-CN"), Some(ActiveLanguage::ZhCn));
        assert_eq!(parse_locale("zh_CN.UTF-8"), Some(ActiveLanguage::ZhCn));
        assert_eq!(parse_locale("zh-Hans"), Some(ActiveLanguage::ZhCn));
        assert_eq!(parse_locale("en-US"), Some(ActiveLanguage::En));
        assert_eq!(parse_locale("fr-FR"), None);
    }

    #[test]
    fn choice_round_trips_through_toml() {
        for choice in LanguageChoice::ALL {
            let encoded = toml::Value::try_from(choice).unwrap();
            let decoded: LanguageChoice = encoded.try_into().unwrap();
            assert_eq!(decoded, choice);
        }
        #[derive(serde::Deserialize)]
        struct Wrap {
            language: LanguageChoice,
        }
        let w: Wrap = toml::from_str("language = \"zh-CN\"").unwrap();
        assert_eq!(w.language, LanguageChoice::ZhCn);
        let w: Wrap = toml::from_str("language = \"system\"").unwrap();
        assert_eq!(w.language, LanguageChoice::System);
    }

    #[test]
    fn missing_translation_and_english_preserve_the_key() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_choice(LanguageChoice::En);
        assert_eq!(
            tr("A string that is not translated"),
            "A string that is not translated"
        );
        set_choice(LanguageChoice::ZhCn);
        assert_eq!(
            tr("A string that is not translated"),
            "A string that is not translated"
        );
        set_choice(LanguageChoice::System);
    }

    #[test]
    fn a_translated_key_returns_chinese_and_placeholders_are_filled() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_choice(LanguageChoice::ZhCn);
        assert_eq!(tr("Settings"), "设置");
        assert_eq!(
            format("No setting matches “{query}”.", &[("query", "sftp".into())]),
            "没有与“sftp”匹配的设置。"
        );
        set_choice(LanguageChoice::System);
    }

    #[test]
    fn every_chinese_entry_preserves_its_placeholders() {
        fn placeholders(s: &str) -> Vec<&str> {
            let mut out = Vec::new();
            let mut rest = s;
            while let Some(start) = rest.find('{') {
                let after = &rest[start + 1..];
                let Some(end) = after.find('}') else { break };
                out.push(&after[..end]);
                rest = &after[end + 1..];
            }
            out.sort_unstable();
            out
        }
        let mut keys = std::collections::HashSet::new();
        for (en, zh) in zh::ENTRIES {
            assert!(!en.is_empty() && !zh.is_empty());
            assert!(keys.insert(*en), "duplicate translation key: {en}");
            assert_eq!(
                placeholders(en),
                placeholders(zh),
                "placeholder mismatch for {en}"
            );
        }
    }
}
