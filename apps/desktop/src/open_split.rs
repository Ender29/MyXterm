//! Several saved sessions as one split tab: "Open {n} in split" and "Open {n} with shared input" (issue #342 item 3,
//! MULTI_HOST_SPLIT.md §3a, PR B). Pure: what opens where, the confirmation's text, and the title of a tab whose panes
//! go to different places. The workspace does the opening.
//!
//! "With shared input" never starts multi-input (Fable M2): the tab connects as any split tab does, and when every
//! pane started from the user's own act the tab's multi-input is Ready (the strip and its Start button, nothing
//! mirrored). In-band logins (telnet, serial, `sudo`) are terminal input, so Start is always a separate act.

use myxterm_l10n::{tr, trn};
use myxterm_sessions::workspaces::SplitLayout;

/// The most panes a tab holds (the workspace's own cap).
pub(crate) const MAX: usize = 9;

/// What a selected id is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum What {
    /// A terminal session (SSH, Telnet, mosh, serial, local): a pane of the split.
    Terminal,
    /// A remote desktop (RDP, VNC): its own tab.
    Desktop,
    /// No such saved session any more.
    Missing,
}

/// What a selection opens as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Plan {
    /// Fewer than two terminal sessions: as "Open selected" (a tab each).
    Separate(Vec<String>),
    /// More terminal sessions than a tab holds: nothing opens (no chunking: shared input never crosses tabs, so
    /// chunks would look like one group and not be one).
    TooMany(usize),
    /// One split tab of `terminals` in selection order, and each of `desktops` in its own tab.
    Split {
        terminals: Vec<String>,
        desktops: Vec<String>,
        missing: usize,
    },
}

/// The selection `ids` (tree order) as a plan; each id once.
pub(crate) fn plan(ids: &[String], what: impl Fn(&str) -> What) -> Plan {
    let mut seen = std::collections::HashSet::new();
    let (mut terminals, mut desktops, mut missing) = (Vec::new(), Vec::new(), 0);
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        match what(id) {
            What::Terminal => terminals.push(id.clone()),
            What::Desktop => desktops.push(id.clone()),
            What::Missing => missing += 1,
        }
    }
    if terminals.len() < 2 {
        return Plan::Separate(terminals.into_iter().chain(desktops).collect());
    }
    if terminals.len() > MAX {
        return Plan::TooMany(terminals.len());
    }
    Plan::Split {
        terminals,
        desktops,
        missing,
    }
}

/// Two side by side; three or more in a grid.
pub(crate) fn layout(k: usize) -> SplitLayout {
    if k == 2 {
        SplitLayout::Columns
    } else {
        SplitLayout::Grid
    }
}

/// What a pane of a Ready tab is known to be about sign-in (Fable MI-B M1): only a positive fact counts as signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SignIn {
    /// A local shell, or the built-in SSH engine after its sign-in finished.
    Done,
    /// A sign-in card is waiting, or the pane can't take input.
    Waiting,
    /// The login happens in the terminal (system OpenSSH, Telnet, serial, Mosh): only the user can see it.
    InTerminal,
}

/// The Ready strip's counts: (signed in, waiting, in the terminal).
pub(crate) fn sign_in_counts(panes: &[SignIn]) -> (usize, usize, usize) {
    let n = |k: SignIn| panes.iter().filter(|&&p| p == k).count();
    (n(SignIn::Done), n(SignIn::Waiting), n(SignIn::InTerminal))
}

/// Whether a tab opened "with shared input" (`flag`) is Ready once it connected: only from that act (`own_act`: its
/// queue run, or being shown) or the card's "Connect, shared input ready" (`asked`), never from a plain Connect
/// (Fable S8), and only when every one of its `panes` (two or more) started (`failed` = 0).
pub(crate) fn ready_after_connect(
    flag: bool,
    own_act: bool,
    asked: bool,
    panes: usize,
    failed: usize,
) -> bool {
    flag && (own_act || asked) && failed == 0 && panes > 1
}

/// Why nothing opened when the selection holds more terminal sessions than a tab.
pub(crate) fn too_many(k: usize) -> String {
    tr!(
        "A tab holds at most {max} panes; {k} are selected. Select {max} or fewer, or use Open selected.",
        max = MAX,
        k = k
    )
}

/// The title of a tab whose panes go to `distinct` different places, the first called `first` (§2.6): "db-1 +3".
/// One place: its own name.
pub(crate) fn title(first: &str, distinct: usize) -> String {
    if distinct > 1 {
        format!("{first} +{}", distinct - 1) // l10n: not-ui a count after a host name
    } else {
        first.to_string()
    }
}

/// One host in the confirmation: its name and its tag (PROD, a label), PROD first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Host {
    pub name: String,
    pub tag: Option<String>,
    pub prod: bool,
    /// Signs in in the terminal (telnet, serial): its login is typed there.
    pub typed_login: bool,
}

/// The confirmation's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sheet {
    pub title: String,
    pub lines: Vec<String>,
    pub button: String,
    pub prod: usize,
}

