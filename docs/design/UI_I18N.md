# App UI translation (APP-111, issue #305)

Status: **reviewed** (Fable, 2026-12-17; the review is a separate file, not reproduced here). **Phase 1 is
implemented** on `feature/ui-i18n` with the reduced 0.1.4 scope; see "Review outcome" below. The sections after it
are the design as reviewed; where phase 1 differs, the Review outcome says so.
Base: `release/batch-0.1.4` at `0e365d5f`.

Tags used below: **[measured]** = counted in this tree with the method in Appendix A. **[estimate]** = reasoned, not
measured. **[verify]** = a claim about a library or OS behaviour that must be checked before it is relied on. No
benchmark was run for this document, so it makes no performance claims. §6 lists what to measure.

## Review outcome (2026-12-17, phase 1)

Written by the implementer. The review's own text is in `docs/reviews/ui-i18n/FABLE_UI_I18N_2026-12-17.md` (kept
outside the repository); this section only says how each of its required changes M1–M13 is met in code, what is
not done yet, and where phase 1 departs from it. The decision record for the reduced scope is in the collaboration
log of the same date.

**Owner decision, 2026-12-17.** Environment labels and plates (PROD, STG, LAB, ADMIN, LOCAL, LEGACY, LAN, TELNET),
and every word that logic depends on, stay English in every UI language, plate names in tooltips included.
Everything else of the main interface is translated (buttons, menus, tooltips, dialogs, Settings). M2 is
recognition only: a localized production word makes a session PROD; its plate still says PROD.

**Reduced scope for 0.1.4.** Phase 1 is the framework plus the safety work the review requires, proven on two real
safety surfaces. Phase 2 converts whole surfaces in this order: workspace chrome (sidebar, tabs, status bar, menus,
palette), Settings, the session editor, connect and auth cards, Files actions, common errors. Number and date
formats stay English in 0.1.4. Packaging metadata, search folding and zh-CN on the website are out of 0.1.4.
Release gate: English output unchanged, not translation coverage.

### How each required change is met

| | Met by | Not done yet |
|---|---|---|
| M1 behaviour never depends on the language | Only `apps/desktop` may depend on `myxterm-l10n`: `deny.toml` (`wrappers`) and `cargo xtask l10n check` (from `cargo metadata`) both fail otherwise. | |
| M2 localized production words | `crates/sessions`: 17 production words of the shipped languages (`prod`, `produktion`, `producción`, `produção`, `прод`, `продакшн`, `бойовий`, `生产`, `线上` …) compared case- and accent-folded; tests in `sessions` and `workspaces`. The plate stays `PROD`. | |
| M3 key lifecycle | Key = FNV-1a 64 of `ctx`, singular and plural, 16 hex digits in tables and catalogs alike; the build recomputes it from `src`. `cargo xtask l10n carry <old> <new>` moves a translation and writes `carried_from`. `check` fails on a one- or two-word message used at more than one place without `ctx`. `trn!` takes exactly one count by its signature. | The CI job summary line "N safety entries carried" (the command prints it; CI does not collect it yet). |
| M4 feature PRs don't touch catalogs | A language catalog holds only entries with a translation; staleness is computed by `check` and `status`; file locations live only in the generated `l10n/app/source.toml`. A feature PR's CI checks that the index is current, `check` and `audit`. | `xtask l10n sync` (writes `stale_since`/`old_src`); nothing needs it while no catalog is reviewed. |
| M5 no per-frame allocation | `tr!` returns `&'static str` for static text, cached per call site; it goes to GPUI with `SharedString::new_static`. `check` refuses `SharedString::from(tr!(…))`. Counting-allocator tests: `crates/l10n/tests/alloc.rs` (lookup allocates nothing) and `apps/desktop/tests/l10n_alloc.rs` (a Cyrillic draft borrowed, not copied; text with values: one allocation). | |
| M6 identity strip | `apps/desktop/src/strip_fit.rs`: every part is measured with the platform's shaper (per face and size, cached), and gives way in one written order (UI_SPEC §5): pane buttons, the note's long form, saved password and BREAK, LOG, the session state, the note's short form; plates, kind and host never. The note is never cut. Tests: the order, with fixed widths; and on macOS every shipped language plus the pseudo-locale shaped by CoreText at 100 % and 200 %: each PROD note (paste and Ctrl+C/V, both platforms' keys) fits whole on SSH, Telnet and serial strips in 600 px (widest measured 561 px, pseudo-locale; English 531 px). VNC: the armed label's reserved width scales with its shaped translation over the English (English unchanged). | The real-shaping test runs on macOS only; Windows (DirectWrite) and Linux shaping are not measured. No build-time English fallback for a translation that doesn't fit: the test is the gate. |
| M7 safety text | Three states in the crate: `Kind::Safety` on a modal surface shows a current draft with the English original under it (caption "Translation not reviewed yet. Original:"); on a space-limited surface a draft shows English; a stale or failed entry shows English. Buttons (`Kind::Button`) show only reviewed text. `check`: no two buttons of one file with the same words, no added or dropped ellipsis, protected words kept. A fork PR may not add or change `reviewed`/`approved_by` (`check --untrusted-base`, in CI); CODEOWNERS on `l10n/app/`. | The glossary of fixed button verbs: `check` makes the 13 core verbs (Save, Cancel, Delete, Close, Connect, Disconnect, Overwrite, Skip, Rename, Copy, Paste, OK, Open) one translation per language across all `ctx`, unless a `comment` says why (error level, always enforced; also zh-CN punctuation and quotes, and a length and zh-CN spacing warning: `l10n/README.md`). Still required before any safety button is marked reviewed: the reviewed glossary itself, and `check` comparing a safety button with it. The back-translation rule is process, not code. de, es, fr, pt-BR, uk and zh-CN have no native reviewer: their safety text will show draft-plus-English (modal) or English (strip) for an open-ended time. Only ru can be reviewed, by the owner. |
| M8 numbers and typed tokens | The session editor's forwards hint takes `allow-network`, `L`/`R`/`D`, separators and flags as placeholders from constants (`sessions::ALLOW_NETWORK`); a test checks them. Numbers are English-formatted in 0.1.4. | Composing "Settings › Files › Edit with" from its label slots: guarded by a test that the setting's path is the row's own, not composed. The y/n grep is for phase 2. |
| M9 grid, logs, files stay English ASCII | A test scans `local_notice` and the X11 status line: no `tr!`, ASCII only. The engine marker is one shared constant (`remote_display::ENGINE_USAGE_MARKER`) on both sides; the auth card compares `ssh::ErrorKind`, not a word. Session log headers are untouched (M1 keeps `l10n` out of that crate). | |
| M10 migration gate | `cargo xtask l10n audit` with `l10n/migrated.txt` (close sheet, language module, strip fit), a CI step in both workflows. The pseudo-locale leaves placeholders, plates, protected words and keys alone (tests). | |
| M11 English unless installed | The language is English until `main()` calls `lang::install_at_start()` on the GUI path; tests and CLI paths never call it. Tests that want a language use `with_lang`, which is per thread (stronger than the serialized global the review asks for: parallel tests can't see each other's language). | |
| M12 prove it on real safety files | `admin::paste_card_body` and `close_sheet.rs` are converted, with tests that English reads exactly as before and that a draft comes with its original. The Language row in Settings is hidden while fewer than two languages are offered (today: English only). | The §6 time measurements are not recorded; only the allocation thresholds are tested. |
| M13 OS language only when reviewed | `choose()` follows the OS list only for a language that is offered and has `approved_by` set; otherwise English, plus a one-time note that a draft exists for the OS language. A chosen language in Settings applies at the next start. | |

zh-CN: the catalog is empty and not offered. Han line breaking, missing glyphs without CJK fonts and IME
Enter/Esc are checks that must pass before zh-CN is offered; none is done yet.

### Phase 2b: Settings and the session editor (APP-111)

`settings_page.rs` and `session_editor.rs` are in `l10n/migrated.txt`. How the parts the design left open were done:

- **The `SETTINGS` table stays a `const`.** Its texts are `Msg(|| tr!("…").into())`: a function pointer, so a `const`
  can hold a lookup that runs when the text is drawn, and the extractor still sees one `tr!` per text. `Msg::t()` is the
  text in the language shown; `Msg::en()` is the English (ids, tests, search). A text with values (the log file name
  row, where the typed tokens come in as one value) returns a `String`, so `Msg` yields a `Cow`. No static `Slot`
  arrays were needed.
- **Section names** are keys (English text in `SECTIONS` and `SettingDef::section`, marked `not-ui`); the title shown
  is `section_title()`.
- **Settings search** reads the English label, section, help and synonyms, and, when the language is not English, the
  translated ones as well (`matches`). Synonyms are one message per setting, a comma-separated list
  (`ctx = "setting search words"`): a translator writes their own words, free length. The Language row's list has no
  translation (design §5.5: fixed). A test checks that, in the pseudo-locale, a row is found by its shown label and
  by its English label, section and every English synonym.
