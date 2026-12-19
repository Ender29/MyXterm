//! Automatic reconnect in the workspace (issue #327): one scheduler for the app and one one-shot timer armed for the
//! nearest deadline (Fable S1: nothing wakes between tries, whatever the number of waiting panes). The pane's own
//! state and its bar are in `terminal_view.rs`; the words and the classification in `auto_reconnect.rs`.
//!
//! A try is the pane's normal reconnect with nobody at it: the built-in engine signs in with keys and the agent only,
//! shows no card and releases no stored secret (`unattended`); everything is re-checked when the timer fires (M11).

use super::*;
use crate::auto_reconnect::{Auto, SessionFacts};
use myxterm_auto_reconnect::{Due, Facts, Outcome, Scheduler, eligible};
use std::time::{Instant, SystemTime};

/// The workspace's automatic-reconnect state.
#[derive(Default)]
pub(crate) struct AutoState {
    pub(crate) scheduler: Scheduler,
    /// The single one-shot timer; replaced (and so cancelled) whenever the nearest deadline changes.
    pub(crate) timer: Option<gpui::Task<()>>,
    /// The deadline the timer is armed for.
    pub(crate) armed_for: Option<Instant>,
    /// Tests: the facts every pane reports, in place of the saved session's.
    #[cfg(test)]
    pub(crate) facts_for_test: Option<Facts>,
}

impl Workspace {
    /// The pane with this id, wherever it is.
    fn auto_pane(&self, id: u64) -> Option<(Entity<TerminalView>, Option<String>)> {
        self.tabs.iter().find_map(|t| match t {
            Tab::Terminal(tt) => tt
                .panes
                .iter()
                .find(|p| p.view.entity_id().as_u64() == id)
                .map(|p| (p.view.clone(), p.session.clone())),
            _ => None,
        })
    }

    fn auto_session_of(&self, view: &Entity<TerminalView>) -> Option<String> {
        self.auto_pane(view.entity_id().as_u64())
            .and_then(|(_, s)| s)
    }

    /// The facts, the session's fingerprint and the budget's destination for `view`, read fresh (Fable M11).
    fn auto_facts(&self, view: &Entity<TerminalView>, cx: &App) -> (Facts, u64, String) {
        #[cfg(test)]
        if let Some(f) = self.auto.facts_for_test {
            return (f, 0, "test@host:22".into());
        }
        let session = self.auto_session_of(view);
        let entry = session.as_deref().and_then(|id| self.entry_by_id(id));
        let v = view.read(cx);
        let (builtin, jumps, dest) = match v.identity() {
            Identity::Ssh(t) => (
                t.is_builtin(),
                self.jump_sessions(t.jump.as_deref()),
                crate::auto_reconnect::destination(
                    t.user.as_deref(),
                    &t.host,
                    t.port.unwrap_or(22),
                    t.jump.as_deref(),
                ),
            ),
            _ => (false, Vec::new(), String::new()),
        };
        let facts = crate::auto_reconnect::facts(
            self.auto_reconnect,
            super::settings_page::Policy::default()
                .lock_of("auto_reconnect")
                .is_some(),
            &SessionFacts {
                entry,
                prod: v.link().prod() || self.session_is_prod(session.as_deref()),
                jumps: &jumps,
                builtin_engine: builtin,
                was_up: v.was_up(),
            },
        );
        (facts, crate::auto_reconnect::revision(entry, &jumps), dest)
    }

    /// A pane's session ended. An automatic try that ended reports to the scheduler; otherwise a lost link of an
    /// eligible pane arms its first try, and an ineligible one says why on its bar.
    pub(super) fn auto_exited(&mut self, view: &Entity<TerminalView>, cx: &mut Context<Self>) {
        let pane = view.entity_id().as_u64();
        let (now, wall) = (Instant::now(), SystemTime::now());
        if let Some((token, attempt)) = view.update(cx, |v, _| v.take_auto_result()) {
            let outcome = self
                .auto
                .scheduler
                .attempt_ended(pane, token, attempt, now, wall);
            self.auto_apply(outcome, pane, cx);
            self.auto_arm(cx);
            return;
        }
        let (by_user, end) = {
            let v = view.read(cx);
            (v.link().is_by_user(), v.end_kind())
        };
        if by_user || !crate::auto_reconnect::end_of(end).may_retry() {
            self.auto.scheduler.stop(pane);
            view.update(cx, |v, cx| v.set_auto(Auto::Off, cx));
            self.auto_arm(cx);
            return;
        }
        let (facts, revision, dest) = self.auto_facts(view, cx);
        let auto = match eligible(&facts) {
            Err(n) => match crate::auto_reconnect::not_auto_text(n) {
                Some(why) => Auto::Ineligible(why),
                None => Auto::Off,
            },
            Ok(()) => match self.auto.scheduler.lost(pane, &dest, revision, now, wall) {
                Ok((token, at)) => Auto::Waiting {
                    token,
                    at: crate::auto_reconnect::clock_in(at.saturating_duration_since(now)),
                },
                Err(stop) => Auto::Stopped(crate::auto_reconnect::stop_text(stop)),
            },
        };
        view.update(cx, |v, cx| v.set_auto(auto, cx));
        self.auto_arm(cx);
    }

