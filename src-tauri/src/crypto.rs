// SPDX-License-Identifier: MIT OR Apache-2.0

use anyhow::{anyhow, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    ChaCha20Poly1305, Key, Nonce,
};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use x25519_dalek::{EphemeralSecret, PublicKey};

type HmacSha256 = Hmac<Sha256>;

pub fn random_pin() -> String {
    let mut rng = OsRng;
    let mut pin = String::with_capacity(6);
    for _ in 0..6 {
        pin.push(char::from(b'0' + (rng.next_u32() % 10) as u8));
    }
    pin
}

/// Ephemeral X25519 keypair used for one handshake.
pub struct HandshakeKeypair {
    secret: Option<EphemeralSecret>,
    pub public: [u8; 32],
}

impl HandshakeKeypair {
    pub fn generate() -> Self {
        let secret = EphemeralSecret::random_from_rng(OsRng);
        let public = PublicKey::from(&secret).to_bytes();
        Self {
            secret: Some(secret),
            public,
        }
    }

    pub fn shared(mut self, peer: &[u8; 32]) -> Result<[u8; 32]> {
        let secret = self
            .secret
            .take()
            .ok_or_else(|| anyhow!("handshake key was already consumed"))?;
        let peer = PublicKey::from(*peer);
        Ok(secret.diffie_hellman(&peer).to_bytes())
    }
}

fn pin_key(pin: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"sys2sys-pin-v1");
    hasher.update(pin.as_bytes());
    hasher.finalize().into()
}

fn proof(
    pin: &str,
    label: &[u8],
    salt: &[u8; 16],
    host_public: &[u8; 32],
    viewer_public: &[u8; 32],
) -> [u8; 32] {
    let key = pin_key(pin);
    let mut mac = <HmacSha256 as Mac>::new_from_slice(&key).expect("HMAC accepts 32-byte keys");
    mac.update(b"sys2sys-auth-v1");
    mac.update(label);
    mac.update(&[0]);
    mac.update(salt);
    mac.update(host_public);
    mac.update(viewer_public);
    let tag = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&tag);
    out
}

/// Proof sent by the viewer, authenticated with the PIN.
pub fn auth_proof(
    pin: &str,
    salt: &[u8; 16],
    host_public: &[u8; 32],
    viewer_public: &[u8; 32],
) -> [u8; 32] {
    proof(pin, b"viewer", salt, host_public, viewer_public)
}

/// Host confirmation, so the viewer knows the host also knows the PIN.
pub fn auth_ok_proof(
    pin: &str,
    salt: &[u8; 16],
    host_public: &[u8; 32],
    viewer_public: &[u8; 32],
) -> [u8; 32] {
    proof(pin, b"host", salt, host_public, viewer_public)
}

/// Returns (host -> viewer key, viewer -> host key).
pub fn derive_session_keys(
    shared: &[u8; 32],
    salt: &[u8; 16],
    host_public: &[u8; 32],
    viewer_public: &[u8; 32],
) -> ([u8; 32], [u8; 32]) {
    let hkdf = Hkdf::<Sha256>::new(Some(salt), shared);
    let mut info = Vec::with_capacity(18 + 64);
    info.extend_from_slice(b"sys2sys-session-v1");
    info.extend_from_slice(host_public);
    info.extend_from_slice(viewer_public);

    let mut okm = [0u8; 64];
    hkdf.expand(&info, &mut okm)
        .expect("64 bytes is a valid HKDF output length");

    let mut host_to_viewer = [0u8; 32];
    let mut viewer_to_host = [0u8; 32];
    host_to_viewer.copy_from_slice(&okm[..32]);
    viewer_to_host.copy_from_slice(&okm[32..]);
    (host_to_viewer, viewer_to_host)
}

fn nonce_for(counter: u64) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[4..].copy_from_slice(&counter.to_be_bytes());
    nonce
}

/// Authenticated encryption for a single direction of a session.
pub struct SecureChannel {
    send: ChaCha20Poly1305,
    recv: ChaCha20Poly1305,
    send_counter: u64,
    recv_counter: u64,
}

