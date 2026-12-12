//! Toasts (APP-005, DES-007 §5.10): short confirmations ("Saved…", "Moved to…", "Opened … in Windows App") appear
//! bottom-right above the status bar and go away by themselves; warnings and errors stay banners until dismissed.
//! At most three; each has one one-shot timer (nothing polls, idle stays at 0 %). A toast may carry actions
//! ("Undo", SESSION_TREE_R1 §1.6; "Details" and the install action of an update found by a check): it stays 8 s
//! (an update toast 15 s), waits while the pointer is on it, and never takes keyboard focus.

use super::*;
use std::time::Duration;

/// How long a toast stays.
const TOAST_TTL: Duration = Duration::from_secs(4);
/// How long a toast with an action stays (R1 §1.6).
const ACTION_TTL: Duration = Duration::from_secs(8);
/// How long the "update available" toast stays (once per version; the status-bar indicator stays after it).
const UPDATE_TTL: Duration = Duration::from_secs(15);
/// While the pointer rests on a toast, its timer re-checks after this long.
const HOVER_RECHECK: Duration = Duration::from_secs(2);
pub(super) const TOAST_MAX: usize = 3;

pub(crate) struct Toast {
    pub id: u64,
    pub text: String,
    /// Click targets, in order (none of them a Tab stop).
    pub actions: Vec<ToastAction>,
}

/// An action a toast can offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// The Flatpak build (no `update-checker`) never finds an update, so it never makes the update actions.
#[cfg_attr(not(feature = "update-checker"), allow(dead_code))]
pub(crate) enum ToastAction {
    /// Undo the tree operation with this sequence number (only while it is still the latest one).
    Undo(u64),
    /// Open (or switch to) the Updates tab.
    UpdateDetails,
    /// The offer card's primary action: download, verify and stage the update; it installs at quit.
    UpdateInstall,
}

impl ToastAction {
    fn label(self) -> &'static str {
        match self {
            ToastAction::Undo(_) => "Undo",
            ToastAction::UpdateDetails => "Details",
            ToastAction::UpdateInstall => crate::updates::INSTALL_LABEL,
        }
    }

    fn is_update(self) -> bool {
        matches!(
            self,
            ToastAction::UpdateDetails | ToastAction::UpdateInstall
        )
    }
}

/// How long a toast with these actions stays.
fn ttl(actions: &[ToastAction]) -> Duration {
    if actions.iter().any(|a| a.is_update()) {
        UPDATE_TTL
    } else if actions.is_empty() {
        TOAST_TTL
    } else {
        ACTION_TTL
    }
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
        self.push_toast_actions(text, action.into_iter().collect(), cx);
    }

    /// A toast with any number of actions (drawn under the text when there is more than one).
    pub(crate) fn push_toast_actions(
        &mut self,
        text: String,
        actions: Vec<ToastAction>,
        cx: &mut Context<Self>,
    ) {
        self.toast_seq += 1;
        let id = self.toast_seq;
        let ttl = ttl(&actions);
        self.toasts.push(Toast { id, text, actions });
        while self.toasts.len() > TOAST_MAX {
            self.toasts.remove(0);
        }
        Self::expire_toast(id, ttl, cx);
        cx.notify();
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

    fn run_toast_action(
        &mut self,
        id: u64,
        action: ToastAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toasts.retain(|t| t.id != id);
        match action {
            ToastAction::Undo(seq) => self.tree_undo(Some(seq), cx),
            // Only on this click: the toast itself never opens a tab or moves focus.
            ToastAction::UpdateDetails => self.open_updates(window, cx),
            ToastAction::UpdateInstall => self.updates_download(false, cx),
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
            let update = t.actions.iter().any(|a| a.is_update());
            // The action is a plain click target, not a tab stop: a toast never takes focus.
            let button = |i: usize, action: ToastAction| {
                div()
                    .id(("toast-action", id as usize * 4 + i))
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
                    .child(action.label())
            };
            let inline = (t.actions.len() == 1).then(|| button(0, t.actions[0]));
            let below = (t.actions.len() > 1).then(|| {
                let mut row = div().flex().flex_wrap().justify_end().gap_1();
                for (i, a) in t.actions.iter().enumerate() {
                    row = row.child(button(i, *a));
                }
                row
            });
            stack = stack.child(
                div()
                    .id(("toast", id as usize))
                    .w(px(320.0))
                    .px_3()
                    .py(px(10.0))
                    .rounded(px(size::R_LG))
                    .bg(c(color::RAISED))
                    .border_1()
                    .border_color(c(color::BORDER))
                    .shadow(theme::elevation(2))
                    .occlude()
                    .on_hover(cx.listener(move |ws, hovered: &bool, _, _| {
                        if *hovered {
                            ws.toast_hover = Some(id);
                        } else if ws.toast_hover == Some(id) {
                            ws.toast_hover = None;
                        }
                    }))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(size::UI_SECONDARY))
                    .text_color(c(color::TEXT))
                    .child(if update {
                        icon("arrow-down", 14.0, color::ACCENT)
                    } else {
                        icon("status-ok", 14.0, color::OK)
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(t.text.clone())
                            .children(below),
                    )
                    .children(inline)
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
                                ws.toasts.retain(|t| t.id != id);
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
    fn update_toasts_stay_longest_and_say_what_their_actions_do() {
        assert_eq!(ttl(&[]), TOAST_TTL);
        assert_eq!(ttl(&[ToastAction::Undo(1)]), ACTION_TTL);
        assert_eq!(ttl(&[ToastAction::UpdateDetails]), UPDATE_TTL);
        assert_eq!(
            ttl(&[ToastAction::UpdateDetails, ToastAction::UpdateInstall]),
            UPDATE_TTL
        );
        assert_eq!(ToastAction::UpdateDetails.label(), "Details");
        assert_eq!(
            ToastAction::UpdateInstall.label(),
            "Download and install when I quit"
        );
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
