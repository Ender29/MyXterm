//! The request lifecycle (design 6–8, review R2-M6, R2-M8 to R2-M12).
//!
//! Every tool call is checked here, whatever the bridge checked: per-run permission, pairing, pause, rate, grant,
//! class and pins, queue limits, the known-secret tripwire on the command text. A request record is written to the
//! audit log before the card is shown; an approval record before anything is sent. Approvals come only from the human
//! through [`Service::decide`] (the UI's card) or from an exact-repeat window the human opened. Each request belongs to
//! the bridge connection that sent it and is withdrawn when that connection goes away.

use crate::connect::{self, Secrets, SpecError};
use crate::exec::{self, ExecRequest, HopCredential};
use myxterm_agent_policy::EnvClass;
use myxterm_agent_policy::approval::{
    ConnectionId, RejectionCounter, RepeatKey, RepeatWindows, TokenBucket, VelocityBrake,
};
use myxterm_agent_policy::audit::{AuditWriter, Decision, RequestRecorded};
use myxterm_agent_policy::grants::{Grants, PinChange, PinCheck, ProfilePin, check_pin};
use myxterm_agent_policy::rules::{limits, rules};
use myxterm_agent_policy::text::sanitise_line;
use myxterm_agent_policy::tripwire::Needles;
use myxterm_mcp::tools::ToolCall;
use myxterm_mcp::wire::{ErrorCode, HostInfo, ProfileInfo, Status, StreamOut, ToolResult};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::{oneshot, watch};
use tokio::time::Instant;

/// A profile as the app's one resolver sees it now (review R2-M3).
#[derive(Debug, Clone)]
pub struct LiveProfile {
    /// Resolved and defaulted, host keys empty.
    pub pin: ProfilePin,
    pub class: EnvClass,
    pub folder: Vec<String>,
}

/// The app's profiles. The service resolves nothing itself.
pub trait Profiles: Send + Sync + 'static {
    fn live(&self, profile_id: &str) -> Option<LiveProfile>;
}

/// What the UI shows on an approval card. The command is the exact text that will be sent.
#[derive(Debug, Clone)]
pub struct ApprovalCard {
    pub request_id: String,
    pub client: String,
    pub profile_id: String,
    pub profile_name: String,
    pub class: EnvClass,
    /// `user@host:port`, and the jump hosts, always shown to the human.
    pub destination: String,
    pub via: Vec<String>,
    pub command: String,
    /// The agent's stated reason, sanitised; unverified.
    pub reason: Option<String>,
    /// Never approved before for this grant and profile (review R2-S: the new-command marker).
    pub new_command: bool,
    /// The human may open an exact-repeat window (LAB only).
    pub repeat_allowed: bool,
    /// The approve control must not work before this (arming, review R2-M12).
    pub armed_after: Duration,
}

/// Why the human should look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PauseReason {
    /// A known secret appeared in a command or its output.
    KnownSecret,
    /// Too many rejections in a short time.
    Rejections,
    ByUser,
}

/// Service → UI.
#[derive(Debug, Clone)]
pub enum Event {
    Approval(ApprovalCard),
    /// The card's request ended (approved, rejected, withdrawn, expired): remove the card.
    RequestEnded {
        request_id: String,
    },
    ClientPaused {
        client: String,
        reason: PauseReason,
    },
    GrantSuspended {
        grant: String,
        profile_id: String,
        changes: Vec<PinChange>,
        /// Caused by a host-key mismatch on the wire: never cleared by Confirm (review R2-M4).
        host_key: bool,
    },
    /// The audit log could not be written: the service stopped.
    AuditFailed,
}

/// The human's answer on a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserDecision {
    Approve {
        /// Also allow the exact same command again for this long (LAB only; one of the fixed lengths).
        repeat: Option<Duration>,
    },
    Reject {
        note: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecideError {
    UnknownRequest,
    NotPending,
    NotArmed,
    RepeatNotAllowed,
}

/// Fixed settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// known_hosts files, consulted only to refuse.
    pub known_hosts: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Pending,
    Connecting,
    Running,
    Done,
}

struct Request {
    id: String,
    client: String,
    conn: ConnectionId,
    grant: String,
    profile: ProfilePin,
    class: EnvClass,
    command: String,
    timeout: Duration,
    max_output: usize,
    show_address: bool,
    phase: Phase,
    result: Option<ToolResult>,
    token: Option<RequestRecorded>,
    shown_at: Option<Instant>,
    armed_after: Duration,
    fetched_at: Option<Instant>,
    finished_at: Option<Instant>,
    cancel: watch::Sender<bool>,
    changed: watch::Sender<u64>,
    /// The calling bridge's progress notifications, kept until the request starts or ends.
    progress: Option<Progress>,
}

