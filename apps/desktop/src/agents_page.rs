//! The AI agents page (MCP-001 step 3d, design 1.4): Stop all agents first, then the requests waiting, the paired
//! clients with their "Copy config" snippets, and the grants with **Add grant…**. The page never approves anything
//! (design 8.2). Agent events never move a control here: the Waiting list has a fixed height and rows are not
//! reordered (step-3 review M7).

use super::agents_ws::Host;
use super::*;
use crate::agents_config::{self as config, Program};
use crate::agents_profiles::ClientRecord;
use myxterm_agent_policy::EnvClass;
use myxterm_agent_policy::grants::{Capability, Grant, ProfilePin, Scope};
use myxterm_agent_policy::rules::rules;
use std::time::Duration;

/// The page's own state.
#[derive(Default)]
pub(crate) struct PageUi {
    pub(super) scroll: crate::page_scroll::PageScroll,
    /// The client whose snippet is shown.
    shown_client: Option<String>,
    /// The snippet just copied (its client id), for the "Copied" mark.
    copied: Option<String>,
    /// A line under the clients or grants after an action failed (a file could not be written).
    error: Option<String>,
    pub(super) draft: Option<GrantDraft>,
}

/// Add grant…: the snapshot the human saves is the one this sheet shows (step-3 review M7).
pub(crate) struct GrantDraft {
    client: Option<String>,
    profile: Option<String>,
    /// The pin as computed when the profile was picked, or why it can't be granted.
    pin: Option<Result<(ProfilePin, EnvClass), String>>,
    life: Option<Duration>,
    /// The human's "this saved password may be sent to port N" tick, per hop in chain order.
    port_ticks: Vec<bool>,
    show_addresses: bool,
    error: Option<String>,
    focus: FocusHandle,
}

impl GrantDraft {
    /// Why the picked profile can't be granted, if it can't.
    #[cfg(test)]
    pub(crate) fn pin_error(&self) -> Option<&str> {
        match &self.pin {
            Some(Err(e)) => Some(e),
            _ => None,
        }
    }
}

/// The lifetimes offered (design 1.4), each only up to the class's maximum.
const LIFETIMES: [Duration; 4] = [
    Duration::from_secs(3600),
    Duration::from_secs(8 * 3600),
    Duration::from_secs(24 * 3600),
    Duration::from_secs(7 * 24 * 3600),
];

