//! Web sessions opened in an external browser (PROTO-008 first step, issue #301; review FABLE_WEB_SESSIONS_301).
//!
//! What runs, per OS and browser (picked by [`plan`], a pure function, so every OS's argv is tested everywhere):
//! - **System** · the system's default browser through GPUI's `open_url`. It reports nothing back, so the note says
//!   MyXterm can't confirm that it opened (review M8: never a silent no-op).
//! - **Firefox, Chrome, Edge** · fixed identities only (M8):
//!   - macOS: `/usr/bin/open -b <bundle id> <url>`; `open` returns at once and says when no app has that id.
//!   - Windows: the browser's `.exe` in its known install folders (Program Files, the per-user `%LOCALAPPDATA%`
//!     install), absolute and a regular `.exe` file. Never `PATH`, the current folder, `cmd` or a `.bat`/`.cmd`.
//!     There is no registry reader in MyXterm, so the `App Paths` key isn't read.
//!   - Linux: [`crate::platform::find_program`] over a fixed list of program names, absolute and a regular file.
//!
//!   The browser's own arguments are exactly `[url]`; stdin, stdout and stderr are null; the browser is never waited
//!   on (a background thread only reaps it, so it leaves no zombie).
//!
//! The URL given to any of them is the parser's serialisation ([`myxterm_sessions::web::parse_url`]), checked again
//! at every open, and asserted to start with `http://` or `https://`. Nothing here holds a password.
//!
//! Production safety (M9): a web session is never opened by restore, startup, workspace presets or reconnect (it has
//! no tab). A PROD session over plain HTTP takes two presses ([`Opener`]), like a PROD RDP/VNC launch; in bulk it is
//! skipped and named. Every note names host, scheme and class in text, and is a toast: it takes no focus and resizes
//! nothing.

use crate::remote_desktop::Os;
use myxterm_l10n::tr;
use myxterm_sessions::web::{UrlError, WebBrowser, WebUrl, parse_url};
use myxterm_sessions::{Entry, Kind};
use std::path::{Path, PathBuf};

/// The address error in words, for the editor (under the URL field) and the open notes.
pub(crate) fn url_error_text(e: &UrlError) -> String {
    match e {
        UrlError::Empty => tr!("type the address, starting with http:// or https://").into(),
        UrlError::TooLong => tr!(
            "the address is longer than {max} characters",
            max = myxterm_sessions::web::MAX_URL_LEN
        ),
        UrlError::Whitespace => {
            tr!("the address can't contain spaces, tabs or line breaks (write a space as %20)")
                .into()
        }
        UrlError::Control => tr!("the address can't contain control characters").into(),
        UrlError::Backslash => tr!("the address can't contain a backslash (\\)").into(),
        UrlError::Invisible => {
            tr!("the address contains an invisible or text-direction character").into()
        }
        UrlError::Scheme => tr!("the address must start with http:// or https://").into(),
        UrlError::UserInfo => tr!(
            "the address can't contain a user name or password (user@): put the login in the Username field"
        )
        .into(),
        UrlError::NoHost => tr!("the address has no host").into(),
        UrlError::PortZero => tr!("port must be 1–65535").into(),
        UrlError::ZoneId => tr!("IPv6 addresses with a zone (%) aren't supported").into(),
        UrlError::HostChars => {
            tr!("the host name can only contain letters a-z, digits, dots, hyphens and underscores").into()
        }
        UrlError::Invalid(why) => tr!("not a valid address ({why})", why = why),
    }
}

/// A browser's name as shown. The three named ones are product names, kept as they are.
pub(crate) fn browser_name(b: WebBrowser) -> &'static str {
    match b {
        WebBrowser::System => tr!("the default browser"),
        WebBrowser::Firefox => "Firefox", // l10n: not-ui product name
        WebBrowser::Chrome => "Chrome",   // l10n: not-ui product name
        WebBrowser::Edge => "Edge",       // l10n: not-ui product name
    }
}

/// A web session's login name, user-typed: at most 256 characters, no control or invisible characters. Anything else
/// (an e-mail address, `DOMAIN\user`, spaces) is the site's business.
pub(crate) fn valid_web_user(u: &str) -> bool {
    let u = u.trim();
    !u.is_empty()
        && u.chars().count() <= 256
        && !u
            .chars()
            .any(|c| c.is_control() || myxterm_sessions::web::invisible(c))
}

/// What [`plan`] may look at: lookups are injected so the plan is pure and testable for every OS.
pub(crate) struct Probe<'a> {
    /// Windows `%ProgramFiles%`, `%ProgramW6432%`, `%ProgramFiles(x86)%`.
    pub program_files: Vec<PathBuf>,
    /// Windows `%LOCALAPPDATA%` (per-user browser installs).
    pub local_app_data: Option<PathBuf>,
    /// Linux: a program by name, on `PATH` or in the usual install folders.
    pub find_program: &'a dyn Fn(&str) -> Option<PathBuf>,
    /// Whether a path is an existing regular file.
    pub regular_file: &'a dyn Fn(&Path) -> bool,
}

impl Probe<'static> {
    /// The real machine.
    pub(crate) fn system() -> Probe<'static> {
        Probe {
            program_files: crate::platform::program_files(),
            local_app_data: std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
            find_program: &crate::platform::find_program,
            regular_file: &crate::remote_desktop::is_regular_file,
        }
    }
}

/// One browser launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Launch {
    /// The system's default browser (GPUI `open_url`): `url` only.
    System { url: String },
    /// A named browser started directly.
    Program {
        program: PathBuf,
        args: Vec<String>,
        /// `open` on macOS: wait for it (it returns at once) and read its status. A browser itself is never waited on.
        hands_off: bool,
    },
}

/// Why no launch was planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlanError {
    /// The named browser isn't installed where MyXterm looks for it.
    Missing(WebBrowser),
    /// The address failed the last check.
    Invalid(String),
}

/// macOS bundle ids (review M8: an id is matched exactly, a name loosely).
fn bundle_id(b: WebBrowser) -> Option<&'static str> {
    match b {
        WebBrowser::System => None,
        WebBrowser::Firefox => Some("org.mozilla.firefox"),
        WebBrowser::Chrome => Some("com.google.Chrome"),
        WebBrowser::Edge => Some("com.microsoft.edgemac"),
    }
}

/// Windows: install folders under Program Files (first) and `%LOCALAPPDATA%` (per-user installs).
fn windows_paths(b: WebBrowser) -> (&'static [&'static str], &'static [&'static str]) {
    match b {
        WebBrowser::System => (&[], &[]),
        WebBrowser::Firefox => (
            &["Mozilla Firefox\\firefox.exe"],
            &["Mozilla Firefox\\firefox.exe"],
        ),
        WebBrowser::Chrome => (
            &["Google\\Chrome\\Application\\chrome.exe"],
            &["Google\\Chrome\\Application\\chrome.exe"],
        ),
        WebBrowser::Edge => (&["Microsoft\\Edge\\Application\\msedge.exe"], &[]),
    }
}