type Progress = Arc<dyn Fn(Status) + Send + Sync>;

#[derive(Default)]
struct State {
    allowed_this_run: bool,
    stopped: bool,
    clients: HashSet<String>,
    paused: HashMap<String, PauseReason>,
    grants: Grants,
    /// (grant, profile) → caused by a host key.
    suspended: HashMap<(String, String), bool>,
    requests: HashMap<String, Request>,
    windows: RepeatWindows,
    velocity: VelocityBrake,
    rejections: HashMap<String, RejectionCounter>,
    buckets: HashMap<String, TokenBucket>,
    /// (grant, profile, command) approved by the human before.
    approved_before: HashSet<(String, String, String)>,
    next_request: u64,
}

/// The agent service of one app instance (the holder of the owner lock).
pub struct Service {
    inner: Arc<Inner>,
}

struct Inner {
    config: Config,
    state: Mutex<State>,
    profiles: Arc<dyn Profiles>,
    secrets: Arc<dyn Secrets>,
    audit: AuditWriter,
    events: Box<dyn Fn(Event) + Send + Sync>,
    rt: Handle,
}

fn lock(m: &Mutex<State>) -> MutexGuard<'_, State> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn err(code: ErrorCode) -> ToolResult {
    ToolResult::error(code)
}

fn sha256_hex(s: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(s.as_bytes()))
}

fn fields(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect()
}

fn destination(pin: &ProfilePin) -> (String, Vec<String>) {
    let hop =
        |h: &myxterm_agent_policy::grants::HopPin| format!("{}@{}:{}", h.user, h.host, h.port);
    (hop(&pin.target), pin.jumps.iter().map(hop).collect())
}

/// Unguessable where the OS gives randomness; unique within the run either way (`n` is the request number).
fn new_request_id(n: u64) -> String {
    let mut b = [0u8; 8];
    match getrandom::fill(&mut b) {
        Ok(()) => format!("r-{}", hex::encode(b)),
        Err(_) => format!("r-{n:x}"),
    }
}

impl Service {
    /// `events` is called from service threads; it must not block (post to the UI thread).
    pub fn new(
        config: Config,
        grants: Grants,
        profiles: Arc<dyn Profiles>,
        secrets: Arc<dyn Secrets>,
        audit: AuditWriter,
        events: impl Fn(Event) + Send + Sync + 'static,
        rt: Handle,
    ) -> Service {
        Service {
            inner: Arc::new(Inner {
                config,
                state: Mutex::new(State {
                    grants,
                    ..State::default()
                }),
                profiles,
                secrets,
                audit,
                events: Box::new(events),
                rt,
            }),
        }
    }

    /// The human allowed agents for this run of the app (review R2-M11). Until then every tool answers
    /// `review_needed`.
    pub fn allow_this_run(&self) {
        lock(&self.inner.state).allowed_this_run = true;
    }

    pub fn pair_client(&self, client: &str) {
        lock(&self.inner.state).clients.insert(client.to_string());
    }

    pub fn is_paired(&self, client: &str) -> bool {
        lock(&self.inner.state).clients.contains(client)
    }

    pub fn pause_client(&self, client: &str) {
        self.inner.pause(client, PauseReason::ByUser);
    }

    pub fn resume_client(&self, client: &str) {
        lock(&self.inner.state).paused.remove(client);
    }

    /// Revokes a client: its grants go, every request of it ends at once.
    pub fn revoke_client(&self, client: &str) {
        let ids: Vec<String> = {
            let mut st = lock(&self.inner.state);
            st.clients.remove(client);
            st.grants.remove_client(client);
            st.windows.end_client(client);
            st.requests
                .values()
                .filter(|r| r.client == client)
                .map(|r| r.id.clone())
                .collect()
        };
        for id in ids {
            self.inner
                .withdraw(&id, Status::Cancelled, Some(ErrorCode::Revoked));
        }
    }

    /// The grants as they are now (for saving and for the Agents page).
    pub fn grants(&self) -> Grants {
        lock(&self.inner.state).grants.clone()
    }

    /// Replaces the grants (after the human edited them). Repeat windows of removed grants end.
    pub fn set_grants(&self, grants: Grants) {
        let mut st = lock(&self.inner.state);
        let keep: HashSet<String> = grants.list().iter().map(|g| g.id.clone()).collect();
        for g in st.grants.list().to_vec() {
            if !keep.contains(&g.id) {
                st.windows.end_grant(&g.id);
            }
        }
        st.grants = grants;
    }

