//! The agent connection, built from a grant's pins only (review R2-M3, R2-M4, R2-M5).
//!
//! The live profile is never used to connect: it is only compared with the pins (a difference suspends the grant).
//! So a field forgotten in the comparison can cause a missed suspension, never a connection nobody approved.

use myxterm_agent_policy::grants::{AgentPin, HopPin, ProfilePin, ProxyPin};
use myxterm_agent_policy::tripwire::{NeedleRefused, Needles};
use myxterm_ssh::{
    AgentConnectSpec, AgentSource, AuthMethods, ConnectConfig, HopConfig, HostKeyPin,
    LegacyAlgorithms, Proxy, ProxyAuth, ProxyKind, ProxyServer, Secret,
};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// Where a stored secret would go (review S8): the vault adapter applies its destination rules per use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretUse {
    /// The SSH password prompt of hop `n` (jumps first, then the target), inside SSH encryption.
    SshHop(usize),
    /// The proxy in front of the first hop: SOCKS5 and HTTP proxies get it **in clear** from a peer nobody verified.
    Proxy,
}

/// Stored secrets for agent connections. Implemented by the app over the vault.
pub trait Secrets: Send + Sync + 'static {
    /// The saved password `credential`, **only** if its keychain scope names exactly this host and port and its user is
    /// `user` (an empty or wildcard scope never qualifies), only if it is a plain stored secret (never one from an
    /// external password-manager program, never one that requires presence, review R2-M5), and only if the vault's
    /// destination rules allow it for `used_for` (a secret marked "encrypted transport only" is never given for
    /// [`SecretUse::Proxy`]). Blocking; called off the async executor.
    fn exact_scope_password(
        &self,
        credential: &str,
        host: &str,
        port: u16,
        user: &str,
        used_for: SecretUse,
    ) -> Option<Secret>;
}

/// No stored secrets (tests; a locked store).
pub struct NoSecrets;

impl Secrets for NoSecrets {
    fn exact_scope_password(
        &self,
        _: &str,
        _: &str,
        _: u16,
        _: &str,
        _: SecretUse,
    ) -> Option<Secret> {
        None
    }
}

/// A stored secret is about to be sent (`released`), or was refused for scope (review S11). The hook writes the audit
/// record (credential id and use, never the secret) and answers whether it is on disk; a secret is sent only after a
/// `true`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub credential: String,
    pub used_for: SecretUse,
    pub released: bool,
}

pub type ReleaseHook =
    Arc<dyn Fn(Release) -> Pin<Box<dyn Future<Output = bool> + Send>> + Send + Sync>;

/// What a connection may release, and where the released secrets go (the run's known-secret tripwire).
#[derive(Clone)]
pub struct Releaser {
    pub secrets: Arc<dyn Secrets>,
    pub hook: ReleaseHook,
    pub needles: Arc<Mutex<Needles>>,
}

/// Asks the store under the exact-scope rule, records the release (or the refusal), adds the secret to the needles.
pub(crate) async fn release(
    r: &Releaser,
    credential: &str,
    host: &str,
    port: u16,
    user: &str,
    used_for: SecretUse,
) -> Option<Secret> {
    let (secrets, c, h, u) = (
        r.secrets.clone(),
        credential.to_string(),
        host.to_string(),
        user.to_string(),
    );
    let got = tokio::task::spawn_blocking(move || {
        secrets.exact_scope_password(&c, &h, port, &u, used_for)
    })
    .await
    .ok()
    .flatten();
    // A secret the tripwire can't hold (the run's needle store is full) is not released (re-check R2); one too short to
    // match reliably still goes to its host.
    let got = got.filter(|s| match r.needles.lock() {
        Ok(mut n) => !matches!(n.add(s.expose().as_bytes()), Err(NeedleRefused::TooMany)),
        Err(_) => false,
    });
    let recorded = (r.hook)(Release {
        credential: credential.to_string(),
        used_for,
        released: got.is_some(),
    })
    .await;
    let s = got.filter(|_| recorded)?;
    Some(s)
}

/// Why a grant's pins don't make a connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    /// A pinned host key does not parse: the grant is damaged.
    BadHostKey { hop: usize },
    /// Unknown proxy kind, or a proxy and a ProxyCommand together.
    BadProxy,
    /// The proxy needs a user name without a saved password: the human must sign in.
    ProxySignInNeeded,
}

