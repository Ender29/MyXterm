//! Issue #342 step 2b (TAB_DETACH_342 §5.2, §7.3, §9): a terminal tab moves into a window of its own and back.
//!
//! The workspace (the hub) keeps owning every tab. A detached window's root is a [`TabWindow`], which draws the hub;
//! the hub draws the strip of the window it is drawn in. A move takes the `Tab` value out of one strip and puts it in
//! another: the same terminal views, sessions, PTYs and SSH channels, so nothing reconnects.
//!
//! Order of a move (Fable M2, M5): the moved panes leave the source window while it still shows them, the tab
//! changes strip, and the source window shows its neighbour, so nothing there keeps the moved tab's focus (M4).
//! The new window is opened after the hub's update has ended (`cx.defer`: opening a window draws it at once, and the
//! hub can't be drawn while it is being updated); then the panes enter it, it takes the focus and comes forward. If
//! the window can't be opened, the tab goes back where it was.

use super::strips::{MAIN_STRIP, Strip, WinId};
use super::*;
use gpui::{AnyWindowHandle, Bounds, Pixels, WindowBounds, WindowOptions};

/// The root view of a detached window: it draws the hub, which shows this window's strip.
pub(crate) struct TabWindow {
    hub: Entity<Workspace>,
    _subs: Vec<Subscription>,
}

impl TabWindow {
    fn new(
        hub: Entity<Workspace>,
        win: WinId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let here = window.window_handle();
        let focus = cx.focus_handle();
        // Before the first frame: the window draws its strip from that frame on.
        hub.update(cx, |ws, _| ws.bind_strip_window(win, here, focus));
        crate::platform::match_title_bar(window, crate::theme::theme().is_dark());
        let mut subs = Vec::new();
        // As in the main window: leaving the window ends a two-step include; coming back is when an edited file's
        // save is noticed (SFTP-006). A key press in this window ends a two-step include too.
        subs.push(cx.observe_window_activation(window, |this, window, cx| {
            let active = window.is_window_active();
            this.hub.update(cx, |ws, cx| {
                if active {
                    ws.check_all_edits(cx);
                } else {
                    ws.disarm(cx);
                }
            });
        }));
        subs.push(cx.observe_keystrokes(move |this, _, window, cx| {
            if window.window_handle() == here {
                this.hub.update(cx, |ws, cx| ws.disarm(cx));
            }
        }));
        let appearance = window.observe_window_appearance(|window, _| {
            crate::platform::match_title_bar(window, crate::theme::theme().is_dark());
            window.refresh();
        });
        subs.push(appearance);
        // The window's own close button: closing it closes its tabs, asking first when any holds a live session.
        let h = hub.clone();
        window.on_window_should_close(cx, move |window, cx| {
            h.update(cx, |ws, cx| ws.detached_should_close(win, window, cx))
        });
        Self { hub, _subs: subs }
    }
}

impl Render for TabWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.hub.clone())
    }
}

/// Why a tab can't go to another window: only terminal tabs move in this version.
pub(crate) fn terminal_only() -> &'static str {
    tr!(
        ctx = "tab menu",
        "Only terminal tabs can move to another window"
    )
}

/// Why "Move tab to main window" is greyed in the main window.
pub(crate) fn in_main_already() -> &'static str {
    tr!(ctx = "tab menu", "This tab is already in the main window")
}

/// Why "Move tab to new window" is greyed for the only tab of a detached window.
pub(crate) fn already_alone() -> &'static str {
    tr!(ctx = "tab menu", "This tab already has a window of its own")
}

/// Where a new window for a tab of `src` (screen coordinates) opens: the same size, 32 px down and right, inside
/// `visible` (the visible area of the display `src` is on), so it is always on a monitor that is there (REG-049).
/// Never smaller than the window minimum and never larger than the display.
pub(crate) fn detached_bounds(
    src: Bounds<Pixels>,
    visible: Option<Bounds<Pixels>>,
) -> Bounds<Pixels> {
    const STEP: f32 = 32.0;
    let (min_w, min_h) = crate::window_geometry::MIN_SIZE;
    let mut w = f32::from(src.size.width).max(min_w);
    let mut h = f32::from(src.size.height).max(min_h);
    let mut x = f32::from(src.origin.x) + STEP;
    let mut y = f32::from(src.origin.y) + STEP;
    if let Some(v) = visible {
        let (vx, vy) = (f32::from(v.origin.x), f32::from(v.origin.y));
        let (vw, vh) = (f32::from(v.size.width), f32::from(v.size.height));
        w = w.min(vw);
        h = h.min(vh);
        x = x.clamp(vx, vx + vw - w);
        y = y.clamp(vy, vy + vh - h);
    }
    Bounds::new(gpui::point(px(x), px(y)), gpui::size(px(w), px(h)))
}

#[cfg(test)]
mod fail {
    thread_local! {
        /// Tests: the next detached window fails to open (Fable M2: the tab goes back where it was).
        pub(crate) static FAIL_NEXT_WINDOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
}
#[cfg(test)]
use fail::FAIL_NEXT_WINDOW;

impl Workspace {
    /// Why tab `i` can't move to another window now, if it can't.
    pub(super) fn window_move_blocked(&self, i: usize) -> Option<&'static str> {
        match self.tabs.get(i) {
            Some(Tab::Terminal(_)) => self.move_blocked(),
            _ => Some(terminal_only()),
        }
    }

