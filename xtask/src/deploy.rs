//! `cargo xtask deploy-local [--dest <dir>] [--no-backup]`: builds the Windows binaries (profile `fast`) and copies
//! them over a local install.
//!
//! Both builds run first and the destination is touched only after they succeed, so a failed build leaves the install
//! exactly as it was. Only the three executables are ever written: `data/`, `MyXterm.portable`, the licence files and
//! anything else beside them stay where they are (portable mode, ADR-0010). The old executables are backed up to
//! `<dest>-backup\deploy-<timestamp>\` before they are replaced.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// The everyday build profile (`[profile.fast]` in the workspace `Cargo.toml`).
const PROFILE: &str = "fast";
/// The install this command updates when `--dest` is not given.
const DEFAULT_DEST: &str = r"D:\tools\myxterm";
/// The only files this command writes into the destination.
const FILES: [&str; 3] = [
    "myxterm.exe",
    "myxterm-vnc-engine.exe",
    "myxterm-rdp-engine.exe",
];
/// How many `deploy-*` backup batches stay in `<dest>-backup`.
const BACKUPS_KEPT: usize = 3;
const BACKUP_SUFFIX: &str = "-backup";
const BATCH_PREFIX: &str = "deploy-";

/// The two builds, in this order, run from the repository root. stdout/stderr are inherited so the output looks like
/// a plain `cargo build`; the RDP engine has its own workspace and shares `target/`.
const BUILD_STEPS: [&[&str]; 2] = [
    &[
        "build",
        "--profile",
        PROFILE,
        "-p",
        "myxterm-desktop",
        "-p",
        "myxterm-vnc-engine",
        "--locked",
    ],
    &[
        "build",
        "--profile",
        PROFILE,
        "--manifest-path",
        "engines/rdp-engine/Cargo.toml",
        "--target-dir",
        "target",
        "--locked",
    ],
];

pub fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    let options = Options::parse(args)?;
    let dest = destination(options.dest.as_deref())?;
    check_destination(&dest)?;
    build(root)?;
    let sources: Vec<PathBuf> = FILES
        .iter()
        .map(|name| root.join("target").join(PROFILE).join(name))
        .collect();
    for source in &sources {
        if !source.is_file() {
            return Err(format!(
                "{} was not built; nothing was copied",
                source.display()
            ));
        }
    }
    ensure_destination(&dest)?;
    let in_use: Vec<&str> = FILES
        .iter()
        .copied()
        .filter(|name| is_in_use(&dest.join(name)))
        .collect();
    if !in_use.is_empty() {
        return Err(format!(
            "{} 被占用：请关闭正在运行的 MyXterm / RDP / VNC 程序后重试",
            in_use.join(", ")
        ));
    }
    let batch = if options.no_backup {
        None
    } else {
        Some(backup(&dest)?)
    };
    let replaced = replace(&dest, &sources)?;
    // The backup batch (if any) holds the previous executables, so the moved-aside copies are no longer needed.
    for done in &replaced {
        if let Some(previous) = &done.previous {
            let _ = fs::remove_file(previous);
        }
    }
    Ok(report(&dest, batch.as_deref()))
}

// ---------------------------------------------------------------- arguments and destination

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    dest: Option<PathBuf>,
    no_backup: bool,
}

