//! #346, SSH-015: per-hop legacy algorithms against the in-process server. Each switch is separate, never automatic,
//! offered after every modern name, and applies only to the hop it is set on.

mod support;

use myxterm_ssh::{
    AgentSource, ConnectConfig, Error, HopConfig, KnownHosts, LegacyAlgorithms, PromptKindTag,
    connect,
};
use russh::MethodKind;
use std::path::{Path, PathBuf};
use std::time::Duration;
use support::*;

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let kh = d.path().join("known_hosts");
    (d, kh)
}

fn trust(known_hosts: &Path, server: &TestServer) {
    KnownHosts::add(
        known_hosts,
        "127.0.0.1",
        server.port(),
        &server.host_key,
        false,
    )
    .unwrap();
}

fn cfg(server: &TestServer, known_hosts: &Path, legacy: LegacyAlgorithms) -> ConnectConfig {
    let mut hop = HopConfig::new("127.0.0.1", server.port(), "tester");
    hop.legacy = legacy;
    let mut c = ConnectConfig::new(hop, vec![known_hosts.to_path_buf()]);
    c.agent = AgentSource::Disabled;
    c.timeout = Duration::from_secs(5);
    c
}

fn old_server(seed: u8, opts: ServerOpts) -> TestServer {
    TestServer::start(
        seed,
        ServerOpts {
            methods: vec![MethodKind::Password],
            password: Some("pw".into()),
            ..opts
        },
    )
}

const NONE: LegacyAlgorithms = LegacyAlgorithms {
    rsa_sha1_user_sig: false,
    sha1_kex: false,
    group1_kex: false,
    ssh_rsa_host_key: false,
    cbc_ciphers: false,
    hmac_sha1: false,
};

const ALL: LegacyAlgorithms = LegacyAlgorithms {
    rsa_sha1_user_sig: true,
    sha1_kex: true,
    group1_kex: true,
    ssh_rsa_host_key: true,
    cbc_ciphers: true,
    hmac_sha1: true,
};

fn protocol_message(e: &Error) -> String {
    match e {
        Error::Protocol { message, .. } => message.clone(),
        other => panic!("expected a protocol error, got {other}"),
    }
}

