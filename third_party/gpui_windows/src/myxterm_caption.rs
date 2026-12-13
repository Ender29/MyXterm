// Modified by the MyXterm project (new file): title-bar presses and opt-in activation diagnostics on Windows
// (issue adramelech/MyXterm#287, BUG-136), see MYXTERM_PATCH.md.
//
// On Windows 10 1809 a window opened by MyXterm could not be moved by its title bar until it had been minimized and
// restored from the taskbar: each press on the caption drew it inactive and nothing moved. Upstream answers every
// `WM_MOUSEACTIVATE` with `MA_ACTIVATE` (see `events.rs`). Windows' own default is `MA_NOACTIVATE` for a left press
// on `HTCAPTION`: `DefWindowProc` activates the window while it handles the following `WM_NCLBUTTONDOWN` and starts
// the move only once that worked. Here a left press on the caption keeps Windows' default, the window takes the
// foreground (the press is this thread's input, so it may) and drops a mouse capture left over from an earlier press
// before `DefWindowProc` starts the move. `MYXTERM_DEBUG_WINDOW_LOG=<file>` appends the activation-related messages,
// with what Windows reports as foreground, active, focus and capture window, so a case that still fails can be read
// from a user's log. Nothing is logged unless the variable is set, and no window titles are written.

use std::{
    fs::File,
    io::Write as _,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use windows::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

/// What to answer `WM_MOUSEACTIVATE` with (`lparam`: low word the hit test, high word the mouse message). `None`
/// leaves it to `DefWindowProc`, which answers `MA_NOACTIVATE` for a left press on the caption and activates the
/// window when it handles the press itself.
pub(crate) fn mouse_activate_answer(hit_test: u32, mouse_message: u32) -> Option<isize> {
    if hit_test == HTCAPTION && is_left_press(mouse_message) {
        None
    } else {
        Some(MA_ACTIVATE as isize)
    }
}

fn is_left_press(mouse_message: u32) -> bool {
    matches!(mouse_message, WM_LBUTTONDOWN | WM_NCLBUTTONDOWN)
}

/// Before `DefWindowProc` starts moving the window for a left press on the caption: the window takes the foreground
/// if it doesn't have it, and a mouse capture still held from an earlier press is released (the move loop takes its
/// own and would end at once).
pub(crate) fn prepare_caption_press(handle: HWND) {
    unsafe {
        if GetForegroundWindow() != handle {
            let ok = SetForegroundWindow(handle).as_bool();
            note(
                handle,
                if ok {
                    "caption press: took the foreground"
                } else {
                    "caption press: foreground refused"
                },
            );
        }
        if !GetCapture().is_invalid() {
            note(handle, "caption press: released a stale capture");
            let _ = ReleaseCapture();
        }
    }
}

struct Log {
    file: Mutex<File>,
    start: Instant,
}

fn log() -> Option<&'static Log> {
    static LOG: OnceLock<Option<Log>> = OnceLock::new();
    LOG.get_or_init(|| {
        let path = std::env::var_os("MYXTERM_DEBUG_WINDOW_LOG")?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some(Log {
            file: Mutex::new(file),
            start: Instant::now(),
        })
    })
    .as_ref()
}

/// The messages worth a line: activation, focus, capture, presses and the move loop (no mouse moves, no hit tests).
fn message_name(msg: u32) -> Option<&'static str> {
    Some(match msg {
        WM_ACTIVATE => "WM_ACTIVATE",
        WM_ACTIVATEAPP => "WM_ACTIVATEAPP",
        WM_NCACTIVATE => "WM_NCACTIVATE",
        WM_MOUSEACTIVATE => "WM_MOUSEACTIVATE",
        WM_SETFOCUS => "WM_SETFOCUS",
        WM_KILLFOCUS => "WM_KILLFOCUS",
        WM_CAPTURECHANGED => "WM_CAPTURECHANGED",
        WM_CANCELMODE => "WM_CANCELMODE",
        WM_ENABLE => "WM_ENABLE",
        WM_SHOWWINDOW => "WM_SHOWWINDOW",
        WM_LBUTTONDOWN => "WM_LBUTTONDOWN",
        WM_LBUTTONUP => "WM_LBUTTONUP",
        WM_NCLBUTTONDOWN => "WM_NCLBUTTONDOWN",
        WM_NCLBUTTONUP => "WM_NCLBUTTONUP",
        WM_NCLBUTTONDBLCLK => "WM_NCLBUTTONDBLCLK",
        WM_SYSCOMMAND => "WM_SYSCOMMAND",
        WM_ENTERSIZEMOVE => "WM_ENTERSIZEMOVE",
        WM_EXITSIZEMOVE => "WM_EXITSIZEMOVE",
        _ => return None,
    })
}

