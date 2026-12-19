//! A web session in a MyXterm tab (PROTO-008, issue #301; binding review FABLE_WEB_TAB_301, W1–W16).
//!
//! The tab is GPUI: the identity strip (the engine's committed origin, the class plate, the HTTP mark, back/forward/
//! reload, Copy address, Copy user), notes, and every card the page can cause (another host, leaving HTTPS, a
//! JavaScript dialog, HTTP sign-in, the certificate card, a load error). The page itself is the system engine
//! (`myxterm_webview`), shown through `gpui::NativeView` beneath GPUI, so cards and toasts draw over it.
//!
//! - A tab starts **cold** ("Load page"); restore, startup, presets and bulk open never load it (W13). A PROD session
//!   over HTTP takes two presses of Load page, as it takes two presses of Open.
//! - Nothing here moves the keyboard: no page event, card or note focuses anything (W3).
//! - Where there is no engine (Windows and Linux in this step) the tab says so, with Copy address, and starts no
//!   program (W12).
//! - At most `myxterm_webview::MAX_LIVE` pages are loaded; the workspace unloads the oldest hidden one (W14).

use crate::remote_view::chrome::{self, strip_button};
use crate::secure_input::SecureInput;
use crate::text_input::TextInput;
use crate::theme::{self, c, color, size};
use crate::workspace::{ButtonKind, Workspace};
use futures::StreamExt as _;
use gpui::{
    App, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, FontWeight, NativeView,
    Render, Task, Window, div, prelude::*, px,
};
use myxterm_l10n::{tr, trn};
use myxterm_sessions::Entry;
use myxterm_sessions::web::{WebUrl, parse_url};
use myxterm_tlstrust::{CertInfo, CertPin};
use myxterm_webview::policy::clean_text;
use myxterm_webview::{
    Denied, DialogAnswer, DialogKind, Event, Origin, PinLookup, Stop, Trust, WebView,
};
use std::collections::VecDeque;
use std::time::Instant;

/// The pin scope of web pages in the shared pin file (`cert_pins.txt`): host:port pins of web tabs, never RDP's.
pub(crate) const PIN_SCOPE: &str = "web";

/// Cards waiting at once; more are answered "cancel" at once (CLAUDE.md §4: bounded).
const MAX_CARDS: usize = 8;
/// Notes kept under the strip.
const MAX_NOTES: usize = 4;

/// The app chords that reach MyXterm before the page sees them (W2): the command palette, new and close tab, and
/// moving between tabs (the open-tabs list has no chord; it is in the palette). Nothing else: every other key, Esc included, is the page's.
macro_rules! reserved {
    ($($a:ident),* $(,)?) => {
        #[cfg_attr(not(test), allow(dead_code))]
        pub(crate) const RESERVED: &[&str] = &[$(stringify!($a)),*];
        fn reserve(view: &NativeView) {
            $(view.reserve_action::<crate::$a>();)*
        }
    };
}
reserved!(
    OpenPalette,
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    SelectTab1,
    SelectTab2,
    SelectTab3,
    SelectTab4,
    SelectTab5,
    SelectTab6,
    SelectTab7,
    SelectTab8,
    SelectTab9,
);

/// What the tab tells the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WebTabEvent {
    /// The page went live (the workspace counts it against the cap).
    Live,
    /// "Copy user" of this session (the workspace reads its credential).
    CopyUser(String),
    Toast(String),
    EditSession(String),
}

/// Something that waits in the page area.
#[derive(Debug, Clone)]
pub(crate) enum Card {
    OtherHost {
        url: String,
        host: String,
    },
    Downgrade {
        url: String,
        host: String,
    },
    Dialog {
        id: u64,
        kind: DialogKind,
        text: String,
    },
    Auth {
        id: u64,
        host: String,
        port: u16,
        realm: String,
        https: bool,
        retry: bool,
    },
    Certificate {
        host: String,
        port: u16,
        url: String,
        info: Box<CertInfo>,
        trust: Trust,
        damaged: Option<String>,
    },
    Error {
        text: String,
    },
    Crashed,
    Repost,
}

/// A line under the strip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Note {
    /// A pop-up the user's click asked for: Open in this tab · Copy link.
    Popup {
        url: String,
    },
    Text(String),
}

struct Live {
    web: WebView,
    view: NativeView,
    _events: Option<Task<()>>,
}

pub(crate) enum Page {
    /// Not loaded: "Load page".
    Cold,
    Live(Box<LiveSlot>),
    /// No engine here (W12): the reason in words.
    Unsupported(String),
}

/// Boxed so a cold tab stays small.
pub(crate) struct LiveSlot(Live);

pub(crate) struct WebTab {
    pub(crate) entry_id: String,
    name: String,
    env: Option<String>,
    prod: bool,
    url: Result<WebUrl, String>,
    pub(crate) page: Page,
    focus: FocusHandle,
    cards: VecDeque<Card>,
    notes: Vec<Note>,
    committed: Option<Origin>,
    title: String,
    loading: bool,
    posted: bool,
    /// Pop-ups a script opened: dropped and counted (W7).
    dropped_popups: usize,
    armed: Option<Instant>,
    supported: bool,
    user: Option<String>,
    auth_user: gpui::Entity<TextInput>,
    auth_pass: gpui::Entity<SecureInput>,
    prompt: gpui::Entity<TextInput>,
    #[cfg(test)]
    pub(crate) log: Option<std::rc::Rc<std::cell::RefCell<myxterm_webview::FakeLog>>>,
}

impl EventEmitter<WebTabEvent> for WebTab {}

impl Focusable for WebTab {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.page {
            Page::Live(l) if self.cards.is_empty() => l.0.view.focus_handle(cx),
            _ => self.focus.clone(),
        }
    }
}

