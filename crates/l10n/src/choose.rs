//! Which language the app starts in (design §5.5, review M13 and decision 8). Pure: the app passes the environment
//! variable, the saved setting and the OS's preferred-language list; the OS calls live in the app's `platform.rs`.

use crate::{Lang, generated};

/// What a language's built-in catalog says about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogInfo {
    /// Offered in the Settings picker.
    pub offered: bool,
    /// A native reader approved the whole catalog: only then does the language follow the OS (M13), and the picker
    /// drops "not reviewed yet".
    pub approved: bool,
    /// Translated messages in the table.
    pub entries: usize,
}

/// The built-in catalog's facts for `lang` (English: offered and approved, it is the source).
pub fn catalog(lang: Lang) -> CatalogInfo {
    if lang == Lang::En {
        return CatalogInfo {
            offered: true,
            approved: true,
            entries: 0,
        };
    }
    match generated::TABLES.tables.get(lang as usize) {
        Some(t) if lang != Lang::Pseudo => CatalogInfo {
            offered: t.offered,
            approved: !t.approved_by.trim().is_empty(),
            entries: t.entries.len(),
        },
        _ => CatalogInfo {
            offered: false,
            approved: false,
            entries: 0,
        },
    }
}

/// The shipped language an OS or environment tag means, or `None` for a language MyXterm does not ship.
///
/// `de-AT` → German, `es-419` → Spanish, `fr-CA` → French, `pt-PT` → Brazilian Portuguese (decision 8), `zh-CN`,
/// `zh-SG`, `zh-Hans-*` and a bare `zh` → Simplified Chinese. Traditional Chinese (`zh-TW`, `zh-HK`, `zh-MO`,
/// `zh-Hant-*`) is never mapped to Simplified: `None`, so the next language in the user's list decides.
/// POSIX locales: `ru_RU.UTF-8` → Russian; `C`, `POSIX`, `C.UTF-8` → English.
pub fn parse_tag(tag: &str) -> Option<Lang> {
    let t = tag.trim();
    let t = t.split(['.', '@']).next().unwrap_or("");
    let t = t.replace('_', "-").to_ascii_lowercase();
    if t.is_empty() || t == "c" || t == "posix" {
        return Some(Lang::En);
    }
    let mut parts = t.split('-');
    let lang = parts.next().unwrap_or("");
    Some(match lang {
        "en" => Lang::En,
        "de" => Lang::De,
        "es" => Lang::Es,
        "fr" => Lang::Fr,
        "pt" => Lang::PtBr,
        "ru" => Lang::Ru,
        "uk" => Lang::Uk,
        "zh" => {
            if parts.any(|p| matches!(p, "hant" | "tw" | "hk" | "mo")) {
                return None;
            }
            Lang::ZhCn
        }
        _ => return None,
    })
}

