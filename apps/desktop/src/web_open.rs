//! Opening web sessions from the workspace (PROTO-008, issue #301): one press, bulk open, the "Open in the system
//! browser" fallback and Copy user. The rules live in [`crate::web_session`]; this is the wiring. Every note is a
//! toast: it takes no focus and resizes nothing (review M9).

use super::*;
use crate::web_session::{self, Launch, PlanError, Press, Ready};

/// How many "Open in the system browser" offers are kept (one per toast that can still show it).
const FALLBACKS_MAX: usize = 8;

impl Workspace {
    /// Opens a web session after one press of Open (double-click, Enter, the menu, the palette). A PROD session over
    /// HTTP arms on the first press.
    pub(crate) fn open_web(&mut self, entry: &Entry, cx: &mut Context<Self>) {
        match self.web.press(entry) {
            Press::Armed(text) | Press::Refused(text) => self.push_toast(text, cx),
            Press::Open(r) => self.launch_web(r, cx),
        }
    }

    /// Bulk open's web sessions (review S3): each launches except PROD over HTTP, which is named in one note.
    pub(super) fn open_web_many(&mut self, entries: &[Entry], cx: &mut Context<Self>) {
        let (go, prod, bad) = web_session::bulk(entries);
        for r in go {
            self.launch_web(r, cx);
        }
        if let Some(note) = web_session::bulk_note(&prod, &bad) {
            self.push_toast(note, cx);
        }
    }

    /// Launches a checked web session in its browser and says what happened. Finding the browser (file checks) and
    /// starting it happen off the UI thread; the system browser is asked from the UI thread, as the platform wants.
    fn launch_web(&mut self, r: Ready, cx: &mut Context<Self>) {
        use crate::remote_desktop::Os;
        enum Outcome {
            System(String),
            Opened,
            Failed(String),
            Missing(String),
        }
        cx.spawn(async move |this, cx| {
            let ready = r.clone();
            let outcome = cx
                .background_spawn(async move {
                    let r = ready;
                    let probe = web_session::Probe::system();
                    match web_session::plan(Os::current(), r.browser, &r.url, &probe) {
                        Ok(Launch::System { url }) => Outcome::System(url),
                        Ok(l @ Launch::Program { .. }) => match web_session::run(&l, r.browser) {
                            Ok(()) => Outcome::Opened,
                            Err(e) => Outcome::Missing(web_session::failed_note(&r, &e)),
                        },
                        Err(e @ PlanError::Missing(_)) => {
                            Outcome::Missing(web_session::plan_error_note(&r, &e))
                        }
                        Err(e @ PlanError::Invalid(_)) => {
                            Outcome::Failed(web_session::plan_error_note(&r, &e))
                        }
                    }
                })
                .await;
            let _ = this.update(cx, |ws, cx| match outcome {
                Outcome::System(url) => {
                    cx.open_url(&url);
                    ws.push_toast(web_session::system_note(&r), cx);
                }
                Outcome::Opened => ws.push_toast(web_session::opened_note(&r), cx),
                Outcome::Missing(text) => ws.offer_system_browser(text, &r, cx),
                Outcome::Failed(text) => ws.push_toast(text, cx),
            });
        })
        .detach();
    }

    /// A failure note with "Open in the system browser" (review M8: a missing browser is never a silent no-op).
    fn offer_system_browser(&mut self, text: String, r: &Ready, cx: &mut Context<Self>) {
        self.web_seq += 1;
        let token = self.web_seq;
        self.web_fallbacks.push((token, r.id.clone()));
        if self.web_fallbacks.len() > FALLBACKS_MAX {
            self.web_fallbacks.remove(0);
        }
        self.push_toast_with(text, Some(toasts::ToastAction::WebSystemBrowser(token)), cx);
    }

    /// The toast's "Open in the system browser": the session is looked up and its address checked again now.
    pub(super) fn web_system_browser(&mut self, token: u64, cx: &mut Context<Self>) {
        let Some(id) = self
            .web_fallbacks
            .iter()
            .find(|(t, _)| *t == token)
            .map(|(_, id)| id.clone())
        else {
            return;
        };
        let Some(mut e) = self.entry_by_id(&id).cloned() else {
            self.push_toast(
                tr!("That web session no longer exists in your saved sessions.").into(),
                cx,
            );
            return;
        };
        e.web.browser = myxterm_sessions::web::WebBrowser::System;
        // The address is checked again now. No second PROD press: this offer follows a launch that already had them.
        match web_session::ready(&e) {
            Ok(r) => {
                cx.open_url(&r.url.url);
                self.push_toast(web_session::system_note(&r), cx);
            }
            Err(text) => self.push_toast(text, cx),
        }
    }

    /// "Copy user" of a web session (review S4): its credential's user name when one is attached, else the session's
    /// own; an ordinary copy (no timer, no marks). A credential not read yet is read off the UI thread first.
    pub(super) fn copy_web_user(&mut self, e: Entry, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = e.credential.clone()
            && !crate::vault_io::is_cached(&id)
        {
            self.read_credentials_then(e, vec![id], window, cx, |ws, e, _, cx| {
                ws.copy_web_user_now(e, cx)
            });
            return;
        }
        self.copy_web_user_now(&e, cx);
    }

