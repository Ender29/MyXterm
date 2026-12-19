//! Issue #341: a session log of a PTY session (the path the system-OpenSSH engine takes: `ssh` runs on the pane's PTY;
//! the built-in engine is a stream session instead) holds everything the pane receives, not only the first output.
//! The log is wired exactly as the app's `TerminalView::start_logging` wires it: the logger's tap as the session's
//! output sink, the pane's width set before the first chunk. The child behaves like an interactive `ssh`: it waits a
//! moment (connecting), puts its terminal in raw mode, prints a login banner and `Last login:`, a coloured prompt with
//! a title sequence, echoes a typed command and its output, then a few hundred lines in several bursts.

#![cfg(unix)]

use myxterm_sessionlog::{Config, Event, Format, IfExists, Names, Timestamps};
use myxterm_terminal::{Command, Notice, Palette, Session, Size};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const PROMPT: &str =
    r"printf '\033]0;user@mint: ~\007\033[01;32muser@mint\033[00m:\033[01;34m~\033[00m$ '";

fn script() -> String {
    [
        "sleep 0.5",
        "stty raw -echo",
        r"printf 'Welcome to Linux Mint 22 (GNU/Linux x86_64)\r\n\r\nLast login: Thu Dec 18 10:00:00 2026 from client\r\n'",
        PROMPT,
        // Reads the typed `whoami` and its Enter (raw mode: no line discipline, like ssh's own terminal).
        "dd bs=1 count=7 >/dev/null 2>&1",
        r"printf 'whoami\r\nuser\r\n'",
        PROMPT,
        "sleep 0.3",
        r"printf 'ls -l\r\n'",
        r"i=1; while [ $i -le 300 ]; do printf 'line %s of the listing\r\n' $i; if [ $((i % 75)) -eq 0 ]; then sleep 0.2; fi; i=$((i+1)); done",
        r"printf 'logout\r\nConnection to mint closed.\r\n'",
        "stty sane",
    ]
    .join("; ")
}

fn screen_has(s: &Session, needle: &str) -> bool {
    s.snapshot(&Palette::default())
        .lines
        .iter()
        .any(|l| l.text.contains(needle))
}

#[test]
fn a_pty_session_log_keeps_everything_after_the_banner() {
    let dir = tempfile::tempdir().expect("tempdir");
    // A log folder that doesn't exist yet, two levels deep: the logger creates it.
    let root = dir.path().join("config").join("myxterm").join("logs");
    let (events_tx, events) = mpsc::channel();
    let events_tx = std::sync::Mutex::new(events_tx);
    let logger = myxterm_sessionlog::start(
        Config {
            root: root.clone(),
            template: myxterm_sessionlog::DEFAULT_TEMPLATE.into(),
            format: Format::Plain,
            timestamps: Timestamps::Off,
            rotate_bytes: None,
            input_lock: None,
            if_exists: IfExists::New,
            header: true,
            resume: None,
        },
        Names {
            folder: String::new(),
            host: "mint".into(),
            user: "user".into(),
            session: "mint".into(),
            port: "22".into(),
        },
        move |e| {
            let _ = events_tx.lock().map(|t| t.send(e));
        },
    )
    .expect("start");

    let (exit_tx, exited) = mpsc::channel();
    let exit_tx = std::sync::Mutex::new(exit_tx);
    let size = Size {
        cols: 100,
        rows: 30,
        cell_width: 8,
        cell_height: 16,
    };
    let cmd = Command {
        program: Some("/bin/sh".into()),
        args: vec!["-c".into(), script()],
        ..Default::default()
    };
    let s = Session::spawn(&cmd, size, move |n| {
        if matches!(n, Notice::Exited) {
            let _ = exit_tx.lock().map(|t| t.send(()));
        }
    })
    .expect("spawn");
    logger.set_columns(s.size().cols);
    let mut tap = logger.tap();
    s.set_output_sink(Some(Box::new(move |b: &[u8]| tap.observe(b))))
        .expect("PTY output can be observed on Unix");

    let deadline = Instant::now() + Duration::from_secs(20);
    while !screen_has(&s, "Last login") {
        assert!(Instant::now() < deadline, "no banner on the screen");
        std::thread::sleep(Duration::from_millis(20));
    }
    s.write(b"whoami\r".to_vec());
    exited
        .recv_timeout(Duration::from_secs(30))
        .expect("the child ended");
    assert!(screen_has(&s, "Connection to mint closed."));
    s.set_output_sink(None).expect("remove");
    assert!(logger.close(Duration::from_secs(10)), "the log was written");

    let mut path = None;
    while let Ok(e) = events.try_recv() {
        match e {
            Event::Opened { path: p } => path = Some(p),
            Event::Failed(f) => panic!("logging failed: {f}"),
            _ => {}
        }
    }
    let path = path.expect("the log was opened");
    assert!(path.starts_with(&root), "{path:?} is in the log folder");
    let text = std::fs::read_to_string(&path).expect("read the log");
    let lines: Vec<&str> = text.lines().collect();
    let has = |want: &str| lines.contains(&want);
    assert!(lines[0].starts_with("=== MyXterm log · "), "{text}");
    assert!(has("Welcome to Linux Mint 22 (GNU/Linux x86_64)"), "{text}");
    assert!(
        has("Last login: Thu Dec 18 10:00:00 2026 from client"),
        "{text}"
    );
    assert!(
        has("user@mint:~$ whoami"),
        "the typed command's line: {text}"
    );
    assert!(has("user"), "the command's output: {text}");
    assert!(has("user@mint:~$ ls -l"), "{text}");
    for i in 1..=300 {
        assert!(has(&format!("line {i} of the listing")), "line {i}: {text}");
    }
    assert!(has("logout") && has("Connection to mint closed."), "{text}");
    assert!(
        lines
            .last()
            .is_some_and(|l| l.starts_with("=== MyXterm log · ended ")),
        "{text}"
    );
}
