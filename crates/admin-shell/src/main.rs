//! `myxterm-admin-shell.exe`: see the library. A thin `main` with no switches of its own.

// No console window behind the administrator window in release builds (the app's rule for myxterm.exe).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    myxterm_admin_shell::main_entry()
}
