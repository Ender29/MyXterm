//! Keystroke → bytes for the PTY: the xterm encoder lives in `myxterm_terminal::keys` (shared with the administrator
//! window, issue #360); the "Option as Meta" setting is the app's own.

pub use myxterm_terminal::keys::{Mods, Route, is_altgr_text, route};

/// Whether this Alt/Option press is Meta under the "Option as Meta" setting (S14.02). `sides` is which Option keys the
/// OS says are held (macOS); where it can't tell (`None`), Left and Right count as Both.
pub fn meta_applies(
    setting: crate::app_settings::OptionAsMeta,
    sides: Option<myxterm_kbd_probe::OptionKeys>,
) -> bool {
    use crate::app_settings::OptionAsMeta as O;
    match (setting, sides) {
        (O::Off, _) => false,
        (O::Both, _) | (O::Left | O::Right, None) => true,
        (O::Left, Some(k)) => k.left,
        (O::Right, Some(k)) => k.right,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use myxterm_terminal::keys::{is_plain_text, to_bytes};

    const NONE: Mods = Mods {
        ctrl: false,
        alt: false,
        shift: false,
    };

    /// S14.02: Option+B / Option+F give ESC b / ESC f under "Option as Meta", only for the chosen side; Off keeps the
    /// composed character. Shift+F10 is ESC [21;2~ like any modified F-key.
    #[test]
    fn option_as_meta_follows_the_setting_and_the_side() {
        use crate::app_settings::OptionAsMeta as O;
        use myxterm_kbd_probe::OptionKeys;
        let left = Some(OptionKeys {
            left: true,
            right: false,
        });
        let right = Some(OptionKeys {
            left: false,
            right: true,
        });
        assert!(!meta_applies(O::Off, left));
        assert!(meta_applies(O::Both, right));
        assert!(meta_applies(O::Left, left));
        assert!(!meta_applies(O::Left, right));
        assert!(meta_applies(O::Right, right));
        assert!(!meta_applies(O::Right, left));
        assert!(meta_applies(O::Left, None), "can't tell the side: as Both");
        let alt = Mods { alt: true, ..NONE };
        for (key, ch, want) in [("b", "∫", b"\x1bb"), ("f", "ƒ", b"\x1bf")] {
            let meta = meta_applies(O::Left, left);
            assert!(!is_plain_text(key, alt, meta));
            assert_eq!(
                to_bytes(key, Some(ch), alt, false, meta).expect("mapped"),
                want
            );
            let meta = meta_applies(O::Off, left);
            assert!(
                is_plain_text(key, alt, meta),
                "Off: the input system types {ch}"
            );
        }
        let shift = Mods {
            shift: true,
            ..NONE
        };
        assert!(!is_plain_text("f10", shift, false));
        assert_eq!(
            to_bytes("f10", None, shift, false, false).expect("mapped"),
            b"\x1b[21;2~"
        );
    }
}