    /// The human confirmed a suspended grant's changes. A host-key suspension is never cleared here.
    pub fn confirm_suspension(&self, grant: &str, profile_id: &str) -> bool {
        let mut st = lock(&self.inner.state);
        let key = (grant.to_string(), profile_id.to_string());
        match st.suspended.get(&key) {
            Some(false) => {
                st.suspended.remove(&key);
                true
            }
            _ => false,
        }
    }

    /// A bridge connection went away: its requests are withdrawn, its repeat windows end.
    pub fn end_connection(&self, conn: ConnectionId) {
        let ids: Vec<String> = {
            let mut st = lock(&self.inner.state);
            st.windows.end_connection(conn);
            st.requests
                .values()
                .filter(|r| r.conn == conn && r.phase != Phase::Done)
                .map(|r| r.id.clone())
                .collect()
        };
        for id in ids {
            self.inner.withdraw(&id, Status::Cancelled, None);
        }
    }

    /// The human's answer on a card.
    pub fn decide(&self, request_id: &str, decision: UserDecision) -> Result<(), DecideError> {
        Inner::decide(&self.inner, request_id, decision)
    }

    /// One tool call from bridge connection `conn` of `client`. `progress` gets the request's phase changes.
    pub async fn call(
        &self,
        conn: ConnectionId,
        client: &str,
        call: ToolCall,
        progress: impl Fn(Status) + Send + Sync + 'static,
    ) -> ToolResult {
        if call.validate().is_err() {
            return err(ErrorCode::InvalidArguments);
        }
        {
            let mut st = lock(&self.inner.state);
            if st.stopped {
                return err(ErrorCode::AuditUnavailable);
            }
            if !st.allowed_this_run {
                return err(ErrorCode::ReviewNeeded);
            }
            if !st.clients.contains(client) {
                return err(ErrorCode::UnknownClient);
            }
            if st.paused.contains_key(client) {
                return err(ErrorCode::ClientPaused);
            }
            let now = Instant::now();
            let bucket = st
                .buckets
                .entry(client.to_string())
                .or_insert_with(|| TokenBucket::per_minute(limits::REQUESTS_PER_MINUTE));
            if !bucket.take(now.into_std()) {
                return err(ErrorCode::Limit);
            }
        }
        match call {
            ToolCall::ListProfiles {
                filter,
                limit,
                cursor,
            } => self
                .inner
                .list(client, filter.as_deref(), limit, cursor.as_deref()),
            ToolCall::RunCommand {
                profile_id,
                command,
                timeout_s,
                max_output_bytes,
                wait_s,
                reason,
            } => {
                let r = Inner::submit(
                    &self.inner,
                    conn,
                    client,
                    &profile_id,
                    command,
                    timeout_s,
                    max_output_bytes,
                    reason,
                    Arc::new(progress),
                )
                .await;
                match r {
                    Ok(id) => self.inner.wait(client, &id, wait_s).await,
                    Err(e) => *e,
                }
            }
            ToolCall::CommandStatus { request_id, wait_s } => {
                self.inner.wait(client, &request_id, wait_s).await
            }
            ToolCall::CancelCommand { request_id } => self.inner.cancel(client, &request_id),
        }
    }
}

impl Inner {
    fn emit(&self, e: Event) {
        (self.events)(e);
    }

    fn pause(&self, client: &str, reason: PauseReason) {
        lock(&self.state)
            .paused
            .insert(client.to_string(), reason.clone());
        self.emit(Event::ClientPaused {
            client: client.to_string(),
            reason,
        });
    }

    /// The audit log failed: nothing more happens until the app restarts (design 12).
    fn stop(&self) {
        let ids: Vec<String> = {
            let mut st = lock(&self.state);
            st.stopped = true;
            st.windows.end_all();
            st.requests
                .values()
                .filter(|r| r.phase != Phase::Done)
                .map(|r| r.id.clone())
                .collect()
        };
        for id in ids {
            self.withdraw(&id, Status::Cancelled, Some(ErrorCode::AuditUnavailable));
        }
        self.emit(Event::AuditFailed);
    }

    async fn record(&self, event: &str, f: Map<String, Value>) -> bool {
        let (tx, rx) = oneshot::channel();
        self.audit.record(event, f, move |r| {
            let _ = tx.send(r.is_ok());
        });
        rx.await.unwrap_or(false)
    }

