//! An agent tab (MCP-001 step 3c, design `MCP_STEP3_UI.md` 1.5, review M1–M3, M8, M9): the identity strip of the
//! pinned destination with an `AGENT` plate, a read-only log of the requests, and the approval card at the bottom.
//!
//! The card draws only what the service put on it and never changes while it is shown (a newer request queues behind
//! it). Whether it is *presented* is decided by [`crate::agents_card::presence`] from the bounds drawn in the last
//! frame and the workspace's overlays; each transition is reported to the service, which refuses a decision on a
//! hidden card, too early after presentation, or on an older render. Nothing here moves keyboard focus or selects a
//! tab: the workspace opens agent tabs in the background.

use crate::agents_backend::Backend;
use crate::agents_card::{Blocked, CardState, Focus, Hidden, KeyAct, Layout, key_act, presence};
use crate::agents_card_text::{self as card_text, Seg};
use crate::agents_desk::{AgentTab, Front, Outcome, PairKey};
use crate::text_input::TextInput;
use crate::theme::{self, c, color, size};
use crate::workspace::{ButtonKind, Workspace, plate};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, KeyDownEvent,
    Pixels, ScrollHandle, Window, canvas, div, prelude::*, px,
};
use myxterm_agent_policy::EnvClass;
use myxterm_agent_policy::rules::limits;
use myxterm_agent_service::{ApprovalCard, DecideError, UserDecision};
use myxterm_l10n::{tr, trn};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The approve chord's key caps.
const APPROVE_KEYS: &[&str] = &[crate::platform::SECONDARY, "Enter"]; // l10n: not-ui key caps

/// The tallest the command block grows before it scrolls.
const COMMAND_MAX_H: f32 = 240.0;

/// Agent tab → workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AgentTabEvent {
    /// The service accepted the human's decision on this request.
    Decided { request_id: String, approved: bool },
    /// **Show next request** after a withdrawn card.
    ShowNext,
}

/// The bounds the last frame drew, for the presentation predicate.
#[derive(Default)]
struct Drawn {
    pane: Cell<Option<Bounds<Pixels>>>,
    identity: Cell<Option<Bounds<Pixels>>>,
    command: Cell<Option<Bounds<Pixels>>>,
    /// The command text itself, inside its scrolling viewport.
    command_text: Cell<Option<Bounds<Pixels>>>,
    buttons: Cell<Option<Bounds<Pixels>>>,
}

impl Drawn {
    fn layout(&self) -> Option<Layout> {
        Some(Layout {
            pane: self.pane.get()?,
            identity: self.identity.get()?,
            command: self.command.get()?,
            buttons: self.buttons.get()?,
        })
    }

    /// How far the command text reaches past its viewport (zero when it fits), and how far it is scrolled.
    fn command_overflow(&self) -> Option<(Pixels, Pixels)> {
        let view = self.command.get()?;
        let text = self.command_text.get()?;
        // The text starts below the viewport's 1 px top border; its furthest scroll is its height past the viewport's.
        let over = (text.size.height - view.size.height).max(px(0.0));
        let scrolled = (view.origin.y + px(1.0) - text.origin.y).max(px(0.0));
        Some((over, scrolled))
    }

    fn clear_card(&self) {
        self.identity.set(None);
        self.command.set(None);
        self.command_text.set(None);
        self.buttons.set(None);
    }
}

/// The shown card's view state.
struct Shown {
    request_id: String,
    render: u64,
    text: card_text::CardText,
    state: CardState,
    /// The agent's description is collapsed until the human opens it.
    reason_open: bool,
    /// The "allow again for…" choice is open.
    repeat_open: bool,
}

pub struct AgentTabView {
    tab: AgentTab,
    backend: Rc<dyn Backend>,
    shown: Option<Shown>,
    /// The predicate's verdict this frame (`None` = presented).
    hidden: Option<Hidden>,
    drawn: Rc<Drawn>,
    command_scroll: ScrollHandle,
    log_scroll: ScrollHandle,
    note: Entity<TextInput>,
    focus: FocusHandle,
    /// The one one-shot timer that redraws when the card arms (M8: no countdown).
    arm_timer: Option<gpui::Task<()>>,
}

impl EventEmitter<AgentTabEvent> for AgentTabView {}