/// The class of `e` as the strip's plate shows it, if any.
fn env_of(e: &Entry) -> Option<String> {
    e.environment
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

impl WebTab {
    /// A cold tab of `e` (nothing loads; W13). `supported`: whether this build has an engine.
    pub(crate) fn new(e: &Entry, supported: bool, cx: &mut Context<Self>) -> WebTab {
        let url = parse_url(&e.web.url).map_err(|why| crate::web_session::url_error_text(&why));
        WebTab {
            entry_id: e.id.clone(),
            name: clean_text(&e.name, 80),
            env: env_of(e),
            prod: e.is_prod(),
            url,
            page: if supported {
                Page::Cold
            } else {
                Page::Unsupported(unsupported_text())
            },
            focus: cx.focus_handle(),
            cards: VecDeque::new(),
            notes: Vec::new(),
            committed: None,
            title: String::new(),
            loading: false,
            posted: false,
            dropped_popups: 0,
            armed: None,
            supported,
            user: e
                .user
                .clone()
                .filter(|u| crate::web_session::valid_web_user(u)),
            auth_user: cx.new(|cx| TextInput::new(tr!("User name"), "", cx).first_line_paste()),
            auth_pass: cx.new(|cx| SecureInput::new(tr!("Password"), cx)),
            prompt: cx.new(|cx| TextInput::new("", "", cx).first_line_paste()),
            #[cfg(test)]
            log: None,
        }
    }

    /// The session was edited: name, class and user follow; the address too while no page is loaded (a loaded page
    /// keeps the origin it was opened for until it is loaded again).
    pub(crate) fn rebind(&mut self, e: &Entry, cx: &mut Context<Self>) {
        self.name = clean_text(&e.name, 80);
        self.env = env_of(e);
        self.prod = e.is_prod();
        self.user = e
            .user
            .clone()
            .filter(|u| crate::web_session::valid_web_user(u));
        if !self.is_live() {
            self.url =
                parse_url(&e.web.url).map_err(|why| crate::web_session::url_error_text(&why));
            self.armed = None;
        }
        cx.notify();
    }

    /// The tab's label: the session's name (W6: never the page's title).
    pub(crate) fn title(&self) -> String {
        self.name.clone()
    }

    pub(crate) fn environment(&self) -> Option<String> {
        self.env.clone()
    }

    pub(crate) fn is_prod(&self) -> bool {
        self.prod
    }

    pub(crate) fn is_live(&self) -> bool {
        matches!(self.page, Page::Live(_))
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn cards(&self) -> &VecDeque<Card> {
        &self.cards
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// The host as a close confirmation names it.
    pub(crate) fn host_label(&self) -> String {
        match (&self.committed, &self.url) {
            (Some(o), _) => o.label(),
            (None, Ok(u)) => Origin::of(&u.url).map(|o| o.label()).unwrap_or_default(),
            (None, Err(_)) => String::new(),
        }
    }

    fn https(&self) -> bool {
        match (&self.committed, &self.url) {
            (Some(o), _) => o.https,
            (None, Ok(u)) => u.https,
            (None, Err(_)) => false,
        }
    }

    fn prod_http(&self) -> bool {
        self.prod && self.url.as_ref().is_ok_and(|u| !u.https)
    }

    fn home(&self) -> Option<Origin> {
        self.url.as_ref().ok().and_then(|u| Origin::of(&u.url))
    }

    fn off_host(&self) -> bool {
        match (&self.committed, self.home()) {
            (Some(c), Some(h)) => c.host != h.host,
            _ => false,
        }
    }

    // ---------------------------------------------------------------------------------------------- loading

    /// "Load page" pressed. A PROD session over HTTP arms on the first press and loads on the second within
    /// `web_session::ARM_FOR` (W13).
    pub(crate) fn press_load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.prod_http() {
            let now = Instant::now();
            let confirmed = self
                .armed
                .is_some_and(|t| now.saturating_duration_since(t) <= crate::web_session::ARM_FOR);
            if !confirmed {
                self.armed = Some(now);
                cx.notify();
                return;
            }
        }
        self.armed = None;
        self.start(window, cx);
    }

    /// Makes the page and loads the saved address (an Open press already went through `web_session::Opener`).
    pub(crate) fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_live() {
            return;
        }
        let Ok(url) = self.url.clone() else {
            cx.notify();
            return;
        };
        if !self.supported {
            self.page = Page::Unsupported(unsupported_text());
            cx.notify();
            return;
        }
        let Some(home) = Origin::of(&url.url) else {
            return;
        };
        let pins: myxterm_webview::PinFn = Box::new(pin_lookup);
        #[cfg(not(test))]
        let made =
            WebView::new(myxterm_webview::Config { home, pins }).map(|(w, rx)| (w, Some(rx)));
        #[cfg(test)]
        let made: Result<_, myxterm_webview::Unsupported> = {
            let _ = (home, pins);
            let (w, log) = WebView::fake();
            self.log = Some(log);
            Ok((w, None::<futures::channel::mpsc::Receiver<Event>>))
        };
        let (web, rx) = match made {
            Ok(m) => m,
            Err(e) => {
                self.page = Page::Unsupported(match e {
                    myxterm_webview::Unsupported::NoEngine => unsupported_text(),
                    myxterm_webview::Unsupported::Failed(why) => {
                        tr!(
                            "This page can't be shown here: the web engine didn't start ({why}).",
                            why = why
                        )
                    }
                });
                cx.notify();
                return;
            }
        };
        let view = match web.attach(window, cx) {
            Ok(v) => v,
            Err(why) => {
                self.page = Page::Unsupported(tr!(
                    "This page can't be shown here: the web engine didn't start ({why}).",
                    why = why
                ));
                cx.notify();
                return;
            }
        };
        reserve(&view);
        view.set_background(gpui::Hsla::from(gpui::rgb(color::SURFACE)), cx);
        let events = rx.map(|mut rx| {
            cx.spawn_in(window, async move |this, cx| {
                while let Some(ev) = rx.next().await {
                    if this
                        .update_in(cx, |t, window, cx| t.on_event(ev, window, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
        web.load(&url.url);
        self.page = Page::Live(Box::new(LiveSlot(Live {
            web,
            view,
            _events: events,
        })));
        self.loading = true;
        self.cards.clear();
        cx.emit(WebTabEvent::Live);
        cx.notify();
    }

    /// Drops the page (the cap, W14): the tab is cold again and says why. Waiting dialogs are answered "cancel" by
    /// the engine's drop.
    pub(crate) fn unload(&mut self, cx: &mut Context<Self>) {
        if !self.is_live() {
            return;
        }
        self.page = Page::Cold;
        self.cards.clear();
        self.committed = None;
        self.loading = false;
        self.note(Note::Text(tr!(
            "Unloaded to save memory: at most {n} web pages stay loaded. Press Load page to load it again.",
            n = myxterm_webview::MAX_LIVE
        )));
        cx.notify();
    }

    fn web(&self) -> Option<&WebView> {
        match &self.page {
            Page::Live(l) => Some(&l.0.web),
            _ => None,
        }
    }

    fn note(&mut self, n: Note) {
        if self.notes.last() == Some(&n) {
            return;
        }
        self.notes.push(n);
        if self.notes.len() > MAX_NOTES {
            self.notes.remove(0);
        }
    }

    fn push_card(&mut self, card: Card) {
        if self.cards.len() >= MAX_CARDS {
            // Answered at once, never left waiting.
            match &card {
                Card::Dialog { id, .. } => {
                    if let Some(w) = self.web() {
                        w.answer_dialog(*id, DialogAnswer::Cancel);
                    }
                }
                Card::Auth { id, .. } => {
                    if let Some(w) = self.web() {
                        w.answer_auth(*id, None);
                    }
                }
                _ => {}
            }
            return;
        }
        self.cards.push_back(card);
    }

    // ---------------------------------------------------------------------------------------------- events

    /// One page event. Nothing here moves the keyboard (W3).
    pub(crate) fn on_event(&mut self, ev: Event, window: &mut Window, cx: &mut Context<Self>) {
        let _ = window;
        match ev {
            Event::Started => self.loading = true,
            Event::Committed { url, posted } => {
                self.committed = Origin::of(&url);
                self.posted = posted;
                self.title.clear();
                self.cards
                    .retain(|c| !matches!(c, Card::Error { .. } | Card::Crashed));
            }
            Event::Finished { title } => {
                if !title.is_empty() {
                    self.title = clean_text(&title, 80);
                }
                self.loading = false;
            }
            Event::Title { title } => {
                if !title.is_empty() {
                    self.title = clean_text(&title, 80);
                }
            }
            Event::Failed(e) => {
                self.loading = false;
                let cert = self.cards.iter().any(|c| matches!(c, Card::Certificate { .. }));
                if !e.cancelled() && !cert {
                    self.cards.retain(|c| !matches!(c, Card::Error { .. }));
                    self.push_card(Card::Error {
                        text: clean_text(&e.text, 300),
                    });
                }
            }
            Event::Crashed => {
                self.loading = false;
                self.push_card(Card::Crashed);
            }
            Event::Stopped(stop) => match stop {
                Stop::Scheme(s) => self.note(Note::Text(tr!(
                    "Blocked a link to \"{scheme}:\": it would open another program. Web tabs open http and https only.",
                    scheme = clean_text(&s, 24)
                ))),
                Stop::Invalid => self.note(Note::Text(
                    tr!("Blocked an address that isn't valid (a user name in it, or a hidden character).").into(),
                )),
                Stop::OtherHost { url, host } => {
                    self.cards.retain(|c| !matches!(c, Card::OtherHost { .. }));
                    self.push_card(Card::OtherHost { url, host });
                }
                Stop::Downgrade { url, host } => {
                    self.cards.retain(|c| !matches!(c, Card::Downgrade { .. }));
                    self.push_card(Card::Downgrade { url, host });
                }
                Stop::NewWindow { url, user: true } => self.note(Note::Popup { url }),
                Stop::NewWindow { user: false, .. } => self.dropped_popups += 1,
            },
            Event::Certificate { host, port, url, der, trust, reason } => {
                let damaged = (trust == Trust::Damaged).then(|| {
                    match crate::rdp_view::pins_path() {
                        Some(p) => crate::rdp_view::pin_in_scope(&p, PIN_SCOPE, &host, port)
                            .err()
                            .unwrap_or_default(),
                        None => String::new(),
                    }
                });
                let info = Box::new(myxterm_tlstrust::describe(&der, clean_text(&reason, 200)));
                self.cards.retain(|c| !matches!(c, Card::Certificate { .. } | Card::Error { .. }));
                self.push_card(Card::Certificate { host, port, url, info, trust, damaged });
            }
            Event::SubresourceCertificate { host } => self.note(Note::Text(tr!(
                "A part of this page from {host} was blocked: its certificate isn't trusted.",
                host = clean_text(&host, 80)
            ))),
            Event::Dialog { id, kind, text } => {
                if let DialogKind::Prompt { default } = &kind {
                    let d = clean_text(default, 200);
                    self.prompt.update(cx, |p, cx| p.set_text(&d, cx));
                }
                self.push_card(Card::Dialog { id, kind, text: clean_text(&text, 500) });
            }
            Event::Auth { id, host, port, realm, https, retry } => {
                if let Some(u) = self.user.clone()
                    && self.auth_user.read(cx).text().is_empty()
                {
                    self.auth_user.update(cx, |i, cx| i.set_text(&u, cx));
                }
                self.push_card(Card::Auth {
                    id,
                    host,
                    port,
                    realm: clean_text(&realm, 120),
                    https,
                    retry,
                });
            }
            Event::Files { id, multiple } => self.pick_files(id, multiple, cx),
            Event::Download { name } => self.note(Note::Text(tr!(
                "Download refused: \"{name}\". Web tabs can't save files yet.",
                name = clean_text(&name, 80)
            ))),
            Event::Denied(d) => self.note(Note::Text(match d {
                Denied::ClientCertificate => tr!("The page asked for a client certificate; web tabs don't send one.").into(),
                Denied::Camera => tr!("The page asked for the camera: denied.").into(),
                Denied::Microphone => tr!("The page asked for the microphone: denied.").into(),
                Denied::Negotiate => tr!("The page asked for a Kerberos sign-in; web tabs don't send one.").into(),
            })),
        }
        cx.notify();
    }

    /// The file input's picker: ours, titled with the host (and PROD) (W7).
    fn pick_files(&mut self, id: u64, multiple: bool, cx: &mut Context<Self>) {
        let host = self.host_label();
        let prompt = if self.prod {
            tr!("PROD · Choose files for {host}", host = host)
        } else {
            tr!("Choose files for {host}", host = host)
        };
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            let files = match rx.await {
                Ok(Ok(Some(paths))) => paths,
                _ => Vec::new(),
            };
            let _ = this.update(cx, |t, _| {
                if let Some(w) = t.web() {
                    w.answer_files(id, files);
                }
            });
        })
        .detach();
    }

    // ---------------------------------------------------------------------------------------------- actions

    fn copy(&self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }

    /// Copy address: the committed address when a page is shown, else the saved one (W12: an ordinary copy).
    pub(crate) fn copy_address(&mut self, cx: &mut Context<Self>) {
        let url = self
            .web()
            .and_then(WebView::committed_url)
            .or_else(|| self.url.as_ref().ok().map(|u| u.url.clone()));
        if let Some(u) = url {
            self.copy(u, cx);
            cx.emit(WebTabEvent::Toast(tr!(
                "Copied the address of \"{name}\".",
                name = self.name
            )));
        }
    }

    fn copy_user(&mut self, cx: &mut Context<Self>) {
        if self.off_host() {
            return;
        }
        cx.emit(WebTabEvent::CopyUser(self.entry_id.clone()));
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if self.posted {
            if !self.cards.iter().any(|c| matches!(c, Card::Repost)) {
                self.push_card(Card::Repost);
            }
            cx.notify();
            return;
        }
        if let Some(w) = self.web() {
            w.reload();
        }
    }

    /// The front card's answer. `ok`: its main button; `false`: Cancel / Stay / Close.
    pub(crate) fn answer(&mut self, ok: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(card) = self.cards.pop_front() else {
            return;
        };
        match card {
            Card::OtherHost { url, host } | Card::Downgrade { url, host } => {
                if ok && let Some(w) = self.web() {
                    w.allow_host(&host);
                    w.load(&url);
                }
            }
            Card::Dialog { id, kind, .. } => {
                let answer = match (ok, &kind) {
                    (true, DialogKind::Prompt { .. }) => {
                        DialogAnswer::Ok(self.prompt.update(cx, |p, cx| p.take_text(cx)))
                    }
                    (true, _) => DialogAnswer::Ok(String::new()),
                    (false, _) => DialogAnswer::Cancel,
                };
                if let Some(w) = self.web() {
                    w.answer_dialog(id, answer);
                }
            }
            Card::Auth { id, .. } => {
                let user = self.auth_user.read(cx).text();
                let pass = self.auth_pass.update(cx, |p, cx| p.take_zeroizing(cx));
                if let Some(w) = self.web() {
                    if ok && !user.trim().is_empty() {
                        w.answer_auth(id, Some((user.trim(), pass.as_str())));
                    } else {
                        w.answer_auth(id, None);
                        self.note(Note::Text(
                            tr!("Sign-in cancelled. Reload to sign in again.").into(),
                        ));
                    }
                }
            }
            Card::Certificate {
                host,
                port,
                url,
                info,
                trust,
                ..
            } => {
                // First use only: a changed or unreadable pin has no accept path here (W4).
                if ok && trust == Trust::FirstUse {
                    match trust_first_use(&host, port, info.sha256) {
                        Ok(()) => {
                            if let Some(w) = self.web() {
                                w.load(&url);
                            }
                        }
                        Err(text) => self.note(Note::Text(text)),
                    }
                }
            }
            Card::Error { .. } | Card::Crashed => {
                if ok {
                    self.retry(window, cx);
                }
            }
            Card::Repost => {
                if ok && let Some(w) = self.web() {
                    w.reload();
                }
            }
        }
        cx.notify();
    }

    /// Retry after an error or a crash: the committed address if there is one, else the saved one; never by itself.
    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let url = self
            .web()
            .and_then(WebView::committed_url)
            .or_else(|| self.url.as_ref().ok().map(|u| u.url.clone()));
        match (self.web(), url) {
            (Some(w), Some(u)) => w.load(&u),
            (None, _) => self.press_load(window, cx),
            _ => {}
        }
    }

    fn open_popup(&mut self, url: &str) {
        let Some(o) = Origin::of(url) else { return };
        if let Some(w) = self.web() {
            let home = self.home();
            if home.as_ref().is_some_and(|h| h.host == o.host) {
                w.load(url);
            } else {
                self.cards.push_back(Card::OtherHost {
                    url: url.to_string(),
                    host: o.host,
                });
            }
        }
        self.notes
            .retain(|n| !matches!(n, Note::Popup { url: u } if u == url));
    }
}

/// W12's words on a system without the engine.
fn unsupported_text() -> String {
    tr!("Web pages in a tab aren't available on this system yet. Copy the address to open it elsewhere; MyXterm doesn't start a browser.").into()
}

/// The pin of host:port in the web scope.
fn pin_lookup(host: &str, port: u16) -> PinLookup {
    let Some(path) = crate::rdp_view::pins_path() else {
        return PinLookup::None;
    };
    match crate::rdp_view::pin_in_scope(&path, PIN_SCOPE, host, port) {
        Ok(Some(p)) => PinLookup::Pinned(p),
        Ok(None) => PinLookup::None,
        Err(_) => PinLookup::Damaged,
    }
}

/// Stores a first-use pin; never replaces one (a changed certificate has no path here).
fn trust_first_use(host: &str, port: u16, sha256: [u8; 32]) -> Result<(), String> {
    let path = crate::rdp_view::pins_path()
        .ok_or_else(|| tr!(ctx = "data folder", "no data folder").to_string())?;
    let saved = myxterm_tlstrust::pins::PinStore::open(&path)
        .and_then(|mut s| s.insert_new(PIN_SCOPE, host, port, CertPin(sha256)))
        .map_err(|e| e.to_string())?;
    if saved {
        Ok(())
    } else {
        Err(tr!(
            safety,
            "A certificate is already trusted for {host}:{port}. MyXterm doesn't replace it from here.",
            host = host,
            port = port
        ))
    }
}

// --------------------------------------------------------------------------------------------------- render

impl WebTab {
    fn strip(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let live = self.is_live();
        let https = self.https();
        let identity = match (&self.committed, self.home()) {
            (Some(c), Some(h)) if c.host != h.host => {
                tr!("left {home} → {now}", home = h.host, now = c.label())
            }
            (Some(c), _) => c.label(),
            (None, Some(h)) => h.label(),
            (None, None) => tr!("no valid address").into(),
        };
        let (back, fwd) = self
            .web()
            .map_or((false, false), |w| (w.can_go_back(), w.can_go_forward()));
        let off = self.off_host();
        div()
            .id("web-strip")
            .h(px(size::IDENTITY_STRIP))
            .px_2()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .bg(c(color::APP))
            .border_b_1()
            .border_color(c(if self.prod {
                color::PROD
            } else {
                color::BORDER
            }))
            .text_size(px(size::UI_SECONDARY))
            .text_color(c(color::TEXT_SECONDARY))
            .when_some(self.env.clone(), |d, env| {
                d.child(crate::workspace::env_plate(&env, true))
            })
            .child(
                div()
                    .id("web-origin")
                    .font_family(theme::MONO_FONT)
                    .text_color(c(if off { color::WARN } else { color::TEXT }))
                    .child(identity),
            )
            .when(!https, |d| {
                d.child(crate::workspace::plate(
                    tr!("HTTP · not encrypted").into(),
                    if self.prod { color::PROD } else { color::WARN },
                    self.prod,
                ))
            })
            .when(https && live && self.committed.is_some(), |d| {
                d.child(
                    div()
                        .text_color(c(color::TEXT_TERTIARY))
                        .child(tr!("HTTPS · certificate checked")),
                )
            })
            .when(!live, |d| {
                d.child(
                    div()
                        .text_color(c(color::TEXT_TERTIARY))
                        .child(tr!("not loaded")),
                )
            })
            .when(self.dropped_popups > 0, |d| {
                d.child(div().text_color(c(color::TEXT_TERTIARY)).child(trn!(
                    n = self.dropped_popups,
                    one = "{n} pop-up blocked",
                    other = "{n} pop-ups blocked"
                )))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child(self.title.clone()),
            )
            .when(live, |d| {
                d.child(
                    strip_button("web-back", tr!(ctx = "web", "Back"))
                        .when(!back, |b| b.opacity(0.4))
                        .on_click(cx.listener(|t, _, _, _| {
                            if let Some(w) = t.web() {
                                w.back();
                            }
                        })),
                )
                .child(
                    strip_button("web-forward", tr!(ctx = "web", "Forward"))
                        .when(!fwd, |b| b.opacity(0.4))
                        .on_click(cx.listener(|t, _, _, _| {
                            if let Some(w) = t.web() {
                                w.forward();
                            }
                        })),
                )
                .child(if self.loading {
                    strip_button("web-stop", tr!(ctx = "web", "Stop")).on_click(cx.listener(
                        |t, _, _, cx| {
                            if let Some(w) = t.web() {
                                w.stop();
                            }
                            t.loading = false;
                            cx.notify();
                        },
                    ))
                } else {
                    strip_button("web-reload", tr!(ctx = "web", "Reload"))
                        .on_click(cx.listener(|t, _, _, cx| t.reload(cx)))
                })
            })
            .child(
                strip_button("web-copy-address", tr!(ctx = "web", "Copy address"))
                    .on_click(cx.listener(|t, _, _, cx| t.copy_address(cx))),
            )
            .child(
                strip_button("web-copy-user", tr!(ctx = "web", "Copy user"))
                    .when(off, |b| b.opacity(0.4))
                    .on_click(cx.listener(|t, _, _, cx| t.copy_user(cx))),
            )
            .into_any_element()
    }

    fn notes_rows(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        self.notes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let row = div()
                    .id(("web-note", i))
                    .role(gpui::Role::Status)
                    .min_h(px(24.0))
                    .px_2()
                    .py_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .bg(c(color::APP))
                    .border_b_1()
                    .border_color(c(color::BORDER))
                    .text_size(px(size::UI_SECONDARY));
                let row = match n {
                    Note::Popup { url } => {
                        let (u1, u2) = (url.clone(), url.clone());
                        let shown = Origin::of(url).map(|o| o.label()).unwrap_or_default();
                        row.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(tr!("Pop-up blocked: {host}", host = shown)),
                        )
                        .child(
                            strip_button("web-popup-open", tr!("Open in this tab")).on_click(
                                cx.listener(move |t, _, _, cx| {
                                    t.open_popup(&u1);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            strip_button("web-popup-copy", tr!(ctx = "web", "Copy link"))
                                .on_click(cx.listener(move |t, _, _, cx| t.copy(u2.clone(), cx))),
                        )
                    }
                    Note::Text(t) => row.child(div().flex_1().min_w_0().child(t.clone())),
                };
                row.child(
                    strip_button("web-note-dismiss", tr!(ctx = "web", "Dismiss")).on_click(
                        cx.listener(move |t, _, _, cx| {
                            if i < t.notes.len() {
                                t.notes.remove(i);
                            }
                            cx.notify();
                        }),
                    ),
                )
                .into_any_element()
            })
            .collect()
    }

    fn card_view(&self, card: &Card, cx: &mut Context<Self>) -> gpui::Div {
        let btn = |id: &'static str,
                   label: String,
                   kind: ButtonKind,
                   ok: bool,
                   cx: &mut Context<Self>| {
            Workspace::button_kind(id, "", label, kind)
                .on_click(cx.listener(move |t, _, window, cx| t.answer(ok, window, cx)))
        };
        let row = || div().flex().gap_2().justify_end();
        let text = |t: String| div().text_color(c(color::TEXT_SECONDARY)).child(t);
        match card {
            Card::OtherHost { url, host } => {
                let u = url.clone();
                chrome::card_frame(
                    self.prod,
                    tr!("The page wants to go to another host").into(),
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(text(tr!(
                            "{host} isn't this session's host. If you open it here, the strip shows that you left {home}.",
                            host = host,
                            home = self.home().map(|h| h.host).unwrap_or_default()
                        )))
                        .child(div().font_family(theme::MONO_FONT).child(clean_text(url, 200)))
                        .child(
                            row()
                                .child(btn("web-card-stay", tr!(ctx = "web", "Stay").into(), ButtonKind::Secondary, false, cx))
                                .child(
                                    Workspace::button_kind("web-card-copy", "", tr!(ctx = "web", "Copy link"), ButtonKind::Secondary)
                                        .on_click(cx.listener(move |t, _, window, cx| {
                                            t.copy(u.clone(), cx);
                                            t.answer(false, window, cx);
                                        })),
                                )
                                .child(btn("web-card-open", tr!("Open here").into(), ButtonKind::Secondary, true, cx)),
                        ),
                )
            }
            Card::Downgrade { host, .. } => chrome::card_frame(
                self.prod,
                tr!(safety, "The page wants to leave HTTPS").into(),
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(tr!(
                        safety,
                        "{host} asks to continue over plain HTTP: what you type there would travel unencrypted.",
                        host = host
                    )))
                    .child(
                        row()
                            .child(btn("web-card-stay", tr!(ctx = "web", "Stay").into(), ButtonKind::Secondary, false, cx))
                            .child(btn("web-card-open", tr!(safety, "Continue over HTTP").into(), ButtonKind::Secondary, true, cx)),
                    ),
            ),
            Card::Dialog { kind, text: msg, .. } => {
                let title = match kind {
                    DialogKind::Alert => tr!("The page says"),
                    DialogKind::Confirm | DialogKind::Prompt { .. } => tr!("The page asks"),
                };
                chrome::card_frame(
                    self.prod,
                    title.into(),
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().child(msg.clone()))
                        .when(matches!(kind, DialogKind::Prompt { .. }), |d| d.child(self.prompt.clone()))
                        .child(
                            row()
                                .when(!matches!(kind, DialogKind::Alert), |r| {
                                    r.child(btn("web-card-cancel", tr!(ctx = "web", "Cancel").into(), ButtonKind::Secondary, false, cx))
                                })
                                .child(btn("web-card-ok", tr!(ctx = "web", "OK").into(), ButtonKind::Secondary, true, cx)),
                        ),
                )
            }
            Card::Auth { host, port, realm, https, retry, .. } => chrome::card_frame(
                self.prod,
                tr!("Sign in to {host}:{port}", host = host, port = port),
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .when(!realm.is_empty(), |d| {
                        d.child(text(tr!("The server says: {realm}", realm = realm)))
                    })
                    .when(*retry, |d| {
                        d.child(chrome::note(tr!("The user name or password was refused."), color::ERROR))
                    })
                    .when(!https, |d| {
                        d.child(chrome::note(
                            tr!(safety, "This sign-in travels unencrypted (HTTP)."),
                            if self.prod { color::PROD } else { color::WARN },
                        ))
                    })
                    .child(self.auth_user.clone())
                    .child(self.auth_pass.clone())
                    .child(chrome::note(tr!("MyXterm doesn't save this password."), color::TEXT_TERTIARY))
                    .child(
                        row()
                            .child(btn("web-card-cancel", tr!(ctx = "web", "Cancel").into(), ButtonKind::Secondary, false, cx))
                            .child(btn("web-card-ok", tr!("Sign in").into(), ButtonKind::Secondary, true, cx)),
                    ),
            ),
            Card::Certificate { host, port, info, trust, damaged, .. } => {
                let (title, body, accept) = match trust {
                    Trust::FirstUse => (
                        tr!(safety, "{host}:{port} has a certificate this computer doesn't trust", host = host, port = port),
                        tr!(
                            safety,
                            "Check the SHA-256 fingerprint against the device (its console or label) before you trust it. MyXterm then trusts this certificate for {host}:{port} only, and refuses any other one there.",
                            host = host,
                            port = port
                        ),
                        true,
                    ),
                    Trust::Changed => (
                        tr!(safety, "The certificate of {host}:{port} changed", host = host, port = port),
                        tr!(
                            safety,
                            "You trusted another certificate for this host and port. The page wasn't loaded: someone may be intercepting the connection. If the device really got a new certificate, remove its old entry from cert_pins.txt in MyXterm's data folder, then load the page again."
                        )
                        .to_string(),
                        false,
                    ),
                    Trust::Damaged | Trust::Accept => (
                        tr!(safety, "The certificate of {host}:{port} can't be checked", host = host, port = port),
                        damaged.clone().unwrap_or_default(),
                        false,
                    ),
                };
                chrome::card_frame(
                    true,
                    title,
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(text(body))
                        .child(crate::rdp_view::RdpView::cert_lines(info))
                        .child(
                            // No default button on first use (UI_SPEC §5): Enter does nothing here.
                            row()
                                .child(btn("web-card-cancel", tr!(ctx = "web", "Cancel").into(), ButtonKind::Secondary, false, cx))
                                .when(accept, |r| {
                                    r.child(btn(
                                        "web-card-trust",
                                        tr!(safety, "Trust this certificate for {host}:{port}", host = host, port = port),
                                        ButtonKind::Secondary,
                                        true,
                                        cx,
                                    ))
                                }),
                        ),
                )
            }
            Card::Error { text: t } => chrome::card_frame(
                self.prod,
                tr!("The page couldn't load").into(),
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(t.clone()))
                    .child(
                        row()
                            .child(btn("web-card-cancel", tr!(ctx = "web", "Dismiss").into(), ButtonKind::Secondary, false, cx))
                            .child(btn("web-card-retry", tr!(button, ctx = "web", "Retry").into(), ButtonKind::Secondary, true, cx)),
                    ),
            ),
            Card::Crashed => chrome::card_frame(
                self.prod,
                tr!("The page stopped").into(),
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(tr!("Its web process ended. MyXterm doesn't reload it by itself.").into()))
                    .child(
                        row()
                            .child(btn("web-card-cancel", tr!(ctx = "web", "Dismiss").into(), ButtonKind::Secondary, false, cx))
                            .child(btn("web-card-retry", tr!(button, ctx = "web", "Retry").into(), ButtonKind::Secondary, true, cx)),
                    ),
            ),
            Card::Repost => chrome::card_frame(
                self.prod,
                tr!("Send the form again?").into(),
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(tr!(
                        "This page is the result of a form. Reloading sends the form to {host} again.",
                        host = self.host_label()
                    )))
                    .child(
                        row()
                            .child(btn("web-card-cancel", tr!(ctx = "web", "Cancel").into(), ButtonKind::Secondary, false, cx))
                            .child(btn("web-card-ok", tr!("Send again").into(), ButtonKind::Secondary, true, cx)),
                    ),
            ),
        }
    }

    fn cold_view(&self, cx: &mut Context<Self>) -> gpui::Div {
        let address = self
            .url
            .as_ref()
            .map(WebUrl::host_label)
            .unwrap_or_else(|e| e.clone());
        let armed = self
            .armed
            .is_some_and(|t| t.elapsed() <= crate::web_session::ARM_FOR);
        let mut body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().font_family(theme::MONO_FONT).child(address));
        match &self.page {
            Page::Unsupported(why) => {
                body = body
                    .child(
                        div()
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(why.clone()),
                    )
                    .child(
                        div().flex().gap_2().child(
                            Workspace::button_kind(
                                "web-copy-address-card",
                                "",
                                tr!(ctx = "web", "Copy address"),
                                ButtonKind::Secondary,
                            )
                            .on_click(cx.listener(|t, _, _, cx| t.copy_address(cx))),
                        ),
                    );
            }
            _ => {
                body = body
                    .child(
                        div()
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(tr!("The page loads only when you press Load page.")),
                    )
                    .when(armed, |d| {
                        d.child(chrome::note(
                            tr!(
                                safety,
                                "PROD over HTTP: the login would travel unencrypted. Press Load page again to load it."
                            ),
                            color::PROD,
                        ))
                    })
                    .when(self.url.is_err(), |d| {
                        d.child(
                            Workspace::button_kind("web-edit", "", tr!("Edit session"), ButtonKind::Secondary)
                                .on_click(cx.listener(|t, _, _, cx| {
                                    cx.emit(WebTabEvent::EditSession(t.entry_id.clone()))
                                })),
                        )
                    })
                    .when(self.url.is_ok(), |d| {
                        d.child(
                            div().flex().gap_2().child(
                                Workspace::button_kind("web-load", "", tr!("Load page"), ButtonKind::Primary)
                                    .on_click(cx.listener(|t, _, window, cx| t.press_load(window, cx))),
                            ),
                        )
                    });
            }
        }
        chrome::card_frame(self.prod, self.name.clone(), body)
    }
}

