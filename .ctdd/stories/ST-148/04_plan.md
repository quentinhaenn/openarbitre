# ST-148: plan

One PR, zone Full (the gate's re-read is part of the go). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-sources` and `arbitre-cli`; `arbitre diff summarize`.

## T-1 account forge (RG-148-1)
Files: `sources/src/forge.rs` (tests there use `Gh::with_bin` with a script). RED TESTS: `account_forge_sets_only_its_token` (fake `gh` script writes `GH_TOKEN`, `GITHUB_TOKEN` and `GH_ENTERPRISE_TOKEN` to a file and prints a valid pull JSON; with the parent env `GITHUB_TOKEN=amb`, the file reads `GH_TOKEN=tok-p`, `GITHUB_TOKEN=`, `GH_ENTERPRISE_TOKEN=`); `account_forge_read_parses_state` (open pull: `ForgeState::Open`); `account_forge_failure_maps_like_gh` (script exits 1 with `404`: `PortError::NotFound`).

## T-2 `source.refresh` per environment (RG-148-2..4)
Files: `wiring/sources.rs`, `wiring/prs.rs` (helper), `wiring/arbitre_forecast.rs` (`owner` made `pub(super)`). RED TESTS (`sources.rs` tests, `SimForge` per environment): `each_environment_reads_with_its_own_forge` (CASE-148-1: two gestures, the employer forge records one read of its locator, the personal forge one of its own, neither the other's); `unassigned_gesture_is_not_read` (CASE-148-2: no read, output `unread` is `1`); `missing_account_is_unread_not_ambient` (environment `personal` has no `account/personal` record: its gesture is `unread`); `a_shared_budget_applies` (the `select` cap of `settings` is the total across environments: 2 per environment with a cap of 3 reads 3).

## T-3 gate re-read (RG-148-5)
Files: `serve/routes.rs` (`Ctx`), `serve/gate.rs` (`fresh`, `Gesture.environment`), `tests_go.rs`. RED TESTS: `go_rereads_with_the_gesture_environments_forge` (two fake forges; a personal gesture asks the personal one only); `go_without_an_account_is_not_verifiable` (id `not_verifiable`, no read, nothing written); existing `tests_go.rs` cases adapt to the lookup (owner's commit).
Wrong case to try: fall back to the ambient forge when no account; `go_without_an_account_is_not_verifiable` fails.

## Close
`07_review.md`, `docs/contract/ST-148.md`, `state.json`, project card; PR body: `ponytail:` on `gh auth token` per call.