    fn copy_web_user_now(&mut self, e: &Entry, cx: &mut Context<Self>) {
        let from_credential = e
            .credential
            .as_deref()
            .and_then(crate::vault_io::cached)
            .and_then(|c| c.username);
        let name = e.name.clone();
        match web_session::user_to_copy(e, from_credential.as_deref()) {
            Some(user) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(user));
                self.push_toast(tr!("Copied the user name of \"{name}\".", name = name), cx);
            }
            None => self.push_toast(
                tr!(
                    "\"{name}\" has no user name to copy. Edit the session to add one.",
                    name = name
                ),
                cx,
            ),
        }
    }
}

/// PROTO-008 in the real workspace, in a throw-away profile (the system browser of the test platform records the
/// URL it was asked to open; nothing is launched).
#[cfg(test)]
mod web_ui_tests {
    use super::super::hosts_ui_tests::{in_profile, profile};
    use super::*;
    use crate::session_tree::Key;
    use gpui::{Entity, TestAppContext, VisualTestContext};

    fn add_web(name: &str, url: &str, env: Option<&str>) -> String {
        let data = myxterm_sessions::data_dir().expect("data dir");
        let mut store = Store::load(data.join("sessions.toml")).expect("store");
        let mut e = Entry {
            name: name.into(),
            kind: Kind::Web,
            host: myxterm_sessions::web::parse_url(url).expect("url").host,
            user: Some("admin".into()),
            environment: env.map(str::to_string),
            folder: vec!["Web".into()],
            ..Entry::default()
        };
        e.web.url = url.into();
        store.add(e).expect("add")
    }

    fn open(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
        let (ws, cx) = cx.add_window_view(Workspace::new);
        cx.simulate_resize(gpui::size(px(1024.0), px(700.0)));
        cx.run_until_parked();
        (ws, cx)
    }

    fn enter_on(ws: &Entity<Workspace>, id: &str, cx: &mut VisualTestContext) {
        ws.update_in(cx, |ws, window, cx| {
            ws.refresh_tree();
            ws.set_cursor(Some(Key::Session(id.to_string())));
            window.focus(&ws.tree.focus, cx);
        });
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    }

    fn toasts(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<String> {
        ws.read_with(cx, |ws, _| {
            ws.toasts.iter().map(|t| t.text.clone()).collect()
        })
    }

    #[test]
    fn enter_opens_a_web_session_in_the_browser_and_prod_http_takes_two_presses() {
        in_profile("workspace::web_open::web_ui_tests::web_child");
    }

    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by enter_opens_a_web_session_in_the_browser_and_prod_http_takes_two_presses"]
    fn web_child(cx: &mut TestAppContext) {
        profile(0);
        let lab = add_web(
            "switch-web",
            "https://192.0.2.30:8443/ui?tab=1",
            Some("lab"),
        );
        let prod = add_web("core-web", "http://192.0.2.31/", Some("prod"));
        let (ws, cx) = open(cx);
        let tabs = ws.read_with(cx, |ws, _| ws.tabs.len());

        // Enter opens: the parsed URL goes to the browser; nothing is copied; no tab; the note names the class.
        enter_on(&ws, &lab, cx);
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://192.0.2.30:8443/ui?tab=1")
        );
        assert!(cx.read_from_clipboard().is_none(), "Enter never copies");
        assert_eq!(ws.read_with(cx, |ws, _| ws.tabs.len()), tabs, "no tab");
        let t = toasts(&ws, cx);
        assert!(
            t.iter().any(|t| t.contains("HTTPS 192.0.2.30")
                && t.contains("LAB")
                && !t.contains("tab=1")),
            "{t:?}"
        );

        // PROD over HTTP: the first press only arms and says so; the second opens.
        enter_on(&ws, &prod, cx);
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://192.0.2.30:8443/ui?tab=1"),
            "not opened on the first press"
        );
        assert!(
            toasts(&ws, cx)
                .iter()
                .any(|t| t.contains("PROD") && t.contains("Open it again")),
            "{:?}",
            toasts(&ws, cx)
        );
        enter_on(&ws, &prod, cx);
        assert_eq!(cx.opened_url().as_deref(), Some("http://192.0.2.31/"));
        assert!(cx.read_from_clipboard().is_none(), "still nothing copied");
        assert!(
            toasts(&ws, cx).iter().any(|t| t.contains("unencrypted")),
            "{:?}",
            toasts(&ws, cx)
        );

        // Copy user is a separate, deliberate act: the session's user name.
        let e = ws.read_with(cx, |ws, _| ws.entry_by_id(&lab).cloned().expect("lab"));
        ws.update_in(cx, |ws, window, cx| ws.copy_web_user(e, window, cx));
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some("admin")
        );
        assert_eq!(ws.read_with(cx, |ws, _| ws.tabs.len()), tabs);
    }
}