    /// An automatic try came up (signed in, shell open): the scheduler counts it, and the pane, which holds its
    /// input, stays out of multi-input (Fable M2: it never joins by itself).
    pub(super) fn auto_up(
        &mut self,
        view: &Entity<TerminalView>,
        token: u64,
        cx: &mut Context<Self>,
    ) {
        let pane = view.entity_id().as_u64();
        let outcome = self.auto.scheduler.attempt_ended(
            pane,
            token,
            myxterm_auto_reconnect::Attempt::Up,
            Instant::now(),
            SystemTime::now(),
        );
        self.auto_apply(outcome, pane, cx);
        self.refresh_members_of(view, cx);
        self.auto_arm(cx);
    }

    /// The user stopped or acknowledged in the pane, or pressed a bar action: a pane no longer waiting leaves the
    /// scheduler (a try already running is then ignored when it ends).
    pub(super) fn auto_changed(&mut self, view: &Entity<TerminalView>, cx: &mut Context<Self>) {
        if view.read(cx).auto().token().is_none() {
            self.auto.scheduler.stop(view.entity_id().as_u64());
        }
        self.refresh_members_of(view, cx);
        self.auto_arm(cx);
        cx.notify();
    }

    /// What a try's end means for the panes.
    fn auto_apply(&mut self, outcome: Outcome, pane: u64, cx: &mut Context<Self>) {
        match outcome {
            Outcome::Stale | Outcome::Up => {}
            Outcome::Again(at) => {
                if let Some((view, _)) = self.auto_pane(pane)
                    && let Some(token) = self.auto.scheduler.token_of(pane)
                {
                    let at = crate::auto_reconnect::clock_in(
                        at.saturating_duration_since(Instant::now()),
                    );
                    view.update(cx, |v, cx| v.set_auto(Auto::Waiting { token, at }, cx));
                }
            }
            Outcome::Stopped(list) => {
                for (p, why) in list {
                    if let Some((view, _)) = self.auto_pane(p) {
                        let text = crate::auto_reconnect::stop_text(why);
                        view.update(cx, |v, cx| v.set_auto(Auto::Stopped(text), cx));
                    }
                }
            }
        }
    }

