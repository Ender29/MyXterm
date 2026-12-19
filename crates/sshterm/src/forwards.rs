//! A tab's own port forwards (issue #335): started on the tab's connection right after the shell opens, never
//! blocking it, and stopped with the connection. A rule that fails is a pane note and a state in the tab menu; it
//! never ends the terminal and is not retried by itself.
//!
//! Each tab's forwards are run by one manager task (Fable review of the forward controls, M1–M7, M10): it holds a
//! `Weak<Connection>` (an idle manager never keeps a transport up), takes commands from a bounded channel one at a
//! time, names each forward by an id within one connection generation, and publishes a final status when it ends.
//! A reconnect starts the saved rules again (the user's act) but never the temporary SOCKS proxy.

use crate::broker::{NoteLevel, UiBroker};
use myxterm_ssh::{
    Connection, DynamicForward, Error, ForwardHandle, LocalForward, RemoteForward,
    RemoteForwardHandle,
};
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use tokio::sync::mpsc;

/// Most concurrent connections one forward carries.
pub const MAX_CONNECTIONS: usize = 64;

/// Commands a tab may have queued for its manager; a full queue drops the command (Fable M6).
pub const COMMAND_QUEUE: usize = 8;

/// A forward's direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleKind {
    Local,
    Remote,
    Dynamic,
}

/// One forward to run, already checked by the app: the bind is `localhost` or an IP literal, and a bind that isn't
/// loopback was allowed by the user on this machine (and, on PROD, this app run). The engine treats every rule it is
/// given as allowed; the app re-checks before it sends Start for one that listens on the network (Fable M12).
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

/// Where a forward listens, typed (Fable M11): the app makes the display text and the copied address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listening {
    /// A local forward on this computer, at the address actually bound.
    Local(SocketAddr),
    /// A SOCKS proxy on this computer, at the address actually bound.
    Socks(SocketAddr),
    /// The server listens on `bind`, `port` (the port it picked when 0 was asked).
    Remote { bind: String, port: u16 },
}

impl Listening {
    /// Whether this computer accepts connections from the network on it (the identity strip's LAN plate).
    pub fn on_network_here(&self) -> bool {
        match self {
            Listening::Local(a) | Listening::Socks(a) => !a.ip().is_loopback(),
            Listening::Remote { .. } => false,
        }
    }
}

/// Where a forward is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForwardState {
    Starting,
    Listening(Listening),
    /// Stop was pressed; its listener is being closed (or the server asked to stop).
    Stopping,
    /// Stopped by the user. `unconfirmed`: a remote forward whose stop the server didn't answer in time.
    Stopped {
        unconfirmed: bool,
    },
    /// It didn't start: what went wrong, in our words first.
    Failed(String),
}

/// A forward and its state, as the tab shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardStatus {
    /// Names this forward within its manager (Fable M2); never reused.
    pub id: u64,
    pub rule: ForwardRule,
    pub state: ForwardState,
    /// The temporary SOCKS proxy (loopback only, never restarted by a reconnect).
    pub proxy: bool,
}

impl ForwardStatus {
    /// A listener on this computer that the network can reach, up now (the identity strip's LAN mark).
    pub fn lan(&self) -> bool {
        matches!(&self.state, ForwardState::Listening(l) if l.on_network_here())
    }
}

/// A tab's forwards: the rows, whether the manager has ended (the connection or the tab ended: no controls then, Fable
/// M7), and the way to command it.
#[derive(Debug, Clone)]
pub struct Forwards {
    pub rows: Vec<ForwardStatus>,
    pub ended: bool,
    pub control: ForwardControl,
}

impl PartialEq for Forwards {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows
            && self.ended == other.ended
            && self.control.generation == other.control.generation
    }
}