impl SecureChannel {
    pub fn new(send_key: [u8; 32], recv_key: [u8; 32]) -> Self {
        Self {
            send: ChaCha20Poly1305::new(Key::from_slice(&send_key)),
            recv: ChaCha20Poly1305::new(Key::from_slice(&recv_key)),
            send_counter: 0,
            recv_counter: 0,
        }
    }

    pub fn seal(&mut self, kind: u8, plaintext: &[u8]) -> Result<Vec<u8>> {
        let nonce = nonce_for(self.send_counter);
        let ciphertext = self
            .send
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: plaintext,
                    aad: &[kind],
                },
            )
            .map_err(|_| anyhow!("failed to encrypt frame"))?;
        self.send_counter = self
            .send_counter
            .checked_add(1)
            .ok_or_else(|| anyhow!("send counter exhausted"))?;
        Ok(ciphertext)
    }

    pub fn open(&mut self, kind: u8, ciphertext: &[u8]) -> Result<Vec<u8>> {
        let nonce = nonce_for(self.recv_counter);
        let plaintext = self
            .recv
            .decrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: ciphertext,
                    aad: &[kind],
                },
            )
            .map_err(|_| anyhow!("failed to decrypt frame (wrong PIN or corrupted data)"))?;
        self.recv_counter = self
            .recv_counter
            .checked_add(1)
            .ok_or_else(|| anyhow!("receive counter exhausted"))?;
        Ok(plaintext)
    }
}

pub fn encode_public(key: &[u8; 32]) -> String {
    STANDARD.encode(key)
}

pub fn decode_key(value: &str) -> Result<[u8; 32]> {
    let bytes = STANDARD
        .decode(value.trim())
        .map_err(|_| anyhow!("invalid base64 public key"))?;
    bytes
        .try_into()
        .map_err(|_| anyhow!("public key must be 32 bytes"))
}

pub fn decode_salt(value: &str) -> Result<[u8; 16]> {
    let bytes = STANDARD
        .decode(value.trim())
        .map_err(|_| anyhow!("invalid base64 salt"))?;
    bytes
        .try_into()
        .map_err(|_| anyhow!("salt must be 16 bytes"))
}

pub fn decode_proof(value: &str) -> Result<[u8; 32]> {
    let bytes = STANDARD
        .decode(value.trim())
        .map_err(|_| anyhow!("invalid base64 proof"))?;
    bytes
        .try_into()
        .map_err(|_| anyhow!("proof must be 32 bytes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_is_six_digits() {
        for _ in 0..100 {
            let pin = random_pin();
            assert_eq!(pin.len(), 6);
            assert!(pin.chars().all(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn handshake_derives_matching_keys() {
        let host = HandshakeKeypair::generate();
        let viewer = HandshakeKeypair::generate();
        let host_public = host.public;
        let viewer_public = viewer.public;
        let salt = [7u8; 16];

        let host_shared = host.shared(&viewer_public).unwrap();
        let viewer_shared = viewer.shared(&host_public).unwrap();
        assert_eq!(host_shared, viewer_shared);

        let host_keys = derive_session_keys(&host_shared, &salt, &host_public, &viewer_public);
        let viewer_keys = derive_session_keys(&viewer_shared, &salt, &host_public, &viewer_public);
        assert_eq!(host_keys.0, viewer_keys.0);
        assert_eq!(host_keys.1, viewer_keys.1);

        let mut sender = SecureChannel::new(host_keys.0, host_keys.1);
        let mut receiver = SecureChannel::new(viewer_keys.1, viewer_keys.0);
        let sealed = sender.seal(1, b"hello").unwrap();
        assert_eq!(receiver.open(1, &sealed).unwrap(), b"hello");
        assert!(receiver.open(1, &sealed).is_err());
    }

    #[test]
    fn proofs_differ_by_role() {
        let salt = [3u8; 16];
        let host = [1u8; 32];
        let viewer = [2u8; 32];
        assert_ne!(
            auth_proof("123456", &salt, &host, &viewer),
            auth_ok_proof("123456", &salt, &host, &viewer)
        );
    }
}