/// A device that offers only SHA-1 key exchange: refused by default with a hint naming the switch (never retried),
/// signed in with the switch, and the strip's "in use" list names the exchange.
#[tokio::test]
async fn sha1_key_exchange_needs_its_switch_and_is_reported() {
    let server = old_server(
        30,
        ServerOpts {
            kex: Some(vec![russh::kex::DH_G14_SHA1]),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let err = connect(cfg(&server, &kh, NONE), ScriptBroker::new(vec![]))
        .await
        .unwrap_err();
    let msg = protocol_message(&err);
    assert!(msg.contains("\"SHA-1 key exchange\""), "{msg}");
    assert_eq!(server.count("auth:"), 0, "nothing sent; no automatic retry");

    // group1 alone does not add group14-sha1: the switches are separate.
    let g1 = LegacyAlgorithms {
        group1_kex: true,
        ..NONE
    };
    assert!(
        connect(cfg(&server, &kh, g1), ScriptBroker::new(vec![]))
            .await
            .is_err()
    );

    let on = LegacyAlgorithms {
        sha1_kex: true,
        ..NONE
    };
    let conn = connect(
        cfg(&server, &kh, on),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    let hop = &conn.hops()[0];
    assert_eq!(
        hop.negotiated.as_ref().unwrap().kex,
        "diffie-hellman-group14-sha1"
    );
    assert_eq!(
        hop.legacy_used,
        vec!["key exchange diffie-hellman-group14-sha1"]
    );
}

/// group1-sha1 (1024-bit) has its own switch: SHA-1 key exchange alone doesn't offer it.
#[tokio::test]
async fn group1_needs_its_own_switch() {
    let server = old_server(
        31,
        ServerOpts {
            kex: Some(vec![russh::kex::DH_G1_SHA1]),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let sha1 = LegacyAlgorithms {
        sha1_kex: true,
        ..NONE
    };
    let err = connect(cfg(&server, &kh, sha1), ScriptBroker::new(vec![]))
        .await
        .unwrap_err();
    assert!(protocol_message(&err).contains("group1 key exchange"));
    let g1 = LegacyAlgorithms {
        group1_kex: true,
        ..NONE
    };
    let conn = connect(
        cfg(&server, &kh, g1),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    assert_eq!(
        conn.hops()[0].legacy_used,
        vec!["key exchange diffie-hellman-group1-sha1"]
    );
}

/// The #346 MAC report: a server with `hmac-sha1` only, and an AES-CBC-only one. The MAC switch alone fixes the first
/// without adding CBC or SHA-1 key exchange.
#[tokio::test]
async fn cbc_and_hmac_sha1_are_separate_switches() {
    let mac_only = old_server(
        32,
        ServerOpts {
            ciphers: Some(vec![russh::cipher::AES_256_CTR]),
            macs: Some(vec![russh::mac::HMAC_SHA1]),
            ..Default::default()
        },
    );
    let (_d, kh) = tmp();
    trust(&kh, &mac_only);
    let err = connect(cfg(&mac_only, &kh, NONE), ScriptBroker::new(vec![]))
        .await
        .unwrap_err();
    assert!(protocol_message(&err).contains("\"hmac-sha1\""));
    let mac = LegacyAlgorithms {
        hmac_sha1: true,
        ..NONE
    };
    let conn = connect(
        cfg(&mac_only, &kh, mac),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    assert_eq!(conn.hops()[0].legacy_used, vec!["MAC hmac-sha1"]);
    drop(conn);

    let cbc_server = old_server(
        33,
        ServerOpts {
            ciphers: Some(vec![russh::cipher::AES_128_CBC]),
            macs: Some(vec![russh::mac::HMAC_SHA1_ETM]),
            ..Default::default()
        },
    );
    trust(&kh, &cbc_server);
    let err = connect(cfg(&cbc_server, &kh, mac), ScriptBroker::new(vec![]))
        .await
        .unwrap_err();
    assert!(protocol_message(&err).contains("\"CBC ciphers\""));
    let both = LegacyAlgorithms {
        hmac_sha1: true,
        cbc_ciphers: true,
        ..NONE
    };
    let conn = connect(
        cfg(&cbc_server, &kh, both),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    let used = &conn.hops()[0].legacy_used;
    assert!(used.contains(&"cipher aes128-cbc".to_string()), "{used:?}");
    assert!(
        used.contains(&"MAC hmac-sha1-etm@openssh.com".to_string()),
        "{used:?}"
    );
}

/// M5.1: with every switch on, a modern server negotiates exactly what it negotiates without them, and nothing is
/// reported as legacy.
#[tokio::test]
async fn a_modern_server_negotiates_the_same_with_every_switch_on() {
    let server = old_server(34, ServerOpts::default());
    let (_d, kh) = tmp();
    trust(&kh, &server);
    let off = connect(
        cfg(&server, &kh, NONE),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    let on = connect(
        cfg(&server, &kh, ALL),
        ScriptBroker::new(vec![password("pw")]),
    )
    .await
    .unwrap();
    let (a, b) = (
        off.hops()[0].negotiated.clone().unwrap(),
        on.hops()[0].negotiated.clone().unwrap(),
    );
    assert_eq!(
        (&a.kex, &a.host_key, &a.cipher, &a.mac),
        (&b.kex, &b.host_key, &b.cipher, &b.mac)
    );
    assert!(
        on.hops()[0].legacy_used.is_empty(),
        "{:?}",
        on.hops()[0].legacy_used
    );
}

fn rsa_host_key(dir: &Path) -> Option<russh::keys::PrivateKey> {
    let path = dir.join("host_rsa");
    let made = std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "rsa", "-b", "2048", "-N", "", "-C", "", "-f"])
        .arg(&path)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    made.then(|| russh::keys::load_secret_key(&path, None).unwrap())
}

/// M5.5: an `ssh-rsa`-only device. Without the switch: refused with a hint. With it: an unknown key is asked for as
/// usual. A host known with another key (Ed25519) that now presents only `ssh-rsa` is the changed-key hard stop,
/// never a quiet first use.
#[tokio::test]
async fn ssh_rsa_host_key_is_opt_in_and_a_known_host_stays_a_changed_key() {
    let (d, kh) = tmp();
    let Some(key) = rsa_host_key(d.path()) else {
        eprintln!("SKIP: ssh-keygen not available");
        return;
    };
    let server = old_server(
        35,
        ServerOpts {
            host_key: Some((key, vec![russh::keys::Algorithm::Rsa { hash: None }])),
            ..Default::default()
        },
    );
    let err = connect(
        cfg(&server, &kh, NONE),
        ScriptBroker::new(vec![accept_host()]),
    )
    .await
    .unwrap_err();
    assert!(protocol_message(&err).contains("\"ssh-rsa host key\""));

    let rsa = LegacyAlgorithms {
        ssh_rsa_host_key: true,
        ..NONE
    };
    let broker = ScriptBroker::new(vec![accept_host(), password("pw")]);
    let conn = connect(cfg(&server, &kh, rsa), broker.clone())
        .await
        .unwrap();
    assert_eq!(broker.kinds()[0], (0, PromptKindTag::HostKey));
    assert_eq!(
        conn.hops()[0].negotiated.as_ref().unwrap().host_key,
        "ssh-rsa"
    );
    assert_eq!(conn.hops()[0].legacy_used, vec!["host key ssh-rsa"]);
    drop(conn);

    // Known with an Ed25519 key: the RSA key it presents now is a change.
    KnownHosts::add(
        &kh,
        "127.0.0.1",
        server.port(),
        &host_key_of(&ed25519(99)),
        false,
    )
    .unwrap();
    let before = server.count("auth:");
    let broker = ScriptBroker::new(vec![accept_host(), password("pw")]);
    let err = connect(cfg(&server, &kh, rsa), broker.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::HostKeyChanged { .. }), "{err}");
    assert!(broker.seen().is_empty(), "no first-use question");
    assert_eq!(server.count("auth:"), before, "nothing sent");
}

/// M5.2: the switches belong to the hop they are set on. A jump host that offers only SHA-1 key exchange is refused
/// although the target allows it; a legacy-only target behind a modern jump host connects with its own switch.
#[tokio::test]
async fn legacy_switches_apply_to_their_hop_only() {
    let legacy_only = old_server(
        36,
        ServerOpts {
            kex: Some(vec![russh::kex::DH_G14_SHA1]),
            ..Default::default()
        },
    );
    let modern = old_server(37, ServerOpts::default());
    let (_d, kh) = tmp();
    trust(&kh, &legacy_only);
    trust(&kh, &modern);
    let sha1 = LegacyAlgorithms {
        sha1_kex: true,
        ..NONE
    };

    // Jump = the legacy device, target modern with the switch: the jump hop never gets it.
    let c = cfg(&modern, &kh, sha1).with_jump(HopConfig::new("127.0.0.1", legacy_only.port(), "j"));
    let err = connect(c, ScriptBroker::new(vec![password("pw"), password("pw")]))
        .await
        .unwrap_err();
    match &err {
        Error::Protocol { hop, .. } => assert!(!hop.is_target(), "failed at the jump hop: {err}"),
        other => panic!("{other}"),
    }

    // Jump modern, target the legacy device with its own switch: connects; only the target reports legacy.
    let c = cfg(&legacy_only, &kh, sha1).with_jump(HopConfig::new("127.0.0.1", modern.port(), "j"));
    let conn = connect(c, ScriptBroker::new(vec![password("pw"), password("pw")]))
        .await
        .unwrap();
    assert!(conn.hops()[0].legacy_used.is_empty());
    assert_eq!(
        conn.hops()[1].legacy_used,
        vec!["key exchange diffie-hellman-group14-sha1"]
    );
}