    fn list(
        &self,
        client: &str,
        filter: Option<&str>,
        limit: u32,
        cursor: Option<&str>,
    ) -> ToolResult {
        let now = jiff::Timestamp::now();
        // Copy out and release the lock before asking the app's resolver.
        let (grants, suspended) = {
            let st = lock(&self.state);
            let grants: Vec<_> = st
                .grants
                .list()
                .iter()
                .filter(|g| g.client == client && !g.is_expired(now))
                .cloned()
                .collect();
            (grants, st.suspended.clone())
        };
        let filter = filter.map(str::to_lowercase);
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for g in &grants {
            for p in &g.profiles {
                if suspended.contains_key(&(g.id.clone(), p.profile_id.clone()))
                    || !seen.insert(p.profile_id.clone())
                {
                    continue;
                }
                let Some(live) = self.profiles.live(&p.profile_id) else {
                    continue;
                };
                let folder = live.folder.join("/");
                if let Some(f) = &filter
                    && !p.name.to_lowercase().contains(f.as_str())
                    && !folder.to_lowercase().contains(f.as_str())
                {
                    continue;
                }
                let (dest, via) = destination(p);
                out.push(ProfileInfo {
                    profile_id: p.profile_id.clone(),
                    name: sanitise_line(&p.name, 120),
                    folder: sanitise_line(&folder, 200),
                    environment: live.class.as_str().to_string(),
                    address: g.show_addresses.then_some(dest),
                    via: if g.show_addresses { via } else { Vec::new() },
                    capabilities: vec!["exec".into()],
                    approval: "each".into(),
                    expires_at: g.expires.clone(),
                });
            }
        }
        let start: usize = cursor.and_then(|c| c.parse().ok()).unwrap_or(0);
        let total = out.len();
        let page: Vec<ProfileInfo> = out.into_iter().skip(start).take(limit as usize).collect();
        let mut r = ToolResult::status(Status::Ok);
        let end = start + page.len();
        r.next_cursor = (end < total).then(|| end.to_string());
        r.profiles = Some(page);
        r
    }

