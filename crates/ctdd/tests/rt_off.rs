//! ST-133 T-1 red test: with no `record_to` and no `LAW_HITS_DIR`, `when` records nothing.
use std::path::Path;

#[test]
fn unset_dir_records_nothing() {
    assert!(std::env::var_os("LAW_HITS_DIR").is_none());
    assert!(anvil_ctdd::rt::when("REF-01", "c", true));
    assert!(!anvil_ctdd::rt::when("REF-01", "c", false));
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    assert!(!tmp.join("hits.tsv").exists());
    assert!(!Path::new("target/law-hits").exists());
    assert!(!Path::new("hits.tsv").exists());
}