fn legacy(p: &myxterm_agent_policy::grants::LegacyPin) -> LegacyAlgorithms {
    let myxterm_agent_policy::grants::LegacyPin {
        sha1_kex,
        group1_kex,
        ssh_rsa_host_key,
        cbc_ciphers,
        hmac_sha1,
        rsa_sha1_user_sig,
    } = *p;
    LegacyAlgorithms {
        sha1_kex,
        group1_kex,
        ssh_rsa_host_key,
        cbc_ciphers,
        hmac_sha1,
        rsa_sha1_user_sig,
    }
}

/// One hop, every field named.
pub fn hop_config(h: &HopPin) -> HopConfig {
    let HopPin {
        host,
        port,
        user,
        credential: _, // released by the broker, under the exact-scope rule
        identity_files,
        default_identities,
        identity_fingerprints,
        methods,
        legacy: legacy_pin,
        host_key: _, // the pin list of the connection
    } = h;
    HopConfig {
        host: host.clone(),
        port: *port,
        user: user.clone(),
        identity_files: identity_files.iter().map(PathBuf::from).collect(),
        default_identity_files: if *default_identities {
            myxterm_ssh::default_identity_files()
        } else {
            Vec::new()
        },
        identity_fingerprints: identity_fingerprints.clone(),
        methods: AuthMethods {
            agent: methods.agent,
            key_files: methods.key_files,
            password: methods.password,
            keyboard_interactive: methods.keyboard_interactive,
        },
        legacy: legacy(legacy_pin),
    }
}

fn proxy(p: &ProxyPin, rel: &Releaser) -> Result<ProxyServer, SpecError> {
    let ProxyPin {
        kind,
        host,
        port,
        username,
        credential,
    } = p;
    let kind = ProxyKind::parse(kind).ok_or(SpecError::BadProxy)?;
    let auth = match (username, credential) {
        (None, _) => None,
        (Some(_), None) => return Err(SpecError::ProxySignInNeeded),
        (Some(u), Some(c)) => {
            let (rel, c, h, port, u2) = (rel.clone(), c.clone(), host.clone(), *port, u.clone());
            Some(ProxyAuth {
                username: u.clone(),
                password: Arc::new(move || {
                    let (rel, c, h, u2) = (rel.clone(), c.clone(), h.clone(), u2.clone());
                    Box::pin(async move {
                        match release(&rel, &c, &h, port, &u2, SecretUse::Proxy).await {
                            Some(s) => Ok(zeroize::Zeroizing::new(s.expose().to_string())),
                            None => {
                                Err("this saved proxy password is not limited to this proxy".into())
                            }
                        }
                    })
                }),
                on_rejected: None,
            })
        }
    };
    Ok(ProxyServer {
        kind,
        host: host.clone(),
        port: *port,
        auth,
    })
}

/// The connection of a request on `pin`.
pub fn config(
    pin: &ProfilePin,
    known_hosts: Vec<PathBuf>,
    rel: &Releaser,
) -> Result<ConnectConfig, SpecError> {
    let mut pinned_host_keys = Vec::new();
    for (i, h) in pin.hops().enumerate() {
        pinned_host_keys.push(
            HostKeyPin::from_openssh(&h.host_key).map_err(|_| SpecError::BadHostKey { hop: i })?,
        );
    }
    let proxy = match (&pin.proxy, pin.proxy_command.is_empty()) {
        (Some(_), false) => return Err(SpecError::BadProxy),
        (Some(p), true) => Some(Proxy::Server(proxy(p, rel)?)),
        (None, false) => Some(Proxy::Command(pin.proxy_command.clone())),
        (None, true) => None,
    };
    let agent = match &pin.agent {
        AgentPin::Env => AgentSource::Env,
        AgentPin::Disabled => AgentSource::Disabled,
        AgentPin::Path(p) => AgentSource::Path(PathBuf::from(p)),
    };
    Ok(ConnectConfig::for_agent(AgentConnectSpec {
        target: hop_config(&pin.target),
        jumps: pin.jumps.iter().map(hop_config).collect(),
        known_hosts,
        agent,
        proxy,
        pinned_host_keys,
    }))
}