impl Forwards {
    /// The temporary proxy, if one runs or is being opened.
    pub fn proxy(&self) -> Option<&ForwardStatus> {
        self.rows.iter().find(|r| r.proxy)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmd {
    Stop(u64),
    Start(u64),
    OpenProxy,
}

/// Sends commands to one manager. A control from before a reconnect belongs to the old generation: what it sends is
/// dropped (Fable M2). Sending never blocks: a full queue or an ended manager drops the command.
#[derive(Debug, Clone)]
pub struct ForwardControl {
    generation: u64,
    tx: mpsc::Sender<(u64, Cmd)>,
}

impl ForwardControl {
    /// Which connection this control belongs to.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Stops the forward `id`: its listener closes and every connection it carries is cut.
    pub fn stop(&self, id: u64) -> bool {
        self.send(Cmd::Stop(id))
    }

    /// Starts the stopped or failed forward `id` again, with the same rule (same bind and port; Fable M4).
    pub fn start(&self, id: u64) -> bool {
        self.send(Cmd::Start(id))
    }

    /// Opens the tab's temporary SOCKS proxy on `127.0.0.1` and a port the system picks. At most one per tab; the app
    /// asks twice on PROD before calling this (Fable M9).
    pub fn open_proxy(&self) -> bool {
        self.send(Cmd::OpenProxy)
    }

    fn send(&self, cmd: Cmd) -> bool {
        self.tx.try_send((self.generation, cmd)).is_ok()
    }

    /// Tests: a control that reaches no manager.
    pub fn detached() -> Self {
        ForwardControl {
            generation: 0,
            tx: mpsc::channel(1).0,
        }
    }
}

static GENERATION: AtomicU64 = AtomicU64::new(1);

/// A running forward's handle.
enum Held {
    Local(ForwardHandle),
    Remote(RemoteForwardHandle),
}

impl Held {
    /// Closes it and waits until it is closed. Whether the server confirmed (always true for a local listener).
    async fn stop(self) -> bool {
        match self {
            Held::Local(h) => {
                h.stop_and_wait().await;
                true
            }
            Held::Remote(h) => h.stop_and_wait().await,
        }
    }
}

struct Row {
    status: ForwardStatus,
    held: Option<Held>,
}

/// Starts the tab's forward manager on `conn` in the background: it starts `rules`, then follows commands until the
/// connection ends or `until` resolves (the owner tab's link ended: its tab closed or its shell ended). A connection
/// shared with a duplicated tab (SESS-106) can outlive the owner tab; its listeners never do. Every state change goes
/// through the broker, the last one with `ended`. Returns nothing: the control reaches the app with the status.
pub(crate) fn start(
    conn: &Arc<Connection>,
    rules: Vec<ForwardRule>,
    broker: Arc<UiBroker>,
    rt: &tokio::runtime::Handle,
    until: impl std::future::Future<Output = ()> + Send + 'static,
) {
    let generation = GENERATION.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel(COMMAND_QUEUE);
    let control = ForwardControl { generation, tx };
    let weak = Arc::downgrade(conn);
    let closed = conn.closed();
    rt.spawn(async move {
        let mut m = Manager {
            conn: weak,
            rows: Vec::new(),
            next_id: 1,
            broker,
            control,
            rx,
            queued: VecDeque::new(),
        };
        let ended = async {
            tokio::select! {
                _ = closed => {}
                () = until => {}
            }
        };
        tokio::pin!(ended);
        tokio::select! {
            () = &mut ended => {}
            () = m.run(rules) => {}
        }
        m.finish();
    });
}

struct Manager {
    conn: Weak<Connection>,
    rows: Vec<Row>,
    next_id: u64,
    broker: Arc<UiBroker>,
    control: ForwardControl,
    rx: mpsc::Receiver<(u64, Cmd)>,
    /// Commands that arrived while a start was in flight, in order.
    queued: VecDeque<Cmd>,
}

impl Manager {
    async fn run(&mut self, rules: Vec<ForwardRule>) {
        for rule in rules {
            let id = self.add(rule, false);
            let _ = id;
        }
        self.publish(false);
        let ids: Vec<u64> = self.rows.iter().map(|r| r.status.id).collect();
        for id in ids {
            self.start_row(id).await;
        }
        loop {
            let cmd = match self.queued.pop_front() {
                Some(c) => c,
                None => match self.rx.recv().await {
                    Some((g, c)) if g == self.control.generation => c,
                    Some(_) => continue,
                    // Every control is gone: nothing can command it any more; keep the forwards until the end.
                    None => std::future::pending().await,
                },
            };
            if self.conn.strong_count() == 0 {
                // The tab let go of the connection (M1): nothing to command.
                return;
            }
            match cmd {
                Cmd::Stop(id) => self.stop_row(id).await,
                Cmd::Start(id) => {
                    if self.row(id).is_some_and(|r| {
                        matches!(
                            r.status.state,
                            ForwardState::Stopped { .. } | ForwardState::Failed(_)
                        ) && !r.status.proxy
                    }) {
                        self.start_row(id).await;
                    }
                }
                Cmd::OpenProxy => {
                    if self.rows.iter().any(|r| r.status.proxy) {
                        continue; // at most one per tab (M6)
                    }
                    let id = self.add(proxy_rule(), true);
                    self.start_row(id).await;
                }
            }
        }
    }

    fn add(&mut self, rule: ForwardRule, proxy: bool) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.rows.push(Row {
            status: ForwardStatus {
                id,
                rule,
                state: ForwardState::Starting,
                proxy,
            },
            held: None,
        });
        id
    }

    fn row(&self, id: u64) -> Option<&Row> {
        self.rows.iter().find(|r| r.status.id == id)
    }

    fn row_mut(&mut self, id: u64) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.status.id == id)
    }

    fn set(&mut self, id: u64, state: ForwardState) {
        if let Some(r) = self.row_mut(id) {
            r.status.state = state;
        }
        self.publish(false);
    }

    /// Starts one row with its own rule. Commands that arrive meanwhile wait; a Stop for this row drops the result
    /// (the listener is closed again before anyone is told it is up).
    async fn start_row(&mut self, id: u64) {
        let Some((rule, proxy)) = self
            .row(id)
            .map(|r| (r.status.rule.clone(), r.status.proxy))
        else {
            return;
        };
        self.set(id, ForwardState::Starting);
        let Some(conn) = self.conn.upgrade() else {
            return;
        };
        let mut stop_after = false;
        let result = {
            let fut = open(&conn, &rule, proxy);
            tokio::pin!(fut);
            loop {
                tokio::select! {
                    r = &mut fut => break r,
                    got = self.rx.recv() => match got {
                        Some((g, Cmd::Stop(s))) if g == self.control.generation && s == id => stop_after = true,
                        Some((g, c)) if g == self.control.generation => {
                            if self.queued.len() < COMMAND_QUEUE {
                                self.queued.push_back(c);
                            }
                        }
                        Some(_) => {}
                        None => {}
                    },
                }
            }
        };
        drop(conn);
        match result {
            Ok((at, held)) if stop_after => {
                let _ = at;
                self.set(id, ForwardState::Stopping);
                let confirmed = held.stop().await;
                self.stopped(id, confirmed);
            }
            Ok((at, held)) => {
                if let Some(r) = self.row_mut(id) {
                    r.held = Some(held);
                }
                self.set(id, ForwardState::Listening(at));
            }
            Err(e) => {
                self.broker.note(
                    NoteLevel::Warn,
                    format!(
                        "Forward {} didn't start: {e}. The terminal is unaffected; start it again in the tab menu > Forwards.",
                        rule.label
                    ),
                );
                if stop_after {
                    self.stopped(id, true);
                } else {
                    self.set(id, ForwardState::Failed(e));
                }
            }
        }
    }

    /// Stop: the row says Stopping until the listener is closed (and the server answered, for a remote forward).
    async fn stop_row(&mut self, id: u64) {
        let Some(held) = self.row_mut(id).and_then(|r| r.held.take()) else {
            return;
        };
        self.set(id, ForwardState::Stopping);
        let confirmed = held.stop().await;
        self.stopped(id, confirmed);
    }

    fn stopped(&mut self, id: u64, confirmed: bool) {
        // The proxy is temporary: stopped means gone, and it can be opened again.
        let proxy = self.row(id).is_some_and(|r| r.status.proxy);
        if proxy {
            self.rows.retain(|r| r.status.id != id);
            self.publish(false);
        } else {
            self.set(
                id,
                ForwardState::Stopped {
                    unconfirmed: !confirmed,
                },
            );
        }
    }

    fn publish(&self, ended: bool) {
        self.broker.forwards(Forwards {
            rows: self.rows.iter().map(|r| r.status.clone()).collect(),
            ended,
            control: self.control.clone(),
        });
    }

    /// The connection or the tab ended: every forward is dropped, and the status says so once (M7).
    fn finish(&mut self) {
        for r in &mut self.rows {
            r.held = None;
        }
        self.rx.close();
        self.publish(true);
    }
}

