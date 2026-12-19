//! The workspace side of agent tabs (MCP-001 step 3c): service events go to the [`Desk`], its effects become agent
//! tabs opened in the background, and every frame each agent tab is told whether its card is presented (review M2,
//! M9). Built only with the `agents` cargo feature.

use super::*;
use crate::agent_tab_view::{AgentTabEvent, AgentTabView};
use crate::agents_backend::Backend;
use crate::agents_desk::{Desk, Effect, PairKey};
use futures::StreamExt;
use myxterm_agent_service::Event as AgentEvent;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Default)]
pub(crate) struct AgentsUi {
    pub(crate) desk: Desk,
    backend: Option<Rc<dyn Backend>>,
    /// Where the toast stack was drawn in the last frame (it moves off the card, and counts as a cover if not).
    pub(crate) toast_bounds: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// Debug builds, `MYXTERM_AGENTS_FAKE=show` (or `show-long`, `show-stg`): select the first (or the last) agent
    /// tab once, for screenshots of the card.
    #[cfg(debug_assertions)]
    show_first: bool,
    #[cfg(debug_assertions)]
    show_last: bool,
    _events: Option<gpui::Task<()>>,
}

impl Workspace {
    /// Connects the agent tabs to a backend and its event stream: the service (step 3d) or the fake event source.
    pub(crate) fn agents_attach(
        &mut self,
        backend: Rc<dyn Backend>,
        mut events: futures::channel::mpsc::UnboundedReceiver<AgentEvent>,
        cx: &mut Context<Self>,
    ) {
        self.agents.backend = Some(backend);
        self.agents._events = Some(cx.spawn(async move |ws, cx| {
            while let Some(e) = events.next().await {
                if ws.update(cx, |ws, cx| ws.agents_event(&e, cx)).is_err() {
                    break;
                }
            }
        }));
    }

    /// Debug builds: `MYXTERM_AGENTS_FAKE=1` drives agent tabs from the fake event source, to check the real
    /// rendered app before the service starts in it. Never in demo, read-only portable, elevated or Windows runs.
    #[cfg(debug_assertions)]
    pub(crate) fn agents_fake_from_env(&mut self, cx: &mut Context<Self>) {
        if std::env::var_os("MYXTERM_AGENTS_FAKE").is_none()
            || !self.agents_enabled
            || crate::agents_ui::Unavailable::here(self.demo).is_some()
        {
            return;
        }
        self.agents.show_first =
            std::env::var_os("MYXTERM_AGENTS_FAKE").is_some_and(|v| v == "show");
        self.agents.show_last =
            std::env::var_os("MYXTERM_AGENTS_FAKE").is_some_and(|v| v == "show-stg");
        let (tx, rx) = futures::channel::mpsc::unbounded();
        let fake = Rc::new(crate::agents_backend::Fake::new(tx));
        let mut demo = crate::agents_backend::demo_events();
        // `show-long`: the long command with marked characters first.
        if std::env::var_os("MYXTERM_AGENTS_FAKE").is_some_and(|v| v == "show-long") {
            demo.swap(0, 1);
            self.agents.show_first = true;
        }
        for e in demo {
            fake.send(e);
        }
        self.agents_attach(fake, rx, cx);
    }

    /// Requests waiting for the human across agent tabs: the plate's count.
    pub(crate) fn agents_waiting(&self) -> usize {
        self.agents.desk.waiting()
    }

    fn agents_event(&mut self, e: &AgentEvent, cx: &mut Context<Self>) {
        let fx = self.agents.desk.apply(e);
        self.agents_effects(fx, cx);
        cx.notify();
    }

    fn agent_view(&self, key: &PairKey, cx: &App) -> Option<Entity<AgentTabView>> {
        self.tabs.iter().find_map(|t| match t {
            Tab::Agent(v) if v.read(cx).key() == key => Some(v.clone()),
            _ => None,
        })
    }