    #[allow(clippy::too_many_arguments)]
    async fn submit(
        this: &Arc<Inner>,
        conn: ConnectionId,
        client: &str,
        profile_id: &str,
        command: String,
        timeout_s: u32,
        max_output_bytes: u32,
        reason: Option<String>,
        progress: Progress,
    ) -> Result<String, Box<ToolResult>> {
        let now = jiff::Timestamp::now();
        // Grant, class and pins.
        let (grant, pinned, show_address, grant_timeout, grant_output) = {
            let st = lock(&this.state);
            let Some((g, p)) = st.grants.covering(client, profile_id, now).next() else {
                let expired = st.grants.list().iter().any(|g| {
                    g.client == client && g.profiles.iter().any(|p| p.profile_id == profile_id)
                });
                return Err(Box::new(err(if expired {
                    ErrorCode::GrantExpired
                } else {
                    ErrorCode::NotGranted
                })));
            };
            if st
                .suspended
                .contains_key(&(g.id.clone(), profile_id.to_string()))
            {
                return Err(Box::new(err(ErrorCode::GrantSuspended)));
            }
            (
                g.id.clone(),
                p.clone(),
                g.show_addresses,
                g.timeout_s,
                g.max_output_bytes,
            )
        };
        let Some(live) = this.profiles.live(profile_id) else {
            return Err(Box::new(err(ErrorCode::NotGranted)));
        };
        let class = match check_pin(&pinned, &live.pin, live.class) {
            PinCheck::Unchanged => live.class,
            PinCheck::Stricter(c) => {
                lock(&this.state).windows.end_profile(profile_id);
                c
            }
            PinCheck::NotGrantable => return Err(Box::new(err(ErrorCode::NotGranted))),
            PinCheck::Suspend(changes) => {
                lock(&this.state)
                    .suspended
                    .insert((grant.clone(), profile_id.to_string()), false);
                this.emit(Event::GrantSuspended {
                    grant,
                    profile_id: profile_id.to_string(),
                    changes,
                    host_key: false,
                });
                return Err(Box::new(err(ErrorCode::GrantSuspended)));
            }
        };
        let class_rules = rules(class);
        if !class_rules.grantable {
            return Err(Box::new(err(ErrorCode::NotGranted)));
        }
        // The known-secret tripwire on the command text (review R2-M6): refused like a hit in output; the audit
        // record has the shape of every refused-before-card record (hash only).
        let needles = Needles::new();
        if needles.hit_in(command.as_bytes()) {
            let ok = this
                .record(
                    "command_refused",
                    fields(&[
                        ("client", client.into()),
                        ("profile", profile_id.into()),
                        ("command_sha256", sha256_hex(&command).into()),
                    ]),
                )
                .await;
            if !ok {
                this.stop();
                return Err(Box::new(err(ErrorCode::AuditUnavailable)));
            }
            this.pause(client, PauseReason::KnownSecret);
            return Err(Box::new(ToolResult::status(Status::Withheld)));
        }
        let timeout = Duration::from_secs(u64::from(
            grant_timeout.map_or(timeout_s, |g| timeout_s.min(g)),
        ));
        let max_output =
            grant_output.map_or(max_output_bytes, |g| max_output_bytes.min(g)) as usize;
        let key = RepeatKey {
            client: client.to_string(),
            grant: grant.clone(),
            profile: profile_id.to_string(),
            connection: conn,
        };
        // Limits, duplicates, the request id.
        let (id, number, new_command) =
            {
                let mut st = lock(&this.state);
                let open = st
                    .requests
                    .values()
                    .filter(|r| r.client == client && r.phase != Phase::Done)
                    .count();
                if open >= limits::QUEUE_PER_CLIENT {
                    return Err(Box::new(err(ErrorCode::Busy)));
                }
                if st.requests.values().any(|r| {
                    r.conn == conn && matches!(r.phase, Phase::Connecting | Phase::Running)
                }) {
                    return Err(Box::new(err(ErrorCode::Busy)));
                }
                if let Some(dup) = st.requests.values().find(|r| {
                    r.phase == Phase::Pending
                        && r.conn == conn
                        && r.client == client
                        && r.profile.profile_id == profile_id
                        && r.command == command
                }) {
                    return Ok(dup.id.clone());
                }
                st.next_request += 1;
                let n = st.next_request;
                let new_command = !st.approved_before.contains(&(
                    grant.clone(),
                    profile_id.to_string(),
                    command.clone(),
                ));
                (new_request_id(n), n, new_command)
            };
        let reason = reason.map(|r| sanitise_line(&r, limits::REASON_MAX));
        let (dest, via) = destination(&pinned);
        let (tx, rx) = oneshot::channel();
        this.audit.record_request(
            number,
            "command_requested",
            fields(&[
                ("request_id", id.clone().into()),
                ("client", client.into()),
                ("grant", grant.clone().into()),
                ("profile", profile_id.into()),
                ("class", class.as_str().into()),
                ("destination", dest.clone().into()),
                ("command", command.clone().into()),
                ("reason", reason.clone().map_or(Value::Null, Value::from)),
            ]),
            move |r| {
                let _ = tx.send(r.ok());
            },
        );
        let Some(token) = rx.await.ok().flatten() else {
            this.stop();
            return Err(Box::new(err(ErrorCode::AuditUnavailable)));
        };
        let (cancel, _) = watch::channel(false);
        let (changed, _) = watch::channel(0u64);
        let req = Request {
            id: id.clone(),
            client: client.to_string(),
            conn,
            grant: grant.clone(),
            profile: pinned.clone(),
            class,
            command: command.clone(),
            timeout,
            max_output,
            show_address,
            phase: Phase::Pending,
            result: None,
            token: Some(token),
            shown_at: None,
            armed_after: limits::ARMING,
            fetched_at: None,
            finished_at: None,
            cancel,
            changed,
            progress: None,
        };
        // An exact-repeat window the human opened covers identical bytes only (LAB only).
        let window = {
            let mut st = lock(&this.state);
            st.requests.insert(id.clone(), req);
            if class_rules.repeat_window {
                st.windows.take(&key, &command, Instant::now().into_std())
            } else {
                None
            }
        };
        progress(Status::PendingApproval);
        match window {
            Some(run) => {
                Inner::approve(
                    this,
                    &id,
                    Decision::ApprovedByWindow {
                        window: run.window,
                        run: run.run,
                    },
                    progress,
                );
            }
            None => {
                let armed_after = {
                    let mut st = lock(&this.state);
                    let d = st.velocity.arming_delay(Instant::now().into_std());
                    if let Some(r) = st.requests.get_mut(&id) {
                        r.shown_at = Some(Instant::now());
                        r.armed_after = d;
                        r.progress = Some(progress);
                    }
                    d
                };
                this.emit(Event::Approval(ApprovalCard {
                    request_id: id.clone(),
                    client: client.to_string(),
                    profile_id: profile_id.to_string(),
                    profile_name: sanitise_line(&pinned.name, 120),
                    class,
                    destination: dest,
                    via,
                    command,
                    reason,
                    new_command,
                    repeat_allowed: class_rules.repeat_window,
                    armed_after,
                }));
                // Unanswered cards expire.
                let weak = Arc::downgrade(this);
                let rid = id.clone();
                this.rt.spawn(async move {
                    tokio::time::sleep(limits::APPROVAL_WAIT).await;
                    if let Some(inner) = weak.upgrade() {
                        let pending = lock(&inner.state)
                            .requests
                            .get(&rid)
                            .is_some_and(|r| r.phase == Phase::Pending);
                        if pending {
                            inner.withdraw(&rid, Status::Expired, None);
                        }
                    }
                });
            }
        }
        Ok(id)
    }

