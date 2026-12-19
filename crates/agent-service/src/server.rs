//! The endpoint on macOS and Linux (design 5.2, review R2-M8): a Unix socket in the checked 0700 control folder. Every
//! connection's peer uid is checked; at most [`IN_HANDSHAKE`] connections may be in their handshake, which has a
//! deadline and a 1 KiB frame limit; at most [`limits::BRIDGES_TOTAL`] bridges, [`limits::BRIDGES_PER_CLIENT`] per
//! client, [`CALLS_IN_FLIGHT`] calls each; idle connections close. Writes go through one writer thread per connection
//! with a bounded queue and a write timeout: a bridge that stops reading loses its connection, it never blocks the
//! runtime (step-2 review M7).

use crate::service::Service;
use myxterm_agent_policy::approval::ConnectionId;
use myxterm_agent_policy::grants::valid_client_id;
use myxterm_agent_policy::rules::limits;
use myxterm_mcp::endpoint::{current_uid, ensure_control_dir};
use myxterm_mcp::handshake::nonce;
use myxterm_mcp::tools::ToolCall;
use myxterm_mcp::wire::{self, ErrorCode, IPC_VERSION, Status, ToApp, ToBridge, ToolResult};
use std::collections::HashMap;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Handle;

/// The handshake must complete within this (review R2-M8).
pub const HANDSHAKE_DEADLINE: Duration = Duration::from_secs(5);
/// Connections in their handshake at once; more are closed at once (review S9).
pub const IN_HANDSHAKE: usize = 8;
/// Calls of one bridge connection being answered at once; more get `busy` (review M7).
pub const CALLS_IN_FLIGHT: usize = 8;
/// The largest frame a bridge may send after the handshake: a `run_command` call is about 20 KiB at most.
pub const CALL_MAX: usize = 64 * 1024;
/// Frames waiting for the writer thread of one connection; a full queue closes the connection.
pub const SEND_QUEUE: usize = 64;
/// A local socket write that takes longer than this means the bridge stopped reading.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

/// The peer's uid, from the kernel.
fn peer_uid(s: &UnixStream) -> io::Result<u32> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
        getsockopt(s, PeerCredentials)
            .map(|c| c.uid())
            .map_err(io::Error::from)
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        nix::unistd::getpeereid(s)
            .map(|(uid, _)| uid.as_raw())
            .map_err(io::Error::from)
    }
}

#[derive(Default)]
struct Counts {
    total: usize,
    per_client: HashMap<String, usize>,
}

/// Bridge connections past their handshake, so stopping can close them (step-3d review S2).
type Live = Arc<Mutex<HashMap<ConnectionId, Arc<UnixStream>>>>;

/// The listener; stops, closes every bridge connection and removes the socket when dropped. Dropping never waits on
/// anything but the accept thread, which it wakes through its own socket pair: not through the socket path, which
/// may be gone (step-3d review M1).
pub struct Server {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    /// Closed to wake the accept thread.
    wake: Option<UnixStream>,
    live: Live,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        drop(self.wake.take());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        for (_, s) in self.live.lock().unwrap_or_else(|p| p.into_inner()).drain() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Waits until the listener has a connection (true) or the server stops (false). Blocks without a timeout: no
/// polling while idle.
fn wait_for_connection(listener: &UnixListener, wake: &UnixStream, stop: &AtomicBool) -> bool {
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use std::os::fd::AsFd;
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        let mut fds = [
            PollFd::new(listener.as_fd(), PollFlags::POLLIN),
            PollFd::new(wake.as_fd(), PollFlags::POLLIN),
        ];
        match poll(&mut fds, PollTimeout::NONE) {
            Ok(_) => {}
            Err(nix::errno::Errno::EINTR) => continue,
            Err(_) => return false,
        }
        if stop.load(Ordering::SeqCst) || fds[1].revents().is_some_and(|r| !r.is_empty()) {
            return false;
        }
        if fds[0]
            .revents()
            .is_some_and(|r| r.contains(PollFlags::POLLIN))
        {
            return true;
        }
        if fds[0]
            .revents()
            .is_some_and(|r| r.intersects(PollFlags::POLLERR | PollFlags::POLLNVAL))
        {
            return false;
        }
    }
}