    fn agents_effects(&mut self, fx: Vec<Effect>, cx: &mut Context<Self>) {
        let Some(backend) = self.agents.backend.clone() else {
            return;
        };
        for e in fx {
            match e {
                Effect::Open(key) => {
                    let Some(tab) = self.agents.desk.tab(&key).cloned() else {
                        continue;
                    };
                    let view = cx.new(|cx| AgentTabView::new(tab, backend.clone(), cx));
                    let sub = cx.subscribe(&view, |ws, view, ev: &AgentTabEvent, cx| {
                        let key = view.read(cx).key().clone();
                        match ev {
                            AgentTabEvent::Decided {
                                request_id,
                                approved,
                            } => ws.agents.desk.decided(request_id, *approved),
                            AgentTabEvent::ShowNext => {
                                let fx = ws.agents.desk.show_next(&key);
                                ws.agents_effects(fx, cx);
                            }
                        }
                        cx.notify();
                    });
                    self._subs.push(sub);
                    // M9: appended at the end, in the background. `active`, the recency list, the index shortcuts
                    // and the keyboard stay where they are.
                    self.tabs.push(Tab::Agent(view));
                }
                Effect::Changed(key) => {
                    if let (Some(view), Some(tab)) = (
                        self.agent_view(&key, cx),
                        self.agents.desk.tab(&key).cloned(),
                    ) {
                        view.update(cx, |v, cx| v.set_tab(tab, cx));
                    }
                }
            }
        }
    }

    /// The human closed an agent tab: its requests keep waiting, and a free slot goes to a waiting pair.
    pub(super) fn agents_tab_closed(&mut self, gone: &Tab, cx: &mut Context<Self>) {
        if let Tab::Agent(v) = gone {
            let key = v.read(cx).key().clone();
            let fx = self.agents.desk.close(&key);
            self.agents_effects(fx, cx);
        }
    }

    /// Every frame: whether each agent card is presented (M2). `overlay` is set when a sheet, menu, palette or the
    /// peeking command bar is drawn over the tab content this frame; those count as covering the whole window. The
    /// toast stack counts by where it was drawn.
    pub(super) fn agents_observe(
        &mut self,
        overlay: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let viewport = gpui::Bounds::new(gpui::point(px(0.0), px(0.0)), window.viewport_size());
        let mut covers = Vec::new();
        if overlay {
            covers.push(viewport);
        }
        if !self.toasts.is_empty()
            && let Some(b) = self.agents.toast_bounds.get()
        {
            covers.push(b);
        }
        #[cfg(debug_assertions)]
        if (self.agents.show_first || self.agents.show_last)
            && let Some(i) = if self.agents.show_last {
                self.tabs.iter().rposition(|t| matches!(t, Tab::Agent(_)))
            } else {
                self.tabs.iter().position(|t| matches!(t, Tab::Agent(_)))
            }
        {
            self.agents.show_first = false;
            self.agents.show_last = false;
            cx.defer_in(window, move |ws, window, cx| ws.activate(i, window, cx));
        }
        let active = window.is_window_active();
        let views: Vec<(bool, Entity<AgentTabView>)> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(i, t)| match t {
                Tab::Agent(v) => Some((i == self.active, v.clone())),
                _ => None,
            })
            .collect();
        for (selected, v) in views {
            if v.update(cx, |v, cx| {
                v.observe(active, selected, viewport, &covers, cx)
            }) {
                let key = v.read(cx).key().clone();
                self.agents.desk.presented(&key);
            }
        }
    }

    /// With an agent tab showing a card, where the toast stack's top goes: below the tab's identity strip, over the
    /// log, away from the card at the bottom (M2). `None`: the usual place, bottom right.
    pub(super) fn agent_toast_top(&self, cx: &App) -> Option<gpui::Pixels> {
        match self.tabs.get(self.active) {
            Some(Tab::Agent(v)) if v.read(cx).waiting() > 0 => {
                let top = v.read(cx).top()?;
                Some(top + px(size::BAND + size::IDENTITY_STRIP + 12.0))
            }
            _ => None,
        }
    }
}

/// The real workspace in GPUI's test window, in a throw-away profile, driven by the fake event source (step 3c).
#[cfg(test)]
mod ui_tests {
    use super::super::hosts_ui_tests::{in_profile, open};
    use super::*;
    use crate::agents_backend::{Call, Fake};
    use crate::agents_desk::tests::card;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use myxterm_agent_service::UserDecision;
    use std::time::Duration;