/// Linux program names, in the order they are looked for.
fn linux_names(b: WebBrowser) -> &'static [&'static str] {
    match b {
        WebBrowser::System => &[],
        WebBrowser::Firefox => &["firefox", "firefox-esr"],
        WebBrowser::Chrome => &["google-chrome-stable", "google-chrome"],
        WebBrowser::Edge => &["microsoft-edge-stable", "microsoft-edge"],
    }
}

/// A candidate program, accepted only as `check_viewer` accepts a viewer: absolute, a regular file, `.exe` on
/// Windows (never `.bat`, `.cmd`, `.lnk`).
fn checked(os: Os, p: &Path, probe: &Probe) -> Option<PathBuf> {
    crate::remote_desktop::check_viewer(&p.to_string_lossy(), os, probe.regular_file)
        .ok()
        .flatten()
}

/// Picks how `url` opens in `browser` on `os`.
pub(crate) fn plan(
    os: Os,
    browser: WebBrowser,
    url: &WebUrl,
    probe: &Probe,
) -> Result<Launch, PlanError> {
    // The parser's output, checked again here: the browser never gets anything but an http(s) URL, never an option.
    if !(url.url.starts_with("http://") || url.url.starts_with("https://")) {
        return Err(PlanError::Invalid(url_error_text(&UrlError::Scheme)));
    }
    let url = url.url.clone();
    if browser == WebBrowser::System {
        return Ok(Launch::System { url });
    }
    match os {
        Os::Mac => Ok(Launch::Program {
            program: PathBuf::from("/usr/bin/open"),
            args: vec![
                "-b".into(),
                bundle_id(browser).unwrap_or_default().into(),
                url,
            ],
            hands_off: true,
        }),
        Os::Windows => {
            let (pf, local) = windows_paths(browser);
            let in_pf = pf.iter().flat_map(|rel| {
                probe
                    .program_files
                    .iter()
                    .map(move |d| d.join(rel.replace('\\', "/")))
            });
            let in_local = local.iter().filter_map(|rel| {
                probe
                    .local_app_data
                    .as_ref()
                    .map(|d| d.join(rel.replace('\\', "/")))
            });
            let program = in_pf
                .chain(in_local)
                .map(|p| PathBuf::from(p.to_string_lossy().replace('/', "\\")))
                .find_map(|p| checked(os, &p, probe))
                .ok_or(PlanError::Missing(browser))?;
            Ok(Launch::Program {
                program,
                args: vec![url],
                hands_off: false,
            })
        }
        Os::Linux => {
            let program = linux_names(browser)
                .iter()
                .filter_map(|n| (probe.find_program)(n))
                .find_map(|p| checked(os, &p, probe))
                .ok_or(PlanError::Missing(browser))?;
            Ok(Launch::Program {
                program,
                args: vec![url],
                hands_off: false,
            })
        }
    }
}

/// Why a started launch failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RunError {
    Missing(WebBrowser),
    Failed(String),
}

/// Starts a planned [`Launch::Program`] (blocking for `open` only; runs on a background thread).
pub(crate) fn run(launch: &Launch, browser: WebBrowser) -> Result<(), RunError> {
    let Launch::Program {
        program,
        args,
        hands_off,
    } = launch
    else {
        return Err(RunError::Failed(
            tr!("the system browser is opened by the app itself").into(),
        ));
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        // Never inherit a Bitwarden session key from MyXterm's launch environment (VAULT-102 F10).
        .env_remove("BW_SESSION")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null());
    if *hands_off {
        let out = cmd
            .stderr(std::process::Stdio::piped())
            .output()
            .map_err(|e| RunError::Failed(e.to_string()))?;
        // `open -b` fails when no app has the id: the browser isn't installed.
        return if out.status.success() {
            Ok(())
        } else {
            Err(RunError::Missing(browser))
        };
    }
    let mut child = cmd
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => RunError::Missing(browser),
            _ => RunError::Failed(e.to_string()),
        })?;
    // Not waited on: a thread only reaps it when it ends (a browser handing the URL to a running one exits at once).
    let _ = std::thread::Builder::new()
        .name("browser reaper".into()) // l10n: not-ui thread name
        .spawn(move || {
            let _ = child.wait();
        });
    Ok(())
}

/// A web session ready to launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ready {
    pub id: String,
    pub name: String,
    pub url: WebUrl,
    pub browser: WebBrowser,
    /// The class as text: `PROD`, `STG`, a custom label, or "no environment".
    pub class: String,
}

/// What one press of Open does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Press {
    /// PROD over HTTP, first press: nothing launched; the note says to press again.
    Armed(String),
    Open(Ready),
    /// Not a web session, or its address fails the check: the note says why.
    Refused(String),
}

/// A name for notes: no control characters, no invisible or bidi ones (a U+202E would reorder the host and class
/// the note states: code review S7), at most 80 characters.
fn clean_name(s: &str) -> String {
    s.chars()
        .filter(|&c| !myxterm_sessions::web::invisible(c))
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(80)
        .collect()
}

/// The class of `e` as text for notes.
fn class_of(e: &Entry) -> String {
    if e.is_prod() {
        // l10n: not-ui the PROD plate is English in every language
        return "PROD".into();
    }
    match e.environment.as_deref().map(str::trim) {
        Some(env) if !env.is_empty() => crate::workspace::env_label(env),
        _ => tr!("no environment").into(),
    }
}

/// A web session's checked launch, or why it can't be opened.
pub(crate) fn ready(e: &Entry) -> Result<Ready, String> {
    let name = clean_name(&e.name);
    if e.kind != Kind::Web {
        return Err(tr!("\"{name}\" isn't a web session.", name = name));
    }
    let url = parse_url(&e.web.url).map_err(|why| {
        tr!(
            "Can't open \"{name}\": {why}. Edit the session.",
            name = name,
            why = url_error_text(&why)
        )
    })?;
    Ok(Ready {
        id: e.id.clone(),
        name,
        url,
        browser: e.web.browser,
        class: class_of(e),
    })
}

/// Whether a web session needs the PROD + HTTP second press.
fn prod_http(e: &Entry, r: &Ready) -> bool {
    e.is_prod() && !r.url.https
}

/// How long a first press of a PROD session over HTTP stays armed (RDP/VNC arming has no timeout to copy).
pub(crate) const ARM_FOR: std::time::Duration = std::time::Duration::from_secs(10);