- **The risky-change list of a PROD session** (`risky_changes`, `new_network_listeners`) stays English in every
  language: it is a diff that the editor compares as text (`needs_confirm`, the "environment: " test) and that an audit
  log reads the same way. Only the sentence around it (`confirm_text`) and the buttons are translated, as safety text
  and buttons (a draft shows English until a native reader reviews it). A test covers it.
- **Where the code compared English text**, it now compares what the text stood for: the VNC tunnel list tests
  `h.proxied` instead of the words "uses a proxy".
- **Default session names** the editor writes into data ("Local shell", "{short} console") are written in the
  language active when saved, as §3.3 says; names with a protocol word ("telnet host", "mosh host", "WSL distro")
  are not translated.

### Day-2 go/no-go

Framework and safety fixes: **green** on macOS (build, tests of the touched crates and the desktop app, workspace
clippy with `-D warnings`, `fmt --check`, clippy of the translation crate for `x86_64-pc-windows-msvc`, the
counting-allocator tests, `l10n check` and `audit`). English text is unchanged: the tests that compare English strings
(close sheet, paste card, strip notes, forwards hint) pass with their English expectations as before. The tests of
the strip's old width estimate were rewritten for the measured model, and one test's cases of when the short note
form shows changed, because widths are now measured instead of estimated; the words shown are the same. **Go** for the framework in 0.1.4.
No language is offered yet: Russian has machine drafts only (`offered = false`, not approved), and offering it
needs the phase 2 surfaces, the button glossary and the owner's review. Until then the framework ships dark and
the app is English. Nothing of this has been checked on a screen; Windows and Linux are verified by CI only.

## 0. Owner decisions (fixed)

- UI languages: English (default and source), German (de), Spanish (es), French (fr), Brazilian Portuguese (pt-BR),
  Russian (ru), Ukrainian (uk). These are the website's 7 languages.
- Simplified Chinese (zh-CN) is planned as the 8th, for the app and for the website.
- Free, offline, no accounts. No translation service is called at runtime.
- The language follows the OS by default. Settings can override it.
- Target: 0.1.5.

## 1. Summary of the proposal

1. **Library: a small in-house layer (option c), not Fluent, gettext or rust-i18n.** English stays in the code,
   inside a `tr!` macro. Each message is keyed by a hash of its English text, the same way `scripts/website/i18n.py`
   keys website segments. Catalogs are one TOML file per language, shaped like `website/i18n/<lang>.toml`. A build
   script turns them into static tables. A lookup returns `&'static str` and allocates nothing. Messages with values
   allocate one `String`, as `format!` does today.
2. **Plurals:** CLDR categories (one, few, many, other). The rules for the 8 languages are written by hand and tested
   against CLDR's sample numbers. **Placeholders:** named, and checked at compile time against the English text.
   Translations are checked in CI.
3. **Switching:** the language changes at the next start (`Needs::Restart`, which already exists in the Settings
   schema). The code rules below keep live switching possible later.
4. **Safety text is never worse than English.** Plates (PROD, STG, LAB, ADMIN, LOCAL, LEGACY, LAN, TELNET) and
   protocol names stay in English. A safety message whose translation is stale or not yet reviewed by a native
   speaker shows the English text. CI checks placeholders, protected words, quoting and a minimum length.
5. **Layout:** no width constant may be derived from English text. Widths are measured with the text system and
   cached, as `command_bar.rs` already does. A pseudo-locale (accented text, about 40 % longer) ships in phase 1, so
   width bugs and missed strings show up before any translation exists. RTL is out of scope.
6. **Search:** the palette and Settings search match the translated text and the English text.
7. **Phases:** (1) framework and the Settings language row; (2) strings moved file by file, with English output
   unchanged; (3) six translations, native review through GitHub issues; (4) zh-CN with CJK fonts. The website's
   zh-CN is a separate track (§13).

## 2. Scope

In scope: every string the desktop app shows. That includes window chrome, menus (also the macOS menu bar),
the command bar, the palette, Settings, sheets and dialogs, cards, toasts, tooltips, status text, empty, loading and
error states, and the About screen. It also includes user-facing text produced in other crates (§5.7) and installer
metadata (§5.8).

Not in scope:
- Terminal content, remote data and user data. These are never translated (§3.3).
- **RTL languages** (Arabic, Hebrew, Persian). No RTL layout work is planned. APP-111's name in `docs/features.toml`
  says "RTL-safe chrome"; that wording should change to "RTL out of scope" when this design is accepted.
- Translating documentation inside the app. The app has no built-in docs; links go to the website, which has its own
  translation pipeline.
- Number and date formats beyond decimal separators, digit grouping and month names (§5.4).

## 3. Survey

### 3.1 Size of the job [measured]

`apps/desktop/src`: 77 files, 113,008 lines (the earlier survey said about 104k; the 0.1.4 batch added code).

Candidate user-visible string literals outside `#[cfg(test)] mod` blocks, grouped by the code around them. "Unique"
counts identical text once. "Words" are Latin-letter words in the unique strings, with placeholders removed.

| Kind | Occurrences | Unique | Words |
|---|---:|---:|---:|
| Labels and other static text | 1,571 | 1,310 | 7,845 |
| `format!` strings with values | 699 | 659 | 4,806 |
| Error text | 317 | 284 | 2,246 |
| Text in `match` arms (enum to text) | 125 | 122 | 560 |
| Dialog, confirmation and title text | 113 | 104 | 493 |
| Placeholders and keyboard hints | 71 | 67 | 651 |
| Tooltips | 66 | 58 | 574 |
| Status-bar and status text | 50 | 49 | 210 |
| Command table (menus, palette, command bar), incl. section names | 156 | 89 | 284 |
| Settings schema (label, help, section) | 128 | 96 | 1,739 |
| macOS app and Window menus (`main.rs`) | 10 | 10 | 18 |
| Toasts | 7 | 7 | 25 |
| **UI total** | **3,313** | **2,731** | **18,371** |
| Settings synonyms (search only, see §9) | — | 312 strings | — |
| Not UI (logs, `expect`/`panic`, selectors), excluded | 189 | — | — |

Structure behind those numbers:
- 72 commands in one table (`palette::commands()`), shown in the command bar, the in-window menus, the macOS menu
  bar and the palette. 6 menu names in `palette::MENUS`.
- 45 settings in `settings_page::SETTINGS: [SettingDef; 45]`, in 9 sections. 312 synonym strings.
- Of the 2,768 unique strings (synonyms included), 1,275 have 20 characters or fewer, so they are buttons, labels and headings, where expansion
  hurts most. 224 have 100 characters or more (help text and explanations). The median is 22 characters; the longest
  is 836.
- English UTF-8 text of those 2,768 strings: about 114 KB.

Largest files by candidate strings: session_editor 342, settings_page 259, workspace 239, palette 170, vnc_view 160,
files_panel 158, rdp_view 157, credentials_view 133, terminal_view 113, keys_view 107, workspaces_view 97,
update_view 86, auth_card 82, commander 80, sidebar_tree 74, run_on_view 73, connect 70, nettools_view 67.

The heuristic's error: a sample of 100 strings had roughly 10 that are not UI text (product names like "Remmina",
ssh_config keys like "ConnectTimeout", a code fragment), and it misses short lower-case words ("now", "min", "h").
Read the totals as ±15 %. The earlier survey's "about 2,600" agrees with this.

**Outside the UI crate** [measured, same method, excluding `tests/`, `benches/` and `vendor/`]:
- `crates/` (186 files, 122,059 lines): about 2,190 unique candidate strings, of which about 950 are error text.
  Most are `Display` texts of errors, which the UI shows as details. The crates with the most: files (lib 155,
  scp 58), vnc (policy 130, sequence 33), sessions (lib 69, mobaxterm 57, putty 43, securecrt 40), ssh (proxy 67,
  keys 53, client 42, known_hosts 34), vault (external 63, credentials 39, askpass 30), tunnels (runner 61, stdio 55,
  lib 31), rdp (lib 32, proto 29), update.
- Some crates hold real UI labels, not only errors. Examples: `vnc/src/policy.rs` ("Connect without TLS…",
  "Not connected: PROD needs encryption") and `update` ("Skip this version").
- Error types: `ssh` and `ftp` use `thiserror` (20 `#[error]` each); 18 crates have hand-written `Display` impls.
  `ssh::Error::category()` returns an id ("network", "host-key", "auth"…), which `auth_card.rs` shows to the user
  as is: "Couldn't connect (network)".
- `engines/` (rdp-engine, vnc-engine): about 88 unique strings, mostly in `rdp-engine/src/main.rs` (48) and
  `redirect.rs` (26). They cross the IPC boundary as free text in `Event::Failed { kind, phase, message }` and
  `Event::Closed { reason }`. `FailKind` and `FailPhase` are already typed enums.