/// The confirmation for `hosts` (shared: "with shared input"), with `desktops` remote desktops that open in their own
/// tabs, `missing` sessions that are gone and `already` that are open in other tabs (each gets a second connection).
pub(crate) fn sheet(
    shared: bool,
    hosts: &[Host],
    desktops: usize,
    missing: usize,
    already: usize,
) -> Sheet {
    let k = hosts.len();
    let mut ordered: Vec<&Host> = hosts.iter().filter(|h| h.prod).collect();
    ordered.extend(hosts.iter().filter(|h| !h.prod));
    let mut lines: Vec<String> = ordered
        .iter()
        .map(|h| match &h.tag {
            Some(t) => format!("{} \u{b7} {t}", h.name), // l10n: not-ui a host and its tag
            None => h.name.clone(),
        })
        .collect();
    let prod = hosts.iter().filter(|h| h.prod).count();
    if shared {
        lines.push(
            tr!(
                safety,
                "Multi-input will be ready, not on: press Start once each host is signed in."
            )
            .to_string(),
        );
        if prod > 0 {
            lines.push(
                tr!(
                    safety,
                    "PROD and ADMIN panes won't receive typing until you include each one."
                )
                .to_string(),
            );
        }
        if hosts.iter().any(|h| h.typed_login) {
            lines.push(
                tr!(
                    safety,
                    "Some of these sign in inside the terminal (system OpenSSH, Telnet, serial): check each one before you press Start."
                )
                .to_string(),
            );
        }
    }
    if already > 0 {
        lines.push(trn!(
            n = already,
            one = "{n} of these is already open in another tab: it gets a second connection here.",
            other =
                "{n} of these are already open in other tabs: they get a second connection here."
        ));
    }
    if desktops > 0 {
        lines.push(trn!(
            n = desktops,
            one = "{n} remote desktop opens in its own tab.",
            other = "{n} remote desktops open in their own tabs."
        ));
    }
    if missing > 0 {
        lines.push(trn!(
            n = missing,
            one = "{n} selected session no longer exists and is skipped.",
            other = "{n} selected sessions no longer exist and are skipped."
        ));
    }
    let (title, button) = if shared {
        (
            trn!(
                safety,
                n = k,
                one = "Open {n} session with shared input?",
                other = "Open {n} sessions with shared input?"
            ),
            tr!(button, "Open with shared input").to_string(),
        )
    } else {
        (
            trn!(
                n = k,
                one = "Open {n} session in one split tab?",
                other = "Open {n} sessions in one split tab?"
            ),
            tr!(button, "Open in split").to_string(),
        )
    };
    Sheet {
        title,
        lines,
        button,
        prod,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn what(id: &str) -> What {
        match id.chars().next() {
            Some('r') => What::Desktop,
            Some('x') => What::Missing,
            _ => What::Terminal,
        }
    }

    /// Tree order is kept, each id once; desktops and missing sessions are set apart.
    #[test]
    fn a_selection_becomes_one_split_in_tree_order() {
        assert_eq!(
            plan(&ids(&["b", "a", "r1", "b", "x1", "c"]), what),
            Plan::Split {
                terminals: ids(&["b", "a", "c"]),
                desktops: ids(&["r1"]),
                missing: 1,
            }
        );
    }

    /// Fewer than two terminal sessions open as "Open selected" does; more than a tab holds open nothing.
    #[test]
    fn one_terminal_opens_separately_and_ten_are_refused() {
        assert_eq!(
            plan(&ids(&["a", "r1"]), what),
            Plan::Separate(ids(&["a", "r1"]))
        );
        let ten: Vec<String> = (0..10).map(|i| format!("t{i}")).collect();
        assert_eq!(plan(&ten, what), Plan::TooMany(10));
        assert!(too_many(10).contains("10"));
        let nine: Vec<String> = (0..9).map(|i| format!("t{i}")).collect();
        assert!(matches!(plan(&nine, what), Plan::Split { .. }));
        assert_eq!(layout(2), SplitLayout::Columns);
        assert_eq!(layout(3), SplitLayout::Grid);
    }

    /// Ready only from the opening act or the card's own button, and only when every pane started; never on.
    #[test]
    fn shared_input_is_ready_only_from_its_own_act_and_a_full_start() {
        assert!(
            ready_after_connect(true, true, false, 3, 0),
            "its queue run"
        );
        assert!(
            ready_after_connect(true, false, true, 3, 0),
            "Connect, shared input ready"
        );
        assert!(
            !ready_after_connect(true, false, false, 3, 0),
            "a plain Connect drops it"
        );
        assert!(
            !ready_after_connect(true, true, false, 3, 1),
            "a pane didn't start"
        );
        assert!(
            !ready_after_connect(true, true, false, 1, 0),
            "one pane left"
        );
        assert!(
            !ready_after_connect(false, true, true, 3, 0),
            "not opened with shared input"
        );
    }

    #[test]
    fn a_tab_of_several_places_is_named_by_the_first_and_a_count() {
        assert_eq!(title("db-1", 4), "db-1 +3");
        assert_eq!(title("db-1", 1), "db-1");
    }

    /// The sheet lists PROD hosts first, says shared input is only Ready, and names in-terminal logins.
    #[test]
    fn the_shared_input_sheet_says_it_never_starts_by_itself() {
        let h = |name: &str, prod: bool, typed: bool| Host {
            name: name.into(),
            tag: prod.then(|| "PROD".into()),
            prod,
            typed_login: typed,
        };
        let s = sheet(
            true,
            &[
                h("a", false, false),
                h("db", true, false),
                h("sw", false, true),
            ],
            1,
            0,
            1,
        );
        assert_eq!(s.lines[0], "db \u{b7} PROD", "PROD first");
        assert_eq!(s.prod, 1);
        let all = s.lines.join("\n");
        assert!(all.contains("ready, not on"), "{all}");
        assert!(all.contains("include each one"), "{all}");
        assert!(all.contains("inside the terminal"), "{all}");
        assert!(all.contains("second connection"), "{all}");
        assert!(all.contains("remote desktop"), "{all}");
        assert!(s.title.contains("shared input"));
        let plain = sheet(false, &[h("a", false, false), h("b", false, true)], 0, 0, 1);
        assert!(
            !plain.lines.join("\n").contains("Start"),
            "no shared-input lines"
        );
    }
}