impl Focusable for AgentTabView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl AgentTabView {
    pub(crate) fn new(tab: AgentTab, backend: Rc<dyn Backend>, cx: &mut Context<Self>) -> Self {
        let note = cx.new(|cx| TextInput::new(tr!("Note for the agent (optional)"), "", cx));
        let mut v = Self {
            tab,
            backend,
            shown: None,
            hidden: Some(Hidden::NotLaidOut),
            drawn: Rc::new(Drawn::default()),
            command_scroll: ScrollHandle::new(),
            log_scroll: ScrollHandle::new(),
            note,
            focus: cx.focus_handle(),
            arm_timer: None,
        };
        v.sync_front(cx);
        v
    }

    pub(crate) fn key(&self) -> &PairKey {
        &self.tab.key
    }

    /// The tab title: the profile's name and the client.
    pub(crate) fn title(&self) -> String {
        format!(
            "{} · {}",
            self.tab.identity.profile_name, self.tab.key.client
        )
    }

    /// Where the tab's content starts in the window (last frame): the toast stack goes below its identity strip.
    pub(crate) fn top(&self) -> Option<Pixels> {
        self.drawn.pane.get().map(|b| b.origin.y)
    }

    /// Requests waiting in this tab: the tab's `WAITING` plate.
    pub(crate) fn waiting(&self) -> usize {
        self.tab.waiting()
    }

    /// The desk changed this tab.
    pub(crate) fn set_tab(&mut self, tab: AgentTab, cx: &mut Context<Self>) {
        if tab.revision == self.tab.revision {
            return;
        }
        self.tab = tab;
        self.sync_front(cx);
        cx.notify();
    }

    /// A new front card gets fresh view state; the same card keeps its own (it never changes while shown).
    fn sync_front(&mut self, cx: &mut Context<Self>) {
        let same = matches!((&self.shown, self.tab.card()), (Some(s), Some(c)) if s.request_id == c.request_id && s.render == c.render);
        if same {
            return;
        }
        if let Some(old) = self.shown.take()
            && old.state.is_presented()
        {
            self.backend.card_hidden(&old.request_id);
        }
        self.drawn.clear_card();
        self.arm_timer = None;
        self.command_scroll = ScrollHandle::new();
        self.note.update(cx, |n, cx| n.set_text("", cx));
        self.shown = self.tab.card().map(|c| Shown {
            request_id: c.request_id.clone(),
            render: c.render,
            text: card_text::layout(&c.command),
            state: CardState::new(c.armed_after),
            reason_open: false,
            repeat_open: false,
        });
    }

