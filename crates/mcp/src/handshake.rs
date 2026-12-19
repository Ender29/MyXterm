//! The Windows bridge ↔ app handshake (design 5.3, review M10 of revision 1).
//!
//! Key: the client's 256-bit token `k`, kept only in Windows Credential Manager. HMAC-SHA-256, standard construction.
//! The transcript is `role ‖ version ‖ client_id ‖ nonce_b ‖ nonce_s`, every field length-prefixed, so no two
//! transcripts can be confused; the role labels differ, so neither side can pass the other's proof off as its own; both
//! nonces exist before either proof is computed, so no proof is valid in another session. The token never crosses the
//! pipe. It authenticates the **app to the bridge** (against pipe squatting by another account); it does not
//! authenticate a client against a process of the same user (design 2.1).

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// Nonce length, bytes.
pub const NONCE_LEN: usize = 32;
/// Token length, bytes.
pub const TOKEN_LEN: usize = 32;

const SERVER: &[u8] = b"myxterm-agent/1 server";
const BRIDGE: &[u8] = b"myxterm-agent/1 bridge";

/// Which side computes the proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Server,
    Bridge,
}

fn mac(
    token: &[u8; TOKEN_LEN],
    role: Role,
    version: u32,
    client_id: &str,
    nonce_b: &[u8; NONCE_LEN],
    nonce_s: &[u8; NONCE_LEN],
) -> Hmac<Sha256> {
    let mut m =
        <Hmac<Sha256> as KeyInit>::new_from_slice(token).expect("HMAC takes any key length");
    let label = match role {
        Role::Server => SERVER,
        Role::Bridge => BRIDGE,
    };
    for field in [
        label,
        &version.to_le_bytes()[..],
        client_id.as_bytes(),
        &nonce_b[..],
        &nonce_s[..],
    ] {
        m.update(&(field.len() as u32).to_le_bytes());
        m.update(field);
    }
    m
}

/// The proof `role` sends.
pub fn proof(
    token: &[u8; TOKEN_LEN],
    role: Role,
    version: u32,
    client_id: &str,
    nonce_b: &[u8; NONCE_LEN],
    nonce_s: &[u8; NONCE_LEN],
) -> [u8; 32] {
    mac(token, role, version, client_id, nonce_b, nonce_s)
        .finalize()
        .into_bytes()
        .into()
}

/// Checks a proof claimed to come from `role`, in constant time.
pub fn verify(
    token: &[u8; TOKEN_LEN],
    role: Role,
    version: u32,
    client_id: &str,
    nonce_b: &[u8; NONCE_LEN],
    nonce_s: &[u8; NONCE_LEN],
    claimed: &[u8],
) -> bool {
    mac(token, role, version, client_id, nonce_b, nonce_s)
        .verify_slice(claimed)
        .is_ok()
}

/// A fresh nonce from the OS CSPRNG.
pub fn nonce() -> std::io::Result<[u8; NONCE_LEN]> {
    let mut n = [0u8; NONCE_LEN];
    getrandom::fill(&mut n).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: [u8; 32] = [7u8; 32];
    const NB: [u8; 32] = [1u8; 32];
    const NS: [u8; 32] = [2u8; 32];

    #[test]
    fn a_proof_verifies_only_for_its_role_and_transcript() {
        let p = proof(&K, Role::Server, 1, "opencode-7f3a", &NB, &NS);
        assert!(verify(&K, Role::Server, 1, "opencode-7f3a", &NB, &NS, &p));
        // Reflection: the server's proof is not a bridge proof.
        assert!(!verify(&K, Role::Bridge, 1, "opencode-7f3a", &NB, &NS, &p));
        // Replay into another session (other nonces), another client, another version, another key.
        assert!(!verify(&K, Role::Server, 1, "opencode-7f3a", &NS, &NB, &p));
        assert!(!verify(&K, Role::Server, 1, "opencode-7f3b", &NB, &NS, &p));
        assert!(!verify(&K, Role::Server, 2, "opencode-7f3a", &NB, &NS, &p));
        assert!(!verify(
            &[8u8; 32],
            Role::Server,
            1,
            "opencode-7f3a",
            &NB,
            &NS,
            &p
        ));
        assert!(!verify(
            &K,
            Role::Server,
            1,
            "opencode-7f3a",
            &NB,
            &NS,
            &p[..31]
        ));
    }

    #[test]
    fn length_prefixes_separate_fields() {
        // "ab" + "c" must not equal "a" + "bc" in any field arrangement: client id is the only variable-length field;
        // a different id never verifies, whatever the nonces.
        let a = proof(&K, Role::Bridge, 1, "abc", &NB, &NS);
        let b = proof(&K, Role::Bridge, 1, "ab", &NB, &NS);
        assert_ne!(a, b);
    }

    #[test]
    fn nonces_are_random() {
        assert_ne!(nonce().unwrap(), nonce().unwrap());
    }
}