    const CHORD: &str = if cfg!(target_os = "macos") {
        "cmd-enter"
    } else {
        "ctrl-enter"
    };

    fn attach(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Rc<Fake> {
        ws.update(cx, |ws, cx| {
            let (tx, rx) = futures::channel::mpsc::unbounded();
            let fake = Rc::new(Fake::new(tx));
            ws.agents_attach(fake.clone(), rx, cx);
            fake
        })
    }

    fn send(fake: &Fake, id: &str, profile: &str, cx: &mut VisualTestContext) {
        let mut c = card(id, "oc", profile, "uptime");
        c.armed_after = Duration::ZERO;
        fake.send(AgentEvent::Approval(Box::new(c)));
        cx.run_until_parked();
    }

    fn agent_tab(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> usize {
        ws.read_with(cx, |ws, _| {
            ws.tabs
                .iter()
                .position(|t| matches!(t, Tab::Agent(_)))
                .expect("an agent tab")
        })
    }

    fn show(ws: &Entity<Workspace>, i: usize, cx: &mut VisualTestContext) {
        ws.update_in(cx, |ws, window, cx| ws.activate(i, window, cx));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
    }

    fn count(fake: &Fake, f: impl Fn(&Call) -> bool) -> usize {
        fake.calls.borrow().iter().filter(|c| f(c)).count()
    }

    fn decisions(fake: &Fake) -> Vec<Call> {
        fake.calls
            .borrow()
            .iter()
            .filter(|c| matches!(c, Call::Decide(..)))
            .cloned()
            .collect()
    }

    #[test]
    fn agent_tabs_open_in_the_background() {
        in_profile("workspace::agents_ws::ui_tests::background_child");
    }

    /// M9: a request opens its agent tab at the end of the tab bar without selecting it, without changing the
    /// recency list and without moving keyboard focus; at most eight agent tabs, the rest wait and are counted.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by agent_tabs_open_in_the_background"]
    fn background_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 2);
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let fake = attach(&ws, cx);
        let before = ws.read_with(cx, |ws, _| (ws.active, ws.tabs.len(), ws.tab_mru.clone()));
        let focus_before = cx.update(|window, cx| window.focused(cx));
        send(&fake, "r1", "p1", cx);
        let after = ws.read_with(cx, |ws, _| (ws.active, ws.tabs.len(), ws.tab_mru.clone()));
        assert_eq!(after.0, before.0, "selection unchanged");
        assert_eq!(after.1, before.1 + 1, "one agent tab");
        assert_eq!(after.2, before.2, "recency unchanged");
        assert_eq!(
            cx.update(|window, cx| window.focused(cx)),
            focus_before,
            "focus unchanged"
        );
        assert!(
            ws.read_with(cx, |ws, _| matches!(ws.tabs.last(), Some(Tab::Agent(_)))),
            "appended at the end"
        );
        assert!(
            fake.calls.borrow().is_empty(),
            "a background card is never reported presented"
        );
        for i in 2..=10 {
            send(&fake, &format!("r{i}"), &format!("p{i}"), cx);
        }
        let agents = ws.read_with(cx, |ws, _| {
            ws.tabs
                .iter()
                .filter(|t| matches!(t, Tab::Agent(_)))
                .count()
        });
        assert_eq!(agents, crate::agents_desk::MAX_TABS);
        assert_eq!(ws.read_with(cx, |ws, _| ws.agents_waiting()), 10);
        assert_eq!(ws.read_with(cx, |ws, _| ws.active), before.0);
        assert!(
            cx.debug_bounds("tab-agent-waiting-3").is_some()
                || cx.debug_bounds("tab-agent-waiting-2").is_some()
        );
    }

    #[test]
    fn a_card_is_presented_only_when_nothing_covers_it() {
        in_profile("workspace::agents_ws::ui_tests::presented_child");
    }

