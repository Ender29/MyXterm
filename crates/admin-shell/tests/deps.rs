//! The dependency ban (issue #360, ADR-0015: "terminal view + ConPTY only"). The elevated program must not link
//! saved sessions, the vault, SSH, RDP, VNC, tunnels, the updater, importers, file transfer, the profile paths or any
//! network crate, on any target. `cargo tree` over every target MyXterm ships for, so a `cfg`-gated dependency can't
//! slip in on another OS. (Not `--target all`: that also counts the Linux-only dependencies of a crate this program
//! only uses on Windows and macOS.) Fails, never skips: a missing `cargo` is a failure too.

/// The targets MyXterm builds for (release workflow).
const TARGETS: &[&str] = &[
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
];

use std::process::Command;

/// MyXterm crates the administrator program must never link.
const BANNED_OURS: &[&str] = &[
    "myxterm-desktop",
    "myxterm-sessions",
    "myxterm-vault",
    "myxterm-vault-format",
    "myxterm-ssh",
    "myxterm-sshterm",
    "myxterm-rdp",
    "myxterm-vnc",
    "myxterm-rfb",
    "myxterm-remote-display",
    "myxterm-helper",
    "myxterm-tunnels",
    "myxterm-update",
    "myxterm-files",
    "myxterm-ftp",
    "myxterm-telnet",
    "myxterm-serial",
    "myxterm-comport",
    "myxterm-nettools",
    "myxterm-runon",
    "myxterm-tlstrust",
    "myxterm-sessionlog",
    "myxterm-zmodem",
    // The user profile's locations (settings, sessions, logs): nothing is read from there.
    "myxterm-paths",
    // The app's translations read the app's language setting.
    "myxterm-l10n",
];

/// Network transports, TLS and SSH stacks, credential stores (exact names).
const BANNED_THEIRS: &[&str] = &[
    "russh",
    "ssh2",
    "libssh2-sys",
    "reqwest",
    "reqwest_client",
    "ureq",
    "curl",
    "curl-sys",
    "isahc",
    "attohttpc",
    "surf",
    "h2",
    "h3",
    "quinn",
    "socket2",
    "native-tls",
    "openssl",
    "openssl-sys",
    "tungstenite",
    "async-tungstenite",
    "hickory-resolver",
    "trust-dns-resolver",
    "keyring",
    "secret-service",
];

/// Families banned by prefix.
const BANNED_PREFIXES: &[&str] = &["hyper", "rustls", "tokio-rustls", "ironrdp", "russh-"];

fn banned(name: &str) -> bool {
    BANNED_OURS.contains(&name)
        || BANNED_THEIRS.contains(&name)
        || BANNED_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// The package names in `cargo tree --prefix none` output (`name vX.Y.Z (…)`).
fn names(tree: &str) -> Vec<&str> {
    tree.lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|n| !n.is_empty())
        .collect()
}

#[test]
fn the_ban_list_catches_what_it_names() {
    let sample = "myxterm-admin-shell v0.1.0 (/x)\nmyxterm-terminal v0.1.0 (/x)\nhyper-util v0.1.0\nrustls v0.23.0\ngpui v0.2.2\n";
    let hits: Vec<&str> = names(sample).into_iter().filter(|n| banned(n)).collect();
    assert_eq!(hits, ["hyper-util", "rustls"]);
    assert!(banned("myxterm-sessions") && banned("ironrdp-connector") && banned("russh"));
    assert!(!banned("myxterm-terminal") && !banned("myxterm-elevation") && !banned("gpui"));
}

#[test]
fn the_administrator_program_links_nothing_it_must_not() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut cmd = Command::new(env!("CARGO"));
    cmd.current_dir(&root).args([
        "tree",
        "-p",
        "myxterm-admin-shell",
        "-e",
        "normal,build",
        "--locked",
        "--offline",
        "--prefix",
        "none",
    ]);
    for t in TARGETS {
        cmd.args(["--target", t]);
    }
    let out = cmd.output().expect("run cargo tree");
    assert!(
        out.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tree = String::from_utf8_lossy(&out.stdout);
    let all = names(&tree);
    assert!(
        all.contains(&"myxterm-terminal") && all.contains(&"myxterm-elevation"),
        "the tree was read: {}",
        all.len()
    );
    let mut hits: Vec<&str> = all.into_iter().filter(|n| banned(n)).collect();
    hits.sort_unstable();
    hits.dedup();
    assert!(hits.is_empty(), "myxterm-admin-shell links {hits:?}");
}