    /// Why "Move tab to new window" can't act on tab `i`, if it can't.
    pub(super) fn new_window_blocked(&self, i: usize) -> Option<&'static str> {
        self.window_move_blocked(i).or_else(|| {
            let s = self.strip_of(i);
            (s != MAIN_STRIP && self.strip_range(s).len() == 1).then(already_alone)
        })
    }

    /// The detached window drawing `win` is open: its handle and root focus (from `TabWindow::new`).
    fn bind_strip_window(&mut self, win: WinId, handle: AnyWindowHandle, focus: FocusHandle) {
        if let Some(s) = self.strip_ix(win) {
            self.strips[s].handle = Some(handle);
            self.strips[s].focus = Some(focus);
        }
    }

    /// The window that shows `id` (a terminal pane or its Files panel): its strip's window. Everything else is in the
    /// main window. Pane events are handled in the pane's own window (hub_route.rs).
    pub(super) fn window_for(&self, id: gpui::EntityId) -> AnyWindowHandle {
        for s in 1..self.strips.len() {
            let Some(h) = self.strips[s].handle else {
                continue;
            };
            let shows = self.tabs[self.strip_range(s)].iter().any(|t| match t {
                Tab::Terminal(t) => t.panes.iter().any(|p| {
                    p.view.entity_id() == id
                        || p.files.as_ref().is_some_and(|f| f.entity_id() == id)
                }),
                _ => false,
            });
            if shows {
                return h;
            }
        }
        self.main
    }

    /// `f` runs after the current effects in the window of strip `win` (the main window if that one closed).
    pub(super) fn in_strip(
        &self,
        win: WinId,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
    ) {
        let handle = self
            .strip_ix(win)
            .and_then(|s| self.strips[s].handle)
            .unwrap_or(self.main);
        let ws = cx.weak_entity();
        App::defer(cx, move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                ws.update(cx, |ws, cx| f(ws, window, cx))
            });
        });
    }

    /// Takes tab `i` out of its strip; the strip's active tab stays the one it was (or its neighbour).
    fn take_tab(&mut self, i: usize) -> Tab {
        let s = self.strip_of(i);
        let at = i - self.strip_start(s);
        let pos = self.active_pos(s);
        let tab = self.remove_tab(i);
        if pos > at {
            self.set_active_pos(s, pos - 1);
        }
        self.tab_bounds.borrow_mut().remove(&tab.key());
        tab
    }

    /// The panes of tab `i` are about to be shown by another window (M5 `leave`, in the window that shows them).
    fn leave_tab(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(Tab::Terminal(t)) = self.tabs.get(i) {
            for p in &t.panes {
                p.view.update(cx, |v, cx| v.leave_window(cx));
            }
        }
    }

    /// The panes of tab `i` are now shown by `window` (M5 `enter`).
    fn enter_tab(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Tab::Terminal(t)) = self.tabs.get(i) {
            for p in &t.panes {
                p.view.update(cx, |v, cx| v.enter_window(window, cx));
            }
        }
    }

    /// Whether `window`'s keyboard is in one of tab `i`'s panes.
    fn focus_in_tab(&self, i: usize, window: &Window, cx: &App) -> bool {
        matches!(self.tabs.get(i), Some(Tab::Terminal(t))
            if t.panes.iter().any(|p| p.view.focus_handle(cx).contains_focused(window, cx)))
    }

    /// "Move tab to new window": terminal tab `i` (asked for in `window`) goes into a new window of its own.
    pub(super) fn move_tab_to_new_window(
        &mut self,
        i: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(why) = self.new_window_blocked(i) {
            self.info = Some(why.to_owned());
            cx.notify();
            return;
        }
        let s = self.strip_of(i);
        let from = (self.strips[s].win, i - self.strip_start(s));
        let key = self.tabs[i].key();
        self.leave_tab(i, cx);
        let tab = self.take_tab(i);
        let win = WinId(self.next_win);
        self.next_win += 1;
        self.strips.push(Strip::new(win, None));
        let ns = self.strips.len() - 1;
        let at = self.push_tab(ns, tab);
        self.set_active(ns, at);
        // The source window shows its neighbour and its keyboard goes there (M4: nothing in it keeps the moved
        // tab's focus). It isn't raised.
        let next = self.active_of(s);
        self.activate(next, window, cx);
        debug_assert!(
            !self.focus_in_tab(at, window, cx),
            "Fable M4: the window a tab left keeps none of its focus"
        );
        let bounds = detached_bounds(
            window.bounds(),
            window.display(cx).map(|d| d.visible_bounds()),
        );
        let display = window.display(cx).map(|d| d.id());
        let hub = cx.entity();
        App::defer(cx, move |cx| {
            open_detached(hub, win, key, from, bounds, display, cx)
        });
        cx.notify();
    }

    /// The new window for strip `win` couldn't be opened: its tab goes back to where it was (M2: a tab with a live
    /// session is never dropped), and the banner says why.
    fn window_failed(
        &mut self,
        win: WinId,
        key: u64,
        from: (WinId, usize),
        error: String,
        cx: &mut Context<Self>,
    ) {
        let Some(i) = self.tab_index(key) else {
            return;
        };
        let tab = self.take_tab(i);
        if let Some(s) = self.strip_ix(win)
            && self.strip_range(s).is_empty()
        {
            self.strips.remove(s);
        }
        let back = self.strip_ix(from.0).unwrap_or(MAIN_STRIP);
        let at = self.strip_start(back) + from.1;
        let at = self.insert_tab(back, at, tab);
        self.set_active(back, at);
        self.banner = Some(tr!(
            "Couldn't open a new window ({error}). The tab stayed where it was.",
            error = error
        ));
        let back_win = self.strips[back].win;
        self.in_strip(back_win, cx, move |ws, window, cx| {
            if let Some(i) = ws.tab_index(key) {
                ws.enter_tab(i, window, cx);
                ws.activate(i, window, cx);
            }
        });
        cx.notify();
    }

    /// The new window of strip `win` is open: its panes enter it, it takes the keyboard and comes forward (the move
    /// was an explicit command).
    fn enter_strip(&mut self, win: WinId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.strip_ix(win) else {
            return;
        };
        for i in self.strip_range(s) {
            self.enter_tab(i, window, cx);
        }
        let i = self.active_of(s);
        self.activate(i, window, cx);
        window.activate_window();
        cx.notify();
    }

    /// "Move tab to main window": tab `i` of a detached window (asked for in `window`, its window) goes back to the
    /// end of the main window's tabs, which shows it and comes forward. A window left without tabs closes.
    pub(super) fn move_tab_to_main(
        &mut self,
        i: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let s = self.strip_of(i);
        if s == MAIN_STRIP {
            return;
        }
        if let Some(why) = self.window_move_blocked(i) {
            self.info = Some(why.to_owned());
            cx.notify();
            return;
        }
        let key = self.tabs[i].key();
        self.leave_tab(i, cx);
        let tab = self.take_tab(i);
        let at = self.push_tab(MAIN_STRIP, tab);
        self.set_active(MAIN_STRIP, at);
        if !self.strip_range(s).is_empty() {
            let next = self.active_of(s);
            self.activate(next, window, cx);
            debug_assert!(
                !self.focus_in_tab(at, window, cx),
                "Fable M4: the window a tab left keeps none of its focus"
            );
        }
        self.in_main(cx, move |ws, window, cx| {
            if let Some(i) = ws.tab_index(key) {
                ws.enter_tab(i, window, cx);
                ws.activate(i, window, cx);
                window.activate_window();
            }
        });
        cx.notify();
    }

    /// Every tab of detached window `win` goes back to the main window (the close sheet's "Move tabs to main
    /// window"); the window then closes.
    pub(super) fn move_window_to_main(
        &mut self,
        win: WinId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(s) = self.strip_ix(win) else {
            return;
        };
        let keys = self.keys_of(&self.strip_range(s).collect::<Vec<_>>());
        for k in keys {
            if let Some(i) = self.tab_index(k) {
                self.move_tab_to_main(i, window, cx);
            }
        }
    }

    /// The close button of detached window `win`. Nothing live: its tabs close with it. Live sessions: the close
    /// sheet, in that window, with Cancel, "Move tabs to main window" and Close. While a close sheet is open in
    /// another window, the window stays and that one comes forward (Fable M6).
    fn detached_should_close(
        &mut self,
        win: WinId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(s) = self.strip_ix(win) else {
            return true;
        };
        if self.sheet_taken_elsewhere(window, cx) || self.pending_close.is_some() {
            return false;
        }
        let tabs: Vec<usize> = self.strip_range(s).collect();
        let keys = self.keys_of(&tabs);
        if self.edits_guard(edit_guard::GuardThen::Close(keys.clone()), window, cx) {
            return false;
        }
        if !self.close_asks(&tabs, cx) {
            for &i in tabs.iter().rev() {
                self.remember_closed_tab(i, cx);
                let gone = self.remove_tab(i);
                self.forget_tab(gone.key());
            }
            if let Some(s) = self.strip_ix(win) {
                self.strips.remove(s);
            }
            cx.notify();
            return true;
        }
        self.menu = None;
        self.pending_disconnect = false;
        self.pending_quit = false;
        self.pending_pane = None;
        self.pending_close = Some(keys);
        self.pending_window = Some(win);
        self.sheet_win = win;
        self.close_on_confirm = false;
        self.close_on_move = false;
        window.focus(&self.close_focus, cx);
        cx.notify();
        false
    }

    /// Fable M6: the close sheet is one slot. While it is open in another window, a request for it from `window` is
    /// refused (`true`), and the window that holds it comes forward (the request was the user's).
    pub(super) fn sheet_taken_elsewhere(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let here = self.strips[self.strip_in(window)].win;
        if self.pending_close.is_none() || self.sheet_win == here {
            return false;
        }
        if let Some(h) = self
            .strip_ix(self.sheet_win)
            .and_then(|s| self.strips[s].handle)
        {
            App::defer(cx, move |cx| {
                let _ = h.update(cx, |_, w, _| w.activate_window());
            });
        }
        true
    }

    /// Tab, arrows and Shift+Tab in the close sheet: the next (`back`: previous) button. Two buttons (Cancel,
    /// Close), or three when closing a detached window (Cancel, Move tabs to main window, Close).
    pub(super) fn close_sheet_step(&mut self, back: bool) {
        if self.pending_window.is_none() {
            self.close_on_confirm = !self.close_on_confirm;
            return;
        }
        let at: u8 = if self.close_on_move {
            1
        } else if self.close_on_confirm {
            2
        } else {
            0
        };
        let next = if back { (at + 2) % 3 } else { (at + 1) % 3 };
        self.close_on_move = next == 1;
        self.close_on_confirm = next == 2;
    }

    /// The close sheet's "Move tabs to main window": nothing closes, the window's tabs go to the main window and the
    /// window closes.
    pub(super) fn close_sheet_move(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(win) = self.pending_window.take() else {
            return;
        };
        self.pending_close = None;
        self.pending_quit = false;
        self.pending_disconnect = false;
        self.pending_pane = None;
        self.close_on_move = false;
        self.close_on_confirm = false;
        self.move_window_to_main(win, window, cx);
    }

    /// The close sheet opens in `window` (it holds the slot).
    pub(super) fn claim_sheet(&mut self, window: &Window) {
        self.sheet_win = self.strips[self.strip_in(window)].win;
        self.pending_window = None;
        self.close_on_move = false;
    }

    /// After every change: a detached window left without tabs closes, and each detached window's title follows its
    /// active tab ("PROD · " first for a PROD session, so window switchers show it, design §8.5).
    pub(super) fn sync_windows(&mut self, cx: &mut Context<Self>) {
        let mut s = 1;
        while s < self.strips.len() {
            if self.strip_range(s).is_empty() && self.strips[s].handle.is_some() {
                let gone = self.strips.remove(s);
                if self.pending_window == Some(gone.win) {
                    self.drop_pending_close();
                }
                if let Some(h) = gone.handle {
                    App::defer(cx, move |cx| {
                        let _ = h.update(cx, |_, w, _| w.remove_window());
                    });
                }
                continue;
            }
            let title = self.detached_title(s, cx);
            if self.strips[s].title != title
                && let Some(h) = self.strips[s].handle
            {
                self.strips[s].title = title.clone();
                App::defer(cx, move |cx| {
                    let _ = h.update(cx, |_, w, _| w.set_window_title(&title));
                });
            }
            s += 1;
        }
    }

    /// A dialog only the main window shows (session editor, saved password, command history, the open-edits
    /// guard) opened by a command given in a detached window: the main window comes forward to show it. A dialog
    /// only ever opens on a command, so no background event raises a window this way.
    pub(super) fn raise_main_for_sheet(&mut self, cx: &mut Context<Self>) {
        let open = self.editor.is_some()
            || self.pw_sheet.is_some()
            || self.history_sheet.is_some()
            || self.edits_guard.is_some();
        if open && !self.main_sheet_open && self.strips.len() > 1 {
            let main = self.main;
            if cx.active_window().is_some_and(|w| w != main) {
                App::defer(cx, move |cx| {
                    let _ = main.update(cx, |_, w, _| w.activate_window());
                });
            }
        }
        self.main_sheet_open = open;
    }

    /// The OS title of detached strip `s`.
    fn detached_title(&self, s: usize, cx: &App) -> String {
        let Some(tab) = self.tabs.get(self.active_of(s)) else {
            return String::new();
        };
        let prod =
            matches!(tab, Tab::Terminal(t) if t.panes.iter().any(|p| p.guard == Guard::Prod));
        let name = format!(
            "{}{} \u{2014} MyXterm", // l10n: not-ui window title pattern (names only)
            if prod { "PROD \u{b7} " } else { "" }, // l10n: not-ui environment plate text
            self.tab_label(tab, cx)
        );
        crate::admin::window_title(&name, myxterm_elevation::app_elevated())
    }

    /// The root of a detached window (no sidebar, command bar or main-window pages): its tab strip, the active
    /// tab, the Files dock, the status bar, and the sheets, palette and menu it holds.
    pub(super) fn render_detached(
        &mut self,
        s: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let win = self.strips[s].win;
        let content: Option<gpui::AnyElement> = match self.tabs.get(self.active_of(s)) {
            Some(Tab::Terminal(t)) => Some(self.panes_view(t, cx)),
            Some(t) => t.view().map(|v| v.into_any_element()),
            None => None,
        };
        let root = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(c(color::TERMINAL))
            .font_family(theme::UI_FONT)
            .text_size(px(size::UI_TEXT))
            .text_color(c(color::TEXT))
            .font_features(theme::no_ligatures())
            .when_some(self.strips[s].focus.clone(), |d, f| d.track_focus(&f))
            .key_context("Workspace");
        let edges = self.csd_resize_edges(window);
        Self::bind_actions(root, cx)
            .child(self.tab_bar(s, window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(div().flex_1().min_w_0().children(content))
                    .when(self.dock_visible(s, cx), |d| {
                        d.child(
                            div()
                                .w(px(380.0))
                                .max_w(gpui::relative(0.45))
                                .flex_none()
                                .border_l_1()
                                .border_color(c(color::SEPARATOR))
                                .child(self.files_dock(s, cx)),
                        )
                    }),
            )
            .child(self.status_bar(window, cx))
            .children(edges)
            .when(self.sheet_win == win, |d| d.children(self.close_box(cx)))
            .when(self.palette.as_ref().is_some_and(|p| p.win == win), |d| {
                d.children(self.palette_box(window, cx))
            })
            .children(self.context_menu(s, cx))
            .children(self.toast_stack(cx))
            .into_any_element()
    }
}

