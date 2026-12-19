//! A tab's own port forwards (issue #335, phase 1): started on the tab's connection right after the shell opens,
//! never blocking it, and stopped with the connection. A rule that fails is a pane note and a state in the tab menu;
//! it never ends the terminal and is not retried by itself (a reconnect starts the rules again).

use crate::broker::{NoteLevel, UiBroker};
use myxterm_ssh::{Connection, DynamicForward, LocalForward, RemoteForward};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

/// Most concurrent connections one forward carries.
pub const MAX_CONNECTIONS: usize = 64;

/// A forward's direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleKind {
    Local,
    Remote,
    Dynamic,
}

/// One forward to run, already checked by the app (bind is `localhost` or an IP literal; a bind that isn't loopback
/// was allowed by the user on this machine).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForwardRule {
    pub kind: RuleKind,
    pub bind: String,
    pub port: u16,
    pub to_host: String,
    pub to_port: u16,
    /// What the tab menu and notes call it: `L 8080 → db:5432`.
    pub label: String,
}

impl ForwardRule {
    /// Listens where others can reach it (not loopback).
    pub fn network(&self) -> bool {
        !(self.bind.eq_ignore_ascii_case("localhost")
            || self.bind.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()))
    }

    /// The local listen address (local and dynamic forwards).
    fn local_addr(&self) -> Result<SocketAddr, String> {
        let ip = if self.bind.eq_ignore_ascii_case("localhost") {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        } else {
            self.bind
                .parse::<IpAddr>()
                .map_err(|_| format!("`{}` isn't an IP address", self.bind))?
        };
        Ok(SocketAddr::new(ip, self.port))
    }
}

/// Where a forward is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForwardState {
    Starting,
    /// Up: where it listens (`127.0.0.1:8080`, or `server port 9000` for a remote forward).
    Listening(String),
    Failed(String),
}

/// A forward and its state, as the tab shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardStatus {
    pub rule: ForwardRule,
    pub state: ForwardState,
}

impl ForwardStatus {
    /// A network listener that is up (the identity strip's LAN mark).
    pub fn lan(&self) -> bool {
        self.rule.network() && matches!(self.state, ForwardState::Listening(_))
    }
}

/// Starts `rules` on `conn` in the background and keeps them until the connection ends or `until` resolves (the
/// owner tab's link ended: its tab closed or its shell ended), whichever comes first. A connection shared with a
/// duplicated tab (SESS-106) can outlive the owner tab; its listeners never do. Reports every state change through
/// the broker.
pub(crate) fn start(
    conn: &Arc<Connection>,
    rules: Vec<ForwardRule>,
    broker: Arc<UiBroker>,
    rt: &tokio::runtime::Handle,
    until: impl std::future::Future<Output = ()> + Send + 'static,
) {
    if rules.is_empty() {
        return;
    }
    let conn = conn.clone();
    let closed = conn.closed();
    rt.spawn(async move {
        let mut status: Vec<ForwardStatus> = rules
            .iter()
            .map(|r| ForwardStatus {
                rule: r.clone(),
                state: ForwardState::Starting,
            })
            .collect();
        broker.forwards(status.clone());
        let mut held: Vec<Box<dyn Send>> = Vec::new();
        for (i, r) in rules.iter().enumerate() {
            let state = match run(&conn, r).await {
                Ok((at, handle)) => {
                    held.push(handle);
                    ForwardState::Listening(at)
                }
                Err(e) => {
                    broker.note(
                        NoteLevel::Warn,
                        format!(
                            "Forward {} didn't start: {e}. The terminal is unaffected; reconnect the tab to try again.",
                            r.label
                        ),
                    );
                    ForwardState::Failed(e)
                }
            };
            status[i].state = state;
            broker.forwards(status.clone());
        }
        // Only the handles keep the forwards; the tabs' controls own the connection.
        drop(conn);
        tokio::select! {
            _ = closed => {}
            () = until => {}
        }
        drop(held);
    });
}

async fn run(conn: &Connection, r: &ForwardRule) -> Result<(String, Box<dyn Send>), String> {
    match r.kind {
        RuleKind::Local => {
            let mut spec = LocalForward::new(r.to_host.clone(), r.to_port);
            spec.bind = r.local_addr()?;
            spec.allow_non_loopback = r.network();
            spec.max_connections = MAX_CONNECTIONS;
            let h = conn.forward_local(spec).await.map_err(|e| e.to_string())?;
            Ok((h.local_addr().to_string(), Box::new(h)))
        }
        RuleKind::Dynamic => {
            let spec = DynamicForward {
                bind: r.local_addr()?,
                allow_non_loopback: r.network(),
                max_connections: MAX_CONNECTIONS,
            };
            let h = conn
                .forward_dynamic(spec)
                .await
                .map_err(|e| e.to_string())?;
            Ok((format!("{} (SOCKS)", h.local_addr()), Box::new(h)))
        }
        RuleKind::Remote => {
            let spec = RemoteForward {
                bind: r.bind.clone(),
                port: r.port,
                to_host: r.to_host.clone(),
                to_port: r.to_port,
                max_connections: MAX_CONNECTIONS,
            };
            let h = conn.forward_remote(spec).await.map_err(|e| e.to_string())?;
            Ok((format!("server {}:{}", r.bind, h.port()), Box::new(h)))
        }
    }
}
