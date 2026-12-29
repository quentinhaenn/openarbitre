# ST-248: extract the pure core of the `shown` machine (M2) from cli wiring to `anvil-agents`

Hand-run. Full cycle (sheet → da → skeleton → code → review): `crates/agents/src/lib.rs` is Full
(ST-217 `zones.toml`) and the new `crates/agents/src/shown.rs` is Full by omission; no downgrade.
Mandate of the pilot, 2026-12-28, amended 2026-12-29: first extraction of the validated target
boundaries (DDD architecture direction), and a measurement experiment on the cost of the full
cycle for a mechanical extraction with no behavior change. Base: `499cd43a` (origin/main after
PR #677, ST-247). No business logic change, no new dependency, no merge, no deployment.

## Need

The pure core of the session "shown" machine (ST-70) lives in the interface crate
(`crates/cli/src/wiring/agents_shown.rs`: `Shown`, `Ask`, `SILENT_MS`, `shown()`), while the
`State` it derives from lives in the domain crate (`crates/agents/src/session.rs`). One state
machine is split across two crates. Move the pure core to `anvil-agents`, behavior strictly
preserved, including known functional limits.

## Acceptance criteria

- **AC-1** The behavior of `agents.session.list` is identical on the existing fixtures and tests.
- **AC-2** No test assertion is modified anywhere; the CLI integration tests stay in the CLI
  layer, untouched, with their `W` harness.
- **AC-3** The moved pure tests live inline in `crates/agents/src/shown.rs` with their auxiliary
  constants and imports, and are sealed at the skeleton phase by content hash (a file-name check
  alone is insufficient).
- **AC-4** The exposed API is minimal: `Shown`, `Ask`, `shown`, `Shown::as_str` public;
  `SILENT_MS` private (no external consumer at base `499cd43a`).
- **AC-5** No `Cargo.toml` change, no new dependency (`proptest` is already a dev-dependency of
  `anvil-agents`; `autotests = false` since ST-247, so no new file under `tests/`).
- **AC-6** Zones are declared honestly (Full); the full cycle applies; no artificial downgrade.
- **AC-7** Verification is proportionate and not repeated (AGENTS.md policy A–D at base
  `499cd43a`): targeted tests of the touched behaviour and its direct consumers; the PR body
  names the tree (`git rev-parse HEAD^{tree}`).

## Rules

- **RG-ST-248-1** `Shown` (+ `as_str`), `Ask`, `SILENT_MS` and `shown()` move verbatim to
  `crates/agents/src/shown.rs` (`use crate::session::State;`), which depends only on
  `anvil_agents::session::State`.
- **RG-ST-248-2** `asks()` and `RequestFact` (defined in `crates/cli/src/wiring/agents.rs:1239`)
  stay in the wiring layer: `asks()` depends on a wiring type.
- **RG-ST-248-3** `crates/cli/src/wiring/agents_session.rs` is not modified: a re-export
  `pub(super) use anvil_agents::shown::{Ask, Shown, shown};` in `wiring/agents_shown.rs` keeps
  its line 41 import compiling. `SILENT_MS` is not re-exported (private, no external consumer).
- **RG-ST-248-4** The pure tests of `shown()` move inline into the `#[cfg(test)] mod tests` of
  `crates/agents/src/shown.rs`, with their auxiliary constants (`ALL`) and imports
  (`proptest::prelude::*`, `State` via `super::*`). At base `499cd43a` they are 3 test
  functions: `each_row_gives_its_word` (table), `an_ended_session_shows_no_wait_even_with_an_ask`,
  and the proptest `the_word_is_a_pure_function_in_the_closed_list`. The 2 `asks()` tests and
  the `fact()` helper stay in `wiring/agents_shown.rs`. Counts are re-verified at each phase's
  start commit.
- **RG-ST-248-5** `crates/cli/src/wiring/agents_shown_tests.rs` (11 `#[test]` at base) and
  `crates/cli/src/wiring/agents_wake_tests.rs` (which declares `mod shown_tests;` at lines
  1380–1381) are not touched: the integration tests stay in the CLI layer, unchanged.
- **RG-ST-248-6** No behavior change, including known functional limits. Characterization and
  equivalence only: no artificial functional requirement is invented to produce a red test; the
  red comes from the `todo!()` skeleton (runtime panic, not a compile error).
- **RG-ST-248-7** The skeleton phase seals the tests by content: the seal records the commit hash
  plus the SHA-256 of the inline test module block of `crates/agents/src/shown.rs` and of the
  remaining test block of `crates/cli/src/wiring/agents_shown.rs`, computed with
  `sed -n '/\[cfg(test)\]/,$p' <file> | shasum -a 256`.
  The code phase verifies byte-identity of those blocks and that
  `git diff --name-only <seal>..HEAD` touches no test file.
- **RG-ST-248-8** No `Cargo.toml` change. Since ST-247 `autotests = false`: a new file under
  `crates/agents/tests/` would need a mount in `tests/all.rs` or a `[[test]]` entry, so the moved
  tests stay inline in `src/` (lib unit tests are unaffected by `autotests`). `proptest` is
  already a dev-dependency of `anvil-agents`.
- **RG-ST-248-9** Verification follows AGENTS.md policy A–D at base `499cd43a`: during
  development, targeted tests of the touched behaviour and its direct consumers
  (`cargo nextest run -p <crate> --all-features -E '<filter>'`, features kept); a whole-crate run
  happens once on the merge candidate only if a module boundary, cross-cutting invariant,
  foundation, authorization, presence or the frozen contract is altered — this extraction is a
  local move, so targeted and regression tests suffice; no repeated verification (the PR body
  names the tree); conformance runs only if affected (no action, namespace or surface parity
  change here); `pgrep -x cargo-nextest` before any suite, one heavy suite at a time, at most
  6 worktrees hold a `target/` besides the main checkout, nextest memory limit 10 GB, nobody
  sets `CARGO_TARGET_DIR`.
- **RG-ST-248-10** The sheet and da phases run no compilation and no Cargo command: static
  verifications only (file presence, diff scope, `zones.toml` format per `docs/ci.md`,
  `state.json` words per `docs/contract/ST-233.md`).

## Architecture

Target: `anvil_agents::shown` (domain crate), declared in `crates/agents/src/lib.rs` between
`sheet` (line 35) and `story` (line 36). The wiring file keeps `asks()`, its tests, the `fact()`
helper, and the re-export. Dependency direction `cli → anvil-agents` already exists; no new
dependency. Visibility: public `Shown`, `Ask`, `shown`, `Shown::as_str`; private `SILENT_MS`.

## Tasks

- **T-1** (phase da, Flash): DA review of this sheet; close every technical decision in tables
  (visibility, inline test relocation, red mechanism, seal format, exact verification commands
  with expected counts). Files: `.ctdd/stories/ST-248/02_da.md`, `state.json`.
- **T-2** (phase skeleton, Nano): create `crates/agents/src/shown.rs` (types, signatures,
  `todo!()` bodies per the visibility table), add `pub mod shown;` to
  `crates/agents/src/lib.rs` (one line), move the 3 pure test functions inline with `ALL` and
  their imports (mechanical import adaptation only, no assertion changed), remove them from the
  wiring inline test module (`asks()` tests and `fact()` stay). Record the seal (commit +
  content hashes) in `state.json`. Files: `crates/agents/src/shown.rs` (new),
  `crates/agents/src/lib.rs`, `crates/cli/src/wiring/agents_shown.rs` (test move only),
  `state.json`.
- **T-3** (phase code, Nano, fresh session): replace the `todo!()` bodies with the
  implementation moved verbatim, remove the old core from `wiring/agents_shown.rs`, add the
  re-export, update header comments. Zero test file touched since the seal. Files:
  `crates/agents/src/shown.rs`, `crates/cli/src/wiring/agents_shown.rs`, `state.json`.
- **T-4** (phase review, independent session): review the full diff against this sheet, the DA
  and the seal; verdict PASS / PASS WITH RESERVATIONS / REFUSED. Files:
  `.ctdd/stories/ST-248/03_review.md`, `state.json`.

## Verification (phases code and review)

Targeted, per RG-ST-248-9: `cargo nextest run -p anvil-agents --all-features` (moved pure tests,
list and count explicit); `cargo nextest run -p anvil --all-features -E 'test(shown_tests)'`
(the 11 integration tests, unchanged, count re-verified) plus the direct consumers in
`agents_session.rs`; `cargo clippy -p anvil-agents -p anvil --all-targets --all-features -- -D warnings`;
`cargo fmt --check`; wrong case tried on `shown()` and reverted;
`git diff --name-only <seal>..HEAD` shows no test file; test module content hashes identical to
the seal. Test names are enumerated with `cargo nextest list -p <crate> | grep -i shown` before
running (grouped programs since ST-247: names start with the mounting file).