/// Opens the window of strip `win` (outside any hub update, Fable M2), then lets the moved tab enter it. On failure
/// the tab goes back to its place in strip `from.0`.
fn open_detached(
    hub: Entity<Workspace>,
    win: WinId,
    key: u64,
    from: (WinId, usize),
    bounds: Bounds<Pixels>,
    display: Option<gpui::DisplayId>,
    cx: &mut App,
) {
    #[cfg(test)]
    if FAIL_NEXT_WINDOW.with(|f| f.replace(false)) {
        hub.update(cx, |ws, cx| {
            ws.window_failed(win, key, from, "test".into(), cx)
        });
        return;
    }
    let title = hub.read(cx).detached_title_of(win, cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        display_id: display,
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: false,
            traffic_light_position: None,
        }),
        window_decorations: (!crate::platform::IS_MAC).then_some(gpui::WindowDecorations::Server),
        window_min_size: Some(gpui::size(
            px(crate::window_geometry::MIN_SIZE.0),
            px(crate::window_geometry::MIN_SIZE.1),
        )),
        app_id: Some(crate::about::APP_ID.into()),
        ..Default::default()
    };
    let h = hub.clone();
    let opened = cx.open_window(options, move |window, cx| {
        cx.new(|cx| TabWindow::new(h, win, window, cx))
    });
    match opened {
        Ok(handle) => {
            let _ = handle.update(cx, |_, window, cx| {
                hub.update(cx, |ws, cx| ws.enter_strip(win, window, cx))
            });
        }
        Err(e) => hub.update(cx, |ws, cx| {
            ws.window_failed(win, key, from, e.to_string(), cx)
        }),
    }
}

