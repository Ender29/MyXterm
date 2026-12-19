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

    /// A failure note with "Open in the system browser" (review M8: a missing browser is never a silent no-op). The
    /// offer keeps the exact launch that failed (code review S3).
    fn offer_system_browser(&mut self, text: String, r: &Ready, cx: &mut Context<Self>) {
        self.web_seq += 1;
        let token = self.web_seq;
        self.web_fallbacks.push((token, r.clone()));
        if self.web_fallbacks.len() > FALLBACKS_MAX {
            self.web_fallbacks.remove(0);
        }
        self.push_toast_with(text, Some(toasts::ToastAction::WebSystemBrowser(token)), cx);
    }

    /// The toast's "Open in the system browser": exactly the address the note named, while the session still has
    /// that address and class ([`web_session::fallback`]); through [`web_session::plan`], the one launch path.
    pub(super) fn web_system_browser(&mut self, token: u64, cx: &mut Context<Self>) {
        let Some(named) = self
            .web_fallbacks
            .iter()
            .find(|(t, _)| *t == token)
            .map(|(_, r)| r.clone())
        else {
            return;
        };
        let now = self.entry_by_id(&named.id).cloned();
        let r = match web_session::fallback(&named, now.as_ref()) {
            Ok(r) => r,
            Err(text) => return self.push_toast(text, cx),
        };
        let probe = web_session::Probe::system();
        match web_session::plan(
            crate::remote_desktop::Os::current(),
            r.browser,
            &r.url,
            &probe,
        ) {
            Ok(Launch::System { url }) => {
                cx.open_url(&url);
                self.push_toast(web_session::system_note(&r), cx);
            }
            Ok(Launch::Program { .. }) => {}
            Err(e) => self.push_toast(web_session::plan_error_note(&r, &e), cx),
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
            Ok(user) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(user));
                self.push_toast(tr!("Copied the user name of \"{name}\".", name = name), cx);
            }
            // Nothing to copy, or a value that isn't safe to paste (code review C1): the clipboard is left alone.
            Err(text) => self.push_toast(text, cx),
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
            user: Some("admin".into()),
            environment: env.map(str::to_string),
            folder: vec!["Web".into()],
            ..Entry::default()
        };
        // The store derives `host` from the address (code review S2); an invalid address is kept as typed.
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

    /// A terminal pane with the keyboard (a Telnet view that never connects), as in the disclosure tests.
    fn terminal_tab(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Entity<TerminalView> {
        let term = ws.update_in(cx, |ws, window, cx| {
            let spec = StreamSpec {
                connecting: None,
                connect: Box::new(|| {
                    loop {
                        std::thread::park();
                    }
                }),
            };
            let view = TerminalView::open_stream_seeded(
                spec,
                Identity::Telnet {
                    host: "127.0.0.1".into(),
                    port: 23,
                },
                b"",
                cx,
            )
            .expect("view");
            let pane = Pane {
                view: view.clone(),
                session: None,
                files: None,
                conn: None,
                link: None,
                dock: Some(false),
                auto_dock: false,
            };
            ws.tabs.push(Tab::Terminal(TermTab::single(pane, cx)));
            let i = ws.tabs.len() - 1;
            ws.activate(i, window, cx);
            view
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        term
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
        // For bulk open (code review C2).
        let bulk_lab = add_web("bulk-lab", "https://192.0.2.40/", Some("lab"));
        let bulk_prod_http = add_web("bulk-prod-http", "http://192.0.2.41/", Some("prod"));
        let bulk_prod_https = add_web("bulk-prod-https", "https://192.0.2.42/", Some("prod"));
        let bulk_bad = add_web("bulk-bad", "javascript:alert(1)", None);
        let cold_one = add_web("cold-one", "https://192.0.2.43/", None);
        let eleven_urls: Vec<String> = (0..11)
            .map(|i| format!("https://192.0.2.{}/", 100 + i))
            .collect();
        let eleven: Vec<String> = (0..11)
            .map(|i| {
                add_web(
                    &format!("many-{i:02}"),
                    &format!("https://192.0.2.{}/", 100 + i),
                    None,
                )
            })
            .collect();
        let (ws, cx) = open(cx);

        // Restore and presets never launch a web session (review M9, code review C2): the pane plan refuses it, the
        // pane builder refuses it, and a restored tab asked to connect shows the reason on its card.
        let saved = myxterm_sessions::workspaces::SavedWorkspace {
            tabs: vec![myxterm_sessions::workspaces::SavedTab {
                panes: vec![myxterm_sessions::workspaces::SavedPane {
                    kind: myxterm_sessions::workspaces::PaneKind::Session,
                    session: Some(lab.clone()),
                    name: Some("switch-web".into()),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        ws.update_in(cx, |ws, window, cx| {
            let pane = &saved.tabs[0].panes[0];
            assert!(
                matches!(ws.plan_pane(pane), Err(t) if t.contains("browser")),
                "plan_pane refuses a web session"
            );
            let e = ws.entry_by_id(&lab).cloned().expect("lab");
            assert!(
                ws.entry_pane(&e, window, cx).is_err(),
                "entry_pane refuses it"
            );
            let keys = ws.add_cold_tabs(&saved, true, true, window, cx);
            assert_eq!(keys.len(), 1);
            let i = ws.tabs.len() - 1;
            assert!(!ws.connect_cold(i, workspaces_view::Why::Asked, window, cx));
            let Some(Tab::Cold(t)) = ws.tabs.get(i) else {
                panic!("still a restored tab")
            };
            assert!(
                t.errors.iter().flatten().any(|e| e.contains("browser")),
                "{:?}",
                t.errors
            );
        });
        cx.run_until_parked();
        assert_eq!(
            cx.opened_url(),
            None,
            "restore and the queue opened nothing"
        );
        ws.update_in(cx, |ws, window, cx| {
            let i = ws.tabs.len() - 1;
            ws.close_now(vec![i], window, cx);
        });
        cx.run_until_parked();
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

        // Bulk open (code review C2, S1): the lab session opens; every PROD one (HTTP and HTTPS) and the invalid one
        // are skipped and named.
        let clear = |ws: &Entity<Workspace>, cx: &mut VisualTestContext| {
            ws.update(cx, |ws, _| ws.toasts.clear());
        };
        clear(&ws, cx);
        ws.update_in(cx, |ws, window, cx| {
            ws.request_open_many(
                vec![
                    bulk_prod_http.clone(),
                    bulk_lab.clone(),
                    bulk_prod_https.clone(),
                    bulk_bad.clone(),
                ],
                String::new(),
                window,
                cx,
            )
        });
        cx.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some("https://192.0.2.40/"));
        let t = toasts(&ws, cx);
        assert!(
            t.iter().any(|t| t.contains("bulk-prod-http")
                && t.contains("bulk-prod-https")
                && t.contains("PROD")
                && t.contains("bulk-bad")),
            "{t:?}"
        );
        assert_eq!(ws.read_with(cx, |ws, _| ws.tabs.len()), tabs, "no tab");

        // "Open folders and selections without connecting" on: nothing is launched, a toast says why.
        clear(&ws, cx);
        ws.update_in(cx, |ws, window, cx| {
            ws.open_many_cold = true;
            ws.request_open_many(vec![cold_one.clone()], String::new(), window, cx);
        });
        cx.run_until_parked();
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://192.0.2.40/"),
            "nothing new opened"
        );
        assert!(
            toasts(&ws, cx)
                .iter()
                .any(|t| t.contains("without connecting")),
            "{:?}",
            toasts(&ws, cx)
        );
        ws.update(cx, |ws, _| ws.open_many_cold = false);

        // Eleven: one confirm with the count (asked above ten), nothing launched before it; confirming launches.
        ws.update_in(cx, |ws, window, cx| {
            ws.request_open_many(eleven.clone(), String::new(), window, cx)
        });
        cx.run_until_parked();
        ws.read_with(cx, |ws, _| {
            let c = ws.tree.confirm.as_ref().expect("one confirm");
            assert!(c.title.contains("11"), "{}", c.title);
            assert!(
                c.lines.iter().any(|l| l.contains("web sessions")),
                "{:?}",
                c.lines
            );
            assert!(
                matches!(&c.action, sidebar_tree::ConfirmAction::OpenAll(ids) if ids.len() == 11)
            );
        });
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://192.0.2.40/"),
            "no URL before the confirm"
        );
        ws.update_in(cx, |ws, window, cx| ws.close_confirm(true, window, cx));
        cx.run_until_parked();
        let last = cx.opened_url().expect("opened");
        assert!(eleven_urls.contains(&last), "one of the eleven: {last}");
        assert_eq!(
            ws.read_with(cx, |ws, _| ws.tabs.len()),
            tabs,
            "still no tab"
        );

        // The note takes no focus (review M9, code review C2): a terminal pane keeps the keyboard when a web session
        // is opened from the palette and its toast appears.
        let term = terminal_tab(&ws, cx);
        let focused = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| term.focus_handle(cx).is_focused(window))
        };
        assert!(focused(cx), "the terminal has the keyboard");
        clear(&ws, cx);
        ws.update_in(cx, |ws, window, cx| {
            ws.run_palette_item(
                PaletteItem::Host(bulk_lab.clone()),
                false,
                false,
                window,
                cx,
            )
        });
        cx.run_until_parked();
        assert!(!toasts(&ws, cx).is_empty(), "the note is shown");
        assert!(focused(cx), "the note never moves keyboard focus");
        assert_eq!(cx.opened_url().as_deref(), Some("https://192.0.2.40/"));
    }
}
