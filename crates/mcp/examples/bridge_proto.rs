//! Prototype 1 (ADR-0016): the bridge with a stub app, to check real MCP clients against it.
//!
//! `bridge_proto <socket>`: runs the bridge on stdio, connecting to `<socket>` (none there: `app_not_running`).
//! `bridge_proto --stub-app <socket>`: a stub app on `<socket>` that answers every call with `pending_approval`
//! and every `command_status` with a completed `uptime`-like result. No hosts are contacted.

#[cfg(unix)]
mod unix_only {
    use myxterm_mcp::bridge::Bridge;
    use myxterm_mcp::tools::ToolCall;
    use myxterm_mcp::unix::UnixConnector;
    use myxterm_mcp::wire::{self, Status, StreamOut, ToApp, ToBridge, ToolResult};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;

    pub fn main() -> std::io::Result<()> {
        let args: Vec<String> = std::env::args().collect();
        if args.len() == 3 && args[1] == "--stub-app" {
            return stub_app(PathBuf::from(&args[2]));
        }
        let socket = PathBuf::from(args.get(1).expect("usage: bridge_proto <socket>"));
        let stdin = std::io::stdin().lock();
        Bridge::new("proto-0001".into(), UnixConnector::new(socket), None)
            .run(stdin, Box::new(std::io::stdout()))
    }

    fn stub_app(path: PathBuf) -> std::io::Result<()> {
        let dir = path.parent().expect("socket in a folder");
        myxterm_mcp::endpoint::ensure_control_dir(dir, myxterm_mcp::endpoint::current_uid())
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let _ = std::fs::remove_file(&path);
        let l = UnixListener::bind(&path)?;
        for s in l.incoming() {
            let mut s = s?;
            std::thread::spawn(move || {
                let _ = wire::read_frame(&mut s, wire::PRE_AUTH_MAX);
                let _ = wire::write_frame(
                    &mut s,
                    &ToBridge::Challenge {
                        nonce_s: hex::encode([0u8; 32]),
                        proof: None,
                    },
                );
                let _ = wire::read_frame(&mut s, wire::PRE_AUTH_MAX);
                let _ = wire::write_frame(&mut s, &ToBridge::Welcome);
                while let Ok(Some(b)) = wire::read_frame(&mut s, wire::FRAME_MAX) {
                    let Ok(ToApp::Call { call, request, .. }) = wire::parse::<ToApp>(&b) else {
                        continue;
                    };
                    let mut r = match request {
                        ToolCall::RunCommand { .. } => {
                            let mut r = ToolResult::status(Status::PendingApproval);
                            r.request_id = Some("r-1".into());
                            r
                        }
                        ToolCall::CommandStatus { .. } => {
                            let mut r = ToolResult::status(Status::Completed);
                            r.request_id = Some("r-1".into());
                            r.exit_code = Some(0);
                            r.stdout = Some(StreamOut {
                                head: " 10:00  up 1 day,  2 users,  load averages: 0.1 0.1 0.1\n"
                                    .into(),
                                total_bytes: 58,
                                ..StreamOut::default()
                            });
                            r.stderr = Some(StreamOut::default());
                            r
                        }
                        _ => {
                            let mut r = ToolResult::status(Status::Ok);
                            r.profiles = Some(Vec::new());
                            r
                        }
                    };
                    r.audit_seq = Some(call);
                    let _ = wire::write_frame(
                        &mut s,
                        &ToBridge::Result {
                            call,
                            result: Box::new(r),
                        },
                    );
                }
            });
        }
        Ok(())
    }
}

#[cfg(unix)]
fn main() -> std::io::Result<()> {
    unix_only::main()
}

#[cfg(not(unix))]
fn main() {
    eprintln!("bridge_proto: the Windows pipe prototype comes with step 2");
}