/// The language to start in:
///
/// 1. `MYXTERM_LANG` (`env`), any shipped language, offered or not (screenshots, support, translators);
/// 2. the Settings choice (`setting`: a code, or empty / `system`), when that language is offered;
/// 3. the OS's preferred languages, in the user's order: the first one MyXterm ships decides. It is used only when a
///    native reader approved its catalog (M13); a language with a draft only means English, and it stays one click
///    away in Settings. No language ever stands in for another (Ukrainian never becomes Russian, or the reverse);
/// 4. English.
pub fn choose(
    env: Option<&str>,
    setting: &str,
    os: &[String],
    info: impl Fn(Lang) -> CatalogInfo,
) -> Lang {
    if let Some(l) = env.filter(|e| !e.trim().is_empty()).and_then(parse_tag) {
        return l;
    }
    let s = setting.trim();
    if !s.is_empty()
        && !s.eq_ignore_ascii_case("system")
        && let Some(l) = Lang::from_code(s).filter(|l| *l == Lang::En || info(*l).offered)
    {
        return l;
    }
    for tag in os {
        match parse_tag(tag) {
            None => continue,
            Some(Lang::En) => return Lang::En,
            Some(l) => {
                let i = info(l);
                return if i.offered && i.approved { l } else { Lang::En };
            }
        }
    }
    Lang::En
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(offered: &[Lang], approved: &[Lang]) -> impl Fn(Lang) -> CatalogInfo {
        let (o, a) = (offered.to_vec(), approved.to_vec());
        move |l| CatalogInfo {
            offered: l == Lang::En || o.contains(&l),
            approved: l == Lang::En || a.contains(&l),
            entries: 0,
        }
    }

    fn os(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_string()).collect()
    }

    #[test]
    fn tags_map_to_shipped_languages() {
        for (tag, want) in [
            ("de-AT", Some(Lang::De)),
            ("de", Some(Lang::De)),
            ("es-419", Some(Lang::Es)),
            ("es-MX", Some(Lang::Es)),
            ("fr-CA", Some(Lang::Fr)),
            ("pt-BR", Some(Lang::PtBr)),
            ("pt-PT", Some(Lang::PtBr)),
            ("ru_RU.UTF-8", Some(Lang::Ru)),
            ("uk-UA", Some(Lang::Uk)),
            ("zh-CN", Some(Lang::ZhCn)),
            ("zh-SG", Some(Lang::ZhCn)),
            ("zh-Hans-CN", Some(Lang::ZhCn)),
            ("zh", Some(Lang::ZhCn)),
            ("zh-TW", None),
            ("zh-HK", None),
            ("zh-MO", None),
            ("zh-Hant-TW", None),
            ("C.UTF-8", Some(Lang::En)),
            ("C", Some(Lang::En)),
            ("POSIX", Some(Lang::En)),
            ("en_GB.UTF-8@euro", Some(Lang::En)),
            ("be-BY", None),
            ("pl", None),
        ] {
            assert_eq!(parse_tag(tag), want, "{tag}");
        }
    }

    #[test]
    fn environment_then_setting_then_os() {
        let all = [Lang::De, Lang::Ru];
        // MYXTERM_LANG wins, offered or not (translators).
        assert_eq!(
            choose(Some("fr"), "de", &os(&["ru"]), info(&all, &all)),
            Lang::Fr
        );
        // Then the setting, when offered.
        assert_eq!(choose(None, "de", &os(&["ru"]), info(&all, &all)), Lang::De);
        assert_eq!(choose(Some(" "), "de", &[], info(&all, &[])), Lang::De);
        // A setting naming a language that is not offered (any more) falls back to the system choice.
        assert_eq!(choose(None, "uk", &os(&["ru"]), info(&all, &all)), Lang::Ru);
        // An unknown value means system.
        assert_eq!(choose(None, "klingon", &[], info(&all, &all)), Lang::En);
        assert_eq!(choose(None, "en", &os(&["ru"]), info(&all, &all)), Lang::En);
        assert_eq!(
            choose(None, "system", &os(&["ru"]), info(&all, &all)),
            Lang::Ru
        );
    }

    /// M13: the OS language is followed only for a natively reviewed catalog; a draft language is opt-in.
    #[test]
    fn the_os_language_is_followed_only_when_reviewed() {
        let offered = [Lang::De, Lang::Ru, Lang::Uk];
        assert_eq!(
            choose(None, "", &os(&["de-DE"]), info(&offered, &[])),
            Lang::En
        );
        assert_eq!(
            choose(None, "", &os(&["de-DE"]), info(&offered, &[Lang::De])),
            Lang::De
        );
        // Approved but not offered: English.
        assert_eq!(
            choose(None, "", &os(&["fr"]), info(&offered, &[Lang::Fr])),
            Lang::En
        );
        // The user's list in order: an unshipped first entry is skipped.
        assert_eq!(
            choose(
                None,
                "",
                &os(&["be", "ru", "en"]),
                info(&offered, &[Lang::Ru])
            ),
            Lang::Ru
        );
        // English earlier in the list wins.
        assert_eq!(
            choose(None, "", &os(&["en-US", "ru"]), info(&offered, &[Lang::Ru])),
            Lang::En
        );
        // Never across languages: Ukrainian unreviewed is English, not Russian.
        assert_eq!(
            choose(None, "", &os(&["uk", "ru"]), info(&offered, &[Lang::Ru])),
            Lang::En
        );
        // Traditional Chinese is skipped, never shown as Simplified.
        assert_eq!(
            choose(
                None,
                "",
                &os(&["zh-Hant-TW"]),
                info(&[Lang::ZhCn], &[Lang::ZhCn])
            ),
            Lang::En
        );
        assert_eq!(choose(None, "", &[], info(&offered, &offered)), Lang::En);
    }

    /// APP-111, 0.1.4: the seven drafts are offered, none is reviewed. The OS language never selects one; only an
    /// explicit Settings choice does; English stays English. Uses the catalogs built into this binary.
    #[test]
    fn built_in_drafts_are_offered_but_opt_in() {
        for l in Lang::SHIPPED.into_iter().filter(|l| *l != Lang::En) {
            let i = catalog(l);
            assert!(i.offered, "{l:?} is offered");
            assert!(!i.approved, "{l:?} is not reviewed yet");
            // The OS asking for it does not switch (M13) ...
            assert_eq!(
                choose(None, "", &os(&[l.code()]), catalog),
                Lang::En,
                "{l:?}"
            );
            // ... the explicit setting does.
            assert_eq!(choose(None, l.code(), &os(&["en-US"]), catalog), l, "{l:?}");
        }
        assert_eq!(choose(None, "", &os(&["ru-RU"]), catalog), Lang::En);
        assert_eq!(choose(None, "ru", &os(&["ru-RU"]), catalog), Lang::Ru);
        assert_eq!(choose(None, "", &[], catalog), Lang::En);
        assert_eq!(choose(None, "en", &os(&["ru"]), catalog), Lang::En);
    }

    #[test]
    fn the_pseudo_locale_is_never_chosen() {
        let all = Lang::SHIPPED;
        assert_eq!(
            choose(Some("en-XA"), "en-XA", &os(&["en-XA"]), info(&all, &all)),
            Lang::En
        );
        assert_eq!(Lang::from_code("en-XA"), None);
        assert!(!catalog(Lang::Pseudo).offered);
    }
}
