//! `myxterm mcp --client <id>` (MCP-001): the stdio bridge for AI agents. Runs before any window, GPU, logging or
//! update code; stdout carries MCP messages only. Built only with the `agents` cargo feature (review R2-M11).

use std::io::Write;

const USAGE: &str = "usage: myxterm mcp --client <client-id>";

/// The exit code. Messages go to stderr; stdout belongs to the protocol.
pub fn main(args: &[String]) -> i32 {
    let client = match args {
        [flag, id] if flag == "--client" => id.clone(),
        _ => {
            let _ = writeln!(std::io::stderr(), "{USAGE}");
            return 2;
        }
    };
    if !myxterm_agent_policy::grants::valid_client_id(&client) {
        let _ = writeln!(
            std::io::stderr(),
            "myxterm mcp: invalid client id (3 to 48 lowercase letters, digits and dashes)"
        );
        return 2;
    }
    let stdin = std::io::stdin().lock();
    let stdout: Box<dyn Write + Send> = Box::new(std::io::stdout());
    let result = run(client, stdin, stdout);
    match result {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "myxterm mcp: {e}");
            1
        }
    }
}

#[cfg(unix)]
fn run(
    client: String,
    stdin: std::io::StdinLock<'static>,
    stdout: Box<dyn Write + Send>,
) -> std::io::Result<()> {
    use myxterm_mcp::bridge::{Bridge, Unavailable};
    use myxterm_mcp::unix::UnixConnector;
    let socket =
        myxterm_paths::config_dir().and_then(|d| myxterm_mcp::endpoint::default_socket_path(&d));
    match socket {
        Some(path) => Bridge::new(client, UnixConnector::new(path), None)
            .with_server_version(crate::about::version())
            .run(stdin, stdout),
        None => Bridge::new(client, Unavailable, None)
            .with_server_version(crate::about::version())
            .run(stdin, stdout),
    }
}

#[cfg(not(unix))]
fn run(
    client: String,
    stdin: std::io::StdinLock<'static>,
    stdout: Box<dyn Write + Send>,
) -> std::io::Result<()> {
    // The Windows named-pipe endpoint and its handshake token come with prototype 5 (ADR-0016).
    myxterm_mcp::bridge::Bridge::new(client, myxterm_mcp::bridge::Unavailable, None)
        .with_server_version(crate::about::version())
        .run(stdin, stdout)
}