    /// M2: selected tab, active window and no overlay: presented, reported once; the palette over it hides it; a
    /// toast moves off the card instead of hiding it; a window too small for the card hides it and says so.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_card_is_presented_only_when_nothing_covers_it"]
    fn presented_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 2);
        let fake = attach(&ws, cx);
        send(&fake, "r1", "p1", cx);
        let i = agent_tab(&ws, cx);
        show(&ws, i, cx);
        let presented = |f: &Fake| count(f, |c| matches!(c, Call::Presented(id, 1) if id == "r1"));
        let hidden = |f: &Fake| count(f, |c| matches!(c, Call::Hidden(id) if id == "r1"));
        assert_eq!(
            presented(&fake),
            1,
            "presented once: {:?}",
            fake.calls.borrow()
        );
        cx.dispatch_action(OpenPalette);
        cx.run_until_parked();
        assert_eq!(hidden(&fake), 1, "the palette covers it");
        ws.update(cx, |ws, cx| {
            ws.palette = None;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(presented(&fake), 2, "shown again");
        // A toast is drawn away from the card and does not hide it.
        ws.update(cx, |ws, cx| ws.push_toast("Saved".into(), cx));
        cx.run_until_parked();
        assert_eq!(hidden(&fake), 1, "a toast never hides the card");
        let toast = ws
            .read_with(cx, |ws, _| ws.agents.toast_bounds.get())
            .expect("toast drawn");
        let buttons = cx.debug_bounds("agent-buttons").expect("buttons");
        assert!(
            toast.intersect(&buttons).size.height <= px(0.0),
            "toast {toast:?} over buttons {buttons:?}"
        );
        // Too small for the card: hidden, said in words, and Approve does nothing.
        cx.simulate_resize(gpui::size(px(1024.0), px(260.0)));
        cx.run_until_parked();
        assert_eq!(hidden(&fake), 2, "too small: {:?}", fake.calls.borrow());
        cx.simulate_resize(gpui::size(px(1024.0), px(700.0)));
        cx.run_until_parked();
        assert_eq!(presented(&fake), 3);
        // Another tab selected: hidden.
        ws.update_in(cx, |ws, window, cx| ws.activate(0, window, cx));
        cx.run_until_parked();
        assert_eq!(hidden(&fake), 3);
        assert!(decisions(&fake).is_empty());
    }

    #[test]
    fn only_a_deliberate_action_approves() {
        in_profile("workspace::agents_ws::ui_tests::keys_child");
    }

    /// M8: Enter and Space never approve; the chord approves only from the card, never from the note field; a click
    /// on Approve does. An accepted decision moves on to the next card (M3: it was the human's own).
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by only_a_deliberate_action_approves"]
    fn keys_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 2);
        let fake = attach(&ws, cx);
        send(&fake, "r1", "p1", cx);
        send(&fake, "r2", "p1", cx);
        send(&fake, "r3", "p1", cx);
        let i = agent_tab(&ws, cx);
        show(&ws, i, cx);
        cx.simulate_keystrokes("enter");
        cx.simulate_keystrokes("space");
        cx.run_until_parked();
        assert!(decisions(&fake).is_empty(), "Enter and Space never approve");
        cx.simulate_keystrokes(CHORD);
        cx.run_until_parked();
        assert_eq!(
            decisions(&fake),
            vec![Call::Decide(
                "r1".into(),
                1,
                UserDecision::Approve { repeat: None }
            )]
        );
        // r2 is shown now; it is presented afresh before anything else.
        assert_eq!(
            count(&fake, |c| matches!(c, Call::Presented(id, _) if id == "r2")),
            1
        );
        // From the note field, the chord does nothing.
        let note = cx.debug_bounds("agent-note").expect("note field");
        cx.simulate_click(note.center(), Modifiers::none());
        cx.run_until_parked();
        cx.simulate_keystrokes(CHORD);
        cx.run_until_parked();
        assert_eq!(decisions(&fake).len(), 1, "not from the note");
        // A click on Approve.
        let approve = cx.debug_bounds("agent-approve").expect("Approve");
        cx.simulate_click(approve.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(decisions(&fake).len(), 2);
        assert!(
            matches!(&decisions(&fake)[1], Call::Decide(id, 1, UserDecision::Approve { repeat: None }) if id == "r2")
        );
        // A refused decision leaves one line on the card and the card stays.
        *fake.refuse.borrow_mut() = Some(myxterm_agent_service::DecideError::Busy);
        let approve = cx.debug_bounds("agent-approve").expect("Approve");
        cx.simulate_click(approve.center(), Modifiers::none());
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("agent-refusal").is_some(),
            "the refusal is said"
        );
        assert_eq!(
            ws.read_with(cx, |ws, _| ws.agents_waiting()),
            1,
            "r3 still waits"
        );
    }

    #[test]
    fn a_long_command_must_be_read_to_its_end() {
        in_profile("workspace::agents_ws::ui_tests::long_child");
    }

    /// M1: a command taller than its block scrolls; Approve stays disabled, and says why, until a human scroll has
    /// brought its last line into view. Every line is drawn, numbered.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_long_command_must_be_read_to_its_end"]
    fn long_child(cx: &mut TestAppContext) {
        use gpui::{ScrollDelta, ScrollEvent, TouchPhase};
        let (ws, cx) = open(cx, 2);
        let fake = attach(&ws, cx);
        let command: String = (1..=80).map(|i| format!("echo line {i}\n")).collect();
        let mut c = card("r1", "oc", "p1", &command);
        c.armed_after = Duration::ZERO;
        fake.send(AgentEvent::Approval(Box::new(c)));
        cx.run_until_parked();
        let i = agent_tab(&ws, cx);
        show(&ws, i, cx);
        assert!(
            cx.debug_bounds("agent-blocked").is_some(),
            "says why Approve is off"
        );
        let approve = cx.debug_bounds("agent-approve").expect("Approve");
        cx.simulate_click(approve.center(), Modifiers::none());
        cx.simulate_keystrokes(CHORD);
        cx.run_until_parked();
        assert!(decisions(&fake).is_empty(), "not read to the end");
        let block = cx.debug_bounds("agent-command").expect("command block");
        let wheel = |lines: f32, cx: &mut VisualTestContext| {
            cx.simulate_mouse_move(block.center(), None, Modifiers::none());
            cx.simulate_event(ScrollEvent {
                position: block.center(),
                delta: ScrollDelta::Lines(gpui::point(0.0, lines)),
                modifiers: Modifiers::none(),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            cx.run_until_parked();
        };
        wheel(-3.0, cx);
        assert!(
            cx.debug_bounds("agent-blocked").is_some(),
            "part way is not enough"
        );
        wheel(-500.0, cx);
        assert!(
            cx.debug_bounds("agent-blocked").is_none(),
            "read to the end"
        );
        // Scrolling back up keeps it read.
        wheel(500.0, cx);
        let approve = cx.debug_bounds("agent-approve").expect("Approve");
        cx.simulate_click(approve.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(decisions(&fake).len(), 1);
    }

    #[test]
    fn a_withdrawn_card_is_not_replaced_unasked() {
        in_profile("workspace::agents_ws::ui_tests::withdrawn_child");
    }

    /// M3: the agent withdraws the card the human was looking at: the tab says so and the next card opens only with
    /// Show next request.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_withdrawn_card_is_not_replaced_unasked"]
    fn withdrawn_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 2);
        let fake = attach(&ws, cx);
        send(&fake, "r1", "p1", cx);
        send(&fake, "r2", "p1", cx);
        let i = agent_tab(&ws, cx);
        show(&ws, i, cx);
        fake.send(AgentEvent::RequestEnded {
            request_id: "r1".into(),
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("agent-withdrawn").is_some(), "the notice");
        assert!(
            cx.debug_bounds("agent-approve").is_none(),
            "no card in its place"
        );
        assert_eq!(
            count(&fake, |c| matches!(c, Call::Presented(id, _) if id == "r2")),
            0
        );
        let next = cx
            .debug_bounds("agent-show-next")
            .expect("Show next request");
        cx.simulate_click(next.center(), Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("agent-approve").is_some());
        assert_eq!(
            count(&fake, |c| matches!(c, Call::Presented(id, _) if id == "r2")),
            1
        );
    }
}
