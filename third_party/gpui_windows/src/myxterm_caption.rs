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
// from a user's log. When the window is shown and whenever it loses activation, the log also names the window under
// the cursor and the visible windows stacked above this one that overlap it (class, process, rectangle, extended
// style), so a press taken by another window shows who took it. Nothing is logged unless the variable is set, and no
// window titles are written.
//
// The cause, found on a Windows 10 1809 VM: with DirectComposition (`WS_EX_NOREDIRECTIONBITMAP`) a press on the
// title bar never reaches the window and activates the desktop instead; with `GPUI_DISABLE_DIRECT_COMPOSITION=1` the
// same build moves. [`direct_composition_disabled`] turns DirectComposition off by default on builds before Windows 10
// 2004; the variable still decides when set.

use std::{
    fs::File,
    io::Write as _,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};

/// The first Windows build (Windows 10 2004) where MyXterm keeps DirectComposition by default. On Windows 10 1809
/// (17763) a window drawn through DirectComposition (`WS_EX_NOREDIRECTIONBITMAP`) lets a press on its title bar fall
/// through to the desktop until the window is activated from the taskbar, so it cannot be moved (issue #287, checked
/// on a 1809 VM: the same build moves with DirectComposition off). Builds from 1809 up to this one are treated the
/// same way; newer ones (Windows 10 22H2, Server 2022, Windows 11) were not affected.
pub(crate) const DIRECT_COMPOSITION_FROM_BUILD: u32 = 19041;

/// Whether to draw without DirectComposition. `GPUI_DISABLE_DIRECT_COMPOSITION` decides when set (`1`/`true` off,
/// `0`/`false` on); otherwise builds older than [`DIRECT_COMPOSITION_FROM_BUILD`] go without it.
pub(crate) fn direct_composition_disabled(env: Option<&str>, build: Option<u32>) -> bool {
    match env.map(str::trim) {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => build.is_some_and(|build| build < DIRECT_COMPOSITION_FROM_BUILD),
    }
}

/// The running Windows build number, from `RtlGetVersion` (not subject to manifest version lies).
pub(crate) fn windows_build() -> Option<u32> {
    let mut version = windows::Win32::System::SystemInformation::OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<
            windows::Win32::System::SystemInformation::OSVERSIONINFOW,
        >() as u32,
        ..Default::default()
    };
    let status = unsafe { windows::Wdk::System::SystemServices::RtlGetVersion(&mut version) };
    status.is_ok().then_some(version.dwBuildNumber)
}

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
        if loses_activation(msg, wparam) {
            scene(log, handle);
        }
    }
}

/// `WM_ACTIVATE` with `WA_INACTIVE`: the moment a press on another window takes activation away.
fn loses_activation(msg: u32, wparam: WPARAM) -> bool {
    msg == WM_ACTIVATE && (wparam.0 & 0xffff) as u32 == WA_INACTIVE
}

/// A free-form line (window created, a caption press prepared) when the log is on.
pub(crate) fn note(handle: HWND, what: &str) {
    if let Some(log) = log() {
        write(log, handle, what);
    }
}

/// When the window has just been shown: the same picture as on deactivation, plus whether a known injected hook
/// library (ConEmu's ConEmuHk) is loaded in this process.
pub(crate) fn note_shown(handle: HWND) {
    if let Some(log) = log() {
        write(log, handle, "window shown");
        let hooks: Vec<&str> = [
            (w!("ConEmuHk64.dll"), "ConEmuHk64.dll"),
            (w!("ConEmuHk.dll"), "ConEmuHk.dll"),
        ]
        .into_iter()
        .filter(|(module, _)| unsafe { GetModuleHandleW(*module) }.is_ok())
        .map(|(_, name)| name)
        .collect();
        line(
            log,
            &format!(
                "  hook libraries loaded: {}",
                if hooks.is_empty() {
                    "none known".to_string()
                } else {
                    hooks.join(", ")
                }
            ),
        );
        scene(log, handle);
    }
}

/// The window under the cursor, the foreground thread's state, and the visible windows above `handle` in z-order
/// that overlap it. Only class names, process ids, rectangles and styles: never titles.
fn scene(log: &Log, handle: HWND) {
    unsafe {
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        let under = WindowFromPoint(cursor);
        let under_root = GetAncestor(under, GA_ROOT);
        line(
            log,
            &format!(
                "  cursor=({},{}) under={} root={}",
                cursor.x,
                cursor.y,
                describe(under, handle),
                describe(under_root, handle)
            ),
        );
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut info).is_ok() {
            line(
                log,
                &format!(
                    "  foreground thread: flags={:#x} active={} focus={} capture={} movesize={} menuowner={}",
                    info.flags.0,
                    who(info.hwndActive, handle),
                    who(info.hwndFocus, handle),
                    who(info.hwndCapture, handle),
                    who(info.hwndMoveSize, handle),
                    who(info.hwndMenuOwner, handle)
                ),
            );
        }
        let mut ours = RECT::default();
        let _ = GetWindowRect(handle, &mut ours);
        line(log, &format!("  self rect={}", rect(&ours)));
        let mut above = GetWindow(handle, GW_HWNDPREV).unwrap_or_default();
        let mut listed = 0;
        let mut walked = 0;
        while !above.is_invalid() && walked < 500 && listed < 20 {
            walked += 1;
            let mut r = RECT::default();
            if IsWindowVisible(above).as_bool()
                && GetWindowRect(above, &mut r).is_ok()
                && overlaps(&r, &ours)
            {
                listed += 1;
                line(log, &format!("  above: {}", describe(above, handle)));
            }
            above = GetWindow(above, GW_HWNDPREV).unwrap_or_default();
        }
        if listed == 0 {
            line(log, "  above: no visible window overlaps this one");
        }
    }
}