    /// The workspace's verdict inputs for this frame. Returns `true` when the card was presented just now (the
    /// workspace records it on the desk). Reports each transition to the service exactly once.
    pub(crate) fn observe(
        &mut self,
        window_active: bool,
        selected: bool,
        viewport: Bounds<Pixels>,
        covers: &[Bounds<Pixels>],
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(s) = self.shown.as_mut() else {
            self.hidden = None;
            return false;
        };
        // The part of the pane inside the window: a card pushed past the window's edge is not on screen.
        let layout = self.drawn.layout().map(|mut l| {
            l.pane = l.pane.intersect(&viewport);
            l
        });
        let verdict = presence(window_active, selected, layout.as_ref(), covers);
        self.hidden = verdict.err();
        // The command block overflows when its content is taller than its viewport (measured in the last frame).
        if let Some((over, scrolled)) = self.drawn.command_overflow() {
            s.state.measured(over > px(0.5));
            // Only a human scroll moves the command block (nothing here sets its offset).
            if over > px(0.5) && scrolled >= over - px(1.0) {
                s.state.scrolled(true);
            }
        }
        let now = Instant::now();
        let changed = s.state.observe(verdict.is_ok(), now);
        match changed {
            Some(true) => {
                self.backend.card_presented(&s.request_id, s.render);
                if let Some(at) = s.state.armed_at() {
                    let wait = at.saturating_duration_since(now) + Duration::from_millis(15);
                    self.arm_timer = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(wait).await;
                        let _ = this.update(cx, |_, cx| cx.notify());
                    }));
                }
                cx.notify();
                true
            }
            Some(false) => {
                self.backend.card_hidden(&s.request_id);
                self.arm_timer = None;
                cx.notify();
                false
            }
            None => false,
        }
    }

    fn focus_now(&self, window: &Window, cx: &App) -> Focus {
        if self.note.focus_handle(cx).is_focused(window) {
            Focus::Note
        } else if self.focus.contains_focused(window, cx) {
            Focus::Card
        } else {
            Focus::Elsewhere
        }
    }

    fn decide(&mut self, decision: UserDecision, pause: bool, cx: &mut Context<Self>) {
        let Some(s) = self.shown.as_mut() else {
            return;
        };
        let approve = matches!(decision, UserDecision::Approve { .. });
        if approve && s.state.approve_ready(self.hidden, Instant::now()).is_err() {
            return;
        }
        match self.backend.decide(&s.request_id, s.render, decision) {
            Ok(()) => {
                if pause {
                    self.backend.pause_client(&self.tab.key.client);
                }
                s.state.refusal = None;
                cx.emit(AgentTabEvent::Decided {
                    request_id: s.request_id.clone(),
                    approved: approve,
                });
            }
            Err(e) => s.state.refusal = Some(refusal_text(&e)),
        }
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = &ev.keystroke.modifiers;
        if key_act(&ev.keystroke.key, m.platform, m.control, m.shift, m.alt) != KeyAct::Approve {
            return;
        }
        // Handled here whatever happens next: the chord never reaches anything else from inside an agent tab.
        cx.stop_propagation();
        let focus = self.focus_now(window, cx);
        let ok = self
            .shown
            .as_ref()
            .is_some_and(|s| s.state.chord_approves(focus, self.hidden, Instant::now()));
        if ok {
            self.decide(UserDecision::Approve { repeat: None }, false, cx);
        }
    }

    fn strip(&self) -> impl IntoElement {
        let id = &self.tab.identity;
        let root = id
            .destination
            .split_once('@')
            .is_some_and(|(u, _)| u == "root");
        let (col, _) = class_style(id.class);
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(div().h(px(size::BAND)).w_full().bg(c(col)))
            .child(
                div()
                    .debug_selector(|| "agent-strip".into())
                    .h(px(size::IDENTITY_STRIP))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .bg(c(color::APP))
                    .border_b_1()
                    .border_color(c(color::SEPARATOR))
                    .child(plate(id.class.plate().into(), col, true))
                    // l10n: not-ui plate
                    .child(plate(
                        format!("AGENT · {}", id.client),
                        color::ACCENT,
                        false,
                    ))
                    .when(root, |d| d.child(plate("ROOT".into(), color::PROD, true))) // l10n: not-ui plate
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .font_family(theme::MONO_FONT)
                            .text_size(px(size::UI_SECONDARY))
                            .child(id.destination.clone()),
                    )
                    .children((!id.via.is_empty()).then(|| {
                        div()
                            .flex_none()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(tr!(
                                ctx = "identity strip",
                                "via {jump}",
                                jump = id.via.join(", ")
                            ))
                    })),
            )
    }

    fn log(&self) -> impl IntoElement {
        let mut list = div()
            .id("agent-log")
            .debug_selector(|| "agent-log".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.log_scroll)
            .px_3()
            .py_2()
            .flex()
            .flex_col()
            .gap_2();
        if self.tab.log.is_empty() {
            list = list.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child(tr!("Requests from this agent on this host appear here.")),
            );
        }
        for b in &self.tab.log {
            let (word, col) = match b.outcome {
                Outcome::Waiting => (tr!(ctx = "agent log", "Waiting for you"), color::WARN),
                Outcome::ApprovedByYou => (tr!(ctx = "agent log", "Approved by you"), color::OK),
                Outcome::RejectedByYou => (
                    tr!(ctx = "agent log", "Rejected by you"),
                    color::TEXT_SECONDARY,
                ),
                Outcome::EndedWithoutYou => (
                    tr!(ctx = "agent log", "Ended without your decision"),
                    color::TEXT_TERTIARY,
                ),
            };
            let first = b.command.lines().next().unwrap_or_default().to_string();
            let more = b.command.lines().count().saturating_sub(1);
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .rounded(px(size::R_SM))
                    .bg(c(color::SURFACE))
                    .child(
                        div()
                            .font_family(theme::MONO_FONT)
                            .text_size(px(size::UI_SECONDARY))
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(first),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .text_size(px(size::CAPTION))
                            .child(div().text_color(c(col)).child(word))
                            .when(more > 0, |d| {
                                d.child(div().text_color(c(color::TEXT_TERTIARY)).child(trn!(
                                    n = more,
                                    one = "and {n} more line",
                                    other = "and {n} more lines"
                                )))
                            }),
                    ),
            );
        }
        list
    }

    /// The command, every character drawn (M1): line numbers, soft wraps, blanks and markers.
    fn command_block(&self, s: &Shown) -> impl IntoElement {
        let drawn = self.drawn.clone();
        let digits = s.text.lines.len().to_string().len();
        // The padding is inside the scrolled content: the viewport's scroll extent is the text's own overflow.
        let mut lines = div()
            .relative()
            .flex()
            .flex_col()
            .px_2()
            .py_1()
            .child(capture(self.drawn.clone(), |d| &d.command_text));
        for l in &s.text.lines {
            let mut row = div().flex().flex_wrap().items_start();
            for seg in &l.segs {
                row = row.child(segment(seg));
            }
            lines = lines.child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_none()
                            .w(px(8.0 * digits as f32 + 4.0))
                            .text_color(c(color::TEXT_TERTIARY))
                            .child(format!("{:>digits$}", l.number)),
                    )
                    .child(div().flex_1().min_w_0().child(row)),
            );
        }
        // The viewport's bounds come from a wrapper that does not scroll (a child of the scroll container moves).
        div()
            .relative()
            .flex_none()
            .child(
                div()
                    .id("agent-command")
                    .debug_selector(|| "agent-command".into())
                    .max_h(px(COMMAND_MAX_H))
                    .overflow_y_scroll()
                    .track_scroll(&self.command_scroll)
                    .rounded(px(size::R_SM))
                    .bg(c(color::TERMINAL))
                    .border_1()
                    .border_color(c(color::BORDER))
                    .font_family(theme::MONO_FONT)
                    .text_size(px(size::TERMINAL_FONT))
                    .child(lines),
            )
            .child(capture(drawn, |d| &d.command))
    }

    fn card(&self, card: &ApprovalCard, s: &Shown, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let ready = s.state.approve_ready(self.hidden, now);
        let (col, _) = class_style(card.class);
        let drawn_id = self.drawn.clone();
        let drawn_btn = self.drawn.clone();
        let mut facts = div()
            .flex()
            .flex_col()
            .gap_1()
            .text_size(px(size::UI_SECONDARY));
        // 3. New or repeated.
        facts = facts.child(if card.new_command {
            div()
                .text_color(c(color::WARN))
                .child(tr!("New command on this host"))
        } else {
            div().child(trn!(
                n = card.times_approved as usize,
                one = "Approved {n} time in this grant since MyXterm started",
                other = "Approved {n} times in this grant since MyXterm started"
            ))
        });
        // 4. Saved passwords and legacy algorithms.
        for r in &card.releases {
            facts = facts.child(
                div()
                    .when(r.other_port, |d| d.text_color(c(color::WARN)))
                    .child(tr!(
                        safety,
                        "MyXterm may send the saved password ‘{credential}’ to {destination}",
                        credential = r.credential,
                        destination = r.destination
                    )),
            );
        }
        for l in &card.legacy {
            facts = facts.child(div().text_color(c(color::WARN)).child(tr!(
                safety,
                "Legacy algorithms on: {what}",
                what = l
            )));
        }
        // 5. Who receives the output.
        facts = facts.child(div().child(tr!(
            safety,
            "{client} and its model provider will receive the output.",
            client = card.client
        )));
        if let Some(t) = card.grant_expires {
            facts = facts.child(
                div()
                    .text_color(c(color::TEXT_SECONDARY))
                    .child(tr!("Grant ends at {time}", time = when(t))),
            );
        }
        // 7. The velocity brake.
        if card.recent_approvals as usize > limits::VELOCITY_APPROVALS {
            facts = facts.child(div().text_color(c(color::WARN)).child(trn!(
                n = card.recent_approvals as usize,
                one = "{n} approved in the last 5 minutes",
                other = "{n} approved in the last 5 minutes"
            )));
        }
        let marks = s.text.has_marks().then(|| {
            let mut parts = Vec::new();
            if s.text.non_ascii > 0 {
                parts.push(trn!(
                    n = s.text.non_ascii,
                    one = "Contains {n} character outside ASCII",
                    other = "Contains {n} characters outside ASCII"
                ));
            }
            if s.text.controls > 0 {
                parts.push(trn!(
                    n = s.text.controls,
                    one = "{n} control character",
                    other = "{n} control characters"
                ));
            }
            div()
                .text_size(px(size::UI_SECONDARY))
                .text_color(c(color::WARN))
                .child(parts.join(" · "))
        });
        let reason = card.reason.clone().map(|r| {
            let open = s.reason_open;
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .id("agent-reason-toggle")
                        .cursor_pointer()
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::TEXT_SECONDARY))
                        // l10n: not-ui disclosure arrow after the label
                        .child(format!(
                            "{} {}",
                            tr!("Agent's description (unverified)"),
                            if open { "▾" } else { "▸" }
                        ))
                        .on_click(cx.listener(|v, _, _, cx| {
                            if let Some(s) = v.shown.as_mut() {
                                s.reason_open = !s.reason_open;
                            }
                            cx.notify();
                        })),
                )
                .when(open, |d| {
                    d.child(
                        div()
                            .px_2()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(r),
                    )
                })
        });
        let blocked_line = match ready {
            Ok(()) => None,
            Err(Blocked::Hidden(Hidden::TooSmall)) => Some(tr!("Make the window larger to decide")),
            Err(Blocked::Hidden(_)) => None,
            Err(Blocked::Arming(_)) => None,
            Err(Blocked::ReadToEnd) => Some(tr!("Scroll to the end of the command to approve it")),
        };
        let repeat_offered = s.state.offers_repeat(card.repeat_allowed, s.text.non_ascii);
        let approve_enabled = ready.is_ok();
        let approve = disabled_unless(
            Workspace::button_kind(
                "agent-approve",
                "check",
                tr!(button, ctx = "agent card", "Approve"),
                ButtonKind::Primary,
            )
            .debug_selector(|| "agent-approve".into())
            .tooltip(crate::files_panel::tip(
                tr!("Approve this command"),
                APPROVE_KEYS,
            )),
            approve_enabled,
        )
        .when(approve_enabled, |d| {
            d.on_click(cx.listener(|v, _, _, cx| {
                v.decide(UserDecision::Approve { repeat: None }, false, cx)
            }))
        });
        let mut buttons = div()
            .debug_selector(|| "agent-buttons".into())
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                Workspace::button_kind(
                    "agent-reject",
                    "",
                    tr!(button, ctx = "agent card", "Reject"),
                    ButtonKind::Secondary,
                )
                .on_click(cx.listener(|v, _, _, cx| {
                    let note = v.note.read(cx).text();
                    let note = (!note.trim().is_empty()).then_some(note);
                    v.decide(UserDecision::Reject { note }, false, cx)
                })),
            )
            .child(
                div()
                    .debug_selector(|| "agent-note".into())
                    .w(px(220.0))
                    .child(self.note.clone()),
            )
            .child(
                Workspace::button_kind(
                    "agent-reject-pause",
                    "",
                    tr!(button, ctx = "agent card", "Reject and pause client"),
                    ButtonKind::Danger,
                )
                .on_click(cx.listener(|v, _, _, cx| {
                    v.decide(UserDecision::Reject { note: None }, true, cx)
                })),
            )
            .child(div().flex_1());
        if repeat_offered {
            if s.repeat_open {
                for (i, d) in limits::REPEAT_WINDOWS.iter().copied().enumerate() {
                    let label = tr!(
                        button,
                        ctx = "agent card",
                        "Approve, again for {minutes} min",
                        minutes = d.as_secs() / 60
                    );
                    buttons = buttons.child(
                        disabled_unless(
                            Workspace::button_kind(
                                ("agent-repeat", i),
                                "",
                                label,
                                ButtonKind::Secondary,
                            ),
                            approve_enabled,
                        )
                        .when(approve_enabled, |b| {
                            b.on_click(cx.listener(move |v, _, _, cx| {
                                v.decide(UserDecision::Approve { repeat: Some(d) }, false, cx)
                            }))
                        }),
                    );
                }
            } else {
                buttons = buttons.child(
                    Workspace::button_kind(
                        "agent-repeat-open",
                        "",
                        tr!(button, ctx = "agent card", "Approve and allow again…"),
                        ButtonKind::Ghost,
                    )
                    .on_click(cx.listener(|v, _, _, cx| {
                        if let Some(s) = v.shown.as_mut() {
                            s.repeat_open = true;
                        }
                        cx.notify();
                    })),
                );
            }
        }
        buttons = buttons
            .child(approve)
            .child(capture(drawn_btn, |d| &d.buttons));
        let queued = self.tab.queue.len();
        div()
            .debug_selector(|| "agent-card".into())
            .flex_none()
            .m_2()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(size::R_LG))
            .bg(c(color::RAISED))
            .border_1()
            .border_color(c(col))
            .shadow(theme::elevation(2))
            // 1. Identity.
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(plate(card.class.plate().into(), col, true))
                            .child(
                                div()
                                    .font_family(theme::MONO_FONT)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(card.destination.clone()),
                            )
                            .children(card.via.iter().map(|v| {
                                div()
                                    .text_size(px(size::UI_SECONDARY))
                                    .text_color(c(color::TEXT_SECONDARY))
                                    .child(tr!(ctx = "identity strip", "via {jump}", jump = v))
                            }))
                            .children(card.proxy.iter().map(|p| {
                                div()
                                    .text_size(px(size::UI_SECONDARY))
                                    .text_color(c(color::WARN))
                                    .child(tr!(safety, "proxy {proxy}", proxy = p))
                            }))
                            .when(!card.proxy_command.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_size(px(size::UI_SECONDARY))
                                        .text_color(c(color::WARN))
                                        .child(tr!(
                                            safety,
                                            "ProxyCommand {command}",
                                            command = card.proxy_command.join(" ")
                                        )),
                                )
                            }),
                    )
                    .when(!card.host_keys.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(size::UI_SECONDARY))
                                .text_color(c(color::OK))
                                .child(tr!(safety, "Host keys must match the grant:")),
                        )
                        .children(card.host_keys.iter().map(|k| {
                            div()
                                .pl_2()
                                .font_family(theme::MONO_FONT)
                                .text_size(px(size::CAPTION))
                                .text_color(c(color::TEXT_SECONDARY))
                                .child(format!("{}  {}", k.hop, k.fingerprint))
                        }))
                    })
                    .child(capture(drawn_id, |d| &d.identity)),
            )
            // 2. The exact command.
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr!(ctx = "agent card", "Run command")),
                    )
                    .children(marks),
            )
            .child(self.command_block(s))
            .child(facts)
            .children(reason)
            .children(blocked_line.map(|t| {
                div()
                    .debug_selector(|| "agent-blocked".into())
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::WARN))
                    .child(t)
            }))
            .children(s.state.refusal.clone().map(|t| {
                div()
                    .debug_selector(|| "agent-refusal".into())
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::ERROR))
                    .child(t)
            }))
            .child(buttons)
            .when(queued > 0, |d| {
                d.child(
                    div()
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::TEXT_SECONDARY))
                        .child(trn!(
                            n = queued,
                            one = "{n} more waiting",
                            other = "{n} more waiting"
                        )),
                )
            })
    }

    fn withdrawn(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "agent-withdrawn".into())
            .flex_none()
            .m_2()
            .p_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(size::R_LG))
            .bg(c(color::RAISED))
            .border_1()
            .border_color(c(color::BORDER))
            // Away from where Approve was: the next card opens only on purpose (M3).
            .when(!self.tab.queue.is_empty(), |d| {
                d.child(
                    Workspace::button_kind(
                        "agent-show-next",
                        "",
                        tr!(button, ctx = "agent card", "Show next request"),
                        ButtonKind::Secondary,
                    )
                    .debug_selector(|| "agent-show-next".into())
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(AgentTabEvent::ShowNext))),
                )
            })
            .child(
                div()
                    .flex_1()
                    .text_color(c(color::WARN))
                    .child(tr!("The agent withdrew the request you were looking at.")),
            )
    }
}