- Installers and metadata: the macOS `Info.plist` built in `xtask/src/bundle.rs` (`NSAppleEventsUsageDescription`,
  `NSHumanReadableCopyright`; no `CFBundleLocalizations`). The MSIX `AppxManifest.xml.in` (`Description`,
  `<Resource Language="en-us"/>` only). The MSI `myxterm.wxs` (`Language="1033"`). Linux
  `org.myxterm.MyXterm.desktop` (`GenericName`, `Comment`) and `.metainfo.xml`. The Store listings.
- About (`about.rs`): credits, licence, privacy lines, and the "Copy system info" block. That block stays in English
  (§3.3).

### 3.2 Code patterns that block translation [measured]

These must be rewritten in phase 2. Wrapping them in `tr!` alone would produce wrong grammar.
- **English plural suffixes:** 76 sites of `if n == 1 { "" } else { "s" }` or the same pattern, plus helpers
  `close_sheet::plural`, `cold::noun`.
- **English list grammar:** 27 `.join(", ")` / `" and "` sites (for example the close sheet's "the Files panel,
  Commander “x” and 2 transfers in progress").
- **Surgery on English text:** `close_sheet.rs:175` `s.title.replacen("Close", "Disconnect", 1)`.
- **Sentences assembled from fragments:**
  - `admin::paste_card_body` puts `" into a PROD session"` in the middle of "You're about to paste…".
  - `close_sheet` chooses "it" or "them".
  - `rdp_files::clean_name` returns `Err("is a hidden file")`, and the caller appends it to a file name.
  - The identity strip builds "{shell} on {host}" and "  ·  via {jump}".
- **English text used as a key:**
  - `c.section == name` (`main.rs:371`, `workspace.rs:7936`) and `d.section == "Logging"` / `"Terminal"`
    (`settings_page.rs:2277, 2306`).
  - `palette::MENUS` holds both the ids and the titles.
  - `category == "cancelled"`, while the raw category is also shown.
- **Width estimated from English character counts:** see §8.2.

### 3.3 What must not be translated

| What | Where in the code | Rule |
|---|---|---|
| Log lines, stderr, session logs | `eprintln!`, `tracing`, `crates/sessionlog`, `edit_copy` "myxterm: edit #…" | English. Never `tr!`. |
| Anything written to a file | `settings.toml` keys and values (`compact`, `wide`), session files (serde names), workspaces, the environment-label export (`myxterm-environment-labels.toml`), `.rdp` files, known_hosts | Data, not UI. |
| CLI output used by scripts | `--version`, `--paths`, `--self-check`, `--proxy-connect`, `--proxy-exec`, `--apply-update`, `--install-msi` (`main.rs:506-581`) | English. Stable for scripts. |
| Diagnostics pasted into issues | About's "Copy system info", `self_check` output | English, so maintainers can read every report. |
| Test selectors and ids | 38 `debug_selector` sites, 106 `.id("…")` sites, `key_context` names, command ids (`a-new`), button ids (`cb-new`), GPUI action names (the menu test at `main.rs:826` compares them) | Ids. Never `tr!`. |
| Protocol strings | ssh_config keys and values (`ControlMaster=no`), env names (`LANG`, `LC_ALL`, `TERM`, `SSH_AUTH_SOCK`, `BW_SESSION`), terminal types (`xterm-256color`), `PROTOCOL_SSL`, algorithm names, `rwxr-xr-x`, `COM1`/`LPT1`, URL schemes, `SHA-256` | Shown verbatim, also inside translated sentences (as placeholders). |
| Text compared in tests | 335 assertions with English text in the desktop test modules, more in the crates | Tests run in English, always (§10.4). |
| Setting ids and policy lock ids | `SettingDef.id`, `Policy.locked` ids, environment ids (`prod`, `staging`) | Ids. The *reason* text in a policy is the admin's, shown as written. |
| Plates | PROD, STG, LAB, ADMIN, LOCAL, LEGACY, LAN, TELNET (`workspace::env_label`, `admin::TAG`, `terminal_view` strip kinds) | English in every language (§7). |
| Remote and untrusted data | server banners, keyboard-interactive prompts, remote file names, server error text, RDP/VNC server messages, GitHub release notes | Shown as received. |
| User data | host, session, folder and tab names, custom environment labels | Never translated. A default name the app writes into data ("New folder") is written in the language active at that moment; from then on it is data. |
| Product and protocol names | MyXterm, SSH, SFTP, RDP, VNC, Telnet, mosh, X11, WSL, PowerShell, Bitwarden, 1Password, KeePassXC, Apache-2.0… | As in the website glossaries' "Never translated" lists. |
| Child-process locale | `connect.rs` sets or forwards `LC_ALL`/`LANG` for shells and mosh | The UI language never changes the locale of local shells or of what is sent to remote hosts. |

### 3.4 Existing structures that constrain the design [measured]

- **`SETTINGS: [SettingDef; 45]`** is a `const` array whose fields are `&'static str`: `section`, `label`, `help`,
  `synonyms`. A runtime lookup cannot run in a `const` initializer. The proposal turns it into a `static` whose text
  fields are `&'static Slot` (§5.3). Choice labels live in compile-time-checked `const` arrays (`MOUSE_PASTE_LABELS`,
  `TAB_WIDTH_LABELS`, `PLUS_OPENS_LABELS`); these become `static` arrays of `&'static Slot` too. `UI_SCALE_LABELS`
  ("100%"…) stays, except the per-language percent sign ("100 %" in de and fr).
  `matches()` builds `label section help synonyms` with `format!` and `to_lowercase` for every setting on every
  keystroke.
- **Command table:** `palette::Cmd { id, section, icon, label, shortcut, action, menu }`. `commands()` builds a new
  `Vec` each call; the command bar calls it during render (`command_bar.rs:346`).
  - Search: `fuzzy_lowered(query, label)`, and the section with −6. It lower-cases every text on every keystroke.
  - `Item::group()` returns the captions "Open tabs", "Recent hosts", "Hosts", "Commands", "Workspaces".
- **Menu bar:** `main.rs::menus()` builds the macOS menus from the same table at start. It adds a hand-written app menu
  ("About MyXterm", "Check for Updates…", "Settings…", "Services", "Quit MyXterm") and a Window menu ("Minimize",
  "Move Tab Left/Right"). It filters by `c.section == name`. The in-window menus (Windows/Linux) use the same filter in
  `workspace.rs:7936`. The command bar measures menu-title widths with `text_system().shape_line` and caches them in
  `bar_metrics`. That is the pattern every width should follow.
- **Shortcut labels:** `platform::key(mac, other)` picks a `&'static str` at compile time ("⌘N" / "Ctrl+Shift+N").
  `palette::shortcut_keys()` splits it into keycaps on `+` or on the mac symbols. Hints spell keys inside sentences
  ("Enter: sign in · Tab: the checkbox, Space ticks it · Esc: cancel").
- **Fixed widths:** §8.2.
- **Fonts:** `theme::UI_FONT = ".SystemUIFont"`. `MONO_FONT = "JetBrains Mono"` (bundled, 816 KB) with fallbacks
  SF Mono, Menlo / Cascadia Mono, Consolas / DejaVu Sans Mono, Noto Sans Mono. None of these has CJK glyphs.
- **IME:** `text_input.rs`, `terminal_view.rs` and other inputs implement GPUI's
  `replace_and_mark_text_in_range`, so composition exists. It has not been tried with a Chinese IME.
- **Locale crates already in the tree:** `sys-locale` (through cosmic-text, Linux text stack) and ICU4X 2.x core
  crates (`icu_segmenter`, `icu_properties`, `icu_normalizer`, `icu_locale_core`, `zerovec`, `tinystr`) through GPUI.
  `deny.toml` allows MIT, Apache-2.0 and Unicode-3.0, and rejects LGPL.

### 3.5 What the website already has, for reuse [measured]

- `scripts/website/i18n.py` (1,832 lines, stdlib Python):
  - Segments are keyed by the first 12 hex digits of SHA-256 of the normalized English source.
  - One TOML catalog per language with `src`, `tgt`, `stale_since` and `old_src`.
  - Similar old text is carried over as a starting point when the English changes.
  - `fact = true` entries must never be stale.
  - Translations are untrusted input: only the source's markup is allowed, and placeholders are checked.
  - Banned phrases, protected terms, and `indexable = false` until a native reviewer approves.
  - `extract` / `build` / `check` / `status`.
  - Plural forms for UI strings in `releases.js` as `entries_one/few/many/other`.
- `website/i18n/glossary.<lang>.md` for de, es, fr, pt-BR, ru, uk:
  - "Never translated" lists: products, protocols, plates PROD/STG/LAB.
  - Fixed terms, register (formal Sie / vous / вы), typography.
  - **They currently say "the app's own UI labels stay in English, because the app is in English".** That rule must
    change when a language ships in the app (§10.3).
- The process on the website's contributing page: native reviewers comment on PRs or send PRs against the catalog,
  are credited by name, and a language is indexed only after review.

The proposal reuses the key scheme, the catalog shape, the stale model, the "facts" idea (here: safety entries), the
untrusted-input rules, the glossaries and the review process. The website's Python tool itself is not reused for
extraction: it parses HTML, and the app's source is Rust (§10.1).

## 4. Options compared

| | (a) Fluent (`fluent-bundle`; `i18n-embed-fl` for checked `fl!`) | (b) gettext `.po`/`.mo` (`gettext-rs`, or the pure-Rust `gettext` crate) | (c) In-house tables (proposed) | (d) `rust-i18n` |
|---|---|---|---|---|
| Plurals (ru/uk/pl rules) | Full CLDR through `intl_pluralrules`. Translators write selectors, so a language can add forms. Best in class. | `Plural-Forms` C expression in the header, evaluated at runtime; handles ru/uk/pl. | CLDR categories. Hand-written integer rules for the 8 languages, tested against CLDR samples (§5.4). | No CLDR plural categories as far as we know [verify]. |
| Placeholders | Named (`{ $host }`); checked at runtime only. By default it inserts Unicode bidi isolation marks (U+2068/U+2069) around every value; `set_use_isolating(false)` turns that off. | None built in; `{}` replaced by hand at runtime. | Named `{host}`. The English is checked at compile time; translations are checked in CI and again in build.rs. | `%{name}`, runtime only. |
| Compile-time safety | None in `fluent-bundle`. `i18n-embed-fl` checks message ids and argument names against the fallback `.ftl` [verify]. | None. | The macro checks args against the English placeholders. CI fails when a catalog is out of date. | Missing keys return the key; nothing checked at compile time [verify]. |
| Allocation for static text | `format_pattern` returns `Cow`, borrowed for a plain message [verify]. But the bundle owns the strings, so `'static` needs a leaked bundle, and each call is a `HashMap` lookup by id. | The `gettext` crate parses `.mo` into a `HashMap` of owned strings; each call is a hash lookup. | `&'static str` from a static table. Per-call-site cache: one atomic load and an index (§5.3). | `Cow` [verify]; global locale and a hash lookup per call. |
| Binary size | `fluent-syntax` parser + `intl_pluralrules` + `unic-langid` + memoizer; a few hundred KB [estimate]. FTL text embedded. | Small; `.mo` embedded. | Small code; tables only. | Small; catalogs embedded. |
| Startup | FTL for the chosen language (and English) parsed at start, about 100–250 KB of text [estimate]. | `.mo` parsed into maps, allocations per entry. | Nothing parsed. Tables are static data; the OS pages in only what is read. | Maps built on first use [verify]. |
| Licence | Apache-2.0 / MIT. OK. | `gettext-rs` builds GNU gettext (LGPL-2.1+): **rejected by `deny.toml`**, and awkward with MSVC. The pure-Rust `gettext` crate: MIT. OK. | Ours (Apache-2.0). | MIT. OK. |
| Maintenance | Mature format, Pontoon and Weblate tooling. The Rust crates have had a slow release cadence [verify]. | Mature format, the best translator tools (Poedit, Weblate). No Rust extractor in GNU xgettext; needs `xtr` or our own. | We own about 3k lines (runtime, macro, xtask, tests) [estimate]. Our TOML layout is not understood by generic tools; the website's translators already use it. | One company maintains it [verify]. |
| Fit with the website | New format, new workflow. | New format, new workflow. | Same keys, catalog shape, stale model and review as the website. | Different keying (ids). |

Why (c):
- Only (c) gives `&'static str` for static text without leaking a bundle or hashing per call.
- Only (c) and `i18n-embed-fl` check placeholders at compile time; (c) checks them against the English text at the call site.
- Only (c) reuses the website's proven workflow and its translators' habits as they are.
- The costs are owning about 3k lines and no off-the-shelf translator tool. The second matters little: the website
  already works this way, and its reviewers send PRs against TOML.

Fallback if the review rejects owning this code: (a) with `i18n-embed-fl`, the bundle leaked into a `static`,
`set_use_isolating(false)` (the app treats bidi controls as dangerous elsewhere; see `rdp_files::clean_name`), and
the plates and placeholders rules of §7 written as a custom lint over the `.ftl` files.

## 5. Design

### 5.1 Crates and files

```
crates/l10n/            runtime: Lang, current language, Slot/Msg, plural rules, list and number helpers.
                        No dependencies outside std. Any crate may use it.
crates/l10n-macros/     proc macros tr!, trn!: key hash, placeholder check, slot creation.
crates/l10n-tables/     build.rs reads l10n/app/*.toml and generates one sorted static table per language.
                        Only the desktop binary depends on it; it registers the tables at startup.
xtask l10n extract|check|status|pseudo
l10n/app/<lang>.toml    one catalog per language for the whole app (de, es, fr, pt-BR, ru, uk, later zh-CN)
```

Keeping the tables in a separate crate means a translation edit does not change the API of `l10n`. The crates that
only call `tr!` then need not rebuild. The desktop crate still rebuilds when the tables crate changes; the cost is to
be measured (§6).

### 5.2 The macros

```rust
tr!("Settings")                                   // -> &'static str (no allocation)
tr!(ctx = "menu", "View")                         // a context splits homonyms; it is part of the key
tr!(note = "Button. Keep it short.", "Save & connect")   // note for translators, extracted to the catalog
tr!("Close “{host}” (PROD)?", host = name)        // -> String; one allocation, like format!
tr!(safety, "…")                                  // a safety-surface message (§7)
trn!(n = lines,
     one   = "You're about to paste {n} line into a PROD session.",
     other = "You're about to paste {n} lines into a PROD session.")   // CLDR category of n
```

Compile-time checks in the macro:
- the first argument is a literal, never built at runtime;
- each `{name}` in the English has exactly one argument, and no argument is left over;
- `trn!` has `one` and `other`, both use `{n}`, and they have the same other placeholders;
- there are no positional `{}` placeholders.

An English literal that is not in the catalogs yet still compiles. It shows English until `extract` runs, and CI fails
in the meantime. Adding a string never blocks a local build.

Rule for the code: **store message identity, not rendered text.** State keeps enums or ids (a `FailKind`, a toast's
message enum with its values) and renders the text when drawn. Phase 2 applies this rule where it is cheap. It is what
makes a later live switch possible.

### 5.3 Keys, tables, lookup

- Key: 64-bit truncation of SHA-256 over `ctx \0 normalized English` (the catalog shows the first 12 hex digits, as
  on the website). For plurals the key covers all English forms.
- `build.rs` in `l10n-tables` writes, per language, a static array sorted by key. Each entry holds the key and the
  text, or the pre-parsed pieces (`Lit(&'static str)` / `Arg(u8)`) for messages with values, or one set of pieces per
  plural category. Argument numbers follow the order of the English placeholders, so a translation may reorder them.
- `Slot { key, en, cell: AtomicU32 }` is created by `tr!` as a `static` at the call site. Its `get()`:
  1. If the language is English, return `en`. That is one relaxed atomic load.
  2. Otherwise, if `cell` holds an index for the current language generation, index the table. That is one more
     atomic load.
  3. Otherwise, binary-search the table (about 12 comparisons for 3,000 entries), store the index or "missing", and
     return the text, or `en` when missing.

  So each call site searches at most once per language. No hashing at runtime, no allocation.
- Static tables like `SETTINGS` become `static` (not `const`) arrays whose text fields are `&'static Slot`. A static
  initializer may refer to other statics, and `Slot` is `Sync`.
- GPUI: `SharedString::from(&'static str)` borrows without allocating [verify at the pinned GPUI rev], so
  `.child(tr!("Settings"))` costs what `.child("Settings")` costs today.
- A message with values builds one `String`, with capacity computed from its pieces and arguments. That is the same
  count as today's `format!`.

### 5.4 Plurals, lists, numbers, dates

Plural rules for whole numbers (the UI counts things; it never shows plural forms for fractions):

| Language | Categories | Rule for integers [from CLDR; verify against CLDR `plurals.xml` samples in a test] |
|---|---|---|
| en, de | one, other | one: n = 1 |
| es | one, many, other | one: n = 1; many: n ≠ 0 and n % 1,000,000 = 0 |
| fr, pt-BR (CLDR `pt`) | one, many, other | one: n = 0 or 1; many: n ≠ 0 and n % 1,000,000 = 0 |
| ru, uk | one, few, many | one: n%10 = 1 and n%100 ≠ 11; few: n%10 in 2..4 and n%100 not in 12..14; many: the rest |
| zh-CN | other | — |
| (pl, for later) | one, few, many | one: n = 1; few: as ru; many: the rest |

The rules are about 40 lines. A test feeds every `@integer` sample from CLDR's plural data for each language and
compares. Adding a language means adding its rule and its samples. If the language list grows past a handful,
switch to `icu_plurals` (Unicode-3.0, allowed; its core crates are already in the tree through GPUI). The size cost is
to be measured.

`xtask l10n check` requires, for each language, exactly its categories. A ru entry with `tgt_one` and `tgt_other` but
no `tgt_few` fails.

Lists ("A, B and C"): `l10n::list(&[…])` with per-language separators and conjunction, taken from the catalog
(de "und", es "y", fr "et", pt "e", ru "и", uk "і", zh "、" and "和"). It replaces the 27 English joins.

Numbers: the decimal separator and digit grouping per language (en "4.2 KB", "1,234"; de/es/pt "4,2 KB", "1.234";
fr/ru/uk "4,2 KB", "1 234" with a no-break space, narrow in French; CLDR data decides each detail [verify]). Used through an explicit `l10n::num(n)` placeholder value,
never implicitly. Unit symbols (B, KB, MB) stay. Note: `file_list::human_size` says KB and `zmodem_card` says KiB for
the same binary units. That is a separate, pre-existing inconsistency.

Dates: `file_list::modified_label` uses English month abbreviations and "now", "min", "h", "d". These become catalog
entries, with a per-language pattern ("Sep 17" / "17. Sep." / "17 сент." / "9月17日"). The format follows the UI
language, not the OS regional format (open question 7).

### 5.5 Choosing the language

Order:
1. `MYXTERM_LANG` (env; for screenshots, support and translators).
2. The setting `ui_language` (`system`, `en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `uk`; later `zh-CN`).
3. The OS preferred-language list, first supported entry wins.
4. English.

The setting can be locked by policy like any setting (its id is `ui_language`).

OS sources:
- **macOS:** the preferred-languages list (`CFLocaleCopyPreferredLanguages` / `NSLocale.preferredLanguages`). It
  reflects the per-app language override in System Settings → General → Language & Region → Applications, but only
  for apps whose `Info.plist` lists `CFBundleLocalizations` [verify]. Phase 3 adds that key. It also lets AppKit draw
  its own UI in the same language: open/save panels and auto-inserted menu items [verify].
- **Windows:** `GetUserPreferredUILanguages` (the display language), not `GetUserDefaultLocaleName` (regional
  format).
- **Linux:** `LANGUAGE` (colon list), then `LC_ALL`, `LC_MESSAGES`, `LANG`. `C`, `POSIX` and `C.UTF-8` mean English.
- `sys-locale` (MIT/Apache-2.0, already in the tree on Linux) covers the three if its macOS and Windows calls are
  the ones above [verify]. Otherwise about 60 lines in `platform.rs`, which owns OS differences.

Matching: exact tag first (`pt-BR`), then the language (`de-AT` → de, `es-MX` → es, `fr-CA` → fr). Later `zh-Hans-*`
and `zh-SG` → zh-CN. Mappings that are not obvious (`pt-PT` → pt-BR? `zh-TW`/`zh-HK` → zh-CN or English?) are open
question 8. The user's list is walked in order: a user with `["be", "ru", "en"]` gets Russian.

The Settings row:
- Appearance → "Language", a list picker (9 entries do not fit a segment control).
- Entries: "System (Deutsch)", showing what the system choice resolves to, then each language by its own name
  (Deutsch, Español, Français, Português (Brasil), Русский, Українська, English).
- A language whose catalog no native speaker has approved yet carries "not reviewed yet" (§10.3).
- Its synonyms include "language" and the word for language in every supported language. A user stuck in a language
  they cannot read can still find it: Sprache, idioma, langue, língua, язык, мова, 语言.
- `Needs::Restart`.

### 5.6 Switching: at the next start

The language is fixed for the process. Changing it shows the existing "applies at next start" marker. There is no
"Restart now" button: a restart must never happen over live sessions, and the app has no "restart when idle" path
today.

Why not live in 0.1.5: much rendered text is stored, not re-rendered, today. Examples are toasts, failure messages,
tab titles of tool tabs, `bar_metrics` and the macOS menus (`cx.set_menus` runs once). A live switch would leave a
mix of languages until each piece is rebuilt. Restart-only is honest and simple.

A live switch stays possible later:
- the slot already carries a language generation;
- `cx.set_menus` can be called again;
- `bar_metrics` can be dropped;
- §5.2's rule moves state towards ids.

### 5.7 Text from other crates and the engines: three tiers

1. **Typed, translated in the UI crate.**
   - Errors and states that have a kind get the kind translated: `ssh::Error::category()`, `rdp::FailKind` and
     `FailPhase`, `rdp::Stage`, and the VNC policy decisions.
   - The UI crate owns the wording. Crates return enums with values, not sentences.
   - Phase 2 moves the real UI labels out of `vnc/src/policy.rs` and `update` this way. This also fixes
     "Couldn't connect (network)", which shows a raw id.
2. **Raw details, kept in English.**
   - `Display` text of errors from crates, the `message` and `reason` strings from the engines, and OS error strings.
   - They are shown as "Details" under a translated heading, in the mono font as today, and are copyable.
   - They are technical, often quoted in bug reports, and frequently embed remote text.
   - Translating 950 error strings across 18 crates would add a dependency on `l10n` to protocol crates for little
     gain.
3. **Import reports** (MobaXterm, PuTTY, SecureCRT) that list skipped entries with reasons. The reasons become enums
   in `sessions`, translated in the UI (tier 1), so that an import summary does not mix languages within a sentence.

Open question 5 asks whether tier 2 is acceptable.

### 5.8 Packaging and metadata (phase 3)

- **macOS:** `CFBundleLocalizations` with the shipped languages; `InfoPlist.strings` per `*.lproj` for
  `NSAppleEventsUsageDescription` and `NSHumanReadableCopyright`. Generated by `xtask bundle` from the catalogs.
- **MSIX:** one `<Resource Language=…>` per shipped language, and translated `Description`. This affects what the
  Store lists as supported languages. Store listings per language are a separate, manual Partner Center step.
- **MSI:** stays English (`Language="1033"`). The MSI shows almost no UI.
- **Linux:** `GenericName[de]=`, `Comment[de]=` in the `.desktop` file; translated `summary`/`description` in
  metainfo (`xml:lang`).
- winget and Chocolatey manifests: English.

## 6. Performance

Rules:
- **The terminal hot path never sees `tr!`.** That path is PTY/SSH bytes → VT parser → grid → renderer. Text-free
  crates (`terminal`, the parser, the grid) never depend on `l10n`.
- **Static text:** `&'static str`, no allocation, no hashing. After the first lookup per call site and language, each
  call costs one or two atomic loads and an index (§5.3).
- **Text with values:** one allocation per message, as with `format!` today. No new allocation on a path that has none
  today.
- **Search:** the lower-cased (and folded, §9) haystacks of the commands and settings are built once per language
  (at startup or the first search), not per keystroke. Today's code lower-cases every text on every keystroke, so this
  should reduce work. That is to be measured, not claimed.
- **No new work while idle:** no timers, no file watching of catalogs, no polling.
- **Startup:** choosing the language is one OS call plus the settings read that already happens. Tables are static
  data, not parsed. Language selection runs before the first frame and before `cx.set_menus`.

What to measure (none of this has been measured):

| Measurement | How | Proposed limit |
|---|---|---|
| Allocations of `tr!` static path, English and non-English, after first use | `myxterm-alloc-count` test in `crates/l10n` | **0** |
| Allocations of a message with values | same | **1** (the `String`) |
| Cost per `Slot::get` (hit), first lookup (binary search), formatted message | iai-callgrind in `benchmarks/` | report; compare slot vs plain binary search (open question 3) |
| Cold start → first frame, en vs de vs ru | `MYXTERM_TRACE_STARTUP=1`, existing startup bench | no change beyond noise (budget: ≤ 250 ms p50) |
| Frame build p99 under streaming, en vs de | existing frame bench | no change beyond noise |
| Palette per-keystroke time, 10k hosts, en vs de (dual matching) | existing palette/filter bench | within the 10k-sessions row (p99 ≤ 10 ms) |
| Binary size delta: framework only; each language | the per-PR binary-size gate (> +1 % / +300 KiB fails) | report per language |
| Debug and release build time after editing one translation | `cargo build --timings` | report (open question 13) |

Binary size [estimate]: the English desktop text is about 114 KB. Latin-script translations about 140–160 KB each,
Cyrillic about 220–260 KB (2 bytes per letter), Chinese about 100–140 KB (3 bytes per character, fewer characters).
So about 1.0–1.4 MB for all 7 non-English tables, not counting crate messages. Each language PR stays under +300 KiB
if languages land one per PR. Compressing non-English tables would save space but cost a decompression and an
allocation at startup (open question 10). Rows for `PERFORMANCE_BUDGET.md` are proposed once measured.

## 7. Safety surfaces (UI_SPEC §5)

Which messages count as safety messages (`tr!(safety, …)`, and `safety = true` in catalogs):
- PROD and ADMIN confirmations: close, disconnect, delete, overwrite, chmod (`close_sheet.rs`, the files panels).
- The paste confirmation (`admin::paste_card_body`, `paste_guard`).
- Host-key first use, changed, revoked, unverifiable cards (`auth_card.rs`); RDP and VNC certificate cards; "Connect
  without TLS…".
- ADMIN, LEGACY and LAN notes in the identity strip; broadcast/multi-input exclusion; input lock / observe mode.
- Settings lock text; vault unlock and master-password text; the update prompt that never restarts over live
  sessions.

A lint in `xtask l10n check` keeps a list of these modules. Every `tr!` in them must carry `safety`, or an explicit
`not_safety` with a reason.

Words that stay in English in every language:
- The plates PROD, STG, LAB, ADMIN, LOCAL, LEGACY, LAN, TELNET. They are not `tr!` text at all. They are the same
  words on the strip, tab, tree, status bar, Go-to rows and every confirmation (UI_SPEC §5), and the same words the
  website and the screenshots use.
- Custom environment labels are the owner's text.
- Protocol and product names (§3.3).
- Key names on macOS (⌘ ⇧ ⌥ ⌃ ↩ ⎋ ⇥) stay as symbols.

Rules for translated safety text:
1. **Stale or unreviewed means English.**
   - A safety entry is used only when it is current (no `stale_since`) and marked `reviewed` by a native speaker.
   - Otherwise the English text shows, in a translated surrounding UI.
   - A wrong translation of "the host key changed" is worse than English.
   - Open question 4 asks whether to show both.
2. **Same facts:** the same placeholders (host, path, count, fingerprint) and the same protected words (the plates,
   "MyXterm", protocol names).
3. **Host names and paths stay delimited:** the translation keeps quotation marks of its language around `{host}`
   and `{path}` (“…”, „…“, «…», 「…」). The check accepts each language's pair.
4. **Not shorter, not vaguer:**
   - Machine checks can only flag; meaning needs a native reader.
   - The check fails when a translation is under 80 % of the English character count (zh-CN: under 25 %), and
     the entry then needs a reviewer's `length_ok_by`.
   - It also fails on `…` or ellipsis in a translation whose English has none (a sign of shortening).
5. **Never cut:** safety text and safety buttons wrap; they are never ellipsized. A layout test renders each safety
   surface in each language at the minimum window size and at 200 % interface size (§8.3).
6. **Keys in hints are placeholders** filled from the actual binding and the language's keycap names, so a hint can
   never name a different key than the one bound. Examples: "Tab to Close, then ↩ · esc cancels"; "Enter: sign in".
7. **No control, bidi or zero-width characters in any translation** (they could hide or reorder a host name). The
   check rejects them, the build drops such entries, and they fall back to English.

## 8. Layout

### 8.1 Expansion and scripts

Rules of thumb [estimate, from common localisation practice, not measured here]:
- German UI text runs 30–35 % longer than English, more for short strings: labels of 10 characters or fewer can
  double.
- French, Spanish and Portuguese run 15–30 % longer; Russian and Ukrainian 15–30 %, with longer words.
- Chinese has far fewer characters, each about twice as wide as a Latin letter, so its widths are often similar or
  shorter. Line heights need more room.

Rules:
- Buttons and labels size to their text.
- Dialog text wraps (sheets are 680 px).
- Fixed-height rows (tabs, tree rows, strip detail) may ellipsize **non-safety** text, with the full text in the
  tooltip.
- Footers stack their buttons when they do not fit, and keyboard hints go first.
- Tool tab titles get longer: "Netzwerkwerkzeuge", "Сетевые инструменты" in a tab of at most 180 px. They ellipsize
  like host names.

### 8.2 Widths derived from English today [measured] (each becomes measured text width, cached per language)

| Where | What | Why it breaks |
|---|---|---|
| `terminal_view.rs` `NOTE_CHAR = 6.6`, `NOTE_WRAP_SLACK` | The identity strip decides whether the PROD/ADMIN note fits by character count × a Latin average advance (BUG-087) | Cyrillic is wider per character; CJK is about twice as wide. The note may be cut, and it must never be cut. **Safety-relevant; fix first.** |
| `vnc_view.rs` `ARMED_LABEL_W = 110`, `strip_level` thresholds 820/560 | Width of "Press again to control" | German and Russian are longer |
| `session_editor.rs` `FOOTER_BUTTONS_W = 300` | Cancel, Save, Save & connect, "never shrink" | "Abbrechen · Speichern · Speichern und verbinden" |
| `session_editor.rs` `FOOTER_HINTS_W = 280` | three hints | longer |
| `session_editor.rs` `TYPE_ROW_NAMED_W` (7 × 76 px, sized for "Telnet") | session type tiles: Local, SSH, Telnet, Serial… | "Seriell", "Локальный", "Последовательный"… |
| `tab_overflow.rs` `OVERFLOW_W = 84` | "100 open" button | "100 geöffnet", "100 открыто" |
| `command_bar.rs` `SEARCH_W = 220` | search field "minimum width with its text" | longer placeholder |
| `workspace.rs` Hosts table 244 / 200 / 84 px | Name, Folder columns and their headers | headers only; fine if they ellipsize |
| `file_list.rs` `MODIFIED_W = 64`, `SIZE_W = 52` | "Sep 17", "187 MB"; a test checks with mono width | "17. Sept.", "17 сент.", "4,2 KB" |
| `command_bar.rs` test `label.len() * 7.0` | estimated label width | byte length of Cyrillic is 2× its characters |

`vnc_view::ENV_PLATE_W = 60` stays: plates are English.

### 8.3 Catching problems early

- **Pseudo-locale `en-XA`** (phase 1):
  - Every message becomes `⟦Ŝéţţîñĝš·····⟧`: accented, about 40 % longer, bracketed. Text without brackets on
    screen was missed by extraction. Text whose end bracket is cut is clipped.
  - **Pseudo-CJK `zh-XA`:** full-width forms of the English, to test widths and fonts before zh-CN exists.
  - Both are available only through `MYXTERM_LANG`, never in the picker.
- **Screens per language:**
  - Use the existing layout-check hooks (`MYXTERM_DEMO=1` for safe host names, `MYXTERM_WINDOW`, `MYXTERM_OPEN`)
    plus `MYXTERM_LANG`.
  - Render a fixed set per language at the minimum window size and at 200 % interface size:
    - Settings;
    - the session editor;
    - the palette;
    - the PROD close sheet;
    - the PROD paste card;
    - the host-key cards;
    - identity strips (SSH, LOCAL, ADMIN, VNC armed);
    - the command bar with labels;
    - the tab bar with overflow.
  - There is no visual-regression gate in CI yet (CONTRIBUTING: "once they exist"). Until there is, these
    screenshots go to Dot's QA batches and to the native reviewers' issues.
- **Overflow detection:** a debug-only check that logs any text whose shaped width exceeds its box, for screens GPUI
  lays out [verify what GPUI exposes].

### 8.4 CJK (phase 4)

- **UI font:** `.SystemUIFont` should cascade to the OS CJK face on each OS [verify on all three]. If it does not,
  add explicit fallbacks: PingFang SC; Microsoft YaHei UI / Microsoft YaHei; Noto Sans CJK SC / Source Han Sans SC /
  WenQuanYi Micro Hei.
- **Terminal font:** `mono_fallbacks()` has no CJK face, so CJK in the terminal depends on the OS cascading on its
  own. This matters already today for English users who `cat` Chinese text, independent of the UI language. Add:
  - macOS: PingFang SC;
  - Windows: Microsoft YaHei, then SimSun / NSimSun;
  - Linux: Noto Sans Mono CJK SC, Noto Sans CJK SC, WenQuanYi Zen Hei Mono.

  `terminal_view` already centres wide glyphs in two cells.
- **No bundled CJK font:** a single weight of Noto Sans CJK SC is many megabytes [estimate]. That conflicts with the
  40 MB binary budget, and the OSes ship good faces.
- **Line breaking:** Chinese has no spaces. GPUI depends on `icu_segmenter`, which suggests UAX-14 line breaking
  [verify that wrapped UI text breaks between Han characters].
- **Typography:**
  - no italics, no forced upper case, no letter-spacing on CJK;
  - full-width punctuation inside Chinese sentences (`：` `，`), ASCII inside codes and paths;
  - placeholders keep their spacing rules (no space between Han characters and a number is the common style; the
    glossary decides).
- **IME:** composition in the palette, Settings search, session editor fields and the terminal, with the macOS
  Pinyin, Windows Microsoft Pinyin and Linux fcitx5/ibus input methods. The palette must not act on Enter while a
  composition is open.
- **Search:** Han characters match as substrings with the existing subsequence matcher. There is no pinyin search;
  English always matches too (§9).
- **Plurals:** zh has one category; `trn!` uses `other`.

## 9. Search

- **Palette commands:** the score is the best of:
  - translated label;
  - English label − 1;
  - translated section − 6;
  - English section − 7.

  In English, the duplicate passes are skipped. A German user typing "settings" or "Einstellungen" finds the same
  command. Group captions are translated; hosts, tabs and workspaces are user data and unchanged. Plates are English,
  so "prod" finds PROD hosts in every language.
- **Settings:** the haystack is the translated label, section, help and synonyms, plus the English label, section,
  help and synonyms.
  - Translators add synonyms per language: the catalog has a `synonyms` list per setting, free length, not
    one-to-one with English.
  - The Language row's synonyms are fixed in all languages (§5.5).
- **Folding:**
  - lower-case (Unicode);
  - strip Latin diacritics, so "configuracion" finds "configuración";
  - ё = е.

  Built once per language with the haystacks, not per keystroke. `icu_normalizer` is already in the tree for the
  decomposition [verify the cost; open question 11].
- The palette's typed-connect detection (`user@host`, `ssh …`, `rdp://`) is protocol text and does not change.

## 10. Workflow

### 10.1 Extract, catalogs, CI

- **`cargo xtask l10n extract`:**
  - parses every workspace crate with `syn` and finds `tr!`/`trn!` with their `ctx`, `note`, `safety` and file;
  - updates `l10n/app/<lang>.toml` for every language: new entries, removed entries dropped, changed English gets
    a new key with `stale_since`, and a similar old translation is carried as `old_src` (the website's model);
  - writes the pseudo-locales.
- **Catalog entry:**

  ```toml
  [msg.3f2a9c01b7de]
  src = "Close “{host}” (PROD)?"
  files = ["apps/desktop/src/close_sheet.rs"]
  safety = true
  tgt = "„{host}“ schließen (PROD)?"
  reviewed = "<github-handle> 2027-01-10"

  [msg.9b1e44c0aa12]
  src_one = "You're about to paste {n} line into a PROD session."
  src_other = "You're about to paste {n} lines into a PROD session."
  safety = true
  tgt_one = "…"
  tgt_few = "…"
  tgt_many = "…"
  stale_since = 2027-01-12
  ```

  `[language]` holds `code`, `name`, `approved_by` (as on the website), the list conjunction, number separators,
  month names and keycap names.
- **`cargo xtask l10n check`** (CI, every PR; it needs no app build). It fails on:
  - a catalog that `extract` would change;
  - placeholder mismatch;
  - missing or extra plural categories for the language;
  - protected words dropped or translated;
  - control, bidi or zero-width characters;
  - the safety rules of §7;
  - safety modules with an unmarked `tr!`;
  - a `tr!` argument that is not a literal.
- **`cargo xtask l10n status`:** coverage per language in words, stale count, safety entries not reviewed.
- **`build.rs`** re-checks placeholders and characters and **drops** a bad entry (English shows) rather than failing
  the build. CI has already failed on it, and a release build never breaks because of a translation.

### 10.2 Fallback

- Per message: missing, stale, rejected or (for safety) unreviewed → English. A partly translated language is a mixed
  UI. That is honest, and better than hiding text.
- Per language: below 90 % of words translated, the language is not offered in the picker [proposed threshold]. It
  is still reachable through `MYXTERM_LANG` for translators.

### 10.3 Who translates, how quality is checked

- **Drafts:** a machine draft per language, constrained by that language's glossary. The catalog marks such
  entries `draft = "machine"` until a person changes them. The app says so honestly: a language without an approved
  native reviewer shows "not reviewed yet" in the picker. This parallels the website's `indexable = false` and its
  note asking for reviewers.
- **Review:**
  - One GitHub issue per language ("Review the German UI translation"), linking the catalog, the screenshots of
    §8.3, and the list of safety entries first.
  - Reviewers comment, or send PRs against `tgt` with DCO sign-off.
  - A reviewed entry gets `reviewed`; the language gets `approved_by` when a native reviewer has read it all.
  - Reviewers are credited as on the website (and in About's credits).
  - On the website, all six catalogs carry `approved_by` = the owner, dated 2026-11-28. That is an approval to
    publish, which the contributing page allows. It is not a native review. For the app's safety entries this design
    asks for a native reader, which is stricter. Only the owner's Russian counts as native among current reviewers
    [to confirm with the owner].
- **Glossaries:**
  - The website glossaries stay the single source per language, and get an "App UI" section: register (the
    website's formal Sie/vous/вы also for the app [proposed]), button style (imperative or infinitive per
    language), fixed UI terms (session, tab, pane, host key, identity strip, paste guard…).
  - When a language ships in the app, the website rule "app UI labels stay in English" changes for that language:
    the site then quotes the label as the app shows it in that language, from the app catalog.
  - The site's statements "the app UI is in English" (contributing page, glossaries, FAQ if any) are facts to update
    in the same release.

### 10.4 Tests

- **Language forced in tests:** `cfg(test)` and the test harness use English regardless of the OS locale or
  `MYXTERM_LANG`. CI runs on en-US hosts, the dev Mac may be set to Russian, and the 335 assertions with English text
  must keep meaning the same thing.
- **Phase 2's proof:** English output unchanged; the existing English-text assertions keep passing, file by file.
- **`crates/l10n` unit tests:**
  - plural rules against the CLDR samples for each language;
  - list and number helpers;
  - slot generation and miss handling.
- **Allocation tests (`myxterm-alloc-count`):** static path 0, formatted path 1.
- **Macro compile-fail tests (`trybuild`):**
  - missing argument, extra argument, positional `{}`;
  - non-literal message;
  - `trn!` without `other`.
- **`xtask l10n` tests:** extract round-trip, stale carry-over, every check of §10.1 with a failing fixture.
- **Language choice:** OS list matching table (`de-AT`, `pt-PT`, `zh-Hant-TW`, `C.UTF-8`, `["be","ru"]`), env over
  setting over OS, policy lock, unknown setting value → system.
- **Search:** palette and Settings match translated and English words; folding.
- **Layout tests per language:**
  - safety surfaces never cut;
  - width constants replaced by measured widths;
  - strip note fit with Cyrillic and CJK pseudo text.
- **Menus:** macOS menu titles and items come from the catalog; menu filtering works by section id, not title.
- **Pseudo-locale smoke:** in `en-XA`, a list of screens renders with no unbracketed text (this catches missed
  strings).
- **Packaging:** `Info.plist` has `CFBundleLocalizations` equal to the shipped languages; `.desktop` and metainfo
  have the translated keys.

## 11. Migration in phases (each merges alone, nothing breaks)

| Phase | Content | Visible change | Rough size [estimate] |
|---|---|---|---|
| **1. Framework + language row** | `l10n`, `l10n-macros`, `l10n-tables`, `xtask l10n`; pseudo-locales; OS detection; `MYXTERM_LANG`; Settings "Language" row (English only offered, pseudo through env); CI check; alloc tests; plural tests; docs (UI_SPEC section, contributing). | The new Settings row only. | about 3–4k lines including tests; 1–2 PRs. |
| **2. Move strings, file by file** | Wrap literals in `tr!`. Rewrite the patterns of §3.2 (76 plural sites, 27 lists, 1 text surgery, fragments, text-as-key). Replace the width constants of §8.2, the strip note fit first. Typed reasons for tier-1 crate text (§5.7). Static tables (`SETTINGS`, `commands()`, `MENUS`) to slots and ids. Order: small leaf files → safety files (close_sheet, admin, paste_guard, auth_card), reviewed carefully → large files in regions (workspace 12k lines, terminal_view 9.8k, session_editor 6.6k). | None in English. Pseudo-locale shows progress. | about 3,000 strings in 77 files plus some crates; 10–15 PRs of 5–10 files each; several thousand changed lines. Main risk: merge conflicts with feature work in the same big files, so PRs stay small and are rebased often. |
| **3. Six translations** | Drafts per language, glossary "App UI" sections, review issues, safety entries first. Packaging metadata (§5.8). Screenshots per language. Website glossary and fact updates. | Languages appear in the picker (with "not reviewed yet" until approved). | about 18–20k English words per language (18.4k measured in the desktop's unique strings, plus tier-1 crate text) × 6; 1 PR per language for the draft, then review PRs. |
| **4. zh-CN** | Catalog, `glossary.zh-CN.md`, CJK font fallbacks (UI and terminal), width and IME QA on 3 OSes, pseudo-CJK checks turned into real ones. | Chinese in the picker. | same word count; font and QA work is the larger part. |

Release plan for 0.1.5 [proposed]:
- phases 1 and 2 complete;
- phase 3 languages ship when their drafts are complete;
- each unreviewed language is labelled in the picker and shows safety text in English until reviewed;
- zh-CN ships when phase 4's QA passes, possibly after 0.1.5.

## 12. Risks

- **Merge conflicts during phase 2.** The big files change in every batch. Mitigation: small PRs and region-by-region
  moves; no reformatting beyond the touched lines.
- **A mistranslated safety message.** Mitigation: §7's reviewed-or-English rule.
- **Width regressions in screens nobody looked at.** Mitigation: the pseudo-locale and screenshots per language.
- **Compile time.** Every `tr!` is a proc macro (about 3,000 expansions). The macro cost and the rebuild after a
  translation edit must be measured in phase 1. If they are bad, the fallback is a `macro_rules!` front end that
  calls a `const fn` hash (SHA-256 in `const fn` is possible but slow to compile; a 64-bit FNV-1a over the literal
  is cheap), with the checks moved to `xtask`.
- **QA scripts that read English text from the screen** (Dot's batches). Mitigation: they set `MYXTERM_LANG=en`;
  language QA is a separate batch.
- **Hash collisions** (64-bit, about 3,000 keys): negligible [estimate], and the build checks for them anyway.

## 13. Website: adding zh-CN as the 8th language

What exists [measured]:
- `i18n.languages()` discovers languages from the catalogs, so i18n.py, news.py and llms.py pick a new catalog up
  automatically.
- `folder_of(code)` is `code.lower()`, so `zh-CN` is served under `/zh-cn/` with no code change, like `/pt-br/`.
- `LANG_CODE` accepts `zh-CN`; a script subtag (`zh-Hans`) does not match.

Needed:
1. **Catalog and briefs:**
   - `website/i18n/zh-CN.toml` with `[language]`: `code = "zh-CN"`, `name = "简体中文"`, `og_locale = "zh_CN"`,
     `indexable = false` until a native reviewer approves;
   - `strings` with `date_long = "{y}年{month}{d}日"` and `months = ["1月", …, "12月"]`, and `date_short`;
   - `glossary.zh-CN.md` (terms such as 会话, 终端, 标签页, 隧道, 跳板机, 主机密钥, 指纹; plates PROD/STG/LAB stay;
     punctuation rules);
   - `zh-CN-keywords.md` (the Chinese names users search for: Xshell, FinalShell, WindTerm and MobaXterm
     alternatives; SSH 客户端).
2. **`seo_check.py`:** `LANGS` is a hard-coded tuple; add `"zh-cn"`.
3. **Word counts** assume spaces:
   - `i18n.words()` (`\w+`) and `news.word_count()` count a whole run of Han characters as one word;
   - this breaks the 15 % / 40 % English-fallback thresholds and `WORDS_TRANSLATED = (200, 650)` for news posts;
   - count each Han character (or CJK run length ÷ about 1.7) for zh, with its own thresholds.
4. **Length limits:** `TITLE_MAX = 60`, `DESCRIPTION_MAX = 155` are character counts. Search results truncate by
   width, and a Han character is about two Latin letters wide. Use about 30 / 80 for zh-CN.
5. **Banned phrases:** add a Chinese pattern like `BANNED_RU` (机器翻译, 机翻, 人工智能…) so the same rule holds.
6. **hreflang:** `zh-CN`, reciprocal in every cluster, in the sitemap and the language switcher once indexable.
   Alternative: `/zh/` with `hreflang="zh-Hans"`, broader (Singapore, Malaysia, readers outside mainland China), but
   it needs `folder_of` and `LANG_CODE` changes (open question 12).
7. **CSS:**
   - a `:lang(zh)` block with system fonts only: "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei UI",
     "Microsoft YaHei", "Noto Sans CJK SC", "Source Han Sans SC", sans-serif. No web font: multi-megabyte, and
     against the site's privacy and speed stance;
   - `letter-spacing: 0` on headings (the site uses negative letter-spacing on h1–h3, and `.eyebrow` uses
     `text-transform: uppercase; letter-spacing: .12em`);
   - line-height about 1.75;
   - CJK fallbacks appended to `--font-mono` for code that contains Chinese.
8. **Reach** [not verified]: Baidu ignores hreflang, and Cloudflare Pages' reachability from mainland China varies.
   There is no ICP filing, which needs hosting in China. Expect readers mainly outside mainland China or through
   Bing/Google. This is no reason to skip the language, but no traffic should be promised.
9. **News:** every news post gets a zh-CN version like the other languages, once the language is indexable.

## 14. Open questions for Fable

1. **Library.** Is owning about 3k lines (option c) justified by `&'static` lookups, compile-time placeholder checks
   and reuse of the website's catalog workflow? Or is Fluent with `i18n-embed-fl` the safer long-term choice, with a
   leaked static bundle, hash lookups and isolation marks off? What would you measure to decide?
2. **Keys.** English-in-code with hash keys (gettext-style, same as the website) makes every English edit stale in
   all 6–7 catalogs, with `old_src` carry-over. The UI text still changes weekly. Are stable ids (`t!("paste.prod")`,
   English in the catalog) better here, despite the cost to readability and the naming work for 2,700 strings?
3. **Lookup cost vs complexity.** The per-call-site `Slot` (atomic generation and index) satisfies "no lookup per
   frame". A plain binary search (about 12 comparisons, no hashing, no allocation) is simpler. Should the rule read
   "no allocation and no hashing per frame", and the slot be dropped unless the benchmark shows a cost?
4. **Safety text in an unreviewed language.** English only (proposed), both languages (translated with the English
   original under it), or the draft? Is the length-ratio check a useful signal or noise that trains people to click
   it away? And is the owner's publishing approval (enough for the website) enough to drop the "not reviewed yet"
   label on a language in the app, or must a native reader sign off?
5. **Tier 2 errors.** Keeping crate `Display` and engine messages in English as "Details" under a translated heading:
   acceptable? Or must protocol crates return typed reasons all the way, at the cost of a large refactor of about 950
   error strings in 18 crates?
6. **Restart vs live switch.** Is restart-only right for 0.1.5? Is there a safety argument for it (a confirmation
   must never change language while it is read), and should a "restart when no session is live" path exist later?
7. **Numbers and dates.** Follow the UI language (proposed) or the OS regional format? An English UI on a German
   system: "4.2 KB" or "4,2 KB"?
8. **Fallback mapping.** `pt-PT` → pt-BR or English? `zh-TW` / `zh-HK` (Traditional) → zh-CN or English? `es-419`
   → es?
9. **Shortcut labels off macOS.** Translate modifier names on Windows/Linux (de "Strg+Umschalt+N", es "Ctrl+Mayús",
   fr "Ctrl+Maj"), as German keyboards print "Strg"? Or keep Ctrl/Shift, as printed on most keyboards elsewhere?
   Does it matter that a translated keycap in a safety hint differs from the key's printed label on some layouts?
10. **Binary size.** All non-English tables are about 1.0–1.4 MB [estimate], against a per-PR gate of +300 KiB and a
    40 MB budget. Land one language per PR uncompressed, or compress non-English tables and decompress the chosen one
    at startup (one allocation, some milliseconds)?
11. **Search folding.** Diacritic and ё/е folding through `icu_normalizer` (already in the tree), or a hand-written
    table for the 7 languages' letters only? Should transliteration (Cyrillic typed in Latin) be in scope?
12. **Website zh.** `/zh-cn/` with `hreflang="zh-CN"` (no code change, like pt-br) or `/zh/` with `zh-Hans` (broader
    targeting, needs script-subtag support in `LANG_CODE` and `folder_of`)?
13. **Catalog layout and build time.** One catalog per language for the whole app (simple for translators; any
    translation edit rebuilds the desktop crate through `l10n-tables`) vs catalogs per crate? Is there a cleaner way
    to keep translation edits from recompiling the 113k-line desktop crate?
14. **Pseudo-locale gate.** Should phase 2 PRs be required to show, in `en-XA` screenshots, no unbracketed text on
    the screens they touch? Or is the extract diff enough?

## Appendix A. How the numbers were measured

- A Python script scanned `.rs` files for string literals. It dropped `#[cfg(test)] mod` blocks and comments, and
  kept literals with at least two letters outside `{…}` placeholders.
- It dropped ids, paths, keys and shortcut text (lower-case or snake/kebab-case tokens, `::` paths, `http…`, `/…`,
  key chords) and all-caps words (plates, env names, device names).
- It classified each literal by the code before it in the same statement: `tracing`/`eprintln!` = log; `.id(` and
  `debug_selector` = selector; `expect`/`panic!`/`assert` = not UI; settings and palette tables by file and field;
  `tooltip`, `toast`, `status`, `Err(`/`error`, `confirm`/`sheet`/`title`, `placeholder`/`hint`, `format!`, `=>`;
  else label.
- "Words" counts `[A-Za-z]+` runs in unique strings.
- Plural sites: `== 1 { "` in non-test code. List joins: `.join(", ")`, `" and "`, `" or "`. Test assertions:
  `assert…!(…"Capitalised` inside test modules.
- Widths, fonts, menus, settings and palette structures were read in the code at the lines cited.
- Error rate: §3.1. The script is not committed. It is a survey tool; `xtask l10n extract` replaces it in phase 1
  with exact counts.