impl Options {
    fn parse(args: &[&str]) -> Result<Self, String> {
        let mut options = Options::default();
        let mut rest = args.iter().copied();
        while let Some(arg) = rest.next() {
            match arg {
                "--dest" => {
                    let value = rest
                        .next()
                        .ok_or_else(|| "--dest needs a directory".to_string())?;
                    options.dest = Some(PathBuf::from(value));
                }
                "--no-backup" => options.no_backup = true,
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        Ok(options)
    }
}

/// `--dest`, else the default install on Windows. The default is a Windows path, so demanding `--dest` elsewhere keeps
/// the command honest instead of writing into a folder that does not mean anything there.
fn destination(dest: Option<&Path>) -> Result<PathBuf, String> {
    match dest {
        Some(dest) => Ok(dest.to_path_buf()),
        None if cfg!(windows) => Ok(PathBuf::from(DEFAULT_DEST)),
        None => Err(format!(
            "no --dest: the default {DEFAULT_DEST} is a Windows path"
        )),
    }
}

/// `true` for `D:\`, `\\server\share` and `/`: a destination is the MyXterm folder, never a whole drive.
fn is_disk_root(path: &Path) -> bool {
    let mut components = path.components().peekable();
    if let Some(Component::Prefix(_)) = components.peek() {
        components.next();
    }
    matches!(components.next(), Some(Component::RootDir)) && components.next().is_none()
}

/// Refuses a file and a drive root before anything is built. A missing destination is fine: it is created once the
/// build has produced the executables, so a failed build leaves no new folder behind.
fn check_destination(dest: &Path) -> Result<(), String> {
    if is_disk_root(dest) {
        return Err(format!(
            "{} is a drive root: pass the MyXterm folder, not the whole drive",
            dest.display()
        ));
    }
    match fs::metadata(dest) {
        Ok(meta) if !meta.is_dir() => Err(format!("{} is a file, not a directory", dest.display())),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", dest.display())),
    }
}

/// Creating a folder for the three executables is a deploy; deleting or clearing one never is.
fn ensure_destination(dest: &Path) -> Result<(), String> {
    if dest.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dest).map_err(|e| format!("create {}: {e}", dest.display()))
}

// ---------------------------------------------------------------- build

fn build(root: &Path) -> Result<(), String> {
    for args in BUILD_STEPS {
        let status = Command::new("cargo")
            .args(args)
            .current_dir(root)
            .status()
            .map_err(|e| format!("cargo: {e}"))?;
        if !status.success() {
            return Err(format!(
                "cargo {} failed; nothing was copied",
                args.join(" ")
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- replacing the executables

/// A running program keeps its executable open without sharing write, so Windows refuses the write-open below. The
/// process is never killed: the user closes the program and runs the command again. On other systems this check does
/// not fire (the deploy targets a Windows install).
fn is_in_use(path: &Path) -> bool {
    match fs::OpenOptions::new().write(true).open(path) {
        Ok(_) => false,
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

struct Replaced {
    target: PathBuf,
    /// The executable that was there before, moved aside; `None` when the destination had no such file.
    previous: Option<PathBuf>,
}

/// Copies every executable into place. Each file is written to a temporary file in the destination folder and renamed
/// over the old one, so a reader never sees half an executable. If a later file fails, the earlier ones are put back:
/// the old files are never lost.
fn replace(dest: &Path, sources: &[PathBuf]) -> Result<Vec<Replaced>, String> {
    let pid = std::process::id();
    let mut done: Vec<Replaced> = Vec::new();
    for (name, source) in FILES.iter().copied().zip(sources) {
        let target = dest.join(name);
        let temp = dest.join(format!(".{name}.new-{pid}"));
        let old = dest.join(format!(".{name}.old-{pid}"));
        match replace_one(source, &target, &temp, &old) {
            Ok(previous) => done.push(Replaced { target, previous }),
            Err(e) => {
                rollback(&done);
                return Err(format!("{e}; the previous files were kept"));
            }
        }
    }
    Ok(done)
}

fn replace_one(
    source: &Path,
    target: &Path,
    temp: &Path,
    old: &Path,
) -> Result<Option<PathBuf>, String> {
    if let Err(e) = fs::copy(source, temp) {
        let _ = fs::remove_file(temp);
        return Err(format!(
            "copy {} to {}: {e}",
            source.display(),
            temp.display()
        ));
    }
    let previous = if target.exists() {
        if let Err(e) = fs::rename(target, old) {
            let _ = fs::remove_file(temp);
            return Err(format!("move {} aside: {e}", target.display()));
        }
        Some(old.to_path_buf())
    } else {
        None
    };
    if let Err(e) = fs::rename(temp, target) {
        if let Some(previous) = &previous {
            let _ = fs::rename(previous, target);
        }
        let _ = fs::remove_file(temp);
        return Err(format!("rename {} into place: {e}", target.display()));
    }
    Ok(previous)
}

fn rollback(replaced: &[Replaced]) {
    for done in replaced.iter().rev() {
        let _ = fs::remove_file(&done.target);
        if let Some(previous) = &done.previous {
            let _ = fs::rename(previous, &done.target);
        }
    }
}

// ---------------------------------------------------------------- backup

/// Copies the executables that are about to be replaced to `<dest>-backup\deploy-<local timestamp>\`, then drops all but
/// the newest `BACKUPS_KEPT` batches.
fn backup(dest: &Path) -> Result<PathBuf, String> {
    let root = backup_root(dest);
    let batch = root.join(format!("{BATCH_PREFIX}{}", local_timestamp()));
    fs::create_dir_all(&batch).map_err(|e| format!("create {}: {e}", batch.display()))?;
    for name in FILES {
        let from = dest.join(name);
        if from.exists() {
            fs::copy(&from, batch.join(name))
                .map_err(|e| format!("back up {}: {e}", from.display()))?;
        }
    }
    prune(&root, &batch);
    Ok(batch)
}

/// `<dest>-backup`, next to the install (also for a `--dest` with a trailing separator).
fn backup_root(dest: &Path) -> PathBuf {
    let text = dest.to_string_lossy();
    PathBuf::from(format!(
        "{}{BACKUP_SUFFIX}",
        text.trim_end_matches(['\\', '/'])
    ))
}

fn is_batch_name(name: &str) -> bool {
    name.len() > BATCH_PREFIX.len() && name.starts_with(BATCH_PREFIX)
}

/// The `deploy-*` batches older than the newest `BACKUPS_KEPT`, oldest first. Names carry a timestamp, so plain
/// sorting is age order.
fn batches_to_prune(names: &[String]) -> Vec<String> {
    let mut batches: Vec<&String> = names.iter().filter(|name| is_batch_name(name)).collect();
    batches.sort();
    let excess = batches.len().saturating_sub(BACKUPS_KEPT);
    batches.into_iter().take(excess).cloned().collect()
}

/// Deletes the excess batches, but only those this command made: a folder holding anything besides the three
/// executables is left alone.
fn prune(root: &Path, keep: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir())
            && let Some(name) = entry.file_name().to_str()
        {
            names.push(name.to_string());
        }
    }
    for name in batches_to_prune(&names) {
        let batch = root.join(&name);
        if batch != keep && holds_only_executables(&batch) {
            let _ = fs::remove_dir_all(&batch);
        }
    }
}

fn holds_only_executables(batch: &Path) -> bool {
    let Ok(entries) = fs::read_dir(batch) else {
        return false;
    };
    entries.flatten().all(|entry| {
        entry.file_type().is_ok_and(|kind| kind.is_file())
            && entry
                .file_name()
                .to_str()
                .is_some_and(|name| FILES.contains(&name))
    })
}

/// `YYYYMMDD-HHMMSS` in local time. There is no time crate here, so ask the system; a machine where that fails still
/// gets a unique, sortable name from the epoch seconds.
fn local_timestamp() -> String {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-Date -Format yyyyMMdd-HHmmss",
        ])
        .output();
    if let Ok(output) = output
        && output.status.success()
    {
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !text.is_empty() {
            return text;
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs:010}")
}

// ---------------------------------------------------------------- report

fn report(dest: &Path, batch: Option<&Path>) -> String {
    let mut message = format!("built profile {PROFILE} and copied into {}", dest.display());
    for name in FILES {
        let path = dest.join(name);
        let size = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
        message.push_str(&format!("\n  {} ({})", path.display(), size_text(size)));
    }
    match batch {
        Some(batch) => message.push_str(&format!(
            "\nreplaced executables backed up to {}",
            batch.display()
        )),
        None => message.push_str("\nno backup (--no-backup)"),
    }
    message
        .push_str("\nthe data directory, MyXterm.portable and the licence files were not touched");
    message
}

fn size_text(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drive_root_is_never_a_destination() {
        for root in [r"D:\", "/", r"\\server\share", r"C:/"] {
            assert!(is_disk_root(Path::new(root)), "{root} should be a root");
        }
        for folder in [r"D:\tools\myxterm", "/opt/myxterm", r"tools\myxterm", "."] {
            assert!(!is_disk_root(Path::new(folder)), "{folder} is a folder");
        }
    }

    #[test]
    fn only_the_three_newest_backup_batches_are_pruned() {
        let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let five = names(&[
            "deploy-20260105-101500",
            "deploy-20260103-101500",
            "deploy-20260104-101500",
            "deploy-20260101-101500",
            "deploy-20260102-101500",
        ]);
        assert_eq!(
            batches_to_prune(&five),
            vec!["deploy-20260101-101500", "deploy-20260102-101500"]
        );
        assert_eq!(
            batches_to_prune(&names(&[
                "deploy-20260101-101500",
                "deploy-20260102-101500",
                "deploy-20260103-101500",
            ])),
            Vec::<String>::new()
        );
        // Nothing this command did not create, and no other name, is ever a candidate.
        assert_eq!(
            batches_to_prune(&names(&[
                "deploy-20260101-101500",
                "old-backup",
                "data",
                "deploy-"
            ])),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_copy_list_is_exactly_the_three_windows_executables() {
        assert_eq!(
            FILES,
            [
                "myxterm.exe",
                "myxterm-vnc-engine.exe",
                "myxterm-rdp-engine.exe"
            ]
        );
        for name in FILES {
            assert!(name.ends_with(".exe"), "{name}");
            assert!(
                !name.contains(['\\', '/']) && !name.contains(".."),
                "{name} must be a plain file name inside the destination"
            );
        }
    }
}