    fn decide(
        this: &Arc<Inner>,
        request_id: &str,
        decision: UserDecision,
    ) -> Result<(), DecideError> {
        let now = Instant::now();
        match decision {
            UserDecision::Approve { repeat } => {
                {
                    let mut st = lock(&this.state);
                    let r = st
                        .requests
                        .get(request_id)
                        .ok_or(DecideError::UnknownRequest)?;
                    if r.phase != Phase::Pending {
                        return Err(DecideError::NotPending);
                    }
                    // The service enforces the arming time too (review R2-M12).
                    if r.shown_at
                        .is_none_or(|t| now.duration_since(t) < r.armed_after)
                    {
                        return Err(DecideError::NotArmed);
                    }
                    let key = RepeatKey {
                        client: r.client.clone(),
                        grant: r.grant.clone(),
                        profile: r.profile.profile_id.clone(),
                        connection: r.conn,
                    };
                    let (class, cmd) = (r.class, r.command.clone());
                    if let Some(len) = repeat {
                        if !rules(class).repeat_window || !limits::REPEAT_WINDOWS.contains(&len) {
                            return Err(DecideError::RepeatNotAllowed);
                        }
                        st.windows.open(key.clone(), &cmd, len, now.into_std());
                    }
                    st.velocity.record_approval(now.into_std());
                    st.approved_before.insert((key.grant, key.profile, cmd));
                }
                let progress = lock(&this.state)
                    .requests
                    .get_mut(request_id)
                    .and_then(|r| r.progress.take())
                    .unwrap_or_else(|| Arc::new(|_| {}));
                Inner::approve(this, request_id, Decision::ApprovedByUser, progress);
                Ok(())
            }
            UserDecision::Reject { note } => {
                let client = {
                    let st = lock(&this.state);
                    let r = st
                        .requests
                        .get(request_id)
                        .ok_or(DecideError::UnknownRequest)?;
                    if r.phase != Phase::Pending {
                        return Err(DecideError::NotPending);
                    }
                    r.client.clone()
                };
                let note = note.map(|n| sanitise_line(&n, limits::REASON_MAX));
                let this2 = this.clone();
                let rid = request_id.to_string();
                this.rt.spawn(async move {
                    let ok = this2
                        .record(
                            "rejected",
                            fields(&[
                                ("request_id", rid.clone().into()),
                                ("note", note.clone().map_or(Value::Null, Value::from)),
                            ]),
                        )
                        .await;
                    if !ok {
                        this2.stop();
                        return;
                    }
                    this2.finish(&rid, |r| {
                        let mut t = ToolResult::status(Status::Rejected);
                        t.note = note;
                        t.request_id = Some(r.id.clone());
                        t
                    });
                    let pause = {
                        let mut st = lock(&this2.state);
                        st.rejections
                            .entry(client.clone())
                            .or_default()
                            .record(Instant::now().into_std())
                    };
                    if pause {
                        this2.pause(&client, PauseReason::Rejections);
                    }
                });
                Ok(())
            }
        }
    }

    /// Writes the approval record, then connects and runs. Nothing is sent before the record is on disk.
    fn approve(this: &Arc<Inner>, request_id: &str, decision: Decision, progress: Progress) {
        let token = {
            let mut st = lock(&this.state);
            let Some(r) = st.requests.get_mut(request_id) else {
                return;
            };
            if r.phase != Phase::Pending {
                return;
            }
            r.phase = Phase::Connecting;
            r.token.take()
        };
        let Some(token) = token else { return };
        this.emit(Event::RequestEnded {
            request_id: request_id.to_string(),
        });
        let this2 = this.clone();
        let rid = request_id.to_string();
        this.rt.spawn(async move {
            let (tx, rx) = oneshot::channel();
            this2
                .audit
                .record_approval(token, decision, Map::new(), move |r| {
                    let _ = tx.send(r.ok());
                });
            let Some(_decision) = rx.await.ok().flatten() else {
                this2.stop();
                return;
            };
            progress(Status::Connecting);
            Inner::execute(&this2, &rid, progress).await;
        });
    }

