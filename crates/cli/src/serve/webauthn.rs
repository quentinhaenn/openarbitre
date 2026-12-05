//! WebAuthn verification, challenges and base64url (ST-36 T-2; RG-ST36-3.3, 3.4). Pure: the clock
//! and the random bytes come in as arguments. Why hand-written: `docs/decisions/ST-36-presence.md`.

use std::collections::VecDeque;

use arbitre_core::Authenticator;

/// A challenge lives 2 minutes (RG-ST36-3.3).
pub const CHALLENGE_TTL_S: u64 = 120;
/// Live challenges at most; the oldest is dropped for a ninth.
pub const CHALLENGES_MAX: usize = 8;

/// base64url without padding (RFC 4648 section 5).
pub fn b64url_encode(_bytes: &[u8]) -> String {
    todo!("T-2 RG-ST36-3.3")
}

/// Strict: no padding, no other alphabet; `None` otherwise.
pub fn b64url_decode(_text: &str) -> Option<Vec<u8>> {
    todo!("T-2 RG-ST36-3.3")
}

/// What the page sends for a proof, decoded.
pub struct Assertion {
    pub credential_id: Vec<u8>,
    pub client_data_json: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub signature: Vec<u8>,
}

/// The key an assertion was verified with: its enrolled record.
pub fn verify_assertion<'a>(
    _a: &Assertion,
    _enrolled: &'a [Authenticator],
    _challenge: &[u8],
    _origin: &str,
) -> Result<&'a Authenticator, &'static str> {
    todo!("T-2 RG-ST36-3.3, INV-ST36-5")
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
    _r: &Registration,
    _challenge: &[u8],
    _origin: &str,
) -> Result<(String, String), &'static str> {
    todo!("T-2 RG-ST36-3.4, INV-ST36-6")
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
        _bytes: [u8; 32],
        _purpose: Purpose,
        _binding: Option<(String, String)>,
        _now: u64,
    ) {
        todo!("T-2 RG-ST36-3.3")
    }

    /// Consumes the challenge, valid or not (D-3). `Err` is a refusal id.
    pub fn take(
        &mut self,
        _bytes: &[u8],
        _purpose: Purpose,
        _binding: Option<(&str, &str)>,
        _now: u64,
    ) -> Result<(), &'static str> {
        todo!("T-2 RG-ST36-3.3, PROP-ST36-3")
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

    #[test]
    fn a_good_assertion_verifies_with_counter_zero_or_seven() {
        assert_eq!(verify(&good()), Ok(()));
        let mut a = good();
        a.authenticator_data[36] = 7;
        a.signature = sign(&a.authenticator_data, &a.client_data_json);
        assert_eq!(verify(&a), Ok(()));
        let e = enrolled();
        let found = verify_assertion(&good(), &e, &CHALLENGE, ORIGIN).unwrap();
        assert_eq!(found.label, "t");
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