fn life_label(d: Duration) -> String {
    let h = d.as_secs() / 3600;
    if h >= 24 {
        trn!(n = h / 24, one = "{n} day", other = "{n} days")
    } else {
        trn!(n = h, one = "{n} hour", other = "{n} hours")
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A new client id for `program`: the program's key and 4 random hex digits, unused so far.
fn new_client_id(program: Program, taken: &[ClientRecord]) -> Option<String> {
    for _ in 0..16 {
        let n = myxterm_mcp::handshake::nonce().ok()?;
        let id = format!("{}-{}", program.key(), hex(&n[..2]));
        if !taken.iter().any(|c| c.id == id) {
            return Some(id);
        }
    }
    None
}

/// The pin for a grant on `e`: the live profile with every hop's host key from this run's human connections (step-3
/// review M4), or why there is none.
fn draft_pin(e: &Entry) -> Result<(ProfilePin, EnvClass), String> {
    let labels = myxterm_sessions::env_labels::installed();
    let state =
        myxterm_sessions::LabelState::of(&labels, myxterm_sessions::env_labels::failed_closed());
    let user = crate::connect::local_user();
    let live = crate::agents_profiles::live_profile(e, state, user.as_deref())?;
    if !crate::agents_profiles::grantable(live.class) {
        return Err(tr!(
            "{class} profiles can't be granted to agents.",
            class = live.class.as_str()
        ));
    }
    let mut pin = live.pin;
    for h in std::iter::once(&mut pin.target).chain(pin.jumps.iter_mut()) {
        match myxterm_sshterm::seen_keys::get(&h.host, h.port) {
            Some(k) => h.host_key = k.to_openssh(),
            None => {
                return Err(tr!(
                    "No verified host key for {host}:{port} yet. Connect to this session once in a normal tab in this MyXterm run.",
                    host = myxterm_agent_policy::text::sanitise_line(&h.host, 120),
                    port = h.port
                ));
            }
        }
    }
    Ok((pin, live.class))
}

impl Workspace {
    /// Opens the AI agents page, or goes to it.
    pub(crate) fn open_agents_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        if let Some(i) = self.tabs.iter().position(|t| matches!(t, Tab::AgentsPage)) {
            self.activate(i, window, cx);
            return;
        }
        self.tabs.push(Tab::AgentsPage);
        self.activate(self.tabs.len() - 1, window, cx);
    }

    fn agents_data_file(&self, name: &str) -> Option<std::path::PathBuf> {
        myxterm_sessions::data_dir().map(|d| d.join(name))
    }

    /// Saves the service's grants and clients; a write that fails is said on the page and nothing else changes.
    fn agents_save(&mut self) {
        let Some(h) = self.agents.host.as_ref() else {
            return;
        };
        let grants = h.service.grants();
        let r = self
            .agents_data_file(myxterm_agent_policy::grants::FILE_NAME)
            .ok_or_else(|| std::io::Error::other("no data folder"))
            .and_then(|p| grants.save(&p))
            .and_then(|()| {
                let p = self
                    .agents_data_file(crate::agents_profiles::CLIENTS_FILE)
                    .ok_or_else(|| std::io::Error::other("no data folder"))?;
                crate::agents_profiles::save_clients(&p, &h.clients)
            });
        self.agents.page.error = r
            .err()
            .map(|e| tr!("The agents files could not be saved: {e}", e = e));
    }

    fn agents_add_client(&mut self, program: Program, cx: &mut Context<Self>) {
        let Some(h) = self.agents.host.as_mut() else {
            return;
        };
        if h.clients.len() >= crate::agents_profiles::MAX_CLIENTS {
            return;
        }
        let Some(id) = new_client_id(program, &h.clients) else {
            return;
        };
        h.clients.push(ClientRecord {
            id: id.clone(),
            name: program.name().into(),
            program: Some(program.key().into()),
            created: jiff::Timestamp::now().to_string(),
        });
        h.service.pair_client(&id);
        self.agents.page.shown_client = Some(id);
        self.agents_save();
        cx.notify();
    }

    fn agents_remove_client(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(h) = self.agents.host.as_mut() else {
            return;
        };
        // Its grants go and every request of it ends at once.
        h.service.revoke_client(id);
        h.clients.retain(|c| c.id != id);
        if self.agents.page.shown_client.as_deref() == Some(id) {
            self.agents.page.shown_client = None;
        }
        self.agents_save();
        self.agents_sync_profiles(cx);
        cx.notify();
    }

    fn agents_revoke_grant(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(h) = self.agents.host.as_ref() else {
            return;
        };
        let mut grants = h.service.grants();
        if grants.remove(id).is_none() {
            return;
        }
        h.service.set_grants(grants);
        self.agents_save();
        self.agents_sync_profiles(cx);
        cx.notify();
    }

    fn agents_open_draft(&mut self, cx: &mut Context<Self>) {
        let client = self
            .agents
            .host
            .as_ref()
            .and_then(|h| (h.clients.len() == 1).then(|| h.clients[0].id.clone()));
        self.agents.page.draft = Some(GrantDraft {
            client,
            profile: None,
            pin: None,
            life: None,
            port_ticks: Vec::new(),
            show_addresses: false,
            error: None,
            focus: cx.focus_handle(),
        });
        self.agents.review_focus = true;
        cx.notify();
    }

    fn agents_pick_profile(&mut self, id: String, cx: &mut Context<Self>) {
        let pin = self.entry_by_id(&id).map(draft_pin);
        let Some(d) = self.agents.page.draft.as_mut() else {
            return;
        };
        d.port_ticks = match &pin {
            Some(Ok((p, _))) => vec![false; p.hops().count()],
            _ => Vec::new(),
        };
        d.life = pin
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|(_, class)| rules(*class).default_lifetime);
        d.pin = pin;
        d.profile = Some(id);
        d.error = None;
        cx.notify();
    }

    /// Save on the snapshot shown.
    fn agents_save_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(h), Some(d)) = (self.agents.host.as_ref(), self.agents.page.draft.as_mut())
        else {
            return;
        };
        let (Some(client), Some(Ok((pin, _))), Some(life)) =
            (d.client.clone(), d.pin.clone(), d.life)
        else {
            return;
        };
        let mut pin = pin;
        for (h, tick) in std::iter::once(&mut pin.target)
            .chain(pin.jumps.iter_mut())
            .zip(d.port_ticks.iter())
        {
            h.password_to_port = *tick && h.port != 22;
        }
        let now = jiff::Timestamp::now();
        let Ok(n) = myxterm_mcp::handshake::nonce() else {
            return;
        };
        let grant = Grant {
            id: format!("g-{}", hex(&n[..8])),
            client,
            created: now.to_string(),
            expires: (now
                + jiff::SignedDuration::try_from(life).unwrap_or(jiff::SignedDuration::ZERO))
            .to_string(),
            scope: Scope::Profile,
            capabilities: vec![Capability::Exec],
            show_addresses: d.show_addresses,
            max_output_bytes: None,
            timeout_s: None,
            profiles: vec![pin],
        };
        let mut grants = h.service.grants();
        if let Err(e) = grant.validate().and_then(|()| grants.add(grant)) {
            d.error = Some(format!("{e:?}"));
            cx.notify();
            return;
        }
        h.service.set_grants(grants);
        self.agents.page.draft = None;
        self.agents_save();
        self.agents_sync_profiles(cx);
        self.refocus_active(window, cx);
        cx.notify();
    }

    /// The page.
    pub(super) fn agents_page(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let small = |t: String| {
            div()
                .text_size(px(size::UI_SECONDARY))
                .text_color(c(color::TEXT_SECONDARY))
                .child(t)
        };
        let heading = |t: String| {
            div()
                .pt_2()
                .text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(color::TEXT))
                .child(t)
        };
        let mut page = div()
            .w(px(size::TOOL_PAGE))
            .max_w_full()
            .px_6()
            .pt_8()
            .pb_8()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(color::TEXT))
                            .child(tr!(ctx = "agents page", "AI agents")),
                    )
                    // Stop all agents comes first (step-3 review M10).
                    .child(
                        Workspace::button_kind(
                            "agents-page-stop",
                            "close",
                            tr!(ctx = "palette command", "Stop all agents"),
                            ButtonKind::Danger,
                        )
                        .debug_selector(|| "agents-page-stop".into())
                        .on_click(cx.listener(|ws, _, window, cx| ws.agents_stop_all(window, cx))),
                    ),
            );
        let Some(h) = self.agents.host.as_ref() else {
            page = page.child(small(self.agents_not_serving_text().unwrap_or_else(|| {
                tr!("AI agents are off. Turn them on in Settings › AI agents.").into()
            })));
            return self.agents_page_wrap(page);
        };
        page = page.child(small(
            tr!("Any program running as you can use any paired client. Agents together can reach everything granted below.").into(),
        ));
        // Waiting: fixed height, rows appended (M7).
        page = page.child(heading(tr!(ctx = "agents page", "Waiting").into()));
        let mut waiting = div()
            .id("agents-page-waiting")
            .h(px(120.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1();
        let mut any = false;
        for t in self.agents.desk.tabs() {
            let n = t.waiting();
            if n == 0 {
                continue;
            }
            any = true;
            let key = t.key.clone();
            let id = t.identity.as_ref();
            waiting =
                waiting.child(
                    div()
                        .id(gpui::SharedString::from(format!(
                            "agents-wait-{}-{}",
                            key.client, key.profile_id
                        )))
                        .flex()
                        .gap_2()
                        .items_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(c(color::HOVER)))
                        .child(plate(
                            id.class.as_str().into(),
                            class_colour(Some(id.class)),
                            true,
                        ))
                        .child(myxterm_agent_policy::text::sanitise_line(
                            &id.profile_name,
                            60,
                        ))
                        .child(small(format!(
                            "{}  ·  {}",
                            key.client,
                            trn!(n = n, one = "{n} waiting", other = "{n} waiting")
                        )))
                        .on_click(cx.listener(move |ws, _, window, cx| {
                            if let Some(i) = ws.tabs.iter().position(
                                |t| matches!(t, Tab::Agent(v) if *v.read(cx).key() == key),
                            ) {
                                ws.activate(i, window, cx);
                            }
                        })),
                );
        }
        if !any {
            waiting = waiting.child(small(tr!("Nothing is waiting.").into()));
        }
        page = page.child(waiting);
        // Clients.
        page = page.child(heading(tr!(ctx = "agents page", "Clients").into()));
        let paused = h.service.paused_clients();
        for client in &h.clients {
            let id = client.id.clone();
            let is_paused = paused.iter().any(|(c, _)| *c == client.id);
            let shown = self.agents.page.shown_client.as_deref() == Some(client.id.as_str());
            let (id1, id2, id3) = (id.clone(), id.clone(), id.clone());
            let mut row = div()
                .flex()
                .gap_2()
                .items_center()
                .child(div().font_family(theme::MONO_FONT).child(client.id.clone()))
                .child(small(myxterm_agent_policy::text::sanitise_line(
                    &client.name,
                    64,
                )));
            if is_paused {
                row = row.child(
                    div()
                        .text_color(c(color::WARN))
                        .child(tr!(ctx = "agents page", "paused")),
                );
            }
            row = row
                .child(div().flex_1())
                .child(
                    Workspace::button_kind(
                        gpui::SharedString::from(format!("agents-config-{id}")),
                        "copy",
                        tr!(button, ctx = "agents page", "Config"),
                        ButtonKind::Secondary,
                    )
                    .on_click(cx.listener(move |ws, _, _, cx| {
                        ws.agents.page.shown_client =
                            if ws.agents.page.shown_client.as_deref() == Some(id1.as_str()) {
                                None
                            } else {
                                Some(id1.clone())
                            };
                        cx.notify();
                    })),
                )
                .child(
                    Workspace::button_kind(
                        gpui::SharedString::from(format!("agents-pause-{id}")),
                        "",
                        if is_paused {
                            tr!(button, ctx = "agents page", "Resume")
                        } else {
                            tr!(button, ctx = "agents page", "Pause")
                        },
                        ButtonKind::Secondary,
                    )
                    .on_click(cx.listener(move |ws, _, _, cx| {
                        if let Some(h) = ws.agents.host.as_ref() {
                            if is_paused {
                                h.service.resume_client(&id2);
                            } else {
                                h.service.pause_client(&id2);
                            }
                        }
                        cx.notify();
                    })),
                )
                .child(
                    Workspace::button_kind(
                        gpui::SharedString::from(format!("agents-remove-{id}")),
                        "",
                        tr!(button, ctx = "agents page", "Remove"),
                        ButtonKind::Secondary,
                    )
                    .debug_selector({
                        let s = format!("agents-remove-{id}");
                        move || s.clone()
                    })
                    .on_click(cx.listener(move |ws, _, _, cx| ws.agents_remove_client(&id3, cx))),
                );
            page = page.child(row);
            if shown {
                page = page.child(self.agents_snippet(client, cx));
            }
        }
        let mut add = div()
            .flex()
            .gap_2()
            .items_center()
            .child(small(tr!("Add a client for:").into()));
        for p in Program::ALL {
            add = add.child(
                Workspace::button_kind(
                    gpui::SharedString::from(format!("agents-add-{}", p.key())),
                    "plus",
                    p.name(),
                    ButtonKind::Secondary,
                )
                .debug_selector(move || format!("agents-add-{}", p.key()))
                .on_click(cx.listener(move |ws, _, _, cx| ws.agents_add_client(p, cx))),
            );
        }
        page = page.child(add);
        // Grants.
        page = page.child(heading(tr!(ctx = "agents page", "Grants").into()));
        let now = jiff::Timestamp::now();
        for g in h.service.grants().list() {
            let gid = g.id.clone();
            let mut row = div()
                .flex()
                .gap_2()
                .items_center()
                .child(div().font_family(theme::MONO_FONT).child(g.client.clone()))
                .child(small(tr!(
                    "until {until}",
                    until = crate::agents_review::when(&g.expires)
                )));
            if g.is_expired(now) {
                row = row.child(
                    div()
                        .text_color(c(color::WARN))
                        .child(tr!(ctx = "agents review", "expired")),
                );
            }
            row = row.child(div().flex_1()).child(
                Workspace::button_kind(
                    gpui::SharedString::from(format!("agents-revoke-{gid}")),
                    "",
                    tr!(button, ctx = "agents page", "Revoke"),
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(move |ws, _, _, cx| ws.agents_revoke_grant(&gid, cx))),
            );
            page = page.child(row);
            for p in &g.profiles {
                page = page.child(
                    div()
                        .pl_4()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(plate(p.class.clone(), class_colour(p.class()), true))
                        .child(myxterm_agent_policy::text::sanitise_line(&p.name, 80))
                        .child(small(myxterm_agent_policy::text::sanitise_line(
                            &format!("{}@{}:{}", p.target.user, p.target.host, p.target.port),
                            200,
                        ))),
                );
            }
        }
        page = page.child(
            div().flex().child(
                Workspace::button_kind(
                    "agents-add-grant",
                    "plus",
                    tr!(button, ctx = "agents page", "Add grant…"),
                    ButtonKind::Secondary,
                )
                .debug_selector(|| "agents-add-grant".into())
                .on_click(cx.listener(|ws, _, _, cx| ws.agents_open_draft(cx))),
            ),
        );
        if let Some(e) = &self.agents.page.error {
            page = page.child(div().text_color(c(color::ERROR)).child(e.clone()));
        }
        self.agents_page_wrap(page)
    }

    fn agents_page_wrap(&self, page: gpui::Div) -> gpui::AnyElement {
        self.agents.page.scroll.wrap(
            div()
                .id("agents-page")
                .size_full()
                .overflow_y_scroll()
                .bg(c(color::TERMINAL))
                .flex()
                .justify_center()
                .items_start()
                .text_size(px(size::UI_TEXT))
                .child(page),
        )
    }

    /// The configuration for one client (design addendum 7.5).
    fn agents_snippet(&self, client: &ClientRecord, cx: &mut Context<Self>) -> gpui::AnyElement {
        let small = |t: String| {
            div()
                .text_size(px(size::UI_SECONDARY))
                .text_color(c(color::TEXT_SECONDARY))
                .child(t)
        };
        let Some(program) = client.program.as_deref().and_then(Program::from_key) else {
            return small(
                tr!("This client was added without a program: no configuration to show.").into(),
            )
            .into_any_element();
        };
        let exe = match config::launcher() {
            Ok(exe) => exe,
            Err(config::NoSnippet::MoveToApplications) => {
                return small(tr!("Move MyXterm to the Applications folder first: this copy's path changes on every start.").into())
                    .into_any_element();
            }
            Err(_) => {
                return small(
                    tr!("MyXterm's own path can't be written into a configuration.").into(),
                )
                .into_any_element();
            }
        };
        let s = config::snippet(program, &exe, &client.id);
        let place = match s.kind {
            config::SnippetKind::PosixCommand => tr!("Run this once in a terminal:"),
            config::SnippetKind::CodexToml => {
                tr!(
                    "Add this to ~/.codex/config.toml (add to the existing file; do not replace it):"
                )
            }
            config::SnippetKind::OpenCodeJson => {
                tr!("Merge this into opencode.json (add to the existing file; do not replace it):")
            }
        };
        let text = s.text.clone();
        let copied = self.agents.page.copied.as_deref() == Some(client.id.as_str());
        let id = client.id.clone();
        div()
            .pl_4()
            .flex()
            .flex_col()
            .gap_1()
            .child(small(place.into()))
            .child(
                div()
                    .debug_selector(|| "agents-snippet".into())
                    .p_2()
                    .rounded(px(size::R_SM))
                    .bg(c(color::RAISED))
                    .font_family(theme::MONO_FONT)
                    .text_size(px(size::UI_SECONDARY))
                    .child(s.text),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Workspace::button_kind(
                            gpui::SharedString::from(format!("agents-copy-{id}")),
                            "copy",
                            if copied {
                                tr!(button, ctx = "agents page", "Copied")
                            } else {
                                tr!(ctx = "agents page", "Copy")
                            },
                            ButtonKind::Secondary,
                        )
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
                            ws.agents.page.copied = Some(id.clone());
                            cx.notify();
                        })),
                    )
                    .child(small(tr!(
                        "Not verified with {client} on {os} yet.",
                        client = program.name(),
                        os = os_name()
                    ))),
            )
            .into_any_element()
    }

    /// The Add grant… sheet, drawn through the overlay list.
    pub(super) fn agents_grant_box(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let d = self.agents.page.draft.as_ref()?;
        let h: &Host = self.agents.host.as_ref()?;
        if std::mem::take(&mut self.agents.review_focus) {
            window.focus(&d.focus, cx);
        }
        let small = |t: String| {
            div()
                .text_size(px(size::UI_SECONDARY))
                .text_color(c(color::TEXT_SECONDARY))
                .child(t)
        };
        let choice = |id: String, label: String, on: bool| {
            div()
                .id(gpui::SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .px_2()
                .py_1()
                .rounded(px(size::R_SM))
                .border_1()
                .border_color(c(if on { color::ACCENT } else { color::BORDER }))
                .when(on, |d| d.bg(c(color::SELECTED)))
                .cursor_pointer()
                .child(label)
        };
        let mut body = div().flex().flex_col().gap_2();
        // Client.
        body = body.child(small(tr!("Client").into()));
        let mut row = div().flex().flex_wrap().gap_2();
        for cl in &h.clients {
            let id = cl.id.clone();
            row = row.child(
                choice(
                    format!("agents-draft-client-{id}"),
                    id.clone(),
                    d.client.as_deref() == Some(id.as_str()),
                )
                .on_click(cx.listener(move |ws, _, _, cx| {
                    if let Some(d) = ws.agents.page.draft.as_mut() {
                        d.client = Some(id.clone());
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(row);
        // Profile: built-in SSH sessions; PROD ones say why not.
        body = body.child(small(tr!("Profile").into()));
        let mut list = div()
            .id("agents-draft-profiles")
            .max_h(px(180.0))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1();
        let labels = myxterm_sessions::env_labels::installed();
        let state = myxterm_sessions::LabelState::of(
            &labels,
            myxterm_sessions::env_labels::failed_closed(),
        );
        let entries: Vec<(String, String, EnvClass)> = self
            .store
            .as_ref()
            .map(|s| {
                s.entries()
                    .iter()
                    .filter(|e| {
                        e.kind == Kind::Ssh && e.ssh.engine == myxterm_sessions::Engine::Builtin
                    })
                    .map(|e| {
                        (
                            e.id.clone(),
                            e.name.clone(),
                            myxterm_sessions::agent_class(e.environment.as_deref(), state),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for (id, name, class) in entries {
            let ok = crate::agents_profiles::grantable(class);
            let on = d.profile.as_deref() == Some(id.as_str());
            let mut item = choice(format!("agents-draft-profile-{id}"), String::new(), on)
                .flex()
                .gap_2()
                .items_center()
                .child(plate(
                    class.as_str().into(),
                    class_colour(Some(class)),
                    true,
                ))
                .child(myxterm_agent_policy::text::sanitise_line(&name, 80));
            if ok {
                item = item.on_click(
                    cx.listener(move |ws, _, _, cx| ws.agents_pick_profile(id.clone(), cx)),
                );
            } else {
                item = item
                    .opacity(0.5)
                    .cursor_default()
                    .child(small(tr!("PROD profiles are never granted").into()));
            }
            list = list.child(item);
        }
        body = body.child(list);
        let mut savable = d.client.is_some();
        match &d.pin {
            None => savable = false,
            Some(Err(why)) => {
                savable = false;
                body = body.child(div().text_color(c(color::WARN)).child(why.clone()));
            }
            Some(Ok((pin, class))) => {
                // Lifetime, up to the class maximum.
                let max = rules(*class).max_lifetime;
                body = body.child(small(tr!("Expires after").into()));
                let mut lives = div().flex().gap_2();
                for l in LIFETIMES.into_iter().filter(|l| *l <= max) {
                    lives = lives.child(
                        choice(
                            format!("agents-draft-life-{}", l.as_secs()),
                            life_label(l),
                            d.life == Some(l),
                        )
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            if let Some(d) = ws.agents.page.draft.as_mut() {
                                d.life = Some(l);
                            }
                            cx.notify();
                        })),
                    );
                }
                body = body.child(lives);
                // The pin that will be stored.
                body = body.child(small(tr!("What will be pinned").into()));
                for (i, hop) in pin.hops().enumerate() {
                    let fp = myxterm_ssh::HostKey::from_openssh(&hop.host_key)
                        .map(|k| k.fingerprint())
                        .unwrap_or_default();
                    let mut line = div().pl_3().flex().flex_col().child(
                        div()
                            .font_family(theme::MONO_FONT)
                            .text_size(px(size::UI_SECONDARY))
                            .child(myxterm_agent_policy::text::sanitise_line(
                                &format!("{}@{}:{}  {fp}", hop.user, hop.host, hop.port),
                                300,
                            )),
                    );
                    if hop.credential.is_some() && hop.methods.password {
                        line = line.child(
                            div()
                                .text_color(c(color::WARN))
                                .child(small(tr!("may sign in with its saved password").into())),
                        );
                        if hop.port != 22 {
                            let ticked = d.port_ticks.get(i).copied().unwrap_or(false);
                            line = line.child(
                                choice(
                                    format!("agents-draft-port-{i}"),
                                    tr!(
                                        "The saved password may be sent to port {port}",
                                        port = hop.port
                                    ),
                                    ticked,
                                )
                                .on_click(cx.listener(
                                    move |ws, _, _, cx| {
                                        if let Some(t) = ws
                                            .agents
                                            .page
                                            .draft
                                            .as_mut()
                                            .and_then(|d| d.port_ticks.get_mut(i))
                                        {
                                            *t = !*t;
                                        }
                                        cx.notify();
                                    },
                                )),
                            );
                        }
                    }
                    if hop.legacy != myxterm_agent_policy::grants::LegacyPin::default() {
                        line = line.child(div().text_color(c(color::WARN)).child(small(
                            tr!(ctx = "agents review", "legacy algorithms").into(),
                        )));
                    }
                    body = body.child(line);
                }
                if let Some(route) = crate::agents_review::proxy_text(pin) {
                    body = body.child(div().text_color(c(color::WARN)).child(small(format!(
                        "{} {}",
                        tr!(ctx = "agents review", "proxy"),
                        myxterm_agent_policy::text::sanitise_line(&route, 200)
                    ))));
                }
                body = body.child(
                    choice(
                        "agents-draft-addresses".into(),
                        tr!("Show host addresses to the agent").into(),
                        d.show_addresses,
                    )
                    .on_click(cx.listener(|ws, _, _, cx| {
                        if let Some(d) = ws.agents.page.draft.as_mut() {
                            d.show_addresses = !d.show_addresses;
                        }
                        cx.notify();
                    })),
                );
                savable &= d.life.is_some();
            }
        }
        if let Some(e) = &d.error {
            body = body.child(
                div()
                    .text_color(c(color::ERROR))
                    .child(myxterm_agent_policy::text::sanitise_line(e, 300)),
            );
        }
        let save = Workspace::button_kind(
            "agents-draft-save",
            "check",
            tr!(button, ctx = "agents page", "Save grant"),
            ButtonKind::Primary,
        )
        .debug_selector(|| "agents-draft-save".into())
        .when(!savable, |b| b.opacity(0.45).cursor_default())
        .when(savable, |b| {
            b.on_click(cx.listener(|ws, _, window, cx| ws.agents_save_draft(window, cx)))
        });
        let cancel = Workspace::button_kind(
            "agents-draft-cancel",
            "",
            tr!(button, ctx = "agents page", "Cancel"),
            ButtonKind::Secondary,
        )
        .on_click(cx.listener(|ws, _, window, cx| {
            ws.agents.page.draft = None;
            ws.refocus_active(window, cx);
            cx.notify();
        }));
        let focus = d.focus.clone();
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::scrim())
                .occlude()
                .child(
                    div()
                        .debug_selector(|| "agents-draft".into())
                        .track_focus(&focus)
                        .on_key_down(cx.listener(|ws, ev: &KeyDownEvent, window, cx| {
                            if ev.keystroke.key == "escape" {
                                ws.agents.page.draft = None;
                                ws.refocus_active(window, cx);
                                cx.stop_propagation();
                                cx.notify();
                            }
                        }))
                        .w(px(640.0))
                        .max_w(gpui::relative(0.92))
                        .max_h(gpui::relative(0.85))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_5()
                        .rounded(px(size::R_LG))
                        .bg(c(color::RAISED))
                        .border_1()
                        .border_color(c(color::BORDER))
                        .shadow(theme::elevation(3))
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(tr!("Add a grant")),
                        )
                        .child(
                            div()
                                .id("agents-draft-body")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(body),
                        )
                        .child(div().flex().gap_2().justify_end().child(cancel).child(save)),
                )
                .into_any_element(),
        )
    }
}

/// Product names of the systems, never translated.
fn os_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS" // l10n: not-ui product name
    } else if cfg!(windows) {
        "Windows" // l10n: not-ui product name
    } else {
        "Linux" // l10n: not-ui product name
    }
}

fn class_colour(class: Option<EnvClass>) -> u32 {
    match class {
        Some(EnvClass::Lab) => color::LAB,
        Some(EnvClass::Stg) => color::STG,
        _ => color::PROD,
    }
}
