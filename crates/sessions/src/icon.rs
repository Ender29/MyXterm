//! The built-in icons a saved session or folder can show instead of its default glyph (issue #343; review
//! FABLE_TINT_ICONS_2026-12-19 B-M2, B-M3, B-M5). Only these: no file, no URL, no name typed by the user is ever
//! drawn. A stored id is data: it is matched against this list and nothing else, so a value this build doesn't know
//! (a newer MyXterm's icon, a hand edit, `../x`) draws the default glyph and is kept as written.
//!
//! Sessions get stroked device glyphs; folders get filled place glyphs (ENV_COLOUR_R1 §7.2: filled = folder,
//! stroked = session). The two lists are separate even where a word repeats (`cloud`).

/// Longest icon id this build writes, in bytes (ASCII lower-case letters, digits and `-`).
pub const MAX_ID: usize = 32;

/// A well-formed id: what [`crate::Op::SetIcon`] accepts. Reading never refuses one that isn't (it is kept).
pub fn well_formed(id: &str) -> bool {
    (1..=MAX_ID).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

macro_rules! icon_set {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $id:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            /// Every icon, in picker order.
            pub const ALL: &'static [$name] = &[$($name::$variant),*];

            /// The id written to the sessions file.
            pub const fn id(self) -> &'static str {
                match self {
                    $($name::$variant => $id),*
                }
            }

            /// The icon with this exact id; `None` for anything else.
            pub fn parse(id: &str) -> Option<$name> {
                match id {
                    $($id => Some($name::$variant),)*
                    _ => None,
                }
            }
        }
    };
}

icon_set!(
    /// A session's device glyph (14, cut to what survives 16 px: B-M5).
    SessionIcon {
        Router = "router",
        Switch = "switch",
        Firewall = "firewall",
        LoadBalancer = "load-balancer",
        Server = "server",
        Hypervisor = "hypervisor",
        Container = "container",
        Database = "database",
        Storage = "storage",
        Cloud = "cloud",
        AccessPoint = "access-point",
        ConsoleServer = "console-server",
        OutOfBand = "out-of-band",
        Power = "power",
    }
);

icon_set!(
    /// A folder's place glyph (B-M2); the default is the plain folder.
    FolderIcon {
        Site = "site",
        Rack = "rack",
        Cloud = "cloud",
        Globe = "globe",
        Home = "home",
        Shield = "shield",
        Pin = "pin",
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_well_formed_and_round_trip() {
        let mut seen = std::collections::HashSet::new();
        for i in SessionIcon::ALL {
            assert!(well_formed(i.id()), "{}", i.id());
            assert!(seen.insert(i.id()), "{}", i.id());
            assert_eq!(SessionIcon::parse(i.id()), Some(*i));
        }
        let mut seen = std::collections::HashSet::new();
        for i in FolderIcon::ALL {
            assert!(well_formed(i.id()), "{}", i.id());
            assert!(seen.insert(i.id()), "{}", i.id());
            assert_eq!(FolderIcon::parse(i.id()), Some(*i));
        }
        assert!(
            SessionIcon::ALL.len() <= 14,
            "B-M5: at most 14 session glyphs"
        );
    }

    #[test]
    fn anything_else_is_no_icon() {
        let long = "a".repeat(10_000);
        for odd in [
            "",
            "Router",
            " router",
            "router\n",
            "../router",
            "icons/router.svg",
            "rack",
            long.as_str(),
            "\u{7}",
        ] {
            assert_eq!(SessionIcon::parse(odd), None, "{odd:?}");
        }
        assert_eq!(FolderIcon::parse("router"), None);
        assert!(!well_formed(""));
        assert!(!well_formed("Router"));
        assert!(!well_formed("a/b"));
        assert!(!well_formed(&"a".repeat(MAX_ID + 1)));
        assert!(well_formed("load-balancer"));
    }
}
