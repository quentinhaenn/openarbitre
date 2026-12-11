//! WebAuthn verification, challenges and base64url (ST-36 T-2; RG-ST36-3.3, 3.4). Pure: the clock
//! and the random bytes come in as arguments. Why hand-written: `docs/decisions/ST-36-presence.md`.

use std::collections::VecDeque;

use arbitre_core::Authenticator;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;
use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const UP: u8 = 0x01;
const UV: u8 = 0x04;
const AT: u8 = 0x40;
/// `rpIdHash` (32), flags (1), counter (4).
const AUTH_DATA_LEN: usize = 37;

/// A challenge lives 2 minutes (RG-ST36-3.3).
pub const CHALLENGE_TTL_S: u64 = 120;
/// Live challenges at most; the oldest is dropped for a ninth.
pub const CHALLENGES_MAX: usize = 8;

/// base64url without padding (RFC 4648 section 5).
pub fn b64url_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = c
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=c.len() {
            out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

/// Strict: no padding, no other alphabet; `None` otherwise.
pub fn b64url_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for c in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        for (i, b) in c.iter().enumerate() {
            let v = ALPHABET.iter().position(|a| a == b)? as u32;
            n |= v << (18 - 6 * i);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        // The unused low bits must be zero: one text per byte string.
        let used = c.len() - 1;
        if n & ((1 << (24 - 8 * used)) - 1) != 0 {
            return None;
        }
        out.extend_from_slice(&bytes[..used]);
    }
    Some(out)
}

fn client_data_ok(
    json: &[u8],
    kind: &str,
    challenge: &[u8],
    origin: &str,
) -> Result<(), &'static str> {
    let v: serde_json::Value =
        serde_json::from_slice(json).map_err(|_| "client data is not JSON")?;
    let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str);
    if text("type") != Some(kind) {
        return Err("wrong client data type");
    }
    if text("challenge") != Some(&b64url_encode(challenge)) {
        return Err("wrong challenge");
    }
    if text("origin") != Some(origin) {
        return Err("wrong origin");
    }
    match v.get("crossOrigin") {
        None | Some(serde_json::Value::Bool(false)) => Ok(()),
        _ => Err("cross-origin request"),
    }
}

/// The 37 bytes of authenticator data, flags checked: user presence and verification.
fn flags_ok(auth: &[u8], at: bool) -> Result<(), &'static str> {
    if auth.len() < AUTH_DATA_LEN || auth[..32] != Sha256::digest(b"localhost")[..] {
        return Err("wrong relying party");
    }
    let need = UP | UV | if at { AT } else { 0 };
    if auth[32] & need != need {
        return Err("user presence or verification missing");
    }
    Ok(())
}

fn verifying_key(spki: &[u8]) -> Option<VerifyingKey> {
    VerifyingKey::from_public_key_der(spki).ok()
}

/// What the page sends for a proof, decoded.
pub struct Assertion {
    pub credential_id: Vec<u8>,
    pub client_data_json: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub signature: Vec<u8>,
}