    async fn execute(this: &Arc<Inner>, request_id: &str, progress: Progress) {
        let (pin, command, timeout, max_output, cancel) = {
            let st = lock(&this.state);
            let Some(r) = st.requests.get(request_id) else {
                return;
            };
            if r.phase == Phase::Done {
                return;
            }
            (
                r.profile.clone(),
                r.command.clone(),
                r.timeout,
                r.max_output,
                r.cancel.subscribe(),
            )
        };
        let cfg = match connect::config(&pin, this.config.known_hosts.clone(), &this.secrets) {
            Ok(c) => c,
            Err(e) => {
                let code = match e {
                    SpecError::ProxySignInNeeded => ErrorCode::SignInNeeded,
                    SpecError::BadHostKey { .. } | SpecError::BadProxy => ErrorCode::Internal,
                };
                this.finish_with(request_id, ToolResult::error(code), Status::NotStarted)
                    .await;
                return;
            }
        };
        let hops = pin
            .hops()
            .map(|h| HopCredential {
                credential: h.credential.clone(),
                host: h.host.clone(),
                port: h.port,
                user: h.user.clone(),
            })
            .collect();
        let this2 = this.clone();
        let rid = request_id.to_string();
        let p2 = progress.clone();
        let outcome = exec::run(
            cfg,
            hops,
            this.secrets.clone(),
            ExecRequest {
                command,
                timeout,
                max_output,
            },
            Needles::new(),
            cancel,
            move || {
                if let Some(r) = lock(&this2.state).requests.get_mut(&rid) {
                    r.phase = Phase::Running;
                }
                p2(Status::Running);
            },
        )
        .await;
        let client = lock(&this.state)
            .requests
            .get(request_id)
            .map(|r| (r.client.clone(), r.grant.clone()));
        if outcome.pin_mismatch
            && let Some((_, grant)) = &client
        {
            lock(&this.state)
                .suspended
                .insert((grant.clone(), pin.profile_id.clone()), true);
            this.emit(Event::GrantSuspended {
                grant: grant.clone(),
                profile_id: pin.profile_id.clone(),
                changes: Vec::new(),
                host_key: true,
            });
        }
        if outcome.status == Status::Withheld
            && let Some((client, _)) = &client
        {
            this.pause(client, PauseReason::KnownSecret);
        }
        let mut r = ToolResult::status(outcome.status);
        r.error = outcome.error;
        r.exit_code = outcome.exit_code;
        r.exit_signal = outcome.exit_signal;
        r.duration_ms = Some(u64::try_from(outcome.duration.as_millis()).unwrap_or(u64::MAX));
        if let Some(c) = outcome.output {
            let conv = |s: myxterm_agent_policy::capture::StreamText| StreamOut {
                head: s.head,
                tail: s.tail,
                omitted_bytes: s.omitted_bytes,
                total_bytes: s.total_bytes,
            };
            r.stdout = Some(conv(c.stdout));
            r.stderr = Some(conv(c.stderr));
        }
        this.finish_with(request_id, r, outcome.status).await;
    }

    /// Records the end of a request that ran (or tried to) and stores its result.
    async fn finish_with(&self, request_id: &str, result: ToolResult, status: Status) {
        let stdout = result.stdout.as_ref().map_or(0, |s| s.total_bytes);
        let stderr = result.stderr.as_ref().map_or(0, |s| s.total_bytes);
        let ok = self
            .record(
                "command_finished",
                fields(&[
                    ("request_id", request_id.into()),
                    (
                        "status",
                        serde_json::to_value(status).unwrap_or(Value::Null),
                    ),
                    (
                        "exit_code",
                        result.exit_code.map_or(Value::Null, Value::from),
                    ),
                    ("stdout_bytes", stdout.into()),
                    ("stderr_bytes", stderr.into()),
                ]),
            )
            .await;
        self.finish(request_id, move |r| {
            let mut t = result;
            t.request_id = Some(r.id.clone());
            t.audit_degraded = !ok;
            t
        });
        if !ok {
            self.stop();
        }
    }

