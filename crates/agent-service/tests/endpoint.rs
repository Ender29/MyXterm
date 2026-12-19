//! The stdio bridge of crates/mcp against the real endpoint and service (macOS and Linux): handshake, pairing, version
//! skew, and a tool call end to end over the Unix socket.
#![cfg(unix)]

use myxterm_agent_policy::EnvClass;
use myxterm_agent_policy::audit::{AuditLog, AuditWriter, Retention};
use myxterm_agent_policy::grants::{
    AgentPin, Capability, Grant, Grants, HopPin, LabelPin, LegacyPin, MethodsPin, ProfilePin, Scope,
};
use myxterm_agent_service::connect::NoSecrets;
use myxterm_agent_service::server::serve;
use myxterm_agent_service::{Config, Event, LiveProfile, Profiles, Service};
use myxterm_mcp::bridge::Bridge;
use myxterm_mcp::tools::ToolCall;
use myxterm_mcp::unix::UnixConnector;
use myxterm_mcp::wire::{self, ErrorCode, IPC_VERSION, Status, ToApp, ToBridge};
use serde_json::Value;
use std::io::Write;
use std::sync::{Arc, Mutex};

fn pin() -> ProfilePin {
    ProfilePin {
        profile_id: "p1".into(),
        name: "lab-web".into(),
        class: "LAB".into(),
        label: LabelPin {
            tag: Some("lab".into()),
            production_like: false,
            lab_class: true,
        },
        engine: "builtin".into(),
        target: HopPin {
            host: "192.0.2.10".into(),
            port: 22,
            user: "ops".into(),
            credential: None,
            identity_files: vec![],
            default_identities: false,
            identity_fingerprints: vec![],
            methods: MethodsPin {
                agent: true,
                ..MethodsPin::default()
            },
            legacy: LegacyPin::default(),
            host_key:
                "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl"
                    .into(),
        },
        jumps: vec![],
        proxy: None,
        proxy_command: vec![],
        agent: AgentPin::Disabled,
    }
}

struct One;
impl Profiles for One {
    fn live(&self, id: &str) -> Option<LiveProfile> {
        let mut p = pin();
        p.target.host_key.clear();
        (id == "p1").then_some(LiveProfile {
            pin: p,
            class: EnvClass::Lab,
            folder: vec!["lab".into()],
        })
    }
}