/// Removes a socket left by a crashed instance; the caller holds the owner lock, so nothing else serves here. Anything
/// that is not our own socket is left alone and refused.
fn clear_stale(path: &Path, uid: u32) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_socket() && m.uid() == uid => std::fs::remove_file(path),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "the agents endpoint path is taken by something else",
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Starts serving `service` at `socket`. Call only while holding the owner lock.
pub fn serve(service: Arc<Service>, socket: PathBuf, rt: Handle) -> io::Result<Server> {
    let uid = current_uid();
    let dir = socket
        .parent()
        .ok_or_else(|| io::Error::other("socket path has no folder"))?;
    ensure_control_dir(dir, uid).map_err(|e| io::Error::other(e.to_string()))?;
    clear_stale(&socket, uid)?;
    let listener = UnixListener::bind(&socket)?;
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
    // Non-blocking, so a connection that went away between the wake-up and accept never blocks the thread.
    listener.set_nonblocking(true)?;
    let (wake, woken) = UnixStream::pair()?;
    let live: Live = Arc::default();
    let live2 = live.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let counts = Arc::new(Mutex::new(Counts::default()));
    let handshaking = Arc::new(AtomicUsize::new(0));
    let next = Arc::new(AtomicU64::new(1));
    let stop2 = stop.clone();
    let thread = std::thread::Builder::new()
        .name("agents-accept".into())
        .spawn(move || {
            while wait_for_connection(&listener, &woken, &stop2) {
                let s = match listener.accept() {
                    Ok((s, _)) => s,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                    // Out of descriptors or similar: don't spin on it.
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(100));
                        continue;
                    }
                };
                // Accepted sockets inherit non-blocking mode on macOS and the BSDs.
                if s.set_nonblocking(false).is_err() {
                    continue;
                }
                // Same user only, whatever the folder's mode.
                if peer_uid(&s).ok() != Some(uid) {
                    continue;
                }
                if handshaking.fetch_add(1, Ordering::SeqCst) >= IN_HANDSHAKE {
                    handshaking.fetch_sub(1, Ordering::SeqCst);
                    continue;
                }
                let (service, counts, rt, hs, live, stopped) = (
                    service.clone(),
                    counts.clone(),
                    rt.clone(),
                    handshaking.clone(),
                    live2.clone(),
                    stop2.clone(),
                );
                let conn = next.fetch_add(1, Ordering::SeqCst);
                let spawned = std::thread::Builder::new()
                    .name("agents-conn".into())
                    .spawn(move || connection(s, conn, service, counts, hs, (live, stopped), rt));
                if spawned.is_err() {
                    handshaking.fetch_sub(1, Ordering::SeqCst);
                }
            }
        })?;
    Ok(Server {
        path: socket,
        stop,
        wake: Some(wake),
        live,
        thread: Some(thread),
    })
}

fn refuse(s: &mut UnixStream, code: ErrorCode) {
    let _ = wire::write_frame(s, &ToBridge::Refused { code });
}

