# ST-133: ctdd, runtime, verdicts and `arbitre law verify`

Specs: `.ctdd/cadre/ctdd-lang/lang.md` 7.2, 9.2; decisions L-4, L-6, L-11, L-24, L-25. Epic: `.ctdd/cadre/refonte-4-epics.md` E4.1. Needs ST-132 (`.spec`, tags).

## Need
Running the tests tells, per rule, whether the code obeys it, and refuses a green test that never exercised the rule or its boundaries.

## Acceptance criteria
- AC-1 Runtime, feature `rt` of `arbitre-ctdd` (std, the crate's only I/O): `law::when(id, guard) -> bool` returns `guard` and records one call, and one activation when `guard` holds; `law::examples(id) -> Vec<Example>` returns the rule's boundary examples read from `laws/<domain>.spec` (found from `CARGO_MANIFEST_DIR` upwards), and each example records itself when the test reads its value. `id` is the rule's project-wide id (`REF-04`, L-25); `law::examples` finds its `.spec` by searching every `laws/*.spec`. Records are tab-separated lines (`call|hit|example`, id, example index) appended to `<dir>/hits.tsv` (test binaries run one after another, so one file per run is enough), where `<dir>` is `LAW_HITS_DIR` read once per process, or set once by `law::record_to(dir)` (tests); with neither, the runtime records nothing and never fails a test.
- AC-2 Verdicts, pure (9.2): from the `.spec`, the records and the test outcomes, one verdict per rule: `FAIL` (a tagged test failed), `MISSING` (no tagged test), `DRIFT` (law changed since the `.spec`), `VACUOUS` (activations under the rule's minimum, or an example never read), `PASS`. Precedence in that order. `VACUOUS` blocks in `Full`, warns in `Std` and `Gen`.
- AC-3 `arbitre law verify` compiles with `--check`, runs `cargo test` on the crates that hold tagged tests with `LAW_HITS_DIR` set to a fresh directory under the target directory (the caller's `CARGO_TARGET_DIR` when set), reads outcomes and records, prints one line per rule, exits non-zero on any blocking verdict. A test outcome `<binary path>::<name> ... ok|FAILED` maps to the check whose codegraph symbol is in that crate (unit tests: the lib binary; integration tests: the `tests/<file>.rs` binary) with the same module path and name.

## Out of scope
Lock and contract (ST-163). A TypeScript runtime (lang 7.3, later).
