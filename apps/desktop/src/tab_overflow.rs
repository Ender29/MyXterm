//! Tab-bar overflow (APP_REVIEW_R1 #6): with 20-100 tabs the bar shows the tabs that fit at their minimum width,
//! always including the active one and the pinned Hosts tab, and a trailing "N open" button opens a filterable list
//! of every open tab. Pure, so the arithmetic is tested without a window.

/// A tab's minimum width (it shrinks from 180 to this before any tab is moved out of the bar).
pub(crate) const TAB_MIN: f32 = 96.0;
/// The gap after every tab (it carries the divider).
pub(crate) const TAB_GAP: f32 = 4.0;
/// The pinned Hosts tab (icon only).
pub(crate) const HOME_W: f32 = 32.0;
/// The "+" new-tab button.
pub(crate) const NEW_TAB_W: f32 = 28.0;
/// The arrow after "+" that opens its menu (issue #356).
pub(crate) const PLUS_MENU_W: f32 = 16.0;
/// The "N open" button with its chevron ("100 open" at 12 px, padding included).
pub(crate) const OVERFLOW_W: f32 = 84.0;

/// How many ordinary (not pinned) tabs fit in `avail` px once `fixed` px (padding, Hosts, "+", the bar's tail and
/// the overflow button) are taken. At least one, so the active tab is always shown.
pub(crate) fn capacity(avail: f32, fixed: f32) -> usize {
    let room = avail - fixed;
    if room <= 0.0 {
        return 1;
    }
    ((room / (TAB_MIN + TAB_GAP)).floor() as usize).max(1)
}

/// The tab indices the bar draws, in order: the pinned tab (`pinned`, the Hosts tab) and a contiguous run of at
/// most `cap` other tabs that contains `active`. The run starts at the first tab unless the active tab is beyond
/// it, then it ends at the active tab. `None` when every tab fits (no overflow).
pub(crate) fn visible(
    n: usize,
    pinned: Option<usize>,
    active: usize,
    cap: usize,
) -> Option<Vec<usize>> {
    let others: Vec<usize> = (0..n).filter(|i| Some(*i) != pinned).collect();
    if others.len() <= cap {
        return None;
    }
    let cap = cap.max(1);
    let pos = others.iter().position(|i| *i == active).unwrap_or(0);
    let start = if pos < cap { 0 } else { pos + 1 - cap };
    let mut out: Vec<usize> = pinned.filter(|p| *p < n).into_iter().collect();
    out.extend_from_slice(&others[start..start + cap]);
    out.sort_unstable();
    Some(out)
}

/// The bar's plan at `avail` px with `fixed` px taken without the overflow button: `None` when every tab fits,
/// else the tabs to draw with room left for the button.
pub(crate) fn plan(
    n: usize,
    pinned: Option<usize>,
    active: usize,
    avail: f32,
    fixed: f32,
) -> Option<Vec<usize>> {
    visible(n, pinned, active, capacity(avail, fixed))?;
    visible(n, pinned, active, capacity(avail, fixed + OVERFLOW_W))
}

/// The overflow button's text: every open tab, Hosts not counted.
pub(crate) fn label(open: usize) -> String {
    format!("{open} open")
}

/// The overflow button's tooltip.
pub(crate) fn tooltip(open: usize, shown: usize) -> String {
    let hidden = open.saturating_sub(shown);
    format!("{open} open tabs, {hidden} not shown here: list and filter them")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_counts_tabs_at_their_minimum_width() {
        assert_eq!(capacity(1000.0, 200.0), 8); // 800 / 100
        assert_eq!(capacity(1000.0, 1200.0), 1);
        assert_eq!(capacity(250.0, 200.0), 1);
    }

    #[test]
    fn everything_fits_means_no_overflow() {
        assert_eq!(visible(5, Some(0), 3, 4), None);
        assert_eq!(visible(5, Some(0), 3, 10), None);
    }

    #[test]
    fn overflow_keeps_hosts_and_starts_at_the_first_tab() {
        assert_eq!(visible(30, Some(0), 2, 4), Some(vec![0, 1, 2, 3, 4]));
        assert_eq!(visible(30, Some(0), 0, 4), Some(vec![0, 1, 2, 3, 4]));
    }

    #[test]
    fn the_active_tab_is_always_drawn() {
        for active in 0..30 {
            let v = visible(30, Some(0), active, 4).expect("overflow");
            assert!(v.contains(&active), "{active}: {v:?}");
            assert!(v.contains(&0), "Hosts is pinned");
            assert_eq!(v.len(), 5);
            assert!(v.windows(2).all(|w| w[0] < w[1]));
        }
        assert_eq!(visible(30, Some(0), 29, 4), Some(vec![0, 26, 27, 28, 29]));
        // Even when only one tab fits.
        assert_eq!(visible(30, Some(0), 17, 1), Some(vec![0, 17]));
        assert_eq!(visible(30, Some(0), 17, 0), Some(vec![0, 17]));
    }

    #[test]
    fn plan_reserves_the_button_only_when_tabs_overflow() {
        // 8 tabs fit in 800 px: no button, nothing hidden.
        assert_eq!(plan(9, Some(0), 3, 1000.0, 200.0), None);
        // 9 don't: the button takes its room, so one fewer tab is drawn.
        let v = plan(10, Some(0), 3, 1000.0, 200.0).expect("overflow");
        assert_eq!(v.len(), 1 + capacity(1000.0, 200.0 + OVERFLOW_W));
        assert!(v.contains(&3));
    }

    #[test]
    fn works_without_a_pinned_tab() {
        assert_eq!(visible(10, None, 9, 3), Some(vec![7, 8, 9]));
    }

    #[test]
    fn label_and_tooltip() {
        assert_eq!(label(24), "24 open");
        assert!(tooltip(24, 6).starts_with("24 open tabs, 18 not shown here"));
    }
}
