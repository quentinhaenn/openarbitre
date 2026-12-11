//! ST-143 RG-143-1: the authenticator record carries its signature counter.

use arbitre_core::Authenticator;

fn fields(extra: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let mut all = vec![
        ("credential_id", "Y3JlZA"),
        ("spki", "c3BraQ"),
        ("alg", "-7"),
        ("label", "t"),
        ("created_at", "0"),
    ];
    all.extend_from_slice(extra);
    let all: Vec<(String, String)> = all
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |k| all.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
}

#[test]
fn authenticator_roundtrips_sign_count() {
    let a = Authenticator::from_fields(fields(&[("sign_count", "7")])).expect("reads");
    assert_eq!(a.sign_count, 7);
    assert!(a.fields().contains(&("sign_count", "7".to_string())));
}

#[test]
fn legacy_record_reads_zero() {
    let a = Authenticator::from_fields(fields(&[])).expect("reads");
    assert_eq!(a.sign_count, 0);
}

#[test]
fn malformed_sign_count_is_none() {
    assert_eq!(
        Authenticator::from_fields(fields(&[("sign_count", "x")])),
        None
    );
    assert_eq!(
        Authenticator::from_fields(fields(&[("sign_count", "-1")])),
        None
    );
    assert_eq!(
        Authenticator::from_fields(fields(&[("sign_count", "4294967296")])),
        None
    );
}