fn overlaps(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

fn rect(r: &RECT) -> String {
    format!("({},{})-({},{})", r.left, r.top, r.right, r.bottom)
}

/// [`who`] plus the window's rectangle, its extended-style flags that change hit testing or activation, and whether
/// DWM cloaks it.
fn describe(other: HWND, handle: HWND) -> String {
    if other.is_invalid() || other == handle {
        return who(other, handle);
    }
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(other, &mut r);
        let ex = GetWindowLongW(other, GWL_EXSTYLE) as u32;
        let flags: Vec<&str> = [
            (WS_EX_TOPMOST.0, "topmost"),
            (WS_EX_LAYERED.0, "layered"),
            (WS_EX_TRANSPARENT.0, "transparent"),
            (WS_EX_TOOLWINDOW.0, "tool"),
            (WS_EX_NOACTIVATE.0, "noactivate"),
        ]
        .into_iter()
        .filter(|(bit, _)| ex & bit != 0)
        .map(|(_, name)| name)
        .collect();
        let mut cloaked = 0u32;
        let cloaked = DwmGetWindowAttribute(
            other,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok_and(|()| cloaked != 0);
        format!(
            "{} rect={} ex={ex:#x}{}{}{}",
            who(other, handle),
            rect(&r),
            if flags.is_empty() { "" } else { " " },
            flags.join(","),
            if cloaked { " cloaked" } else { "" }
        )
    }
}

fn line(log: &Log, text: &str) {
    if let Ok(mut file) = log.file.lock() {
        let _ = file.write_all(format!("{text}\n").as_bytes());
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

    /// Issue #287 (second log): the scene is written when activation is lost, not when it is gained.
    #[test]
    fn the_scene_is_logged_when_activation_is_lost() {
        assert!(loses_activation(WM_ACTIVATE, WPARAM(WA_INACTIVE as usize)));
        assert!(
            loses_activation(WM_ACTIVATE, WPARAM(0x0001_0000)),
            "minimized, inactive"
        );
        assert!(!loses_activation(WM_ACTIVATE, WPARAM(WA_ACTIVE as usize)));
        assert!(!loses_activation(
            WM_ACTIVATE,
            WPARAM(WA_CLICKACTIVE as usize)
        ));
        assert!(!loses_activation(WM_NCACTIVATE, WPARAM(0)));
        let a = RECT {
            left: 0,
            top: 0,
            right: 100,
            bottom: 30,
        };
        assert!(overlaps(
            &a,
            &RECT {
                left: 50,
                top: 10,
                right: 400,
                bottom: 300
            }
        ));
        assert!(
            !overlaps(
                &a,
                &RECT {
                    left: 100,
                    top: 0,
                    right: 200,
                    bottom: 30
                }
            ),
            "touching edges"
        );
    }

    /// Issue #287: Windows 10 1809 draws without DirectComposition unless the variable says otherwise; newer builds
    /// keep it; the variable always wins.
    #[test]
    fn direct_composition_is_off_on_windows_10_1809_unless_asked_for() {
        assert!(direct_composition_disabled(None, Some(17763)), "1809");
        assert!(direct_composition_disabled(None, Some(18363)), "1909");
        assert!(!direct_composition_disabled(None, Some(19041)), "2004");
        assert!(!direct_composition_disabled(None, Some(19045)), "22H2");
        assert!(
            !direct_composition_disabled(None, Some(26100)),
            "Windows 11"
        );
        assert!(!direct_composition_disabled(None, None), "unknown build");
        assert!(!direct_composition_disabled(Some(""), Some(26100)));
        assert!(direct_composition_disabled(Some("1"), Some(26100)));
        assert!(direct_composition_disabled(Some("true"), Some(26100)));
        assert!(!direct_composition_disabled(Some("0"), Some(17763)));
        assert!(!direct_composition_disabled(Some("false"), Some(17763)));
        assert!(
            direct_composition_disabled(Some("yes"), Some(17763)),
            "unknown value: by build"
        );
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