/// The press that armed: the session, the exact address its note named, and when.
#[derive(Debug, Clone)]
struct Armed {
    id: String,
    url: String,
    at: std::time::Instant,
}

/// Open presses for web sessions: a PROD session over HTTP arms on the first press and opens on the second, as a
/// PROD RDP/VNC launch does (`remote_desktop::Launcher`). The second press must come within [`ARM_FOR`], for the
/// same session and the same address the first note named (code review S3). Opening anything else disarms
/// ([`Opener::disarm`] for presses that aren't web sessions).
#[derive(Debug, Default)]
pub(crate) struct Opener {
    armed: Option<Armed>,
}

impl Opener {
    pub(crate) fn press(&mut self, e: &Entry) -> Press {
        self.press_at(e, std::time::Instant::now())
    }

    pub(crate) fn press_at(&mut self, e: &Entry, now: std::time::Instant) -> Press {
        let armed = self.armed.take();
        let r = match ready(e) {
            Ok(r) => r,
            Err(why) => return Press::Refused(why),
        };
        if !prod_http(e, &r) {
            return Press::Open(r);
        }
        let confirmed = armed.is_some_and(|a| {
            a.id == e.id && a.url == r.url.url && now.saturating_duration_since(a.at) <= ARM_FOR
        });
        if confirmed {
            return Press::Open(r);
        }
        self.armed = Some(Armed {
            id: e.id.clone(),
            url: r.url.url.clone(),
            at: now,
        });
        Press::Armed(tr!(
            safety,
            "\"{name}\" is PROD and uses HTTP: the login would travel unencrypted to {host}. Open it again to launch the browser.",
            name = r.name,
            host = r.url.host_label()
        ))
    }

    /// Something other than a web session was opened: a pending PROD arming no longer applies.
    pub(crate) fn disarm(&mut self) {
        self.armed = None;
    }
}

/// "Open in the system browser" after a named browser failed (code review S3): opens exactly the address the failure
/// note named, and only while the session still has that address and class; otherwise the note says to open it
/// again, which goes through the PROD gate anew.
pub(crate) fn fallback(named: &Ready, now: Option<&Entry>) -> Result<Ready, String> {
    let Some(e) = now else {
        return Err(tr!("That web session no longer exists in your saved sessions.").into());
    };
    let r = ready(e)?;
    if r.url.url != named.url.url || r.class != named.class {
        return Err(tr!(
            "\"{name}\" changed since that note (its address or environment): open it again.",
            name = r.name
        ));
    }
    Ok(Ready {
        browser: WebBrowser::System,
        ..r
    })
}

/// Bulk open (review S3, code review S1): the sessions that launch, the names of PROD sessions that are skipped
/// (every PROD session, HTTPS too: bulk open never connects a PROD session of any kind) and of sessions whose
/// address fails the check.
pub(crate) fn bulk<'a>(
    entries: impl IntoIterator<Item = &'a Entry>,
) -> (Vec<Ready>, Vec<String>, Vec<String>) {
    let (mut go, mut prod, mut bad) = (Vec::new(), Vec::new(), Vec::new());
    for e in entries {
        match ready(e) {
            Ok(r) if e.is_prod() => prod.push(r.name),
            Ok(r) => go.push(r),
            Err(_) => bad.push(clean_name(&e.name)),
        }
    }
    (go, prod, bad)
}