/// The key an assertion was verified with, and its new signature counter.
pub fn verify_assertion<'a>(
    a: &Assertion,
    enrolled: &'a [Authenticator],
    challenge: &[u8],
    origin: &str,
) -> Result<(&'a Authenticator, u32), &'static str> {
    let id = b64url_encode(&a.credential_id);
    let auth = enrolled
        .iter()
        .find(|e| e.credential_id == id)
        .ok_or("unknown credential")?;
    client_data_ok(&a.client_data_json, "webauthn.get", challenge, origin)?;
    flags_ok(&a.authenticator_data, false)?;
    if a.authenticator_data.len() != AUTH_DATA_LEN {
        return Err("trailing bytes in authenticator data");
    }
    let key = b64url_decode(&auth.spki)
        .and_then(|d| verifying_key(&d))
        .ok_or("stored key unreadable")?;
    let sig = Signature::from_der(&a.signature).map_err(|_| "signature unreadable")?;
    let mut msg = a.authenticator_data.clone();
    msg.extend_from_slice(&Sha256::digest(&a.client_data_json));
    key.verify(&msg, &sig).map_err(|_| "signature invalid")?;
    // Counter at bytes 33..37 (big-endian): 0 -> 0 is allowed, else it must grow.
    let new = u32::from_be_bytes([
        a.authenticator_data[33],
        a.authenticator_data[34],
        a.authenticator_data[35],
        a.authenticator_data[36],
    ]);
    if !((auth.sign_count == 0 && new == 0) || new > auth.sign_count) {
        return Err("counter did not increase");
    }
    Ok((auth, new))
}

/// What the page sends for an enrolment, decoded.
pub struct Registration {
    pub credential_id: Vec<u8>,
    pub client_data_json: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub spki: Vec<u8>,
    pub alg: i64,
}

/// `(credential id, spki)` as base64url, ready to store.
pub fn verify_registration(
    r: &Registration,
    challenge: &[u8],
    origin: &str,
) -> Result<(String, String), &'static str> {
    if r.alg != -7 {
        return Err("algorithm is not ES256");
    }
    client_data_ok(&r.client_data_json, "webauthn.create", challenge, origin)?;
    flags_ok(&r.authenticator_data, true)?;
    // Attested data: aaguid (16), id length (2), the credential id, then the COSE key.
    let d = &r.authenticator_data[AUTH_DATA_LEN..];
    let len = d
        .get(16..18)
        .map(|l| usize::from(u16::from_be_bytes([l[0], l[1]])));
    if len != Some(r.credential_id.len())
        || d.get(18..18 + r.credential_id.len()) != Some(&r.credential_id[..])
    {
        return Err("credential id mismatch");
    }
    verifying_key(&r.spki).ok_or("key is not P-256")?;
    Ok((b64url_encode(&r.credential_id), b64url_encode(&r.spki)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Open,
    Enrol,
    Go,
}

struct Live {
    bytes: [u8; 32],
    purpose: Purpose,
    binding: Option<(String, String)>,
    made_at: u64,
}

#[derive(Default)]
pub struct ChallengeStore {
    live: VecDeque<Live>,
}

impl ChallengeStore {
    /// Registers `bytes` (random, from the caller) for `purpose` and, for `Go`, `(id, fingerprint)`.
    pub fn make(
        &mut self,
        bytes: [u8; 32],
        purpose: Purpose,
        binding: Option<(String, String)>,
        now: u64,
    ) {
        if self.live.len() == CHALLENGES_MAX {
            self.live.pop_front();
        }
        self.live.push_back(Live {
            bytes,
            purpose,
            binding,
            made_at: now,
        });
    }

    /// Consumes the challenge, valid or not (D-3). `Err` is a refusal id.
    pub fn take(
        &mut self,
        bytes: &[u8],
        purpose: Purpose,
        binding: Option<(&str, &str)>,
        now: u64,
    ) -> Result<(), &'static str> {
        let at = self
            .live
            .iter()
            .position(|c| c.bytes[..] == *bytes)
            .ok_or("proof_invalid")?;
        let c = self.live.remove(at).ok_or("proof_invalid")?;
        let same = c.binding.as_ref().map(|(a, b)| (a.as_str(), b.as_str())) == binding;
        if c.purpose != purpose || !same {
            return Err("proof_invalid");
        }
        if now.saturating_sub(c.made_at) > CHALLENGE_TTL_S {
            return Err("proof_expired");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::{Signature, SigningKey};
    use p256::pkcs8::EncodePublicKey;
    use sha2::{Digest, Sha256};

    use super::*;

    const ORIGIN: &str = "http://localhost:8406";
    const CHALLENGE: [u8; 32] = [9; 32];
    const CRED: &[u8] = b"credential-1";

    fn key() -> SigningKey {
        SigningKey::from_slice(&[7u8; 32]).unwrap()
    }

    fn spki() -> Vec<u8> {
        key()
            .verifying_key()
            .to_public_key_der()
            .unwrap()
            .as_bytes()
            .to_vec()
    }

    fn enrolled() -> Vec<Authenticator> {
        vec![Authenticator {
            credential_id: b64url_encode(CRED),
            spki: b64url_encode(&spki()),
            alg: -7,
            label: "t".into(),
            created_at: 0,
            sign_count: 0,
        }]
    }

    fn client_data(kind: &str, challenge: &[u8], origin: &str, cross: Option<bool>) -> Vec<u8> {
        let cross = cross.map_or(String::new(), |c| format!(r#","crossOrigin":{c}"#));
        format!(
            r#"{{"type":"{kind}","challenge":"{}","origin":"{origin}"{cross}}}"#,
            b64url_encode(challenge)
        )
        .into_bytes()
    }

    fn rp_hash() -> Vec<u8> {
        Sha256::digest(b"localhost").to_vec()
    }

    fn auth_data(flags: u8) -> Vec<u8> {
        let mut d = rp_hash();
        d.push(flags);
        d.extend_from_slice(&[0, 0, 0, 0]);
        d
    }

    fn sign(auth: &[u8], cd: &[u8]) -> Vec<u8> {
        let mut msg = auth.to_vec();
        msg.extend_from_slice(&Sha256::digest(cd));
        let s: Signature = key().sign(&msg);
        s.to_der().as_bytes().to_vec()
    }

    fn good() -> Assertion {
        let cd = client_data("webauthn.get", &CHALLENGE, ORIGIN, None);
        let ad = auth_data(0x05);
        Assertion {
            credential_id: CRED.to_vec(),
            signature: sign(&ad, &cd),
            client_data_json: cd,
            authenticator_data: ad,
        }
    }

    fn verify(a: &Assertion) -> Result<(), &'static str> {
        verify_assertion(a, &enrolled(), &CHALLENGE, ORIGIN).map(|_| ())
    }

    #[test]
    fn base64url_vectors_of_rfc_4648() {
        for (raw, text) in [
            ("", ""),
            ("f", "Zg"),
            ("fo", "Zm8"),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg"),
            ("fooba", "Zm9vYmE"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(b64url_encode(raw.as_bytes()), text);
            assert_eq!(b64url_decode(text), Some(raw.as_bytes().to_vec()));
        }
        assert_eq!(b64url_encode(&[0xfb, 0xff, 0xfe]), "-__-");
        assert_eq!(b64url_decode("-__-"), Some(vec![0xfb, 0xff, 0xfe]));
        for bad in ["Zg==", "Z", "Zm9v+", "Zm9v/", "Zm 9v", "Zh", "é"] {
            assert_eq!(b64url_decode(bad), None, "{bad}");
        }
    }

    // ST-143 RG-143-2, RG-143-3: the counter is read after the signature and must increase.
    fn with_counter(n: u32) -> Assertion {
        let mut a = good();
        a.authenticator_data[33..37].copy_from_slice(&n.to_be_bytes());
        a.signature = sign(&a.authenticator_data, &a.client_data_json);
        a
    }

    fn counter(stored: u32, new: u32) -> Result<u32, &'static str> {
        let mut e = enrolled();
        e[0].sign_count = stored;
        verify_assertion(&with_counter(new), &e, &CHALLENGE, ORIGIN).map(|(_, n)| n)
    }

    #[test]
    fn a_good_assertion_names_its_key() {
        let e = enrolled();
        let (found, n) = verify_assertion(&good(), &e, &CHALLENGE, ORIGIN).unwrap();
        assert_eq!((found.label.as_str(), n), ("t", 0));
    }

    #[test]
    fn counter_zero_zero_ok() {
        assert_eq!(counter(0, 0), Ok(0));
    }

    #[test]
    fn counter_zero_then_seven_ok() {
        assert_eq!(counter(0, 7), Ok(7));
    }

    #[test]
    fn counter_seven_eight_ok() {
        assert_eq!(counter(7, 8), Ok(8));
    }

    #[test]
    fn counter_big_endian() {
        assert_eq!(counter(0, 0x0102_0304), Ok(0x0102_0304));
    }

    #[test]
    fn counter_seven_seven_refused() {
        assert_eq!(counter(7, 7), Err("counter did not increase"));
    }

    #[test]
    fn counter_seven_six_refused() {
        assert_eq!(counter(7, 6), Err("counter did not increase"));
    }

    #[test]
    fn counter_seven_zero_refused() {
        assert_eq!(counter(7, 0), Err("counter did not increase"));
    }

    #[test]
    fn a_bad_signature_is_refused_before_the_counter() {
        let mut e = enrolled();
        e[0].sign_count = 7;
        let mut a = with_counter(6);
        a.signature = sign(&with_counter(9).authenticator_data, &a.client_data_json);
        assert_eq!(
            verify_assertion(&a, &e, &CHALLENGE, ORIGIN).map(|(_, n)| n),
            Err("signature invalid")
        );
    }

    #[test]
    fn each_single_alteration_fails() {
        let resign = |mut a: Assertion| {
            a.signature = sign(&a.authenticator_data, &a.client_data_json);
            a
        };
        let with_cd = |cd: Vec<u8>| {
            resign(Assertion {
                client_data_json: cd,
                ..good()
            })
        };
        let with_ad = |ad: Vec<u8>| {
            resign(Assertion {
                authenticator_data: ad,
                ..good()
            })
        };
        let cases: Vec<(&str, Assertion)> = vec![
            (
                "type",
                with_cd(client_data("webauthn.create", &CHALLENGE, ORIGIN, None)),
            ),
            (
                "challenge",
                with_cd(client_data("webauthn.get", &[1; 32], ORIGIN, None)),
            ),
            (
                "origin",
                with_cd(client_data(
                    "webauthn.get",
                    &CHALLENGE,
                    "http://evil.test",
                    None,
                )),
            ),
            (
                "origin 127",
                with_cd(client_data(
                    "webauthn.get",
                    &CHALLENGE,
                    "http://127.0.0.1:8406",
                    None,
                )),
            ),
            (
                "cross origin",
                with_cd(client_data("webauthn.get", &CHALLENGE, ORIGIN, Some(true))),
            ),
            (
                "rp id",
                with_ad({
                    let mut d = auth_data(0x05);
                    d[0] ^= 1;
                    d
                }),
            ),
            ("up missing", with_ad(auth_data(0x04))),
            ("uv missing", with_ad(auth_data(0x01))),
            (
                "trailing byte",
                with_ad({
                    let mut d = auth_data(0x05);
                    d.push(0);
                    d
                }),
            ),
            ("short", with_ad(vec![0; 36])),
            ("signature bit", {
                let mut a = good();
                let n = a.signature.len() - 1;
                a.signature[n] ^= 1;
                a
            }),
            (
                "garbage signature",
                Assertion {
                    signature: vec![1, 2, 3],
                    ..good()
                },
            ),
            (
                "unknown credential",
                Assertion {
                    credential_id: b"other".to_vec(),
                    ..good()
                },
            ),
            ("not json", with_cd(b"nope".to_vec())),
        ];
        for (what, a) in cases {
            assert!(verify(&a).is_err(), "{what} must fail");
        }
        assert_eq!(verify(&good()), Ok(()));
        let cd_false = client_data("webauthn.get", &CHALLENGE, ORIGIN, Some(false));
        let a = Assertion {
            signature: sign(&auth_data(0x05), &cd_false),
            client_data_json: cd_false,
            ..good()
        };
        assert_eq!(verify(&a), Ok(()), "crossOrigin false is allowed");
    }

    #[test]
    fn another_key_for_the_same_credential_fails() {
        let mut e = enrolled();
        let other = SigningKey::from_slice(&[8u8; 32]).unwrap();
        e[0].spki = b64url_encode(
            other
                .verifying_key()
                .to_public_key_der()
                .unwrap()
                .as_bytes(),
        );
        assert!(verify_assertion(&good(), &e, &CHALLENGE, ORIGIN).is_err());
    }

    fn reg() -> Registration {
        let mut ad = auth_data(0x45);
        ad.extend_from_slice(&[0; 16]);
        ad.extend_from_slice(&(CRED.len() as u16).to_be_bytes());
        ad.extend_from_slice(CRED);
        ad.extend_from_slice(&[0xa5, 1, 2]);
        Registration {
            credential_id: CRED.to_vec(),
            client_data_json: client_data("webauthn.create", &CHALLENGE, ORIGIN, None),
            authenticator_data: ad,
            spki: spki(),
            alg: -7,
        }
    }

    #[test]
    fn a_good_registration_gives_the_ids_and_each_alteration_fails() {
        let (c, k) = verify_registration(&reg(), &CHALLENGE, ORIGIN).unwrap();
        assert_eq!((c, k), (b64url_encode(CRED), b64url_encode(&spki())));
        let alt: Vec<(&str, Registration)> = vec![
            ("alg", Registration { alg: -257, ..reg() }),
            (
                "type",
                Registration {
                    client_data_json: client_data("webauthn.get", &CHALLENGE, ORIGIN, None),
                    ..reg()
                },
            ),
            (
                "origin",
                Registration {
                    client_data_json: client_data(
                        "webauthn.create",
                        &CHALLENGE,
                        "http://evil.test",
                        None,
                    ),
                    ..reg()
                },
            ),
            (
                "not P-256",
                Registration {
                    spki: vec![0x30, 0x03, 0x02, 0x01, 0x00],
                    ..reg()
                },
            ),
            (
                "uv",
                Registration {
                    authenticator_data: {
                        let mut d = reg().authenticator_data;
                        d[32] = 0x41;
                        d
                    },
                    ..reg()
                },
            ),
            (
                "no attested data",
                Registration {
                    authenticator_data: {
                        let mut d = reg().authenticator_data;
                        d[32] = 0x05;
                        d
                    },
                    ..reg()
                },
            ),
            (
                "credential id differs",
                Registration {
                    credential_id: b"credential-2".to_vec(),
                    ..reg()
                },
            ),
            (
                "rp id",
                Registration {
                    authenticator_data: {
                        let mut d = reg().authenticator_data;
                        d[0] ^= 1;
                        d
                    },
                    ..reg()
                },
            ),
        ];
        for (what, r) in alt {
            assert!(
                verify_registration(&r, &CHALLENGE, ORIGIN).is_err(),
                "{what} must fail"
            );
        }
        assert!(
            verify_registration(&reg(), &[1; 32], ORIGIN).is_err(),
            "challenge"
        );
    }

    #[test]
    fn a_challenge_is_used_once_for_its_purpose_and_binding() {
        let mut s = ChallengeStore::default();
        s.make([1; 32], Purpose::Open, None, 100);
        assert_eq!(s.take(&[1; 32], Purpose::Open, None, 101), Ok(()));
        assert_eq!(
            s.take(&[1; 32], Purpose::Open, None, 101),
            Err("proof_invalid")
        );
        s.make([2; 32], Purpose::Open, None, 100);
        assert_eq!(
            s.take(&[2; 32], Purpose::Go, None, 101),
            Err("proof_invalid")
        );
        assert_eq!(
            s.take(&[2; 32], Purpose::Open, None, 101),
            Err("proof_invalid"),
            "spent by the refusal"
        );
        assert_eq!(
            s.take(&[3; 32], Purpose::Open, None, 101),
            Err("proof_invalid")
        );
    }

    #[test]
    fn a_go_challenge_is_bound_to_gesture_and_fingerprint() {
        let bind = || Some(("g1".to_string(), "f1".to_string()));
        for other in [("g2", "f1"), ("g1", "f2")] {
            let mut s = ChallengeStore::default();
            s.make([1; 32], Purpose::Go, bind(), 0);
            assert_eq!(
                s.take(&[1; 32], Purpose::Go, Some(other), 1),
                Err("proof_invalid")
            );
        }
        let mut s = ChallengeStore::default();
        s.make([1; 32], Purpose::Go, bind(), 0);
        assert_eq!(s.take(&[1; 32], Purpose::Go, Some(("g1", "f1")), 1), Ok(()));
    }

    #[test]
    fn a_challenge_expires_after_120_seconds() {
        let mut s = ChallengeStore::default();
        s.make([1; 32], Purpose::Open, None, 0);
        assert_eq!(s.take(&[1; 32], Purpose::Open, None, 120), Ok(()));
        s.make([2; 32], Purpose::Open, None, 0);
        assert_eq!(
            s.take(&[2; 32], Purpose::Open, None, 121),
            Err("proof_expired")
        );
    }

    #[test]
    fn a_ninth_challenge_drops_the_oldest() {
        let mut s = ChallengeStore::default();
        for i in 0..9u8 {
            s.make([i; 32], Purpose::Open, None, 0);
        }
        assert_eq!(
            s.take(&[0; 32], Purpose::Open, None, 1),
            Err("proof_invalid")
        );
        assert_eq!(s.take(&[1; 32], Purpose::Open, None, 1), Ok(()));
        assert_eq!(s.take(&[8; 32], Purpose::Open, None, 1), Ok(()));
    }
}