#[derive(Clone, Default)]
struct Out(Arc<Mutex<Vec<u8>>>);
impl Write for Out {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn meta(v: &Value) -> Value {
    serde_json::from_str(v["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

fn grant() -> Grant {
    let now = jiff::Timestamp::now();
    Grant {
        id: "g1".into(),
        client: "opencode-7f3a".into(),
        created: now.to_string(),
        expires: (now + jiff::SignedDuration::from_hours(1)).to_string(),
        scope: Scope::Profile,
        capabilities: vec![Capability::Exec],
        show_addresses: false,
        max_output_bytes: None,
        timeout_s: None,
        profiles: vec![pin()],
    }
}

fn service(dir: &std::path::Path, events: Arc<Mutex<Vec<Event>>>) -> Arc<Service> {
    let service = Arc::new(Service::new(
        Config {
            known_hosts: vec![],
        },
        Grants::new(vec![grant()]).unwrap(),
        Arc::new(One),
        Arc::new(NoSecrets),
        AuditWriter::spawn(AuditLog::open(&dir.join("agents"), Retention::default()).unwrap())
            .unwrap(),
        move |e| events.lock().unwrap().push(e),
        tokio::runtime::Handle::current(),
    ));
    service.allow_this_run();
    service.pair_client("opencode-7f3a");
    service
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bridge_reaches_the_service_over_the_socket() {
    let dir = tempfile::tempdir().unwrap();
    let service = service(dir.path(), Arc::default());
    let socket = dir.path().join("run").join("a.sock");
    let _server = serve(
        service.clone(),
        socket.clone(),
        tokio::runtime::Handle::current(),
    )
    .unwrap();

    // stdin stays open until both answers are out (a client that ends stdin is gone, and so are its answers).
    let run_bridge = |client: &'static str| {
        let socket = socket.clone();
        tokio::task::spawn_blocking(move || {
            let (mut feed, stdin) = std::os::unix::net::UnixStream::pair().unwrap();
            let out = Out::default();
            let out2 = out.clone();
            let t = std::thread::spawn(move || {
                Bridge::new(client.into(), UnixConnector::new(socket), None)
                    .run(std::io::BufReader::new(stdin), Box::new(out2))
                    .unwrap();
            });
            feed.write_all(concat!(
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
                "\n",
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_profiles","arguments":{}}}"#,
                "\n"
            ).as_bytes())
            .unwrap();
            let lines = || {
                let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
                text.lines()
                    .map(|l| serde_json::from_str::<Value>(l).unwrap())
                    .collect::<Vec<_>>()
            };
            for _ in 0..500 {
                if lines().len() >= 2 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            drop(feed);
            t.join().unwrap();
            lines()
        })
    };
    let lines = run_bridge("opencode-7f3a").await.unwrap();
    let m = meta(&lines[1]);
    assert_eq!(m["status"], "ok", "{m}");
    assert_eq!(m["profiles"][0]["profile_id"], "p1");
    assert_eq!(m["profiles"][0]["environment"], "LAB");
    assert!(
        m["profiles"][0].get("address").is_none(),
        "addresses hidden by default"
    );

    let lines = run_bridge("claude-code-91c0").await.unwrap();
    assert_eq!(meta(&lines[1])["error"], "unknown_client");

    // A newer bridge gets a typed refusal before anything else.
    let mut s = std::os::unix::net::UnixStream::connect(&socket).unwrap();
    wire::write_frame(
        &mut s,
        &serde_json::json!({"type": "hello", "ipc_version": 99, "client_id": "opencode-7f3a", "nonce_b": "00"}),
    )
    .unwrap();
    let body = wire::read_frame(&mut s, wire::PRE_AUTH_MAX)
        .unwrap()
        .unwrap();
    assert_eq!(
        wire::parse::<ToBridge>(&body).unwrap(),
        ToBridge::Refused {
            code: ErrorCode::AppRestartNeeded
        }
    );
}

fn read(s: &mut std::os::unix::net::UnixStream) -> ToBridge {
    let body = wire::read_frame(s, wire::FRAME_MAX).unwrap().unwrap();
    wire::parse::<ToBridge>(&body).unwrap()
}

/// The agent cancels its `run_command` call before it got a request id: the card goes (review M5), and the call is
/// answered once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_mcp_cancel_of_a_waiting_run_command_withdraws_its_card() {
    let dir = tempfile::tempdir().unwrap();
    let events: Arc<Mutex<Vec<Event>>> = Arc::default();
    let service = service(dir.path(), events.clone());
    let socket = dir.path().join("run").join("a.sock");
    let _server = serve(service, socket.clone(), tokio::runtime::Handle::current()).unwrap();
    let ev = events.clone();
    tokio::task::spawn_blocking(move || {
        let mut s = std::os::unix::net::UnixStream::connect(&socket).unwrap();
        wire::write_frame(
            &mut s,
            &ToApp::Hello {
                ipc_version: IPC_VERSION,
                client_id: "opencode-7f3a".into(),
                nonce_b: "ab".repeat(32),
            },
        )
        .unwrap();
        assert!(matches!(read(&mut s), ToBridge::Challenge { .. }));
        wire::write_frame(&mut s, &ToApp::Proof { proof: None }).unwrap();
        assert_eq!(read(&mut s), ToBridge::Welcome);
        wire::write_frame(
            &mut s,
            &ToApp::Call {
                call: 7,
                request: ToolCall::RunCommand {
                    profile_id: "p1".into(),
                    command: "uptime".into(),
                    timeout_s: 10,
                    max_output_bytes: 32 * 1024,
                    wait_s: 30,
                    reason: None,
                },
                progress: false,
            },
        )
        .unwrap();
        let card = (0..500)
            .find_map(|_| {
                let found = ev.lock().unwrap().iter().find_map(|e| match e {
                    Event::Approval(c) => Some(c.request_id.clone()),
                    _ => None,
                });
                if found.is_none() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                found
            })
            .expect("a card");
        wire::write_frame(&mut s, &ToApp::Cancel { call: 7 }).unwrap();
        match read(&mut s) {
            ToBridge::Result { call, result } => {
                assert_eq!(call, 7);
                assert_eq!(result.status, Status::Cancelled);
            }
            other => panic!("{other:?}"),
        }
        let ended = (0..200).any(|_| {
            let hit =
                ev.lock().unwrap().iter().any(
                    |e| matches!(e, Event::RequestEnded { request_id } if *request_id == card),
                );
            if !hit {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            hit
        });
        assert!(ended, "the card was withdrawn");
        // No second answer for call 7.
        s.set_read_timeout(Some(std::time::Duration::from_millis(500)))
            .unwrap();
        assert!(wire::read_frame(&mut s, wire::FRAME_MAX).is_err());
    })
    .await
    .unwrap();
}
