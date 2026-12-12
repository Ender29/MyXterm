//! Toasts (APP-005, DES-007 §5.10): short confirmations ("Saved…", "Moved to…", "Opened … in Windows App") appear
//! bottom-right above the status bar and go away by themselves; warnings and errors stay banners until dismissed.
//! At most three; each has one one-shot timer (nothing polls, idle stays at 0 %). A toast may carry one action
//! ("Undo", SESSION_TREE_R1 §1.6): it stays 8 s, waits while the pointer is on it, and never takes keyboard focus.
//!
//! The "update available" toast (owner report; Fable review M1/F1/F2) is different: its action is "Details" only, it
//! is never pushed out by other toasts, and its 15 s count only while the window is active and the pointer is not on
//! it. Only then, or a click on Details or its close button, does the user count as told; otherwise a later check
//! shows it again (at most three times per version). A security release stays until closed.

use super::*;
use std::time::{Duration, Instant};

/// How long a toast stays.
const TOAST_TTL: Duration = Duration::from_secs(4);
/// How long a toast with an action stays (R1 §1.6).
const ACTION_TTL: Duration = Duration::from_secs(8);
/// How long the "update available" toast stays on screen in an active window before it counts as seen.
pub(crate) const UPDATE_TTL: Duration = Duration::from_secs(15);
/// While the pointer rests on a toast, its timer re-checks after this long.
const HOVER_RECHECK: Duration = Duration::from_secs(2);
pub(super) const TOAST_MAX: usize = 3;

pub(crate) struct Toast {
    pub id: u64,
    pub text: String,
    pub action: Option<ToastAction>,
    /// Set for the "update available" toast.
    pub update: Option<UpdateToastClock>,
}

/// The one action a toast can offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// The Flatpak build (no `update-checker`) never finds an update, so it never makes the update action.
#[cfg_attr(not(feature = "update-checker"), allow(dead_code))]
pub(crate) enum ToastAction {
    /// Undo the tree operation with this sequence number (only while it is still the latest one).
    Undo(u64),
    /// Open (or switch to) the Updates tab.
    UpdateDetails,
}

impl ToastAction {
    fn label(self) -> &'static str {
        match self {
            ToastAction::Undo(_) => "Undo",
            ToastAction::UpdateDetails => "Details",
        }
    }
}

/// The update toast's state: which version it announces, whether it stays until closed, and how long it has been on
/// screen in an active window without the pointer on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UpdateToastClock {
    pub version: String,
    pub sticky: bool,
    pub exposure: Exposure,
}

/// Time on screen that counts (window active, not hovered): accumulated across pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Exposure {
    shown: Duration,
    since: Option<Instant>,
}

impl Exposure {
    /// Counting from `now` (if not already); returns how much of [`UPDATE_TTL`] is left.
    pub(crate) fn run(&mut self, now: Instant) -> Duration {
        if self.since.is_none() {
            self.since = Some(now);
        }
        UPDATE_TTL.saturating_sub(self.total(now))
    }

    /// Stops counting (window inactive or minimised, or the pointer on the toast).
    pub(crate) fn pause(&mut self, now: Instant) {
        if let Some(s) = self.since.take() {
            self.shown += now.saturating_duration_since(s);
        }
    }

    pub(crate) fn total(&self, now: Instant) -> Duration {
        self.shown
            + self
                .since
                .map_or(Duration::ZERO, |s| now.saturating_duration_since(s))
    }
}

/// Which toast goes when there are more than [`TOAST_MAX`]: the oldest one that is not the update toast (Fable M1:
/// three quick "Saved…" confirmations must not push the update announcement out).
fn evict_index(update: &[bool]) -> Option<usize> {
    update.iter().position(|u| !u)
}

/// Whether a banner text is a warning (stays a banner) rather than a confirmation (becomes a toast).
pub(crate) fn is_warning(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "couldn't",
        "can't",
        "cannot",
        "failed",
        "error",
        "not saved",
        "refused",
        "denied",
        "invalid",
        "no ",
        "isn't",
        "doesn't",
        "won't",
    ]
    .iter()
    .any(|w| lower.contains(w))
}

impl Workspace {
    pub(crate) fn push_toast(&mut self, text: String, cx: &mut Context<Self>) {
        self.push_toast_with(text, None, cx);
    }

    pub(crate) fn push_toast_with(
        &mut self,
        text: String,
        action: Option<ToastAction>,
        cx: &mut Context<Self>,
    ) {
        self.toast_seq += 1;
        let id = self.toast_seq;
        self.toasts.push(Toast {
            id,
            text,
            action,
            update: None,
        });
        self.trim_toasts();
        let ttl = if action.is_some() {
            ACTION_TTL
        } else {
            TOAST_TTL
        };
        Self::expire_toast(id, ttl, cx);
        cx.notify();
    }