    /// Arms the one timer for the scheduler's nearest deadline, or drops it when nothing waits.
    pub(super) fn auto_arm(&mut self, cx: &mut Context<Self>) {
        let next = self.auto.scheduler.next_deadline();
        if next == self.auto.armed_for && (next.is_none() || self.auto.timer.is_some()) {
            return;
        }
        self.auto.armed_for = next;
        self.auto.timer = next.map(|at| {
            let wait = at.saturating_duration_since(Instant::now());
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |ws, cx| {
                    ws.auto.timer = None;
                    ws.auto.armed_for = None;
                    ws.auto_fire(cx);
                });
            })
        });
    }

    /// The timer fired: start the tries that are due (re-checked first), stop the ones the scheduler stopped.
    fn auto_fire(&mut self, cx: &mut Context<Self>) {
        self.auto_fire_at(Instant::now(), SystemTime::now(), cx);
    }

    /// [`Self::auto_fire`] at a given time (tests move the clock).
    fn auto_fire_at(&mut self, now: Instant, wall: SystemTime, cx: &mut Context<Self>) {
        let due = self.auto.scheduler.due(now, wall);
        for d in due {
            match d {
                Due::Stop { pane, why } => {
                    if let Some((view, _)) = self.auto_pane(pane) {
                        let text = crate::auto_reconnect::stop_text(why);
                        view.update(cx, |v, cx| v.set_auto(Auto::Stopped(text), cx));
                    } else {
                        self.auto.scheduler.forget(pane);
                    }
                }
                Due::Try { pane, token } => {
                    let Some((view, _)) = self.auto_pane(pane) else {
                        self.auto.scheduler.forget(pane);
                        continue;
                    };
                    // Still down, still this pane's wait (a manual R or a close came first otherwise).
                    let still = {
                        let v = view.read(cx);
                        v.exited() && v.auto().token() == Some(token)
                    };
                    if !still {
                        self.auto.scheduler.stop(pane);
                        continue;
                    }
                    let (facts, revision, _) = self.auto_facts(&view, cx);
                    match self
                        .auto
                        .scheduler
                        .fire_check(pane, token, &facts, revision)
                    {
                        Err(None) => {}
                        Err(Some(why)) => {
                            let text = crate::auto_reconnect::stop_text(why);
                            view.update(cx, |v, cx| v.set_auto(Auto::Stopped(text), cx));
                        }
                        Ok(()) => self.auto_try(&view, token, cx),
                    }
                }
            }
        }
        self.auto_arm(cx);
    }

    /// Starts one unattended try in the pane: the pane's own reconnect, signing in with keys and the agent only.
    fn auto_try(&mut self, view: &Entity<TerminalView>, token: u64, cx: &mut Context<Self>) {
        let req = view.update(cx, |v, cx| {
            v.set_auto(Auto::Trying { token }, cx);
            v.begin_reconnect(cx)
        });
        let Some(req) = req else {
            // The pane's link would not start (it is not down any more): leave automatic mode quietly.
            self.auto.scheduler.stop(view.entity_id().as_u64());
            view.update(cx, |v, cx| v.set_auto(Auto::Off, cx));
            return;
        };
        self.reconnect_pane_with(view, &req, true, cx);
        // A try that could not even start (the plan was refused) ends here, as the pane's exit would.
        if view.read(cx).exited() {
            let pane = view.entity_id().as_u64();
            let outcome = self.auto.scheduler.attempt_ended(
                pane,
                token,
                myxterm_auto_reconnect::Attempt::Refused,
                Instant::now(),
                SystemTime::now(),
            );
            view.update(cx, |v, cx| v.set_auto(Auto::Off, cx));
            self.auto_apply(outcome, pane, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::admin_ui_tests::local_pane;
    use super::super::hosts_ui_tests::{in_profile, open};
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use std::time::Duration;

    /// Facts of an eligible pane (the real ones come from the saved session: auto_reconnect.rs tests).
    fn eligible_facts() -> Facts {
        Facts {
            setting_on: true,
            saved: true,
            builtin_engine: true,
            was_up: true,
            ..Facts::default()
        }
    }

    fn auto_of(v: &Entity<TerminalView>, cx: &mut VisualTestContext) -> Auto {
        v.read_with(cx, |v, _| v.auto().clone())
    }

    fn timer_armed(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> bool {
        ws.read_with(cx, |ws, _| ws.auto.timer.is_some())
    }

    /// A tab of two local panes with multi-input on.
    fn tab(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Vec<Entity<TerminalView>> {
        let views = ws.update_in(cx, |ws, window, cx| {
            let panes: Vec<Pane> = (0..2).map(|_| local_pane(ws, false, window, cx)).collect();
            let views: Vec<_> = panes.iter().map(|p| p.view.clone()).collect();
            let uid = next_tab_uid(cx);
            ws.tabs
                .push(Tab::Terminal(TermTab::new(uid, panes, 0, Layout::Columns)));
            let ti = ws.tabs.len() - 1;
            ws.activate(ti, window, cx);
            ws.toggle_broadcast(cx);
            views
        });
        cx.run_until_parked();
        views
    }

    #[test]
    fn automatic_reconnect_in_the_workspace() {
        in_profile("workspace::workspace_auto::tests::auto_child");
    }

    /// Issue #327 (Fable M1, M2, M10, M11, M13, S1): the whole cycle in the real workspace, with the facts and the
    /// clock given: one timer while a pane waits and none after; Esc stops; a try that can't sign in by itself
    /// stops with its reason; a pane that came back drops every key until Enter in that pane and never rejoins
    /// multi-input by itself.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by automatic_reconnect_in_the_workspace"]
    fn auto_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 0);
        let v = tab(&ws, cx);

        // Off (the default): a lost link changes nothing, and no timer is armed.
        v[1].update(cx, |v, cx| v.lose_for_test(cx));
        cx.run_until_parked();
        assert_eq!(auto_of(&v[1], cx), Auto::Off);
        assert!(!timer_armed(&ws, cx));

        // On, but not eligible (a local shell): the bar says why, still no timer (M10).
        ws.update(cx, |ws, _| ws.auto_reconnect = true);
        let v2 = ws.update_in(cx, |ws, window, cx| {
            let p = local_pane(ws, false, window, cx);
            let view = p.view.clone();
            let uid = next_tab_uid(cx);
            ws.tabs.push(Tab::Terminal(TermTab::single(p, cx)));
            let _ = uid;
            view
        });
        v2.update(cx, |v, cx| v.lose_for_test(cx));
        cx.run_until_parked();
        assert!(
            matches!(auto_of(&v2, cx), Auto::Ineligible(ref why) if why.contains("not a saved session")),
            "{:?}",
            auto_of(&v2, cx)
        );
        assert!(!timer_armed(&ws, cx));

        // Eligible: waiting, with one timer; Esc on the pane stops it and the timer goes (S1).
        ws.update(cx, |ws, _| ws.auto.facts_for_test = Some(eligible_facts()));
        let lose = |v: &Entity<TerminalView>, cx: &mut VisualTestContext| {
            v.update(cx, |v, cx| {
                v.set_auto(Auto::Off, cx);
                v.lose_for_test(cx)
            });
            cx.run_until_parked();
        };
        lose(&v[0], cx);
        assert!(matches!(auto_of(&v[0], cx), Auto::Waiting { .. }));
        assert!(timer_armed(&ws, cx));
        v[0].update_in(cx, |v, window, cx| window.focus(&v.focus_handle(cx), cx));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(auto_of(&v[0], cx), Auto::Off, "Esc stops");
        assert!(!timer_armed(&ws, cx), "nothing waits: no timer");

        // A try the engine can't make with nobody there (a local shell is not the built-in engine) stops with its
        // reason, and the pane stays down for R (M9, M11).
        lose(&v[0], cx);
        let later = Instant::now() + Duration::from_secs(30);
        ws.update(cx, |ws, cx| {
            ws.auto_fire_at(later, SystemTime::now() + Duration::from_secs(30), cx)
        });
        cx.run_until_parked();
        assert!(
            matches!(auto_of(&v[0], cx), Auto::Stopped(ref why) if why.contains("can't sign in by itself")),
            "{:?}",
            auto_of(&v[0], cx)
        );
        assert!(v[0].read_with(cx, |v, _| v.exited()));
        assert!(!timer_armed(&ws, cx));

        // The computer slept past the deadline: stopped, nothing started (M12).
        lose(&v[0], cx);
        ws.update(cx, |ws, cx| {
            ws.auto_fire_at(later, SystemTime::now() + Duration::from_secs(600), cx)
        });
        cx.run_until_parked();
        assert!(
            matches!(auto_of(&v[0], cx), Auto::Stopped(ref why) if why.contains("slept")),
            "{:?}",
            auto_of(&v[0], cx)
        );

        // It came back by itself: every key is dropped, typed here or mirrored from the other pane, until Enter in
        // this pane; then it types again but stays out of multi-input until the user puts it back (M1, M2).
        lose(&v[0], cx);
        let token = auto_of(&v[0], cx).token().expect("waiting");
        v[0].update(cx, |v, cx| v.set_auto(Auto::Trying { token }, cx));
        ws.update(cx, |ws, _| {
            let _ = ws
                .auto
                .scheduler
                .due(later, SystemTime::now() + Duration::from_secs(30));
        });
        v[0].update(cx, |v, cx| v.auto_up_for_test(cx));
        cx.run_until_parked();
        assert!(matches!(auto_of(&v[0], cx), Auto::Held { .. }));
        assert!(
            cx.debug_bounds("auto-held-bar").is_some(),
            "the notice is drawn"
        );
        v[1].update(cx, |v, cx| v.type_for_test(b"reboot\r", cx));
        cx.run_until_parked();
        assert!(
            v[0].read_with(cx, |v, _| v.mirrored_for_test().is_empty()),
            "nothing mirrored reaches it"
        );
        v[0].update(cx, |v, cx| v.type_for_test(b"x", cx));
        assert!(
            matches!(auto_of(&v[0], cx), Auto::Held { .. }),
            "a key is not Enter"
        );
        v[0].update(cx, |v, cx| v.type_for_test(b"\r", cx));
        cx.run_until_parked();
        assert_eq!(auto_of(&v[0], cx), Auto::Off, "Enter acknowledges");
        v[1].update(cx, |v, cx| v.type_for_test(b"ls", cx));
        cx.run_until_parked();
        assert!(
            v[0].read_with(cx, |v, _| v.mirrored_for_test().is_empty()),
            "it does not rejoin multi-input by itself"
        );
        let _ = Modifiers::none();
    }
}