/// The note of a bulk open's skipped sessions, if any.
pub(crate) fn bulk_note(prod: &[String], bad: &[String]) -> Option<String> {
    let quote = |v: &[String]| {
        crate::lang::and_list(v.iter().map(|n| format!("\u{201c}{n}\u{201d}")).collect())
    };
    let mut parts = Vec::new();
    if !prod.is_empty() {
        parts.push(tr!(
            safety,
            "Not opened: {names} (PROD: open each one by itself).",
            names = quote(prod)
        ));
    }
    if !bad.is_empty() {
        parts.push(tr!(
            "Not opened: {names} (the address isn't valid; edit the session).",
            names = quote(bad)
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// The scheme, host and class line every note carries (review M9).
fn what(r: &Ready) -> String {
    tr!(
        "{scheme} {host} · {class}",
        scheme = r.url.scheme_label(),
        host = r.url.host_label(),
        class = r.class
    )
}

/// The cleartext line of an HTTP note (review S1: one line, no card).
fn cleartext(r: &Ready) -> Option<String> {
    (!r.url.https).then(|| {
        tr!(
            "{host} uses HTTP: the login travels unencrypted.",
            host = r.url.host_label()
        )
    })
}

fn with_cleartext(text: String, r: &Ready) -> String {
    match cleartext(r) {
        Some(c) => format!("{text} {c}"),
        None => text,
    }
}

/// After a named browser started.
pub(crate) fn opened_note(r: &Ready) -> String {
    with_cleartext(
        tr!(
            "Opened \"{name}\" in {browser}: {what}.",
            name = r.name,
            browser = browser_name(r.browser),
            what = what(r)
        ),
        r,
    )
}

/// After the system was asked to open the default browser (it reports nothing back).
pub(crate) fn system_note(r: &Ready) -> String {
    with_cleartext(
        tr!(
            "Asked the system to open \"{name}\" in the default browser: {what}. MyXterm can't confirm that it opened.",
            name = r.name,
            what = what(r)
        ),
        r,
    )
}

/// A named browser couldn't open the session; the toast offers the system browser.
pub(crate) fn failed_note(r: &Ready, e: &RunError) -> String {
    match e {
        RunError::Missing(b) => tr!(
            "Couldn't open \"{name}\": {browser} wasn't found on this computer.",
            name = r.name,
            browser = browser_name(*b)
        ),
        RunError::Failed(why) => tr!(
            "Couldn't open \"{name}\" in {browser}: {why}",
            name = r.name,
            browser = browser_name(r.browser),
            why = why
        ),
    }
}

/// The plan's refusal in words.
pub(crate) fn plan_error_note(r: &Ready, e: &PlanError) -> String {
    match e {
        PlanError::Missing(b) => failed_note(r, &RunError::Missing(*b)),
        PlanError::Invalid(why) => tr!(
            "Can't open \"{name}\": {why}. Edit the session.",
            name = r.name,
            why = why
        ),
    }
}

/// "Copy user" in the tree's menu (review S4): the credential's user name when one is attached and readable, else
/// the session's own user. An ordinary copy: no timer, no marks. Checked at copy time (code review C1): a name from a
/// hand-edited file or an outside credential with a line break, a control, bidi or invisible character, or over 256
/// characters is refused, never copied (pasted into a terminal, a line break is a command). `Err`: the note.
pub(crate) fn user_to_copy(e: &Entry, credential_user: Option<&str>) -> Result<String, String> {
    let name = clean_name(&e.name);
    let user = credential_user
        .filter(|u| !u.trim().is_empty())
        .or_else(|| e.user.as_deref().filter(|u| !u.trim().is_empty()));
    let Some(user) = user else {
        return Err(tr!(
            "\"{name}\" has no user name to copy. Edit the session to add one.",
            name = name
        ));
    };
    // The whole value, edges included: a trailing line break is refused, not trimmed away.
    let hidden = user
        .chars()
        .any(|c| c.is_control() || myxterm_sessions::web::invisible(c));
    if hidden || !valid_web_user(user) {
        return Err(tr!(
            "The user name of \"{name}\" wasn't copied: it contains a line break or a hidden character, or is longer than 256 characters. Edit the session or its credential.",
            name = name
        ));
    }
    Ok(user.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web(url: &str, browser: WebBrowser, env: Option<&str>) -> Entry {
        let mut e = Entry {
            id: "w1".into(),
            name: "Switch admin".into(),
            kind: Kind::Web,
            environment: env.map(str::to_string),
            ..Entry::default()
        };
        e.web.url = url.into();
        e.web.browser = browser;
        e
    }

    fn url(s: &str) -> WebUrl {
        parse_url(s).expect("valid")
    }

    struct Machine {
        files: Vec<PathBuf>,
        on_path: Vec<(&'static str, PathBuf)>,
    }

    /// `let $p = probe!(machine);` — a [`Probe`] over the machine's files and `PATH` (closures live in the caller).
    macro_rules! probe {
        ($m:expr, $p:ident) => {
            let m = &$m;
            let find = |n: &str| {
                m.on_path
                    .iter()
                    .find(|(name, _)| *name == n)
                    .map(|(_, p)| p.clone())
            };
            let regular = |p: &Path| m.files.iter().any(|f| f == p);
            let $p = Probe {
                program_files: vec![
                    PathBuf::from("C:\\Program Files"),
                    PathBuf::from("C:\\Program Files (x86)"),
                ],
                local_app_data: Some(PathBuf::from("C:\\Users\\u\\AppData\\Local")),
                find_program: &find,
                regular_file: &regular,
            };
        };
    }

    fn program(l: &Launch) -> (String, Vec<String>) {
        match l {
            Launch::Program { program, args, .. } => {
                (program.to_string_lossy().into_owned(), args.clone())
            }
            Launch::System { url } => ("system".into(), vec![url.clone()]),
        }
    }

    #[test]
    fn the_system_browser_gets_the_parsed_url_on_every_os() {
        let m = Machine {
            files: vec![],
            on_path: vec![],
        };
        probe!(m, probe);
        for os in [Os::Mac, Os::Windows, Os::Linux] {
            let l = plan(
                os,
                WebBrowser::System,
                &url("HTTP://Router.LAN:8080/a?b=1"),
                &probe,
            )
            .expect("plan");
            assert_eq!(
                l,
                Launch::System {
                    url: "http://router.lan:8080/a?b=1".into()
                }
            );
        }
    }

    #[test]
    fn macos_opens_by_bundle_id() {
        let m = Machine {
            files: vec![],
            on_path: vec![],
        };
        probe!(m, probe);
        let u = url("https://h.example/x?y=1&z=%20#f");
        for (b, id) in [
            (WebBrowser::Firefox, "org.mozilla.firefox"),
            (WebBrowser::Chrome, "com.google.Chrome"),
            (WebBrowser::Edge, "com.microsoft.edgemac"),
        ] {
            let l = plan(Os::Mac, b, &u, &probe).expect("plan");
            assert_eq!(
                l,
                Launch::Program {
                    program: PathBuf::from("/usr/bin/open"),
                    args: vec![
                        "-b".into(),
                        id.into(),
                        "https://h.example/x?y=1&z=%20#f".into()
                    ],
                    hands_off: true,
                }
            );
        }
    }

    #[test]
    fn windows_uses_known_install_folders_and_exe_files_only() {
        let u = url("https://h.example/");
        let ff = PathBuf::from("C:\\Program Files (x86)\\Mozilla Firefox\\firefox.exe");
        let chrome_user =
            PathBuf::from("C:\\Users\\u\\AppData\\Local\\Google\\Chrome\\Application\\chrome.exe");
        let edge =
            PathBuf::from("C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe");
        let m = Machine {
            files: vec![ff.clone(), chrome_user.clone(), edge.clone()],
            // A PATH hit is never used on Windows.
            on_path: vec![("firefox", PathBuf::from("C:\\tools\\firefox.exe"))],
        };
        probe!(m, probe);
        for (b, want) in [
            (WebBrowser::Firefox, &ff),
            (WebBrowser::Chrome, &chrome_user),
            (WebBrowser::Edge, &edge),
        ] {
            let (p, args) = program(&plan(Os::Windows, b, &u, &probe).expect("plan"));
            assert_eq!(p, want.to_string_lossy());
            assert_eq!(
                args,
                vec!["https://h.example/".to_string()],
                "argv is [url]"
            );
        }
        // Nothing installed: Missing, never a PATH lookup.
        let none = Machine {
            files: vec![],
            on_path: vec![("firefox", PathBuf::from("C:\\tools\\firefox.exe"))],
        };
        probe!(none, none_probe);
        assert_eq!(
            plan(Os::Windows, WebBrowser::Firefox, &u, &none_probe),
            Err(PlanError::Missing(WebBrowser::Firefox))
        );
    }

    #[test]
    fn a_batch_file_or_relative_path_is_never_a_browser() {
        let u = url("https://h.example/");
        // `check_viewer` refuses these whatever the probe says.
        let p = Probe {
            program_files: vec![PathBuf::from("Program Files")],
            local_app_data: None,
            find_program: &|_| None,
            regular_file: &|_| true,
        };
        assert_eq!(
            plan(Os::Windows, WebBrowser::Edge, &u, &p),
            Err(PlanError::Missing(WebBrowser::Edge)),
            "a relative install folder is refused"
        );
        assert!(checked(Os::Windows, Path::new("C:\\b\\firefox.bat"), &p).is_none());
        assert!(checked(Os::Windows, Path::new("C:\\b\\firefox.cmd"), &p).is_none());
        assert!(checked(Os::Windows, Path::new("firefox.exe"), &p).is_none());
        assert!(checked(Os::Linux, Path::new("firefox"), &p).is_none());
    }

    #[test]
    fn linux_finds_fixed_program_names() {
        let u = url("http://[::1]:8080/");
        let m = Machine {
            files: vec![
                PathBuf::from("/usr/bin/firefox-esr"),
                PathBuf::from("/opt/google/chrome/google-chrome"),
            ],
            on_path: vec![
                ("firefox-esr", PathBuf::from("/usr/bin/firefox-esr")),
                (
                    "google-chrome",
                    PathBuf::from("/opt/google/chrome/google-chrome"),
                ),
                // Found but relative: refused.
                ("microsoft-edge", PathBuf::from("bin/microsoft-edge")),
            ],
        };
        probe!(m, probe);
        let (p, args) = program(&plan(Os::Linux, WebBrowser::Firefox, &u, &probe).expect("ff"));
        assert_eq!(
            (p.as_str(), args),
            (
                "/usr/bin/firefox-esr",
                vec!["http://[::1]:8080/".to_string()]
            )
        );
        let (p, _) = program(&plan(Os::Linux, WebBrowser::Chrome, &u, &probe).expect("chrome"));
        assert_eq!(p, "/opt/google/chrome/google-chrome");
        assert_eq!(
            plan(Os::Linux, WebBrowser::Edge, &u, &probe),
            Err(PlanError::Missing(WebBrowser::Edge))
        );
    }

    #[test]
    fn the_launched_url_must_be_http_or_https() {
        let m = Machine {
            files: vec![],
            on_path: vec![],
        };
        probe!(m, probe);
        let mut u = url("https://h.example/");
        u.url = "-a Calculator".into();
        assert!(matches!(
            plan(Os::Mac, WebBrowser::Firefox, &u, &probe),
            Err(PlanError::Invalid(_))
        ));
        u.url = "javascript:alert(1)".into();
        assert!(matches!(
            plan(Os::Linux, WebBrowser::System, &u, &probe),
            Err(PlanError::Invalid(_))
        ));
    }

    #[test]
    fn prod_over_http_takes_two_presses_and_other_presses_disarm() {
        let mut o = Opener::default();
        let prod_http = web("http://192.0.2.20/", WebBrowser::System, Some("prod"));
        let Press::Armed(note) = o.press(&prod_http) else {
            panic!("first press arms")
        };
        assert!(
            note.contains("PROD") && note.contains("192.0.2.20"),
            "{note}"
        );
        assert!(
            matches!(o.press(&prod_http), Press::Open(_)),
            "second press opens"
        );
        assert!(
            matches!(o.press(&prod_http), Press::Armed(_)),
            "and arms again after"
        );
        // Another session in between disarms.
        let lab = web("http://192.0.2.21/", WebBrowser::System, Some("lab"));
        assert!(
            matches!(o.press(&lab), Press::Open(_)),
            "non-PROD HTTP opens at once"
        );
        assert!(matches!(o.press(&prod_http), Press::Armed(_)));
        // So does opening something that isn't a web session.
        o.disarm();
        assert!(matches!(o.press(&prod_http), Press::Armed(_)));
        // So does a refused press.
        let bad = web("javascript:alert(1)", WebBrowser::System, None);
        assert!(matches!(o.press(&bad), Press::Refused(t) if t.contains("http://")));
        assert!(matches!(o.press(&prod_http), Press::Armed(_)));
        // PROD over HTTPS opens at once.
        o.disarm();
        let prod_https = web("https://192.0.2.20/", WebBrowser::System, Some("prod"));
        assert!(matches!(o.press(&prod_https), Press::Open(_)));
        // Not a web session.
        let ssh = Entry::default();
        assert!(matches!(o.press(&ssh), Press::Refused(_)));
    }

    /// Code review S3: the second press counts only for the address the first note named, and only for 10 s.
    #[test]
    fn arming_is_bound_to_the_named_address_and_expires() {
        let t0 = std::time::Instant::now();
        let mut o = Opener::default();
        let mut e = web("http://192.0.2.20/", WebBrowser::System, Some("prod"));
        assert!(matches!(o.press_at(&e, t0), Press::Armed(_)));
        // The file changed between the presses: the new address is named and armed first.
        e.web.url = "http://192.0.2.99/".into();
        let Press::Armed(note) = o.press_at(&e, t0) else {
            panic!("a changed address arms again")
        };
        assert!(note.contains("192.0.2.99"), "{note}");
        assert!(
            matches!(o.press_at(&e, t0 + ARM_FOR), Press::Open(r) if r.url.url == "http://192.0.2.99/")
        );
        // Too late: arms again instead of opening.
        assert!(matches!(o.press_at(&e, t0), Press::Armed(_)));
        assert!(matches!(
            o.press_at(&e, t0 + ARM_FOR + std::time::Duration::from_millis(1)),
            Press::Armed(_)
        ));
        // A different session with the same address doesn't confirm.
        let mut other = e.clone();
        other.id = "s-other".into();
        assert!(matches!(o.press_at(&other, t0), Press::Armed(_)));
        assert!(matches!(o.press_at(&e, t0), Press::Armed(_)));
    }

    /// Code review S3: "Open in the system browser" opens exactly the named address, only while it and the class
    /// are unchanged.
    #[test]
    fn the_system_browser_fallback_opens_only_what_was_named() {
        let e = web("https://192.0.2.20/x?y=1", WebBrowser::Firefox, Some("lab"));
        let named = ready(&e).expect("ready");
        let r = fallback(&named, Some(&e)).expect("unchanged");
        assert_eq!(r.url.url, "https://192.0.2.20/x?y=1");
        assert_eq!(r.browser, WebBrowser::System);
        let mut moved = e.clone();
        moved.web.url = "https://192.0.2.66/".into();
        assert!(fallback(&named, Some(&moved)).is_err_and(|t| t.contains("open it again")));
        let mut now_prod = e.clone();
        now_prod.environment = Some("prod".into());
        assert!(fallback(&named, Some(&now_prod)).is_err());
        assert!(fallback(&named, None).is_err_and(|t| t.contains("no longer exists")));
        let mut broken = e.clone();
        broken.web.url = "javascript:x".into();
        assert!(fallback(&named, Some(&broken)).is_err());
    }

    #[test]
    fn notes_name_host_scheme_and_class_and_never_the_query() {
        let mut o = Opener::default();
        let e = web(
            "http://192.0.2.20:8080/a?token=s3cret",
            WebBrowser::Firefox,
            Some("lab"),
        );
        let Press::Open(r) = o.press(&e) else {
            panic!("opens")
        };
        let n = opened_note(&r);
        assert!(n.contains("HTTP 192.0.2.20") && n.contains("LAB"), "{n}");
        assert!(n.contains("unencrypted"), "the HTTP line: {n}");
        assert!(!n.contains("s3cret"), "{n}");
        let s = system_note(&r);
        assert!(s.contains("can't confirm"), "{s}");
        let https = web("https://bücher.example/", WebBrowser::System, None);
        let Press::Open(r) = o.press(&https) else {
            panic!("opens")
        };
        let n = system_note(&r);
        assert!(
            n.contains("HTTPS xn--bcher-kva.example (bücher.example)")
                && n.contains("no environment"),
            "{n}"
        );
        assert!(!n.contains("unencrypted"), "{n}");
        let f = failed_note(&r, &RunError::Missing(WebBrowser::Edge));
        assert!(f.contains("Edge"), "{f}");
    }

    #[test]
    fn bulk_skips_every_prod_session_and_names_it() {
        let a = web("http://192.0.2.1/", WebBrowser::System, Some("prod"));
        let mut b = web("https://192.0.2.2/", WebBrowser::System, Some("prod"));
        b.name = "b".into();
        let mut c = web("http://192.0.2.3/", WebBrowser::System, None);
        c.name = "c".into();
        let mut d = web("file:///etc/passwd", WebBrowser::System, None);
        d.name = "d".into();
        let mut e = web("https://192.0.2.5/", WebBrowser::System, Some("Produktion"));
        e.name = "e".into();
        let mut f = web("https://192.0.2.6/", WebBrowser::System, Some("stage"));
        f.name = "f".into();
        let (go, prod, bad) = bulk([&a, &b, &c, &d, &e, &f]);
        assert_eq!(
            go.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
            ["c", "f"]
        );
        assert_eq!(
            prod,
            ["Switch admin", "b", "e"],
            "HTTPS and custom PROD labels too"
        );
        assert_eq!(bad, ["d"]);
        let note = bulk_note(&prod, &bad).expect("note");
        assert!(
            note.contains("Switch admin")
                && note.contains("PROD")
                && note.contains("\u{201c}b\u{201d}"),
            "{note}"
        );
        assert_eq!(bulk_note(&[], &[]), None);
    }

    #[test]
    fn copy_user_prefers_the_credential() {
        let mut e = web("https://h/", WebBrowser::System, None);
        assert!(user_to_copy(&e, None).is_err_and(|t| t.contains("no user name")));
        e.user = Some(" admin ".into());
        assert_eq!(user_to_copy(&e, None).as_deref(), Ok("admin"));
        assert_eq!(user_to_copy(&e, Some("ops")).as_deref(), Ok("ops"));
        assert_eq!(user_to_copy(&e, Some(" ")).as_deref(), Ok("admin"));
    }

    /// Code review C1: what reaches the clipboard is checked at copy time, from the file and from a credential.
    #[test]
    fn copy_user_refuses_line_breaks_hidden_characters_and_long_names() {
        let long = "a".repeat(257);
        let bad = [
            "ad\nmin",
            "admin\n",
            "admin\r",
            "a\u{202E}nimda",
            "ad\u{200B}min",
            "a\tb",
            long.as_str(),
        ];
        for b in bad {
            let mut e = web("https://h/", WebBrowser::System, None);
            e.user = Some(b.into());
            assert!(
                user_to_copy(&e, None).is_err_and(|t| t.contains("wasn't copied")),
                "stored {b:?}"
            );
            e.user = Some("admin".into());
            assert!(
                user_to_copy(&e, Some(b)).is_err_and(|t| t.contains("wasn't copied")),
                "from the credential {b:?}: never falls back to another name"
            );
        }
        let mut e = web("https://h/", WebBrowser::System, None);
        e.user = Some("a".repeat(256));
        assert!(user_to_copy(&e, None).is_ok());
    }

    /// Code review S7: a session name can't reorder the note that states host and class.
    #[test]
    fn names_in_notes_lose_bidi_and_invisible_characters() {
        assert_eq!(clean_name("core\u{202E}lab\u{200B}-fw\n"), "corelab-fw ");
        assert_eq!(clean_name(&"x".repeat(100)).chars().count(), 80);
    }

    #[test]
    fn web_user_names() {
        assert!(valid_web_user("admin"));
        assert!(valid_web_user("ops@example.com"));
        assert!(valid_web_user("CORP\\Иван Петров"));
        assert!(!valid_web_user(""));
        assert!(!valid_web_user("a\nb"));
        assert!(!valid_web_user("ad\u{202E}min"));
        assert!(!valid_web_user(&"a".repeat(257)));
    }

    /// Review M10 (widened by code review S4): no `match` on a session `Kind` has a catch-all arm, so a new kind (Web
    /// here) never inherits SSH or remote-desktop behaviour by falling through. Scanned: `apps/desktop/src` and the
    /// `src` of every crate that depends on `myxterm-sessions` (and that crate itself). A match counts as one on
    /// `Kind` when an arm's pattern names a session kind (`Kind::Ssh`, `SessionKind::Rdp`, … or a bare variant after
    /// `use …Kind::*`; in a file with its own `enum Kind` only `myxterm_sessions::Kind::…`). Refused arms: `_`, a
    /// binding (`other =>`, `k if … =>`), and in a tuple pattern `_`, `..` or a binding at a position where another
    /// arm names a kind (`(_, Some(e)) =>`). NOT covered (checked by hand): `matches!`, `==`/`!=` with an `else`,
    /// `if let`, `Self::Ssh` patterns, struct patterns.
    #[test]
    fn no_match_on_kind_has_a_wildcard_arm() {
        let desktop = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = desktop.join("../..");
        let mut dirs = vec![desktop.join("src")];
        for c in std::fs::read_dir(root.join("crates"))
            .expect("crates")
            .flatten()
        {
            let toml = std::fs::read_to_string(c.path().join("Cargo.toml")).unwrap_or_default();
            if c.file_name() == "sessions" || toml.contains("myxterm-sessions") {
                dirs.push(c.path().join("src"));
            }
        }
        assert!(
            dirs.len() >= 3,
            "the dependents of myxterm-sessions are found: {dirs:?}"
        );
        let mut found = Vec::new();
        let mut kind_matches = 0;
        let mut files: Vec<PathBuf> = Vec::new();
        let mut stack = dirs.clone();
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else {
                continue;
            };
            for f in rd.flatten() {
                let p = f.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p);
                }
            }
        }
        let sessions_lib = root.join("crates/sessions/src/lib.rs");
        for p in files {
            let text = std::fs::read_to_string(&p).expect("read");
            let code = scan::strip(&text);
            let own_kind = code.contains("enum Kind ")
                && p.canonicalize().ok() != sessions_lib.canonicalize().ok();
            for m in scan::matches(&code) {
                let names = |a: &String| scan::names_session_kind_in(a, own_kind);
                if m.arms.iter().any(names) {
                    kind_matches += 1;
                    if scan::catch_all(&m.arms, own_kind).is_some() {
                        let line = code[..m.at].matches('\n').count() + 1;
                        found.push(format!(
                            "{}:{line}",
                            p.strip_prefix(&root).unwrap_or(&p).display()
                        ));
                    }
                }
            }
        }
        assert!(
            kind_matches > 20,
            "the scanner finds the matches ({kind_matches})"
        );
        assert!(
            found.is_empty(),
            "a match on Kind with a catch-all arm (decide every kind explicitly, review M10): {found:#?}"
        );
    }

    /// A tiny Rust scanner for [`no_match_on_kind_has_a_wildcard_arm`].
    mod scan {
        /// `text` with comments, string and char literals blanked (same length, newlines kept).
        pub fn strip(text: &str) -> String {
            let b: Vec<char> = text.chars().collect();
            let mut out = String::with_capacity(text.len());
            let mut i = 0;
            let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
            while i < b.len() {
                let c = b[i];
                let next = b.get(i + 1).copied();
                if c == '/' && next == Some('/') {
                    while i < b.len() && b[i] != '\n' {
                        out.push(' ');
                        i += 1;
                    }
                } else if c == '/' && next == Some('*') {
                    let mut depth = 0;
                    while i < b.len() {
                        if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                            depth += 1;
                            out.push_str("  ");
                            i += 2;
                        } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                            depth -= 1;
                            out.push_str("  ");
                            i += 2;
                            if depth == 0 {
                                break;
                            }
                        } else {
                            out.push(blank(b[i]));
                            i += 1;
                        }
                    }
                } else if c == 'r'
                    && (next == Some('"') || next == Some('#'))
                    && !b
                        .get(i.wrapping_sub(1))
                        .is_some_and(|p| p.is_alphanumeric() || *p == '_')
                {
                    // Raw string: r"…", r#"…"#.
                    let mut j = i + 1;
                    let mut hashes = 0;
                    while b.get(j) == Some(&'#') {
                        hashes += 1;
                        j += 1;
                    }
                    if b.get(j) != Some(&'"') {
                        out.push(c);
                        i += 1;
                        continue;
                    }
                    j += 1;
                    loop {
                        if j >= b.len() {
                            break;
                        }
                        if b[j] == '"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&'#')) {
                            j += 1 + hashes;
                            break;
                        }
                        j += 1;
                    }
                    out.extend(b[i..j.min(b.len())].iter().map(|&c| blank(c)));
                    i = j;
                } else if c == '"' {
                    out.push(' ');
                    i += 1;
                    while i < b.len() && b[i] != '"' {
                        if b[i] == '\\' {
                            out.push(' ');
                            i += 1;
                        }
                        if i < b.len() {
                            out.push(blank(b[i]));
                            i += 1;
                        }
                    }
                    out.push(' ');
                    i += 1;
                } else if c == '\'' {
                    // A char literal ('x', '\n', '\u{..}'); otherwise a lifetime.
                    let end = if next == Some('\\') {
                        (i + 3..b.len().min(i + 12)).find(|&k| b[k] == '\'')
                    } else if b.get(i + 2) == Some(&'\'') {
                        Some(i + 2)
                    } else {
                        None
                    };
                    match end {
                        Some(e) => {
                            for _ in i..=e {
                                out.push(' ');
                            }
                            i = e + 1;
                        }
                        None => {
                            out.push(c);
                            i += 1;
                        }
                    }
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            out
        }

        pub struct Match {
            /// Byte offset of the `match` keyword in the stripped text.
            pub at: usize,
            /// Each arm's pattern (with its guard), trimmed.
            pub arms: Vec<String>,
        }

        fn word_at(code: &[u8], i: usize, w: &str) -> bool {
            let w = w.as_bytes();
            code.get(i..i + w.len()) == Some(w)
                && !code
                    .get(i.wrapping_sub(1))
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
                && !code
                    .get(i + w.len())
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
        }

        /// Every `match … { … }` with its arms' patterns.
        pub fn matches(code: &str) -> Vec<Match> {
            let b = code.as_bytes();
            let mut out = Vec::new();
            for at in 0..b.len() {
                if !word_at(b, at, "match") {
                    continue;
                }
                // The body's `{`: the first one at depth 0 of () and [] after the scrutinee.
                let mut i = at + 5;
                let mut depth = 0i32;
                while i < b.len() {
                    match b[i] {
                        b'(' | b'[' => depth += 1,
                        b')' | b']' => depth -= 1,
                        b'{' if depth == 0 => break,
                        b';' if depth == 0 => {
                            i = b.len();
                            break;
                        }
                        _ => {}
                    }
                    i += 1;
                }
                if i >= b.len() {
                    continue;
                }
                // Arms at the body's top level: a pattern runs from an arm start to `=>`; the arm's expression runs
                // to a `,` at depth 0 or the end of a `{…}` block.
                let mut arms = Vec::new();
                let mut depth = 0i32;
                let mut pat = String::new();
                let mut in_expr = false;
                let mut j = i + 1;
                while j < b.len() {
                    let c = b[j];
                    match c {
                        b'{' | b'(' | b'[' => {
                            depth += 1;
                            if !in_expr {
                                pat.push(c as char);
                            }
                        }
                        b'}' | b')' | b']' => {
                            if depth == 0 {
                                break;
                            }
                            depth -= 1;
                            if !in_expr {
                                pat.push(c as char);
                            } else if depth == 0 && c == b'}' {
                                // A block arm ends here (a `,` may follow).
                                let rest = code[j + 1..].trim_start();
                                if !rest.starts_with('.') && !rest.starts_with('?') {
                                    in_expr = false;
                                    pat.clear();
                                    if rest.starts_with(',') {
                                        j += 1 + (code[j + 1..].len() - rest.len());
                                    }
                                }
                            }
                        }
                        b',' if depth == 0 => {
                            in_expr = false;
                            pat.clear();
                        }
                        b'=' if depth == 0 && !in_expr && b.get(j + 1) == Some(&b'>') => {
                            arms.push(pat.trim().to_string());
                            pat.clear();
                            in_expr = true;
                            j += 1;
                        }
                        _ => {
                            if !in_expr {
                                pat.push(c as char);
                            }
                        }
                    }
                    j += 1;
                }
                out.push(Match { at, arms });
            }
            out
        }

        const VARIANTS: [&str; 8] = [
            "Ssh", "Local", "Serial", "Telnet", "Rdp", "Vnc", "Mosh", "Web",
        ];
        /// Variant names no other enum matched in the app uses bare.
        const BARE: [&str; 6] = ["Ssh", "Serial", "Telnet", "Rdp", "Mosh", "Web"];

        /// Whether a pattern names a session kind. A guard (`Some(e) if e.kind == Kind::Ssh`) doesn't count: that
        /// is a match on something else.
        pub fn names_session_kind(pat: &str) -> bool {
            names_session_kind_in(pat, false)
        }

        /// [`names_session_kind`]; `qualified_only` for a file with an `enum Kind` of its own.
        pub fn names_session_kind_in(pat: &str, qualified_only: bool) -> bool {
            let pat = pat.split(" if ").next().unwrap_or(pat);
            let b = pat.as_bytes();
            let prefixes: &[&str] = if qualified_only {
                &["myxterm_sessions::Kind::"]
            } else {
                &["Kind::", "SessionKind::", "myxterm_sessions::Kind::"]
            };
            for &prefix in prefixes {
                let mut from = 0;
                while let Some(k) = pat[from..].find(prefix) {
                    let at = from + k;
                    from = at + prefix.len();
                    // `ErrorKind::`, `ProxyKind::`, `myxterm_vault::Kind::` … are other enums.
                    let before = b.get(at.wrapping_sub(1)).copied();
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') {
                        continue;
                    }
                    if prefix == "Kind::" && pat[..at].ends_with("vault::") {
                        continue;
                    }
                    if VARIANTS.iter().any(|v| word_at(b, from, v)) {
                        return true;
                    }
                }
            }
            // `use myxterm_sessions::Kind::*` then `Ssh | Rdp =>`.
            !qualified_only
                && BARE.iter().any(|v| {
                    (0..b.len()).any(|i| {
                        word_at(b, i, v)
                            && !pat[..i].ends_with("::")
                            && !pat[i + v.len()..].trim_start().starts_with("::")
                            && !pat[i + v.len()..].trim_start().starts_with('(')
                            && !pat[i + v.len()..].trim_start().starts_with('{')
                    })
                })
        }

        /// `_` or `_ if …` (after any `if … { } else { }` tail of the arm before, which the scanner may keep).
        pub fn is_wildcard(pat: &str) -> bool {
            let p = pat.rsplit('}').next().unwrap_or(pat);
            let p = p.trim().trim_start_matches('|').trim();
            p == "_" || p.starts_with("_ if ")
        }

        /// The pattern without the tail the scanner may keep from the arm before, a leading `|` and a guard.
        fn core(pat: &str) -> &str {
            let p = pat.rsplit('}').next().unwrap_or(pat);
            let p = p.trim().trim_start_matches('|').trim();
            p.split(" if ").next().unwrap_or(p).trim()
        }

        /// `_`, `..` or a plain binding (`other`, `k`, `ref x`, `mut y`): matches anything.
        fn any_value(p: &str) -> bool {
            let p = p.trim();
            let p = p.strip_prefix("ref ").unwrap_or(p).trim();
            let p = p.strip_prefix("mut ").unwrap_or(p).trim();
            p == "_"
                || p == ".."
                || (!p.is_empty()
                    && !matches!(p, "true" | "false")
                    && p.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
                    && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        }

        /// A tuple pattern's top-level elements, or `None` when it isn't one.
        fn tuple(p: &str) -> Option<Vec<&str>> {
            let inner = p.strip_prefix('(')?.strip_suffix(')')?;
            let mut out = Vec::new();
            let (mut depth, mut from) = (0i32, 0);
            for (i, c) in inner.char_indices() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        out.push(inner[from..i].trim());
                        from = i + 1;
                    }
                    _ => {}
                }
                if depth < 0 {
                    return None;
                }
            }
            let last = inner[from..].trim();
            if !last.is_empty() {
                out.push(last);
            }
            (out.len() >= 2).then_some(out)
        }

        /// The first arm of a match on `Kind` that catches any kind: `_`, a binding, or a tuple with `_`, `..` or a
        /// binding where another arm names a kind.
        pub fn catch_all(arms: &[String], qualified_only: bool) -> Option<String> {
            let names = |p: &str| names_session_kind_in(p, qualified_only);
            let kind_at: Vec<usize> = arms
                .iter()
                .filter_map(|a| tuple(core(a)))
                .flat_map(|t| {
                    t.iter()
                        .enumerate()
                        .filter(|(_, e)| names(e))
                        .map(|(i, _)| i)
                        .collect::<Vec<_>>()
                })
                .collect();
            arms.iter()
                .find(|a| {
                    let p = core(a);
                    if is_wildcard(a) || any_value(p) || p == "(..)" {
                        return true;
                    }
                    match tuple(p) {
                        Some(t) => {
                            t.contains(&"..")
                                || kind_at
                                    .iter()
                                    .any(|&i| t.get(i).is_none_or(|e| any_value(e)))
                        }
                        None => false,
                    }
                })
                .cloned()
        }

        #[test]
        fn the_scanner_reads_arms() {
            let code = strip(
                "fn f(k: Kind) { match k { Kind::Ssh => 1, Kind::Rdp | Kind::Vnc => { 2 } _ => 3 } \
                 let s = \"match x { _ => }\"; match e { ErrorKind::NotFound => {}, _ => {} } }",
            );
            let m = matches(&code);
            assert_eq!(m.len(), 2, "the one in the string is blanked");
            assert_eq!(m[0].arms, ["Kind::Ssh", "Kind::Rdp | Kind::Vnc", "_"]);
            assert!(m[0].arms.iter().any(|a| names_session_kind(a)));
            assert!(m[0].arms.iter().any(|a| is_wildcard(a)));
            assert!(!m[1].arms.iter().any(|a| names_session_kind(a)));
        }

        /// Code review S4: binding arms and tuple wildcards are catch-alls too; a `_` beside the kind isn't.
        #[test]
        fn the_scanner_finds_every_catch_all() {
            let arms = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
            assert!(catch_all(&arms(&["Kind::Ssh", "other"]), false).is_some());
            assert!(catch_all(&arms(&["Kind::Ssh", "k if k.is_web()"]), false).is_some());
            assert!(catch_all(&arms(&["Kind::Ssh", "ref k"]), false).is_some());
            assert!(catch_all(&arms(&["(Kind::Ssh, Some(e))", "(_, Some(e))"]), false).is_some());
            assert!(catch_all(&arms(&["(Kind::Ssh, x)", "(other, None)"]), false).is_some());
            assert!(catch_all(&arms(&["(Kind::Ssh, 1)", "(..)"]), false).is_some());
            // Explicit kinds with `_` in another position are fine.
            assert!(
                catch_all(
                    &arms(&[
                        "(Kind::Ssh, _)",
                        "(Kind::Rdp | Kind::Vnc, Some(_))",
                        "(Kind::Rdp | Kind::Vnc, None)"
                    ]),
                    false
                )
                .is_none()
            );
            assert!(catch_all(&arms(&["Kind::Ssh", "Kind::Rdp", "Kind::Web"]), false).is_none());
            assert!(catch_all(&arms(&["Kind::Ssh", "true"]), false).is_none());
            // A file with its own `enum Kind`: only the qualified session kind counts.
            assert!(!names_session_kind_in("Kind::Local", true));
            assert!(names_session_kind_in("myxterm_sessions::Kind::Ssh", true));
        }
    }
}