    /// The "update available" toast (one at a time: a newer one replaces it). Its timer runs only while the window
    /// is active and the pointer is not on it; a security release has none.
    #[cfg_attr(not(feature = "update-checker"), allow(dead_code))]
    pub(crate) fn push_update_toast(
        &mut self,
        t: crate::updates::UpdateToast,
        cx: &mut Context<Self>,
    ) {
        self.toasts.retain(|t| t.update.is_none());
        self.toast_seq += 1;
        let id = self.toast_seq;
        self.toasts.push(Toast {
            id,
            text: t.text,
            action: Some(ToastAction::UpdateDetails),
            update: Some(UpdateToastClock {
                version: t.version,
                sticky: t.sticky,
                exposure: Exposure::default(),
            }),
        });
        self.trim_toasts();
        self.update_toast_clock(cx);
        cx.notify();
    }

    fn trim_toasts(&mut self) {
        while self.toasts.len() > TOAST_MAX {
            let kinds: Vec<bool> = self.toasts.iter().map(|t| t.update.is_some()).collect();
            match evict_index(&kinds) {
                Some(i) => {
                    self.toasts.remove(i);
                }
                None => break,
            }
        }
    }

    /// Starts or pauses the update toast's clock after anything that changes whether it counts (pushed, window
    /// activated or deactivated, pointer on or off it), and removes it as seen once its full time has counted. One
    /// one-shot timer at a time; nothing runs while it is paused.
    pub(crate) fn update_toast_clock(&mut self, cx: &mut Context<Self>) {
        let active = self.win_active;
        let hover = self.toast_hover;
        let now = Instant::now();
        let Some(t) = self.toasts.iter_mut().find(|t| t.update.is_some()) else {
            self.update_toast_timer = None;
            return;
        };
        let id = t.id;
        let Some(u) = t.update.as_mut() else { return };
        if u.sticky || !active || hover == Some(id) {
            u.exposure.pause(now);
            self.update_toast_timer = None;
            return;
        }
        let left = u.exposure.run(now);
        if left.is_zero() {
            // Seen for its full time in an active window: the user was told.
            let version = u.version.clone();
            self.toasts.retain(|t| t.id != id);
            self.update_toast_timer = None;
            self.upd.toast_told(&version);
            cx.notify();
            return;
        }
        self.update_toast_timer = Some(cx.spawn(async move |ws, cx| {
            cx.background_executor().timer(left).await;
            let _ = ws.update(cx, |ws, cx| ws.update_toast_clock(cx));
        }));
    }

    /// The window became active or inactive (minimised included).
    pub(crate) fn toast_window_active(&mut self, active: bool, cx: &mut Context<Self>) {
        self.win_active = active;
        self.update_toast_clock(cx);
    }