impl Workspace {
    /// The OS title for detached strip `win` (empty while it has no tab).
    fn detached_title_of(&self, win: WinId, cx: &App) -> String {
        self.strip_ix(win)
            .map(|s| self.detached_title(s, cx))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(gpui::point(px(x), px(y)), gpui::size(px(w), px(h)))
    }

    /// REG-049: a new window is always inside the visible area of the source window's display, whatever its size and
    /// wherever that display is (negative coordinates included).
    #[test]
    fn a_new_window_opens_on_the_source_display() {
        // Room: 32 px down and right, the same size.
        assert_eq!(
            detached_bounds(
                b(100.0, 100.0, 800.0, 600.0),
                Some(b(0.0, 0.0, 1920.0, 1080.0))
            ),
            b(132.0, 132.0, 800.0, 600.0)
        );
        // A maximized source: the same size fits only where the source is.
        assert_eq!(
            detached_bounds(
                b(0.0, 25.0, 1920.0, 1055.0),
                Some(b(0.0, 25.0, 1920.0, 1055.0))
            ),
            b(0.0, 25.0, 1920.0, 1055.0)
        );
        // A display left of the primary one.
        let r = detached_bounds(
            b(-1900.0, 50.0, 1000.0, 700.0),
            Some(b(-1920.0, 0.0, 1920.0, 1080.0)),
        );
        assert_eq!(r, b(-1868.0, 82.0, 1000.0, 700.0));
        // A source partly off its display comes fully onto it.
        let r = detached_bounds(
            b(1500.0, 900.0, 800.0, 600.0),
            Some(b(0.0, 0.0, 1920.0, 1080.0)),
        );
        assert_eq!(r, b(1120.0, 480.0, 800.0, 600.0));
        // Never below the window minimum, never above the display.
        let r = detached_bounds(b(10.0, 10.0, 100.0, 100.0), Some(b(0.0, 0.0, 400.0, 250.0)));
        assert_eq!(r, b(0.0, 0.0, 400.0, 250.0));
        // No display known: 32 px from the source, at least the minimum.
        let r = detached_bounds(b(10.0, 10.0, 100.0, 100.0), None);
        let (mw, mh) = crate::window_geometry::MIN_SIZE;
        assert_eq!(r, b(42.0, 42.0, mw, mh));
    }
}