fn handshake(s: &mut UnixStream, service: &Service, counts: &Mutex<Counts>) -> Option<String> {
    s.set_read_timeout(Some(HANDSHAKE_DEADLINE)).ok()?;
    let body = wire::read_frame(s, wire::PRE_AUTH_MAX).ok()??;
    // Review 3b-3 M2: either direction gets a typed answer. An older bridge (the agent program kept its MCP server
    // process across an app update) would otherwise see the socket close and read "MyXterm is not running".
    if wire::hello_version(&body).is_some_and(|v| v != IPC_VERSION) {
        refuse(s, ErrorCode::AppRestartNeeded);
        return None;
    }
    let Ok(ToApp::Hello {
        ipc_version,
        client_id,
        nonce_b,
    }) = wire::parse::<ToApp>(&body)
    else {
        return None;
    };
    if ipc_version != IPC_VERSION || nonce_b.len() != 64 || !valid_client_id(&client_id) {
        return None;
    }
    if !service.is_paired(&client_id) {
        refuse(s, ErrorCode::UnknownClient);
        return None;
    }
    {
        let mut c = counts.lock().unwrap_or_else(|p| p.into_inner());
        let mine = c.per_client.get(&client_id).copied().unwrap_or(0);
        if c.total >= limits::BRIDGES_TOTAL || mine >= limits::BRIDGES_PER_CLIENT {
            drop(c);
            refuse(s, ErrorCode::Busy);
            return None;
        }
        c.total += 1;
        *c.per_client.entry(client_id.clone()).or_default() += 1;
    }
    let ok = (|| {
        let ns = nonce().ok()?;
        wire::write_frame(
            s,
            &ToBridge::Challenge {
                nonce_s: hex::encode(ns),
                proof: None,
            },
        )
        .ok()?;
        let body = wire::read_frame(s, wire::PRE_AUTH_MAX).ok()??;
        match wire::parse::<ToApp>(&body).ok()? {
            ToApp::Proof { proof: None } => {}
            _ => return None,
        }
        wire::write_frame(s, &ToBridge::Welcome).ok()?;
        s.set_read_timeout(Some(limits::CONNECTION_IDLE)).ok()
    })();
    if ok.is_none() {
        release(counts, &client_id);
        return None;
    }
    Some(client_id)
}

fn release(counts: &Mutex<Counts>, client: &str) {
    let mut c = counts.lock().unwrap_or_else(|p| p.into_inner());
    c.total = c.total.saturating_sub(1);
    if let Some(n) = c.per_client.get_mut(client) {
        *n = n.saturating_sub(1);
        if *n == 0 {
            c.per_client.remove(client);
        }
    }
}

/// One call being answered.
struct CallEntry {
    /// The waiting task; `None` until it is spawned.
    task: Option<tokio::task::AbortHandle>,
    /// The request a `run_command` created, once known.
    request: Option<String>,
    run_command: bool,
}

type Calls = Arc<Mutex<HashMap<u64, CallEntry>>>;

fn lock_calls(c: &Calls) -> std::sync::MutexGuard<'_, HashMap<u64, CallEntry>> {
    c.lock().unwrap_or_else(|p| p.into_inner())
}

/// Sends through the connection's writer thread; a full queue means the bridge stopped reading: close the connection.
#[derive(Clone)]
struct Sender {
    tx: SyncSender<ToBridge>,
    sock: Arc<UnixStream>,
}

impl Sender {
    fn send(&self, m: ToBridge) {
        match self.tx.try_send(m) {
            Ok(()) => {}
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => {
                let _ = self.sock.shutdown(std::net::Shutdown::Both);
            }
        }
    }
}

fn writer(mut w: UnixStream, rx: std::sync::mpsc::Receiver<ToBridge>) {
    if w.set_write_timeout(Some(WRITE_TIMEOUT)).is_err() {
        let _ = w.shutdown(std::net::Shutdown::Both);
        return;
    }
    for m in rx {
        if wire::write_frame(&mut w, &m).is_err() {
            // Timed out or broken: the reader sees the shutdown and ends the connection.
            let _ = w.shutdown(std::net::Shutdown::Both);
            return;
        }
    }
}