    /// One one-shot timer per toast; a hovered toast re-arms it instead of disappearing under the pointer.
    fn expire_toast(id: u64, after: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |ws, cx| {
            cx.background_executor().timer(after).await;
            let _ = ws.update(cx, |ws, cx| {
                if ws.toast_hover == Some(id) {
                    Self::expire_toast(id, HOVER_RECHECK, cx);
                    return;
                }
                ws.toasts.retain(|t| t.id != id);
                cx.notify();
            });
        })
        .detach();
    }

    /// Closes a toast by the user's hand (its action or its close button): for the update toast, the user was told.
    fn close_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(t) = self.toasts.iter().find(|t| t.id == id)
            && let Some(u) = &t.update
        {
            let version = u.version.clone();
            self.upd.toast_told(&version);
        }
        self.toasts.retain(|t| t.id != id);
        if self.toast_hover == Some(id) {
            self.toast_hover = None;
        }
        self.update_toast_clock(cx);
    }

    fn run_toast_action(
        &mut self,
        id: u64,
        action: ToastAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_toast(id, cx);
        match action {
            ToastAction::Undo(seq) => self.tree_undo(Some(seq), cx),
            // Only on this click: the toast itself never opens a tab or moves focus.
            ToastAction::UpdateDetails => self.open_updates(window, cx),
        }
        cx.notify();
    }

    pub(crate) fn toast_stack(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if self.toasts.is_empty() {
            return None;
        }
        let mut stack = div()
            .absolute()
            .right(px(16.0))
            .bottom(px(size::STATUS_BAR + 12.0))
            .flex()
            .flex_col()
            .gap_2()
            .items_end();
        for t in &self.toasts {
            let id = t.id;
            let action = t.action;
            let update = t.update.as_ref();
            stack = stack.child(
                div()
                    .id(("toast", id as usize))
                    .w(px(320.0))
                    .px_3()
                    .py(px(10.0))
                    .rounded(px(size::R_LG))
                    .bg(c(color::RAISED))
                    .border_1()
                    .border_color(c(if update.is_some_and(|u| u.sticky) {
                        color::WARN
                    } else {
                        color::BORDER
                    }))
                    .shadow(theme::elevation(2))
                    .occlude()
                    .on_hover(cx.listener(move |ws, hovered: &bool, _, cx| {
                        if *hovered {
                            ws.toast_hover = Some(id);
                        } else if ws.toast_hover == Some(id) {
                            ws.toast_hover = None;
                        }
                        ws.update_toast_clock(cx);
                    }))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::TEXT))
                    .child(match update {
                        Some(u) if u.sticky => icon("lock", 14.0, color::WARN),
                        Some(_) => icon("arrow-down", 14.0, color::ACCENT),
                        None => icon("status-ok", 14.0, color::OK),
                    })
                    .child(div().flex_1().min_w_0().child(t.text.clone()))
                    // The action is a plain click target, not a tab stop: a toast never takes focus.
                    .when_some(action, |d, action| {
                        d.child(
                            div()
                                .id(("toast-action", id as usize))
                                .h(px(22.0))
                                .px_2()
                                .flex()
                                .flex_none()
                                .items_center()
                                .rounded(px(size::R_SM))
                                .cursor_pointer()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(c(color::ACCENT))
                                .hover(|s| s.bg(c(color::HOVER)))
                                .on_click(cx.listener(move |ws, _, window, cx| {
                                    ws.run_toast_action(id, action, window, cx)
                                }))
                                .child(action.label()),
                        )
                    })
                    .child(
                        focusable(div().id(("toast-close", id as usize)))
                            .size(px(20.0))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(px(size::R_SM))
                            .cursor_pointer()
                            .hover(|s| s.bg(c(color::HOVER)))
                            .on_click(cx.listener(move |ws, _, _, cx| {
                                ws.close_toast(id, cx);
                                cx.notify();
                            }))
                            .child(icon("close", 12.0, color::TEXT_TERTIARY)),
                    ),
            );
        }
        Some(stack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_update_toast_counts_only_active_unhovered_time() {
        let t0 = Instant::now();
        let mut e = Exposure::default();
        assert_eq!(e.run(t0), UPDATE_TTL, "a fresh toast has its full time");
        // 5 s on screen, then the window goes inactive for an hour: the hour doesn't count.
        e.pause(t0 + Duration::from_secs(5));
        assert_eq!(
            e.total(t0 + Duration::from_secs(3600)),
            Duration::from_secs(5)
        );
        // Active again: 10 s left, counted from the activation.
        let back = t0 + Duration::from_secs(3600);
        assert_eq!(e.run(back), Duration::from_secs(10));
        // Running twice (re-armed by another event) doesn't restart or double-count.
        assert_eq!(e.run(back + Duration::from_secs(4)), Duration::from_secs(6));
        // Pointer on it for a minute: paused.
        e.pause(back + Duration::from_secs(4));
        e.pause(back + Duration::from_secs(64));
        assert_eq!(
            e.total(back + Duration::from_secs(64)),
            Duration::from_secs(9)
        );
        let again = back + Duration::from_secs(64);
        assert_eq!(e.run(again), Duration::from_secs(6));
        assert_eq!(
            e.run(again + Duration::from_secs(6)),
            Duration::ZERO,
            "seen in full"
        );
    }

    #[test]
    fn other_toasts_never_push_the_update_toast_out() {
        // [update, saved, saved, saved]: the oldest confirmation goes, not the older update toast.
        assert_eq!(evict_index(&[true, false, false, false]), Some(1));
        assert_eq!(evict_index(&[false, true, false, false]), Some(0));
        assert_eq!(evict_index(&[true]), None);
        assert_eq!(ToastAction::UpdateDetails.label(), "Details");
    }

    #[test]
    fn confirmations_become_toasts_and_problems_stay_banners() {
        for ok in [
            "Saved \"rdp-via-db\".",
            "Moved to DC-East.",
            "Opened \"win-lab\" in Windows App.",
            "Updated \"x\".",
        ] {
            assert!(!is_warning(ok), "{ok}");
        }
        for warn in [
            "Couldn't save the session: disk full",
            "Can't open: no terminal",
            "Import failed: bad file",
            "Host key refused",
        ] {
            assert!(is_warning(warn), "{warn}");
        }
    }
}
