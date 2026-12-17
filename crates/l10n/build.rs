// Turns the catalogs `l10n/app/<lang>.toml` into static tables (`$OUT_DIR/tables.rs`): per language, the keys sorted
// and their entries in the same order. Nothing is parsed at run time.
//
// A catalog is untrusted input in a language the maintainer may not read. `cargo xtask l10n check` fails CI on every
// problem below; this build re-checks and DROPS a bad entry with a `cargo:warning` naming it (review S9), so the
// message shows English and a release build never breaks because of a translation:
// - the key does not match its `src` (and `ctx`): the key is recomputed, never trusted;
// - a placeholder set that differs from the English one;
// - plural forms other than exactly the language's CLDR categories;
// - a control, bidi or zero-width character;
// - a plate or name of `PROTECTED` (PROD, ADMIN, SSH …) that the English has and the translation lost.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

include!("src/shared.rs");

struct Built {
    reviewed: bool,
    /// One text, or the four plural slots (one, few, many, other; "" = unused).
    text: Option<String>,
    plural: [String; 4],
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let dir = manifest.join("../../l10n/app");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed=src/shared.rs");
    let mut out = String::from("pub(crate) static TABLES: TableSet = TableSet { tables: [\n");
    for code in CODES {
        let path = dir.join(format!("{code}.toml"));
        println!("cargo:rerun-if-changed={}", path.display());
        let (offered, approved, entries) = if code == "en" {
            (true, String::new(), BTreeMap::new())
        } else {
            match std::fs::read_to_string(&path) {
                Ok(text) => load(code, &text),
                Err(_) => (false, String::new(), BTreeMap::new()),
            }
        };
        emit(&mut out, offered, &approved, &entries);
    }
    out.push_str("]};\n");
    let dest = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("tables.rs");
    std::fs::write(dest, out).expect("write tables.rs");
}

fn warn(code: &str, key: &str, why: &str) {
    println!("cargo:warning=l10n/app/{code}.toml [msg.{key}] dropped (English shows): {why}");
}

fn load(code: &str, text: &str) -> (bool, String, BTreeMap<u64, Built>) {
    let table: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            println!(
                "cargo:warning=l10n/app/{code}.toml is not valid TOML, the language is English: {e}"
            );
            return (false, String::new(), BTreeMap::new());
        }
    };
    let lang = table.get("language").and_then(toml::Value::as_table);
    let offered = lang
        .and_then(|l| l.get("offered"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let approved = lang
        .and_then(|l| l.get("approved_by"))
        .and_then(toml::Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut entries = BTreeMap::new();
    let Some(msgs) = table.get("msg").and_then(toml::Value::as_table) else {
        return (offered, approved, entries);
    };
    for (hex, v) in msgs {
        let Some(m) = v.as_table() else { continue };
        let s = |k: &str| m.get(k).and_then(toml::Value::as_str);
        match build(code, m, &s) {
            Ok(Some((k, b))) => {
                if format!("{k:016x}") != *hex {
                    warn(code, hex, &format!("the key of this `src` is {k:016x}"));
                } else if entries.insert(k, b).is_some() {
                    warn(code, hex, "the key is there twice");
                }
            }
            Ok(None) => {}
            Err(why) => warn(code, hex, &why),
        }
    }
    (offered, approved, entries)
}

fn clean(t: &str) -> Result<(), String> {
    match t.chars().find(|c| bad_char(*c)) {
        Some(c) => Err(format!("forbidden character U+{:04X}", c as u32)),
        None => Ok(()),
    }
}

fn same_set(a: &str, b: &str) -> Result<(), String> {
    let mut pa = placeholders(a)?;
    let mut pb = placeholders(b)?;
    pa.sort_unstable();
    pb.sort_unstable();
    if pa == pb {
        Ok(())
    } else {
        Err(format!("placeholders {pb:?}, the English has {pa:?}"))
    }
}

fn build<'a>(
    code: &str,
    m: &'a toml::Table,
    s: &dyn Fn(&str) -> Option<&'a str>,
) -> Result<Option<(u64, Built)>, String> {
    let ctx = s("ctx").unwrap_or("");
    let reviewed = s("reviewed").is_some_and(|r| !r.trim().is_empty());
    if let Some(src) = s("src") {
        let Some(tgt) = s("tgt") else { return Ok(None) };
        same_set(src, tgt)?;
        protected_kept(src, tgt)?;
        clean(tgt)?;
        if tgt.trim().is_empty() {
            return Err("empty translation".into());
        }
        let b = Built {
            reviewed,
            text: Some(tgt.to_string()),
            plural: Default::default(),
        };
        return Ok(Some((key(ctx, "", src), b)));
    }
    let (Some(one), Some(other)) = (s("src_one"), s("src_other")) else {
        return Err("no `src` and no `src_one` + `src_other`".into());
    };
    let wanted = categories(code);
    let mut plural: [String; 4] = Default::default();
    let mut missing = None;
    for (i, cat) in ["one", "few", "many", "other"].iter().enumerate() {
        let t = m.get(&format!("tgt_{cat}")).and_then(toml::Value::as_str);
        match (t, wanted.contains(cat)) {
            (Some(t), true) => {
                same_set(other, t)?;
                protected_kept(other, t)?;
                clean(t)?;
                plural[i] = t.to_string();
            }
            (Some(_), false) => return Err(format!("`tgt_{cat}` is not a plural form of {code}")),
            (None, true) => missing = missing.or(Some(*cat)),
            (None, false) => {}
        }
    }
    if plural.iter().all(String::is_empty) {
        return Ok(None);
    }
    if let Some(miss) = missing {
        return Err(format!("`tgt_{miss}` is missing"));
    }
    if m.get("tgt").is_some() {
        return Err("a plural entry has `tgt`".into());
    }
    Ok(Some((
        key(ctx, one, other),
        Built {
            reviewed,
            text: None,
            plural,
        },
    )))
}

fn emit(out: &mut String, offered: bool, approved: &str, entries: &BTreeMap<u64, Built>) {
    let _ = write!(
        out,
        "  Table {{ offered: {offered}, approved_by: {approved:?}, keys: &["
    );
    for k in entries.keys() {
        let _ = write!(out, "{k:#018x},");
    }
    out.push_str("], entries: &[\n");
    for b in entries.values() {
        let forms = match &b.text {
            Some(t) => format!("Forms::Text({t:?})"),
            None => format!(
                "Forms::Plural([{:?}, {:?}, {:?}, {:?}])",
                b.plural[0], b.plural[1], b.plural[2], b.plural[3]
            ),
        };
        let _ = writeln!(
            out,
            "    Entry {{ reviewed: {}, forms: {forms} }},",
            b.reviewed
        );
    }
    out.push_str("  ] },\n");
}