    fn finish(&self, request_id: &str, make: impl FnOnce(&Request) -> ToolResult) {
        let mut st = lock(&self.state);
        let Some(r) = st.requests.get_mut(request_id) else {
            return;
        };
        if r.phase == Phase::Done {
            return;
        }
        let mut t = make(r);
        if let Some(h) = &mut t.host {
            if !r.show_address {
                h.address = None;
            }
        } else {
            t.host = Some(HostInfo {
                profile_id: r.profile.profile_id.clone(),
                name: sanitise_line(&r.profile.name, 120),
                environment: r.class.as_str().into(),
                address: r.show_address.then(|| destination(&r.profile).0),
            });
        }
        r.result = Some(t);
        r.phase = Phase::Done;
        r.progress = None;
        r.finished_at = Some(Instant::now());
        r.changed.send_modify(|n| *n += 1);
        let client = r.client.clone();
        prune(&mut st, &client);
    }

    /// Ends a request that is not running anything (pending), or cancels a running one.
    fn withdraw(&self, request_id: &str, status: Status, error: Option<ErrorCode>) {
        let phase = {
            let st = lock(&self.state);
            match st.requests.get(request_id) {
                Some(r) => r.phase,
                None => return,
            }
        };
        match phase {
            Phase::Pending => {
                self.emit(Event::RequestEnded {
                    request_id: request_id.to_string(),
                });
                let id = request_id.to_string();
                self.audit.record(
                    "withdrawn",
                    fields(&[
                        ("request_id", id.into()),
                        (
                            "status",
                            serde_json::to_value(status).unwrap_or(Value::Null),
                        ),
                    ]),
                    |_| {},
                );
                self.finish(request_id, |r| {
                    let mut t = ToolResult::status(status);
                    t.error = error;
                    t.request_id = Some(r.id.clone());
                    t
                });
            }
            Phase::Connecting | Phase::Running => {
                if let Some(r) = lock(&self.state).requests.get(request_id) {
                    let _ = r.cancel.send(true);
                }
            }
            Phase::Done => {}
        }
    }

    fn cancel(&self, client: &str, request_id: &str) -> ToolResult {
        let known = lock(&self.state)
            .requests
            .get(request_id)
            .is_some_and(|r| r.client == client);
        if !known {
            return err(ErrorCode::UnknownRequest);
        }
        self.withdraw(request_id, Status::Cancelled, None);
        let mut r = ToolResult::status(Status::Ok);
        r.request_id = Some(request_id.to_string());
        r
    }

    /// Waits up to `wait_s` for the request to end, then answers with its state.
    async fn wait(&self, client: &str, request_id: &str, wait_s: u32) -> ToolResult {
        let mut rx = {
            let st = lock(&self.state);
            match st.requests.get(request_id) {
                Some(r) if r.client == client => r.changed.subscribe(),
                _ => return err(ErrorCode::UnknownRequest),
            }
        };
        let deadline = Instant::now() + Duration::from_secs(u64::from(wait_s));
        loop {
            {
                let mut st = lock(&self.state);
                let Some(r) = st.requests.get_mut(request_id) else {
                    return err(ErrorCode::UnknownRequest);
                };
                if r.phase == Phase::Done {
                    r.fetched_at.get_or_insert_with(Instant::now);
                    return r.result.clone().unwrap_or_else(|| err(ErrorCode::Internal));
                }
                if Instant::now() >= deadline {
                    let mut t = ToolResult::status(match r.phase {
                        Phase::Pending => Status::PendingApproval,
                        Phase::Connecting => Status::Connecting,
                        _ => Status::Running,
                    });
                    t.request_id = Some(r.id.clone());
                    return t;
                }
            }
            if tokio::time::timeout_at(deadline, rx.changed())
                .await
                .is_err()
            {
                continue;
            }
        }
    }
}

/// Drops finished results of `client` beyond the kept number, and fetched ones older than the keep time.
fn prune(st: &mut State, client: &str) {
    let now = Instant::now();
    st.requests.retain(|_, r| {
        !(r.phase == Phase::Done
            && r.fetched_at
                .is_some_and(|f| now.duration_since(f) > limits::RESULT_KEEP_AFTER_FETCH))
    });
    let mut done: Vec<(Instant, String)> = st
        .requests
        .values()
        .filter(|r| r.client == client && r.phase == Phase::Done)
        .map(|r| (r.finished_at.unwrap_or(now), r.id.clone()))
        .collect();
    if done.len() > limits::RESULTS_KEPT {
        done.sort();
        for (_, id) in done.iter().take(done.len() - limits::RESULTS_KEPT) {
            st.requests.remove(id);
        }
    }
}
