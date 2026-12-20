//! Development preview of the administrator window's view, never shipped and never elevated: it opens the same
//! window around an ordinary shell of the developer's machine, so the view can be looked at on macOS and Linux too.
//! The shipped program (`src/main.rs`) has no way to reach this: it is a separate example binary.
//!
//! `cargo run -p myxterm-admin-shell --example preview`

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("The administrator window's view is built on Windows and macOS only.");
}

#[cfg(any(windows, target_os = "macos"))]
fn main() -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "cmd.exe".to_string()
    } else {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into())
    };
    let labels = myxterm_admin_shell::view::Labels {
        title: "PREVIEW (not elevated) · ADMIN window layout · MyXterm".into(),
        strip: format!("Preview of the administrator window: {program} · not elevated"),
        ended: "The preview shell ended.".into(),
        high_contrast: std::env::var_os("MYXTERM_PREVIEW_HC").is_some()
            || myxterm_elevation::launch::high_contrast(),
    };
    let command = myxterm_terminal::Command {
        program: Some(program),
        ..Default::default()
    };
    myxterm_admin_shell::view::run(labels, command)
}