/// One line for `msg` when the log is on and the message is one of [`message_name`]'s.
pub(crate) fn trace(handle: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) {
    if let (Some(log), Some(name)) = (log(), message_name(msg)) {
        write(
            log,
            handle,
            &format!("{name} w={:#x} l={:#x}", wparam.0, lparam.0),
        );
    }
}

/// A free-form line (window created, a caption press prepared) when the log is on.
pub(crate) fn note(handle: HWND, what: &str) {
    if let Some(log) = log() {
        write(log, handle, what);
    }
}

fn write(log: &Log, handle: HWND, what: &str) {
    let line = format!(
        "{:>8} ms {what} | {}\n",
        log.start.elapsed().as_millis(),
        state(handle)
    );
    if let Ok(mut file) = log.file.lock() {
        let _ = file.write_all(line.as_bytes());
    }
}

fn state(handle: HWND) -> String {
    unsafe {
        format!(
            "fg={} active={} focus={} capture={} enabled={} visible={} iconic={}",
            who(GetForegroundWindow(), handle),
            who(GetActiveWindow(), handle),
            who(GetFocus(), handle),
            who(GetCapture(), handle),
            IsWindowEnabled(handle).as_bool(),
            IsWindowVisible(handle).as_bool(),
            IsIconic(handle).as_bool(),
        )
    }
}

/// `self`, `none`, or another window's class and owning process (class names only, never titles).
fn who(other: HWND, handle: HWND) -> String {
    if other.is_invalid() {
        return "none".into();
    }
    if other == handle {
        return "self".into();
    }
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(other, &mut class) }.max(0) as usize;
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(other, Some(&mut pid)) };
    let ours = if pid == std::process::id() {
        " ours"
    } else {
        ""
    };
    format!(
        "{:#x}[{} pid={pid}{ours}]",
        other.0 as usize,
        String::from_utf16_lossy(&class[..len.min(class.len())])
    )
}

#[cfg(test)]
mod myxterm_caption_tests {
    use super::*;

    /// Issue #287: a left press on the caption keeps Windows' own answer; every other press is still activated
    /// eagerly, as upstream does for its click handlers.
    #[test]
    fn only_a_left_press_on_the_caption_keeps_windows_own_answer() {
        assert_eq!(mouse_activate_answer(HTCAPTION, WM_LBUTTONDOWN), None);
        assert_eq!(mouse_activate_answer(HTCAPTION, WM_NCLBUTTONDOWN), None);
        let eager = Some(MA_ACTIVATE as isize);
        assert_eq!(mouse_activate_answer(HTCLIENT, WM_LBUTTONDOWN), eager);
        assert_eq!(mouse_activate_answer(HTCAPTION, WM_RBUTTONDOWN), eager);
        assert_eq!(mouse_activate_answer(HTCLOSE, WM_LBUTTONDOWN), eager);
        assert_eq!(mouse_activate_answer(HTTOP, WM_LBUTTONDOWN), eager);
    }

    #[test]
    fn only_activation_presses_and_the_move_loop_are_logged() {
        for msg in [
            WM_ACTIVATE,
            WM_NCACTIVATE,
            WM_MOUSEACTIVATE,
            WM_NCLBUTTONDOWN,
            WM_SYSCOMMAND,
            WM_CAPTURECHANGED,
        ] {
            assert!(message_name(msg).is_some(), "{msg:#x}");
        }
        for msg in [
            WM_MOUSEMOVE,
            WM_NCHITTEST,
            WM_PAINT,
            WM_SETCURSOR,
            WM_KEYDOWN,
        ] {
            assert!(message_name(msg).is_none(), "{msg:#x}");
        }
    }
}
