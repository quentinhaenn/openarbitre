//! ST-133 T-1 red test: with no `record_to` and no `LAW_HITS_DIR`, `when` records nothing.
use std::path::Path;

#[test]
fn rt_off_writes_nothing() {
    assert!(std::env::var_os("LAW_HITS_DIR").is_none());
    assert!(anvil_ctdd::rt::when(
        "REF-01",
        anvil_ctdd::rt::case(&1),
        true
    ));
    assert!(!anvil_ctdd::rt::when(
        "REF-01",
        anvil_ctdd::rt::case(&1),
        false
    ));
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    assert!(!tmp.join("hits.tsv").exists());
    assert!(!Path::new("target/law-hits").exists());
    assert!(!Path::new("hits.tsv").exists());
}