impl Render for WebTab {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strip = self.strip(cx);
        let notes = self.notes_rows(cx);
        let card = self.cards.front().cloned().map(|k| self.card_view(&k, cx));
        let page: gpui::AnyElement = match &self.page {
            Page::Live(l) => div()
                .size_full()
                .relative()
                .child(l.0.view.clone())
                .when_some(card, |d, card| {
                    d.child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(gpui::Hsla::from(gpui::rgb(color::APP)).opacity(0.85))
                            .child(card),
                    )
                })
                .into_any_element(),
            Page::Cold | Page::Unsupported(_) => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(self.cold_view(cx))
                .into_any_element(),
        };
        div()
            .id("web-tab")
            .key_context("WebTab")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(c(color::SURFACE))
            .text_color(c(color::TEXT))
            .font_weight(FontWeight::NORMAL)
            .child(strip)
            .children(notes)
            .child(div().flex_1().min_h_0().child(page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// W2: the chords the page never sees are exactly this list, and each is a real binding on both key sets.
    #[test]
    fn reserved_chords_are_the_documented_list_and_all_bound() {
        assert_eq!(
            RESERVED,
            [
                "OpenPalette",
                "NewTab",
                "CloseTab",
                "NextTab",
                "PrevTab",
                "SelectTab1",
                "SelectTab2",
                "SelectTab3",
                "SelectTab4",
                "SelectTab5",
                "SelectTab6",
                "SelectTab7",
                "SelectTab8",
                "SelectTab9",
            ]
        );
        for mac in [true, false] {
            let b = crate::key_bindings_for(mac);
            for a in RESERVED {
                assert!(
                    b.iter()
                        .any(|kb| kb.action().name().rsplit("::").next() == Some(a)),
                    "{a} has a binding (mac: {mac})"
                );
            }
        }
    }

    use gpui::{Entity, TestAppContext, VisualTestContext};
    use myxterm_webview::LoadError;

    fn entry(url: &str, env: Option<&str>) -> Entry {
        let mut e = Entry {
            id: "w1".into(),
            name: "core-web".into(),
            kind: myxterm_sessions::Kind::Web,
            user: Some("admin".into()),
            environment: env.map(str::to_string),
            ..Entry::default()
        };
        e.web.url = url.into();
        e
    }

    fn tab(cx: &mut TestAppContext, e: Entry) -> (Entity<WebTab>, &mut VisualTestContext) {
        let (t, cx) = cx.add_window_view(|_, cx| WebTab::new(&e, true, cx));
        cx.simulate_resize(gpui::size(px(900.0), px(600.0)));
        cx.run_until_parked();
        (t, cx)
    }

    fn ev(t: &Entity<WebTab>, e: Event, cx: &mut VisualTestContext) {
        cx.update(|window, cx| t.update(cx, |t, cx| t.on_event(e, window, cx)));
        cx.run_until_parked();
    }

    fn answer(t: &Entity<WebTab>, ok: bool, cx: &mut VisualTestContext) {
        cx.update(|window, cx| t.update(cx, |t, cx| t.answer(ok, window, cx)));
        cx.run_until_parked();
    }

    fn log(t: &Entity<WebTab>, cx: &mut VisualTestContext) -> myxterm_webview::FakeLog {
        t.read_with(cx, |t, _| t.log.as_ref().expect("live").borrow().clone())
    }

    fn load(t: &Entity<WebTab>, cx: &mut VisualTestContext) {
        cx.update(|window, cx| t.update(cx, |t, cx| t.press_load(window, cx)));
        cx.run_until_parked();
    }

    /// W13: a tab starts cold; Load page loads the saved address once; the page is attached beneath GPUI.
    #[gpui::test]
    fn a_tab_is_cold_until_load_page(cx: &mut TestAppContext) {
        let (t, cx) = tab(cx, entry("https://192.0.2.30:8443/ui", Some("lab")));
        t.read_with(cx, |t, _| {
            assert!(!t.is_live() && t.log.is_none());
            assert_eq!(t.title(), "core-web");
            assert_eq!(t.host_label(), "https://192.0.2.30:8443");
        });
        load(&t, cx);
        assert!(t.read_with(cx, |t, _| t.is_live()));
        assert_eq!(log(&t, cx).loads, ["https://192.0.2.30:8443/ui"]);
        // W6: the strip follows the engine's committed origin, never the page's title.
        ev(
            &t,
            Event::Committed {
                url: "https://192.0.2.30:8443/login".into(),
                posted: false,
            },
            cx,
        );
        ev(
            &t,
            Event::Finished {
                title: "Totally 192.0.2.99\u{202E}".into(),
            },
            cx,
        );
        t.read_with(cx, |t, _| {
            assert_eq!(t.host_label(), "https://192.0.2.30:8443");
            assert_eq!(t.title(), "core-web", "the tab label is the session's name");
            assert!(
                !t.title.contains('\u{202E}'),
                "invisible characters are dropped"
            );
            assert!(!t.loading);
        });
    }

    /// W13: a PROD session over HTTP takes two presses of Load page.
    #[gpui::test]
    fn prod_http_load_page_takes_two_presses(cx: &mut TestAppContext) {
        let (t, cx) = tab(cx, entry("http://192.0.2.31/", Some("prod")));
        load(&t, cx);
        t.read_with(cx, |t, _| {
            assert!(!t.is_live() && t.armed.is_some(), "armed only")
        });
        load(&t, cx);
        assert!(t.read_with(cx, |t, _| t.is_live()));
        assert_eq!(log(&t, cx).loads, ["http://192.0.2.31/"]);
    }

    /// W5 and W7: another host is a card (Stay, Copy link, Open here); a JavaScript dialog and an HTTP sign-in are
    /// cards answered by us; a user's pop-up is a note, a script's is counted; a cancelled load is no error.
    #[gpui::test]
    fn page_events_become_cards_and_notes(cx: &mut TestAppContext) {
        let (t, cx) = tab(cx, entry("https://192.0.2.30/", Some("lab")));
        load(&t, cx);
        ev(
            &t,
            Event::Stopped(Stop::OtherHost {
                url: "https://sso.example/x".into(),
                host: "sso.example".into(),
            }),
            cx,
        );
        assert!(matches!(
            t.read_with(cx, |t, _| t.cards().front().cloned()),
            Some(Card::OtherHost { .. })
        ));
        answer(&t, false, cx);
        assert!(log(&t, cx).allowed.is_empty(), "Stay allows nothing");
        ev(
            &t,
            Event::Stopped(Stop::OtherHost {
                url: "https://sso.example/x".into(),
                host: "sso.example".into(),
            }),
            cx,
        );
        answer(&t, true, cx);
        let l = log(&t, cx);
        assert_eq!(l.allowed, ["sso.example"]);
        assert_eq!(
            l.loads.last().map(String::as_str),
            Some("https://sso.example/x")
        );

        ev(
            &t,
            Event::Dialog {
                id: 7,
                kind: DialogKind::Confirm,
                text: "Reboot?".into(),
            },
            cx,
        );
        answer(&t, false, cx);
        assert_eq!(log(&t, cx).dialogs, [(7, DialogAnswer::Cancel)]);

        ev(
            &t,
            Event::Auth {
                id: 9,
                host: "192.0.2.30".into(),
                port: 443,
                realm: "switch".into(),
                https: true,
                retry: false,
            },
            cx,
        );
        t.read_with(cx, |t, cx| {
            assert_eq!(
                t.auth_user.read(cx).text(),
                "admin",
                "the session's user is offered"
            )
        });
        answer(&t, true, cx);
        assert_eq!(log(&t, cx).auths.len(), 1);
        assert_eq!(log(&t, cx).auths[0].0, 9);

        ev(
            &t,
            Event::Stopped(Stop::NewWindow {
                url: "https://192.0.2.30/help".into(),
                user: true,
            }),
            cx,
        );
        ev(
            &t,
            Event::Stopped(Stop::NewWindow {
                url: "https://ads.example/".into(),
                user: false,
            }),
            cx,
        );
        t.read_with(cx, |t, _| {
            assert!(t.notes().iter().any(|n| matches!(n, Note::Popup { .. })));
            assert_eq!(t.dropped_popups, 1);
        });
        ev(
            &t,
            Event::Failed(LoadError {
                domain: "NSURLErrorDomain".into(),
                code: -999,
                text: "cancelled".into(),
            }),
            cx,
        );
        assert!(
            t.read_with(cx, |t, _| t.cards().is_empty()),
            "a cancelled load is no error"
        );
        ev(
            &t,
            Event::Failed(LoadError {
                domain: "NSURLErrorDomain".into(),
                code: -1004,
                text: "Could not connect".into(),
            }),
            cx,
        );
        assert!(matches!(
            t.read_with(cx, |t, _| t.cards().front().cloned()),
            Some(Card::Error { .. })
        ));
        let before = log(&t, cx).loads.len();
        answer(&t, true, cx);
        assert_eq!(
            log(&t, cx).loads.len(),
            before + 1,
            "Retry loads again, only when pressed"
        );
        ev(
            &t,
            Event::Download {
                name: "backup.cfg".into(),
            },
            cx,
        );
        assert!(t.read_with(cx, |t, _| {
            t.notes()
                .iter()
                .any(|n| matches!(n, Note::Text(s) if s.contains("backup.cfg")))
        }));
    }

    /// W4: a changed certificate has no way to accept it here; a first-use card offers Trust (never by default).
    #[gpui::test]
    fn a_changed_certificate_is_refused(cx: &mut TestAppContext) {
        let (t, cx) = tab(cx, entry("https://192.0.2.30/", Some("lab")));
        load(&t, cx);
        let loads = log(&t, cx).loads.len();
        ev(
            &t,
            Event::Certificate {
                host: "192.0.2.30".into(),
                port: 443,
                url: "https://192.0.2.30/".into(),
                der: vec![1, 2, 3],
                trust: Trust::Changed,
                reason: "not trusted".into(),
            },
            cx,
        );
        assert!(matches!(
            t.read_with(cx, |t, _| t.cards().front().cloned()),
            Some(Card::Certificate {
                trust: Trust::Changed,
                ..
            })
        ));
        // A load error from the refused handshake doesn't hide the certificate card.
        ev(
            &t,
            Event::Failed(LoadError {
                domain: "NSURLErrorDomain".into(),
                code: -1202,
                text: "untrusted".into(),
            }),
            cx,
        );
        assert_eq!(t.read_with(cx, |t, _| t.cards().len()), 1);
        answer(&t, true, cx);
        assert_eq!(
            log(&t, cx).loads.len(),
            loads,
            "nothing loads on a changed certificate"
        );
    }

    /// Bounded: at most MAX_CARDS wait; more dialogs are answered "cancel" at once, never left hanging.
    #[gpui::test]
    fn extra_dialogs_are_cancelled_at_once(cx: &mut TestAppContext) {
        let (t, cx) = tab(cx, entry("https://192.0.2.30/", None));
        load(&t, cx);
        for id in 0..(MAX_CARDS as u64 + 3) {
            ev(
                &t,
                Event::Dialog {
                    id,
                    kind: DialogKind::Alert,
                    text: "x".into(),
                },
                cx,
            );
        }
        assert_eq!(t.read_with(cx, |t, _| t.cards().len()), MAX_CARDS);
        assert_eq!(log(&t, cx).dialogs.len(), 3);
        assert!(
            log(&t, cx)
                .dialogs
                .iter()
                .all(|(_, a)| *a == DialogAnswer::Cancel)
        );
        // Unloading (the cap) clears them; the engine's drop answers the rest.
        t.update(cx, |t, cx| t.unload(cx));
        t.read_with(cx, |t, _| assert!(!t.is_live() && t.cards().is_empty()));
    }
}
