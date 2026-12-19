//! The agent connection, built from a grant's pins only (review R2-M3, R2-M4, R2-M5).
//!
//! The live profile is never used to connect: it is only compared with the pins (a difference suspends the grant).
//! So a field forgotten in the comparison can cause a missed suspension, never a connection nobody approved.

use myxterm_agent_policy::grants::{AgentPin, HopPin, ProfilePin, ProxyPin};
use myxterm_ssh::{
    AgentConnectSpec, AgentSource, AuthMethods, ConnectConfig, HopConfig, HostKeyPin,
    LegacyAlgorithms, Proxy, ProxyAuth, ProxyKind, ProxyServer, Secret,
};
use std::path::PathBuf;
use std::sync::Arc;

/// Stored secrets for agent connections. Implemented by the app over the vault.
pub trait Secrets: Send + Sync + 'static {
    /// The saved password `credential`, **only** if its keychain scope names exactly this host and port and its user is
    /// `user` (an empty or wildcard scope never qualifies), and only if it is a plain stored secret: never one from an
    /// external password-manager program and never one that requires presence (review R2-M5). Blocking; called off the
    /// async executor.
    fn exact_scope_password(
        &self,
        credential: &str,
        host: &str,
        port: u16,
        user: &str,
    ) -> Option<Secret>;
}

/// No stored secrets (tests; a locked store).
pub struct NoSecrets;

impl Secrets for NoSecrets {
    fn exact_scope_password(&self, _: &str, _: &str, _: u16, _: &str) -> Option<Secret> {
        None
    }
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

fn proxy(p: &ProxyPin, secrets: &Arc<dyn Secrets>) -> Result<ProxyServer, SpecError> {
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
            let (secrets, c, h, port, u2) =
                (secrets.clone(), c.clone(), host.clone(), *port, u.clone());
            Some(ProxyAuth {
                username: u.clone(),
                password: Arc::new(move || {
                    let (secrets, c, h, u2) = (secrets.clone(), c.clone(), h.clone(), u2.clone());
                    Box::pin(async move {
                        let got = tokio::task::spawn_blocking(move || {
                            secrets.exact_scope_password(&c, &h, port, &u2)
                        })
                        .await
                        .ok()
                        .flatten();
                        match got {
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
    secrets: &Arc<dyn Secrets>,
) -> Result<ConnectConfig, SpecError> {
    let mut pinned_host_keys = Vec::new();
    for (i, h) in pin.hops().enumerate() {
        pinned_host_keys.push(
            HostKeyPin::from_openssh(&h.host_key).map_err(|_| SpecError::BadHostKey { hop: i })?,
        );
    }
    let proxy = match (&pin.proxy, pin.proxy_command.is_empty()) {
        (Some(_), false) => return Err(SpecError::BadProxy),
        (Some(p), true) => Some(Proxy::Server(proxy(p, secrets)?)),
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