/// The temporary proxy's rule: loopback only, a port the system picks. Built here; no caller can pass a bind (M10).
fn proxy_rule() -> ForwardRule {
    ForwardRule {
        kind: RuleKind::Dynamic,
        bind: "127.0.0.1".into(),
        port: 0,
        to_host: String::new(),
        to_port: 0,
        label: "SOCKS proxy".into(),
    }
}

/// Our own words for the common failures first; the library's text only after them (Fable S4).
fn explain(rule: &ForwardRule, e: &Error) -> String {
    use std::io::ErrorKind as K;
    let detail = clean(&e.to_string());
    match e {
        Error::ForwardBind { addr, kind, .. } => match kind {
            K::AddrInUse => format!("port {} is in use on this computer", addr.port()),
            K::PermissionDenied => format!(
                "this computer doesn't allow listening on port {} (ports below 1024 need administrator rights)",
                addr.port()
            ),
            K::AddrNotAvailable => format!("{} isn't an address of this computer", addr.ip()),
            _ => detail,
        },
        _ if rule.kind == RuleKind::Remote => detail,
        _ => detail,
    }
}

/// Untrusted text (from the server or the OS) without control characters, for a menu row.
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

async fn open(
    conn: &Connection,
    r: &ForwardRule,
    proxy: bool,
) -> Result<(Listening, Held), String> {
    if proxy {
        let spec = DynamicForward {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            allow_non_loopback: false,
            max_connections: MAX_CONNECTIONS,
        };
        let h = conn
            .forward_dynamic(spec)
            .await
            .map_err(|e| explain(r, &e))?;
        return Ok((Listening::Socks(h.local_addr()), Held::Local(h)));
    }
    match r.kind {
        RuleKind::Local => {
            let mut spec = LocalForward::new(r.to_host.clone(), r.to_port);
            spec.bind = r.local_addr()?;
            spec.allow_non_loopback = r.network();
            spec.max_connections = MAX_CONNECTIONS;
            let h = conn.forward_local(spec).await.map_err(|e| explain(r, &e))?;
            Ok((Listening::Local(h.local_addr()), Held::Local(h)))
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
                .map_err(|e| explain(r, &e))?;
            Ok((Listening::Socks(h.local_addr()), Held::Local(h)))
        }
        RuleKind::Remote => {
            let spec = RemoteForward {
                bind: r.bind.clone(),
                port: r.port,
                to_host: r.to_host.clone(),
                to_port: r.to_port,
                max_connections: MAX_CONNECTIONS,
            };
            let h = conn
                .forward_remote(spec)
                .await
                .map_err(|e| explain(r, &e))?;
            Ok((
                Listening::Remote {
                    bind: r.bind.clone(),
                    port: h.port(),
                },
                Held::Remote(h),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_proxy_rule_is_loopback_only() {
        let r = proxy_rule();
        assert!(!r.network());
        assert_eq!(
            r.local_addr().unwrap().ip(),
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        );
        assert_eq!(r.port, 0);
    }

    #[test]
    fn only_a_listener_here_on_the_network_is_lan() {
        let st = |l: Listening| ForwardStatus {
            id: 1,
            rule: proxy_rule(),
            state: ForwardState::Listening(l),
            proxy: false,
        };
        assert!(st(Listening::Local("0.0.0.0:8080".parse().unwrap())).lan());
        assert!(st(Listening::Socks("192.168.1.5:1080".parse().unwrap())).lan());
        assert!(!st(Listening::Local("127.0.0.1:8080".parse().unwrap())).lan());
        assert!(
            !st(Listening::Remote {
                bind: "0.0.0.0".into(),
                port: 9000
            })
            .lan(),
            "a remote forward listens on the server, not here"
        );
    }

    #[test]
    fn our_words_come_first() {
        let r = ForwardRule {
            kind: RuleKind::Local,
            bind: "127.0.0.1".into(),
            port: 8080,
            to_host: "db".into(),
            to_port: 5432,
            label: "L 8080 → db:5432".into(),
        };
        let e = Error::ForwardBind {
            addr: "127.0.0.1:8080".parse().unwrap(),
            kind: std::io::ErrorKind::AddrInUse,
            detail: "Address already in use (os error 48)".into(),
        };
        assert_eq!(explain(&r, &e), "port 8080 is in use on this computer");
        assert_eq!(clean("a\u{1b}[31mb\nc"), "a[31mbc");
    }
}
