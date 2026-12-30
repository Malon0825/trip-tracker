//! Keys and encryption. The relay only ever sees the output of `seal` and `opaque`.
use crate::db::{e, R};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use sha2::Sha256;

pub fn b64(b: &[u8]) -> String { B64.encode(b) }
pub fn unb64(s: &str) -> R<Vec<u8>> { B64.decode(s.trim()).map_err(e) }
pub fn random<const N: usize>() -> R<[u8; N]> { let mut b = [0u8; N]; getrandom::fill(&mut b).map_err(e)?; Ok(b) }

#[derive(Clone)]
pub struct Keys { enc: [u8; 32], id: [u8; 32], pub space: String, pub auth: String }
impl Keys {
    pub fn new(root: &str) -> R<Keys> {
        let k = unb64(root)?; if k.len() != 32 { return Err("That code is not complete".into()) }
        let h = Hkdf::<Sha256>::new(Some(b"our-days/1"), &k);
        let d = |i: &str| -> R<[u8; 32]> { let mut o = [0u8; 32]; h.expand(i.as_bytes(), &mut o).map_err(e)?; Ok(o) };
        Ok(Keys { enc: d("enc")?, id: d("id")?, space: b64(&d("space")?[..16]), auth: b64(&d("auth")?) })
    }
    /// The relay stores records under this name, which says nothing about them.
    pub fn opaque(&self, kind: &str, id: &str) -> String { let h = Hkdf::<Sha256>::new(Some(&self.id), format!("{kind}\0{id}").as_bytes()); let mut o = [0u8; 18]; let _ = h.expand(b"name", &mut o); b64(&o) }
    pub fn seal(&self, name: &str, data: &[u8]) -> R<Vec<u8>> { seal(&self.enc, name.as_bytes(), data) }
    pub fn open(&self, name: &str, data: &[u8]) -> R<Vec<u8>> { open(&self.enc, name.as_bytes(), data) }
}
pub fn seal(key: &[u8; 32], aad: &[u8], msg: &[u8]) -> R<Vec<u8>> {
    let n = random::<24>()?; let c = XChaCha20Poly1305::new(key.into()).encrypt(XNonce::from_slice(&n), Payload { msg, aad }).map_err(|_| "Could not encrypt")?;
    Ok([&n[..], &c].concat())
}
pub fn open(key: &[u8; 32], aad: &[u8], b: &[u8]) -> R<Vec<u8>> {
    if b.len() < 40 { return Err("Too short".into()) }
    XChaCha20Poly1305::new(key.into()).decrypt(XNonce::from_slice(&b[..24]), Payload { msg: &b[24..], aad }).map_err(|_| "Wrong password or damaged data".into())
}
pub fn from_password(pw: &str, salt: &[u8]) -> R<[u8; 32]> {
    let mut o = [0u8; 32]; let p = argon2::Params::new(32 * 1024, 3, 1, Some(32)).map_err(e)?;
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, p).hash_password_into(pw.as_bytes(), salt, &mut o).map_err(e)?; Ok(o)
}
