//! The endpoint on macOS and Linux (design 5.2, review R2-M8): a Unix socket in the checked 0700 control folder. Every
//! connection's peer uid is checked; the handshake has a deadline and a 1 KiB frame limit; at most
//! [`limits::BRIDGES_TOTAL`] bridges, [`limits::BRIDGES_PER_CLIENT`] per client; idle connections close.

use crate::service::Service;
use myxterm_agent_policy::approval::ConnectionId;
use myxterm_agent_policy::grants::valid_client_id;
use myxterm_agent_policy::rules::limits;
use myxterm_mcp::endpoint::{current_uid, ensure_control_dir};
use myxterm_mcp::handshake::nonce;
use myxterm_mcp::wire::{self, ErrorCode, IPC_VERSION, Status, ToApp, ToBridge, ToolResult};
use std::collections::HashMap;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Handle;

/// The handshake must complete within this (review R2-M8).
pub const HANDSHAKE_DEADLINE: Duration = Duration::from_secs(5);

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

/// The listener; stops (and removes the socket) when dropped.
pub struct Server {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wake the accept loop.
        let _ = UnixStream::connect(&self.path);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let _ = std::fs::remove_file(&self.path);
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
    let stop = Arc::new(AtomicBool::new(false));
    let counts = Arc::new(Mutex::new(Counts::default()));
    let next = Arc::new(AtomicU64::new(1));
    let stop2 = stop.clone();
    let thread = std::thread::Builder::new()
        .name("agents-accept".into())
        .spawn(move || {
            for s in listener.incoming() {
                if stop2.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(s) = s else { continue };
                // Same user only, whatever the folder's mode.
                if peer_uid(&s).ok() != Some(uid) {
                    continue;
                }
                let (service, counts, rt) = (service.clone(), counts.clone(), rt.clone());
                let conn = next.fetch_add(1, Ordering::SeqCst);
                let _ = std::thread::Builder::new()
                    .name("agents-conn".into())
                    .spawn(move || connection(s, conn, service, counts, rt));
            }
        })?;
    Ok(Server {
        path: socket,
        stop,
        thread: Some(thread),
    })
}

fn refuse(s: &mut UnixStream, code: ErrorCode) {
    let _ = wire::write_frame(s, &ToBridge::Refused { code });
}

fn handshake(s: &mut UnixStream, service: &Service, counts: &Mutex<Counts>) -> Option<String> {
    s.set_read_timeout(Some(HANDSHAKE_DEADLINE)).ok()?;
    let body = wire::read_frame(s, wire::PRE_AUTH_MAX).ok()??;
    if wire::hello_version(&body).is_some_and(|v| v > IPC_VERSION) {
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

fn connection(
    mut s: UnixStream,
    conn: ConnectionId,
    service: Arc<Service>,
    counts: Arc<Mutex<Counts>>,
    rt: Handle,
) {
    let Some(client) = handshake(&mut s, &service, &counts) else {
        return;
    };
    let Ok(w) = s.try_clone() else {
        release(&counts, &client);
        return;
    };
    let writer = Arc::new(Mutex::new(w));
    let send = {
        let writer = writer.clone();
        move |m: &ToBridge| {
            let mut w = writer.lock().unwrap_or_else(|p| p.into_inner());
            let _ = wire::write_frame(&mut *w, m);
        }
    };
    let send = Arc::new(send);
    let tasks: Arc<Mutex<HashMap<u64, tokio::task::AbortHandle>>> = Arc::default();
    while let Ok(Some(body)) = wire::read_frame(&mut s, wire::FRAME_MAX) {
        match wire::parse::<ToApp>(&body) {
            Ok(ToApp::Call {
                call,
                request,
                progress,
            }) => {
                let (service, send2, client2, tasks2) =
                    (service.clone(), send.clone(), client.clone(), tasks.clone());
                let task = rt.spawn(async move {
                    let psend = send2.clone();
                    let result = service
                        .call(conn, &client2, request, move |status: Status| {
                            if progress {
                                psend(&ToBridge::Progress { call, status });
                            }
                        })
                        .await;
                    tasks2
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .remove(&call);
                    send2(&ToBridge::Result {
                        call,
                        result: Box::new(result),
                    });
                });
                tasks
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .insert(call, task.abort_handle());
            }
            Ok(ToApp::Cancel { call }) => {
                // Stops waiting for this call (MCP cancellation); a request it created stays until cancel_command,
                // its approval or its expiry, and ends with the connection.
                if let Some(t) = tasks
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .remove(&call)
                {
                    t.abort();
                    send(&ToBridge::Result {
                        call,
                        result: Box::new(ToolResult::status(Status::Cancelled)),
                    });
                }
            }
            // A second hello, a proof, or anything unexpected: protocol error.
            _ => break,
        }
    }
    for (_, t) in tasks.lock().unwrap_or_else(|p| p.into_inner()).drain() {
        t.abort();
    }
    let _ = s.shutdown(std::net::Shutdown::Both);
    service.end_connection(conn);
    release(&counts, &client);
}
