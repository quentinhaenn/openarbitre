//! INV-ST22-7: same files, any listing order => byte-identical report.

mod common;

use arbitre_core::encode;
use arbitre_diff::check_snapshot;
use arbitre_diff::facts::{Reader, Snapshot};
use common::Fake;
use proptest::prelude::*;

const INV: &str = "format = 1\n[[invariant]]\nname = \"one\"\ndescription = \"d\"\nfrom = \"fake:a\"\nnever_imports = [\"fake:b\"]\n[[invariant]]\nname = \"two\"\ndescription = \"d\"\nfrom = \"fake:a\"\nnever_imports = [\"fake:c\"]\n";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("a/x.fake", "import b/c\nimport c/d\nBROKEN\n"),
        ("a/y.fake", "import b/e\n"),
        ("b/z.fake", "import a/q\n"),
        ("t/gen.py", "x"),
        ("u/v.py", "x"),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]
    #[test]
    fn report_is_independent_of_listing_order(order in Just(files()).prop_shuffle()) {
        let f = Fake;
        let readers: [&dyn Reader; 1] = [&f];
        let canon = check_snapshot(&Snapshot::from_files(&files()), Some(INV), &readers).unwrap();
        let shuffled = check_snapshot(&Snapshot::from_files(&order), Some(INV), &readers).unwrap();
        prop_assert_eq!(encode(&canon.to_value()), encode(&shuffled.to_value()));
        prop_assert_eq!(canon.violations.len(), 3);
    }
}