#[cfg(test)]
mod ui_tests {
    use super::super::admin_ui_tests::local_pane;
    use super::super::hosts_ui_tests::{in_profile, open};
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use myxterm_terminal::{NoControl, Stream, StreamSpec};
    use std::io::Read;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{Receiver, Sender, channel};

    /// The remote end of a scripted session: what the test sends is what the terminal reads.
    struct Script(Receiver<Vec<u8>>, Vec<u8>);

    impl Read for Script {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.1.is_empty() {
                match self.0.recv() {
                    Ok(b) => self.1 = b,
                    Err(_) => return Ok(0),
                }
            }
            let n = buf.len().min(self.1.len());
            buf[..n].copy_from_slice(&self.1[..n]);
            self.1.drain(..n);
            Ok(n)
        }
    }

    /// `f` in the main window. (`update_in` runs in the window that drew the workspace last, which is a detached one
    /// once there is one.)
    fn in_main_window<R>(
        ws: &Entity<Workspace>,
        cx: &mut VisualTestContext,
        f: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) -> R,
    ) -> R {
        cx.update(|window, app| ws.update(app, |ws, cx| f(ws, window, cx)))
    }

    struct Scripted {
        ti: usize,
        view: Entity<TerminalView>,
        tx: Sender<Vec<u8>>,
        /// How many times the session's stream was opened.
        opened: Arc<AtomicUsize>,
    }

    /// A terminal tab in the main window whose session reads what the test sends; active and focused.
    fn scripted_tab(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> Scripted {
        let (tx, rx) = channel::<Vec<u8>>();
        let opened = Arc::new(AtomicUsize::new(0));
        let o = opened.clone();
        let spec = StreamSpec {
            connecting: None,
            connect: Box::new(move || {
                o.fetch_add(1, Ordering::SeqCst);
                Ok(Stream {
                    reader: Box::new(Script(rx, Vec::new())),
                    writer: Box::new(std::io::sink()),
                    control: Arc::new(NoControl),
                    banner: None,
                })
            }),
        };
        let (ti, view) = in_main_window(ws, cx, |ws, window, cx| {
            let identity = Identity::Local {
                shell: "cmd".into(),
            };
            let view = TerminalView::open_stream(spec, identity, cx).expect("view");
            let pane = ws.wire_pane(view.clone(), None, window, cx);
            let uid = next_tab_uid(cx);
            let ti = ws.push_tab(
                MAIN_STRIP,
                Tab::Terminal(TermTab::new(uid, vec![pane], 0, Layout::Columns)),
            );
            ws.activate(ti, window, cx);
            (ti, view)
        });
        cx.run_until_parked();
        Scripted {
            ti,
            view,
            tx,
            opened,
        }
    }

    /// A terminal tab of one parked local pane (it never ends), active.
    fn quiet_tab(
        ws: &Entity<Workspace>,
        cx: &mut VisualTestContext,
    ) -> (usize, Entity<TerminalView>) {
        let r = in_main_window(ws, cx, |ws, window, cx| {
            let pane = local_pane(ws, false, window, cx);
            let view = pane.view.clone();
            let uid = next_tab_uid(cx);
            let ti = ws.push_tab(
                MAIN_STRIP,
                Tab::Terminal(TermTab::new(uid, vec![pane], 0, Layout::Columns)),
            );
            ws.activate(ti, window, cx);
            (ti, view)
        });
        cx.run_until_parked();
        r
    }

    /// The terminal's text once it shows `want` (the session's reader runs on its own thread).
    fn wait_for(v: &Entity<TerminalView>, want: &str, cx: &mut VisualTestContext) -> String {
        for _ in 0..300 {
            cx.run_until_parked();
            let t = v.read_with(cx, |v, _| v.text_for_test());
            if t.contains(want) {
                return t;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the terminal never showed {want:?}");
    }

    /// Where the tab holding `v` is: (index, strip).
    fn place(
        ws: &Entity<Workspace>,
        v: &Entity<TerminalView>,
        cx: &mut VisualTestContext,
    ) -> (usize, usize) {
        ws.read_with(cx, |ws, _| {
            let i = ws
                .tabs
                .iter()
                .position(
                    |t| matches!(t, Tab::Terminal(tt) if tt.panes.iter().any(|p| &p.view == v)),
                )
                .expect("the tab is open");
            (i, ws.strip_of(i))
        })
    }

    fn handle_of(ws: &Entity<Workspace>, s: usize, cx: &mut VisualTestContext) -> AnyWindowHandle {
        ws.read_with(cx, |ws, _| ws.strips[s].handle.expect("the window is open"))
    }

    /// Whether `v` has the keyboard in window `w`.
    fn focused_in(
        v: &Entity<TerminalView>,
        w: AnyWindowHandle,
        cx: &mut VisualTestContext,
    ) -> bool {
        cx.cx.update(|app| {
            w.update(app, |_, window, app| v.focus_handle(app).is_focused(window))
                .expect("window")
        })
    }

    fn windows(cx: &mut VisualTestContext) -> usize {
        cx.cx.update(|app| app.windows().len())
    }

    #[test]
    fn a_tab_moves_to_a_window_and_back_with_its_session() {
        in_profile("workspace::tab_window::ui_tests::session_moves_child");
    }

    /// Issue #342 step 2b: "Move tab to new window" and "Move tab to main window" move the same terminal view, and
    /// its session reads on: what the remote end sent before, while and after the tab was in its own window is what
    /// the terminal shows, byte for byte, and the stream was opened once (nothing reconnected). Focus follows the
    /// tab into the new window; the window it left keeps none of it (Fable M4).
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_tab_moves_to_a_window_and_back_with_its_session"]
    fn session_moves_child(cx: &mut TestAppContext) {
        // The session's reader thread delivers the output: not deterministic for the scheduler, so allowed here.
        cx.executor().allow_parking();
        let (ws, cx) = open(cx, 0);
        let s = scripted_tab(&ws, cx);
        let main = ws.read_with(cx, |ws, _| ws.main);
        s.tx.send(b"one\r\n".to_vec()).expect("send");
        wait_for(&s.view, "one", cx);

        in_main_window(&ws, cx, |ws, window, cx| {
            ws.move_tab_to_new_window(s.ti, window, cx)
        });
        cx.run_until_parked();
        let (i, strip) = place(&ws, &s.view, cx);
        assert_eq!(strip, 1, "the tab is in the new window's strip");
        assert_eq!(windows(cx), 2);
        let b = handle_of(&ws, 1, cx);
        assert!(
            focused_in(&s.view, b, cx),
            "the moved pane has the new window's keyboard"
        );
        assert!(
            !focused_in(&s.view, main, cx),
            "the main window keeps none of the moved tab's focus"
        );
        assert!(s.view.read_with(cx, |v, _| v.window_bound_for_test()));
        assert!(ws.read_with(cx, |ws, _| ws.is_shown(i)));
        s.tx.send(b"two\r\n".to_vec()).expect("send");
        wait_for(&s.view, "two", cx);

        // Back, from the detached window (as its tab menu or palette would).
        cx.cx.update(|app| {
            b.update(app, |_, window, app| {
                ws.update(app, |ws, cx| ws.move_tab_to_main(i, window, cx))
            })
            .expect("window")
        });
        cx.run_until_parked();
        let (i, strip) = place(&ws, &s.view, cx);
        assert_eq!(strip, MAIN_STRIP);
        assert_eq!(
            ws.read_with(cx, |ws, _| ws.strips.len()),
            1,
            "the empty window's strip is gone"
        );
        assert_eq!(windows(cx), 1, "the empty window closed");
        assert!(ws.read_with(cx, |ws, _| ws.is_shown(i)));
        assert!(
            focused_in(&s.view, main, cx),
            "the tab has the main window's keyboard again"
        );
        s.tx.send(b"three\r\n".to_vec()).expect("send");
        let text = wait_for(&s.view, "three", cx);

        assert_eq!(
            text, "one\ntwo\nthree",
            "every byte reached the moved tab, in order"
        );
        assert_eq!(s.opened.load(Ordering::SeqCst), 1, "nothing reconnected");
        assert!(!s.view.read_with(cx, |v, _| v.exited()));
    }

    #[test]
    fn a_window_that_cannot_open_loses_no_tab() {
        in_profile("workspace::tab_window::ui_tests::window_fails_child");
    }

    /// Fable M2: when the new window can't be opened, the tab goes back to its place in the window it came from,
    /// with its session, and the banner says so.
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_window_that_cannot_open_loses_no_tab"]
    fn window_fails_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 0);
        let (a, va) = quiet_tab(&ws, cx);
        let (_, vb) = quiet_tab(&ws, cx);
        FAIL_NEXT_WINDOW.with(|f| f.set(true));
        in_main_window(&ws, cx, |ws, window, cx| {
            ws.move_tab_to_new_window(a, window, cx)
        });
        cx.run_until_parked();
        assert_eq!(place(&ws, &va, cx), (a, MAIN_STRIP), "back at its place");
        assert_eq!(place(&ws, &vb, cx).1, MAIN_STRIP);
        assert_eq!(ws.read_with(cx, |ws, _| ws.strips.len()), 1);
        assert_eq!(windows(cx), 1);
        assert!(ws.read_with(cx, |ws, _| ws.banner.is_some()));
        assert!(
            va.read_with(cx, |v, _| v.window_bound_for_test()),
            "bound to the main window again"
        );
        assert!(ws.read_with(cx, |ws, _| ws.is_shown(a)));
    }

    #[test]
    fn closing_a_detached_window_asks_like_a_quit() {
        in_profile("workspace::tab_window::ui_tests::window_close_child");
    }

    /// Issue #342 §9: a detached window with a live session asks before closing, in that window, with Cancel first,
    /// "Move tabs to main window" and Close. The quit guard counts its tabs too, and one window's open sheet is
    /// never replaced from another window (Fable M6).
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by closing_a_detached_window_asks_like_a_quit"]
    fn window_close_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 0);
        let (a, va) = quiet_tab(&ws, cx);
        let (other, _) = quiet_tab(&ws, cx);
        in_main_window(&ws, cx, |ws, window, cx| {
            ws.move_tab_to_new_window(a, window, cx)
        });
        cx.run_until_parked();
        let b = handle_of(&ws, 1, cx);
        let win = ws.read_with(cx, |ws, _| ws.strips[1].win);
        let mut bcx = VisualTestContext::from_window(b, &cx.cx);

        // Quit from the main window: the sheet counts the detached window's tab.
        let asked = in_main_window(&ws, cx, |ws, window, cx| !ws.request_quit(window, cx));
        assert!(asked, "a live session in a detached window makes Quit ask");
        let listed = ws.read_with(cx, |ws, _| ws.pending_tabs().unwrap_or_default());
        let (bi, _) = place(&ws, &va, cx);
        assert!(
            listed.contains(&bi),
            "the quit sheet lists the detached window's tab"
        );
        // M6: the detached window's close button while the quit sheet waits in main: it stays open.
        assert!(!bcx.simulate_close(), "another window holds the sheet");
        assert!(ws.read_with(cx, |ws, _| ws.pending_quit && ws.sheet_win == WinId::MAIN));
        ws.update(cx, |ws, _| ws.drop_pending_close());

        // Its own close button: the sheet, in that window, Cancel selected.
        assert!(!bcx.simulate_close(), "a live session: it asks");
        bcx.run_until_parked();
        assert!(ws.read_with(cx, |ws, _| ws.pending_window == Some(win)
            && ws.sheet_win == win
            && !ws.close_on_move
            && !ws.close_on_confirm));
        assert!(
            bcx.debug_bounds("close-move").is_some(),
            "three buttons in the detached window"
        );
        cx.run_until_parked();
        assert!(bcx.debug_bounds("close-sheet").is_some());
        assert!(
            cx.debug_bounds("close-sheet").is_none(),
            "the main window draws no sheet"
        );
        // M6: closing a tab in the main window meanwhile doesn't replace that sheet.
        in_main_window(&ws, cx, |ws, window, cx| {
            ws.request_close(vec![other], window, cx)
        });
        assert!(ws.read_with(cx, |ws, _| ws.pending_window == Some(win)
            && ws.sheet_win == win));

        // Move tabs to main window: nothing closes, the window does.
        bcx.simulate_keystrokes("tab");
        assert!(ws.read_with(cx, |ws, _| ws.close_on_move && !ws.close_on_confirm));
        bcx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(place(&ws, &va, cx).1, MAIN_STRIP);
        assert!(!va.read_with(cx, |v, _| v.exited()));
        assert_eq!(ws.read_with(cx, |ws, _| ws.strips.len()), 1);
        assert!(ws.read_with(cx, |ws, _| ws.pending_close.is_none()));

        // Again, and Close: the tab and its window go.
        let (a, _) = place(&ws, &va, cx);
        in_main_window(&ws, cx, |ws, window, cx| {
            ws.move_tab_to_new_window(a, window, cx)
        });
        cx.run_until_parked();
        let b = handle_of(&ws, 1, cx);
        let mut bcx = VisualTestContext::from_window(b, &cx.cx);
        assert!(!bcx.simulate_close());
        bcx.run_until_parked();
        ws.update(cx, |ws, _| {
            ws.close_sheet_step(false);
            ws.close_sheet_step(false);
        });
        assert!(ws.read_with(cx, |ws, _| ws.close_on_confirm && !ws.close_on_move));
        bcx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let open = ws.read_with(cx, |ws, _| {
            ws.tabs
                .iter()
                .any(|t| matches!(t, Tab::Terminal(tt) if tt.panes.iter().any(|p| p.view == va)))
        });
        assert!(!open, "the tab closed");
        assert_eq!(ws.read_with(cx, |ws, _| ws.strips.len()), 1);
    }

    #[test]
    fn a_detached_window_acts_on_its_own_tab() {
        in_profile("workspace::tab_window::ui_tests::actions_route_child");
    }

    /// Issue #342: an action given in a detached window acts on that window's tab; a pane's events are handled in
    /// the window that shows it (its close request opens the sheet there); a background event moves no focus in
    /// either window (UI_SPEC §6).
    #[gpui::test]
    #[ignore = "runs in a throw-away profile, started by a_detached_window_acts_on_its_own_tab"]
    fn actions_route_child(cx: &mut TestAppContext) {
        let (ws, cx) = open(cx, 0);
        // A split tab of two parked local panes, and another tab that stays in the main window.
        let (a, va, va2) = {
            let r = in_main_window(&ws, cx, |ws, window, cx| {
                let p1 = local_pane(ws, false, window, cx);
                let p2 = local_pane(ws, false, window, cx);
                let (v1, v2) = (p1.view.clone(), p2.view.clone());
                let uid = next_tab_uid(cx);
                let ti = ws.push_tab(
                    MAIN_STRIP,
                    Tab::Terminal(TermTab::new(uid, vec![p1, p2], 0, Layout::Columns)),
                );
                ws.activate(ti, window, cx);
                (ti, v1, v2)
            });
            cx.run_until_parked();
            r
        };
        let (_, vm) = quiet_tab(&ws, cx);
        let main = ws.read_with(cx, |ws, _| ws.main);
        in_main_window(&ws, cx, |ws, window, cx| {
            ws.move_tab_to_new_window(a, window, cx)
        });
        cx.run_until_parked();
        let b = handle_of(&ws, 1, cx);
        assert!(
            focused_in(&vm, main, cx),
            "the main window shows its other tab, with the keyboard"
        );
        assert!(
            focused_in(&va, b, cx),
            "the moved tab's focused pane has the new window's keyboard"
        );
        let mut bcx = VisualTestContext::from_window(b, &cx.cx);

        // Background events in the detached window's pane move no focus anywhere.
        va.update(cx, |_, cx| cx.emit(TerminalEvent::TitleChanged));
        va.update(cx, |_, cx| cx.emit(TerminalEvent::Attention));
        cx.run_until_parked();
        assert!(focused_in(&vm, main, cx));
        assert!(focused_in(&va, b, cx));

        // A pane's close request is handled in the window that shows it: the other pane gets that window's
        // keyboard, and the main window's stays where it was.
        va.update(cx, |_, cx| cx.emit(TerminalEvent::CloseRequested));
        cx.run_until_parked();
        assert_eq!(place(&ws, &va2, cx).1, 1);
        assert!(
            focused_in(&va2, b, cx),
            "focus moved within the detached window"
        );
        assert!(
            focused_in(&vm, main, cx),
            "the main window's keyboard stays where it was"
        );

        // Rename, given in the detached window: its tab, not the main window's active one.
        bcx.dispatch_action(RenameTab);
        cx.run_until_parked();
        let (ai, _) = place(&ws, &va2, cx);
        let key = ws.read_with(cx, |ws, _| ws.tabs[ai].key());
        assert_eq!(
            ws.read_with(cx, |ws, _| ws.renaming.as_ref().map(|r| r.key)),
            Some(key)
        );
        cx.cx.update(|app| {
            b.update(app, |_, window, app| {
                ws.update(app, |ws, cx| ws.end_tab_rename(false, true, window, cx))
            })
            .expect("window")
        });
        cx.run_until_parked();

        // "Move tab to main window" given in the detached window brings its tab back.
        bcx.dispatch_action(MoveTabToMainWindow);
        cx.run_until_parked();
        assert_eq!(place(&ws, &va2, cx).1, MAIN_STRIP);
        assert_eq!(windows(cx), 1);
        assert!(focused_in(&va2, main, cx));
    }
}