/// Records where an element was drawn. A change asks for one more frame, so the presentation predicate sees the new
/// layout (nothing is redrawn while the layout stays put: idle stays at 0 %).
fn capture(
    drawn: Rc<Drawn>,
    pick: fn(&Drawn) -> &Cell<Option<Bounds<Pixels>>>,
) -> impl IntoElement {
    canvas(
        move |b, window, cx| {
            if pick(&drawn).replace(Some(b)) != Some(b) {
                // After this frame: a refresh requested while drawing would be dropped.
                let handle = window.window_handle();
                cx.defer(move |cx| {
                    let _ = handle.update(cx, |_, window, _| window.refresh());
                });
            }
        },
        |_, _, _, _| {},
    )
    // Pinned to the corner: an absolute child without insets sits where it would flow, after the content.
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn disabled_unless(b: gpui::Stateful<gpui::Div>, enabled: bool) -> gpui::Stateful<gpui::Div> {
    if enabled {
        b
    } else {
        b.opacity(0.45).cursor_default()
    }
}

/// A class's colour and band.
fn class_style(class: EnvClass) -> (u32, ()) {
    match class {
        EnvClass::Lab => (color::LAB, ()),
        EnvClass::Stg => (color::STG, ()),
        EnvClass::Prod => (color::PROD, ()),
    }
}

/// One segment of a command line, in the marker style where it is not plain ASCII.
fn segment(seg: &Seg) -> gpui::AnyElement {
    let marker = |text: String| {
        div()
            .px(px(2.0))
            .mx(px(1.0))
            .rounded(px(2.0))
            .bg(theme::tint(color::WARN))
            .text_color(c(color::WARN))
            .child(text)
            .into_any_element()
    };
    match seg {
        Seg::Text(t) => div().child(t.clone()).into_any_element(),
        Seg::Blanks(n) => {
            // One visible glyph per space; the count from BLANK_COUNT_FROM on.
            let dots = "·".repeat(*n);
            let text = if *n >= card_text::BLANK_COUNT_FROM {
                format!("{dots}({n})")
            } else {
                dots
            };
            div()
                .text_color(c(color::TEXT_TERTIARY))
                .child(text)
                .into_any_element()
        }
        Seg::Tab => div()
            .text_color(c(color::TEXT_TERTIARY))
            .child("→\u{2003}")
            .into_any_element(),
        Seg::Control(code) => marker(card_text::code(*code)),
        Seg::Invisible(ch) => marker(card_text::code(u32::from(*ch))),
        Seg::NonAscii(ch) => marker(ch.to_string()),
    }
}

/// When a grant ends, in the local time zone.
fn when(t: jiff::Timestamp) -> String {
    t.to_zoned_datetime(jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

fn refusal_text(e: &DecideError) -> String {
    match e {
        DecideError::UnknownRequest | DecideError::NotPending => {
            tr!("This request is no longer waiting.").into()
        }
        DecideError::NotArmed => tr!(
            "Not accepted: the card was not on screen long enough. Look at it again, then decide."
        )
        .into(),
        DecideError::StaleRender => {
            tr!("Not accepted: the card changed since it was drawn. Look at it again, then decide.")
                .into()
        }
        DecideError::RepeatNotAllowed => {
            tr!("Not accepted: repeating is not allowed for this host.").into()
        }
        DecideError::Busy => {
            tr!("Not accepted yet: another command of this agent is still running. The card stays.")
                .into()
        }
        DecideError::NoLongerAllowed(code) => tr!(
            "Withdrawn: the client, grant or host changed since the card was shown ({code}).",
            code = format!("{code:?}")
        ),
    }
}

impl Render for AgentTabView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = self.drawn.clone();
        let bottom: Option<gpui::AnyElement> =
            match (&self.tab.front, self.tab.card(), self.shown.as_ref()) {
                (Front::Withdrawn, _, _) => Some(self.withdrawn(cx).into_any_element()),
                (Front::Card(_), Some(card), Some(s)) => {
                    let card = card.clone();
                    // A borrow of `self.shown` can't cross `cx.listener`; the view state is cheap to clone per frame.
                    let s = Shown {
                        request_id: s.request_id.clone(),
                        render: s.render,
                        text: s.text.clone(),
                        state: s.state.clone(),
                        reason_open: s.reason_open,
                        repeat_open: s.repeat_open,
                    };
                    Some(self.card(&card, &s, cx).into_any_element())
                }
                _ => None,
            };
        div()
            .id("agent-tab")
            .debug_selector(|| "agent-tab".into())
            .track_focus(&self.focus)
            .key_context("AgentTab")
            .on_key_down(cx.listener(Self::on_key))
            .on_scroll(cx.listener(|_, _, _, cx| {
                // A human scroll: the command's end counts as read once its last line was in view. The new position
                // is drawn in the next frame, where `observe` checks it; this frame only asks for that frame.
                cx.notify();
            }))
            .relative()
            .size_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(c(color::TERMINAL))
            .child(self.strip())
            .child(self.log())
            .children(bottom)
            .child(capture(drawn, |d| &d.pane))
    }
}