fn connection(
    mut s: UnixStream,
    conn: ConnectionId,
    service: Arc<Service>,
    counts: Arc<Mutex<Counts>>,
    handshaking: Arc<AtomicUsize>,
    // The server's live connections and its stop flag.
    (live, stopped): (Live, Arc<AtomicBool>),
    rt: Handle,
) {
    let client = handshake(&mut s, &service, &counts);
    handshaking.fetch_sub(1, Ordering::SeqCst);
    let Some(client) = client else {
        return;
    };
    let (Ok(w), Ok(sock), Ok(watch)) = (s.try_clone(), s.try_clone(), s.try_clone()) else {
        release(&counts, &client);
        return;
    };
    live.lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(conn, Arc::new(watch));
    // The server stopped while this bridge was in its handshake: Drop may have closed the live connections already
    // (step-3d recheck R2). The flag is set before that, so one of the two closes this one.
    if stopped.load(Ordering::SeqCst) {
        let _ = s.shutdown(std::net::Shutdown::Both);
        live.lock().unwrap_or_else(|p| p.into_inner()).remove(&conn);
        release(&counts, &client);
        return;
    }
    let (tx, rx) = sync_channel::<ToBridge>(SEND_QUEUE);
    let writer_thread = std::thread::Builder::new()
        .name("agents-write".into())
        .spawn(move || writer(w, rx));
    if writer_thread.is_err() {
        release(&counts, &client);
        return;
    }
    let out = Sender {
        tx,
        sock: Arc::new(sock),
    };
    let calls: Calls = Arc::default();
    while let Ok(Some(body)) = wire::read_frame(&mut s, CALL_MAX) {
        match wire::parse::<ToApp>(&body) {
            Ok(ToApp::Call {
                call,
                request,
                progress,
            }) => {
                let run_command = matches!(request, ToolCall::RunCommand { .. });
                // Registered before the task can run, under the same lock (review S9).
                let mut c = lock_calls(&calls);
                if c.contains_key(&call) {
                    // A duplicate call id: protocol error.
                    break;
                }
                if c.len() >= CALLS_IN_FLIGHT {
                    drop(c);
                    out.send(ToBridge::Result {
                        call,
                        result: Box::new(ToolResult::error(ErrorCode::Busy)),
                    });
                    continue;
                }
                c.insert(
                    call,
                    CallEntry {
                        task: None,
                        request: None,
                        run_command,
                    },
                );
                let (service2, out2, client2, calls2, calls3) = (
                    service.clone(),
                    out.clone(),
                    client.clone(),
                    calls.clone(),
                    calls.clone(),
                );
                let task = rt.spawn(async move {
                    let pout = out2.clone();
                    let (service3, client3) = (service2.clone(), client2.clone());
                    let result = service2
                        .call(
                            conn,
                            &client2,
                            request,
                            move |status: Status| {
                                if progress {
                                    pout.send(ToBridge::Progress { call, status });
                                }
                            },
                            move |id: &str| {
                                let mut c = lock_calls(&calls3);
                                match c.get_mut(&call) {
                                    Some(e) => e.request = Some(id.to_string()),
                                    // Cancelled before the id existed: withdraw what it created (review M5).
                                    None => {
                                        drop(c);
                                        service3.cancel_request(&client3, id);
                                    }
                                }
                            },
                        )
                        .await;
                    // Answered only if the call was not cancelled meanwhile.
                    if lock_calls(&calls2).remove(&call).is_some() {
                        out2.send(ToBridge::Result {
                            call,
                            result: Box::new(result),
                        });
                    }
                });
                if let Some(e) = c.get_mut(&call) {
                    e.task = Some(task.abort_handle());
                }
            }
            Ok(ToApp::Cancel { call }) => {
                // MCP cancellation. A `run_command` call is not aborted: the request it created (or will create) is
                // withdrawn, or its run cancelled, since the agent has no id to follow up with (review R2-M8, M5).
                // Other calls only stop waiting.
                let entry = lock_calls(&calls).remove(&call);
                if let Some(e) = entry {
                    if e.run_command {
                        if let Some(id) = &e.request {
                            service.cancel_request(&client, id);
                        }
                    } else if let Some(t) = e.task {
                        t.abort();
                    }
                    out.send(ToBridge::Result {
                        call,
                        result: Box::new(ToolResult::status(Status::Cancelled)),
                    });
                }
            }
            // A second hello, a proof, or anything unexpected: protocol error.
            _ => break,
        }
    }
    for (_, e) in lock_calls(&calls).drain() {
        if !e.run_command
            && let Some(t) = e.task
        {
            t.abort();
        }
    }
    let _ = s.shutdown(std::net::Shutdown::Both);
    live.lock().unwrap_or_else(|p| p.into_inner()).remove(&conn);
    // Withdraws every request of this connection (running ones cancelled); the run_command tasks then end.
    service.end_connection(conn);
    release(&counts, &client);
}
