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

## Amendment 2026-12-11 (devil's advocate against main 863d6b47; pilot decisions of the same day)

Scope grows by the agents module's forge and the exec envelope (DA F-1). Skeleton committed with the red tests: `AccountForge` (`todo!`), `wiring/envforge.rs` (`todo!` bodies), `sources::run` (new signature, `todo!`; the old body is kept as `run_with`, still used by `execute` until T-2), `Ctx.forge_for` (gate `fresh` is `todo!`). The coder makes them green and removes `run_with`.

### Design
- **Token of an environment** (`envforge::account_token(store, env, token_of)`): login of record `prs/account/<env>` (`login_of` logic of `wiring/prs.rs`), then `token_of(login)` (production: `GhPulls::token`, i.e. `gh auth token --user`). No record, a port error: `None`. No ambient fallback anywhere.
- **Environment of a repository** (`envforge::environment_of(repo, projects)`): the `owner` rule of `arbitre_forecast.rs` (`item_project::resolve` with `same_dir`); `employer`/`personal`, else `None`. Share it, do not copy it.
- **`envforge::forge_for(store, env, timeout) -> Option<AccountForge>`** is the one production constructor; every site below uses it.
- **`arbitre.source.refresh`**: `run(env, &forge_for)` where `forge_for: &dyn Fn(&str) -> Option<Box<dyn Forge>>`. `Pile` keeps the `repo` of each gesture (record field `repo`); the object's environment is the one of its first citing gesture (declared projects through `ops::projects`). One `select` over all objects (one budget), then the wanted objects are partitioned by environment and read with that environment's forge. An object whose environment is unassigned or has no forge is not read and counted in the new output `unread` (descriptor gains `count("unread")`). `execute` passes `|e| envforge::forge_for(env.store, e, settings.timeout)`.
- **Gate**: `Ctx.forge: Box<dyn Forge>` becomes `Ctx.forge_for: ForgeFor` (`Fn(&str) -> Option<Box<dyn Forge>>`, defined in `routes.rs`; `Ctx::new` builds it from `envforge::forge_for` on the store path). `agents.gesture.show` gains `repo` (output `out("repo")`, the gesture's `repo` field); `read_card` stores it in `Gesture.repo`; `fresh(ctx, run, g, seen)` derives the environment with `environment_of(&g.repo, projects)`; none, or `forge_for` returns `None`: `not_verifiable` (text of `pr_account_unset`), no read, nothing called.
- **Agents module forge (F-1)**: the module cannot read `prs/account` (modules are isolated) and its `ProjectRef` has no environment, so the seam is a port keyed by repository path: `trait RepoForge { fn read<'a>(&'a self, repo: &'a str, kind, locator) -> LocalBoxFuture<...> }` in `wiring/agents.rs`, with the blanket `impl<F: Forge> RepoForge for F` (ignores `repo`, so every test that builds `Agents::new(repo, SimForge::default())` keeps compiling) and a production `EnvForge` (`wiring/envforge.rs`) that resolves `environment_of(repo)` then `envforge::forge_for` per read, and answers `PortError::Failed("no GitHub account for <repo>")` otherwise. `Agents.forge` becomes `Box<dyn RepoForge>`; the two readers in `agents_end.rs` (`review_of`, `ended_state`) pass `self.repo` / `st.repo` (the work item's repository path, already in `Env` and `Stored`). `modules.rs` builds `Agents::new(Git, EnvForge::new(...))`.
- **Exec envelope (F-1)**: `agents_exec.rs:631` builds the same `EnvForge` as `modules.rs` (one constructor, `envforge::production_repo_forge()` or similar). Verified: `Agents::take` and `finish` never read `self.forge` today (only `agents_end.rs` does), so no behaviour can be pinned on this site by a test; the rule is the shared constructor. Not pinned, stated.
- INV-148-1: after this story `Gh::new` is built only by `GhPulls` (token-bound through `run_as`), `AccountForge` and the account-token read (`Auth::Bare`). `Gh` keeps `impl Forge` for the `gh` argument tests only.
- Ceiling for the PR body: `ponytail:` `gh auth token --user` is one process per read; resolving the environment of a work item from its repository path (not from the object's slug).

### Red tests (each one, and why it fails now)
`crates/sources/tests/forge.rs` (T-1; `todo!` in `AccountForge::read`):
- `account_forge_sets_only_its_token`: `GH_TOKEN=tok-p`, the other two token variables empty. The parent-env `GITHUB_TOKEN=amb` case of the old plan cannot be set without `set_var` (racy in a parallel run); the removal is the pre-existing `run_as` behaviour, pinned by the prs tests.
- `account_forge_read_parses_state`, `account_forge_failure_maps_like_gh` (404 gives `NotFound`; a bad locator never spawns `gh`).

`crates/cli/src/wiring/envforge_tests.rs` (T-2; `todo!`): `a_declared_repo_has_the_environment_of_its_project`, `an_undeclared_or_empty_repo_has_no_environment`, `a_project_in_another_environment_word_has_none`, `the_token_is_the_one_of_the_bound_login`, `no_bound_login_gives_no_token`, `a_port_failure_gives_no_token`.

`crates/cli/src/wiring/sources.rs` tests (T-2; `run` is `todo!`; the helper `Tagged` records `(environment, locator)`):
- `each_environment_reads_with_its_own_forge` (CASE-148-1: reads are exactly `[(employer, acme/app#36), (personal, me/blog#2)]`, `unread` 0), `unassigned_gesture_is_not_read` (CASE-148-2: `read` 0, `unread` 1, no read), `missing_account_is_unread_not_ambient` (only employer bound: `read` 1, `unread` 1), `a_shared_budget_applies` (`sources.budget` 3 over 2+2 objects in two environments: `read` 3).

`crates/cli/src/serve/tests_go.rs` (T-3; `fresh` is `todo!`): `go_rereads_with_the_gesture_environments_forge` (personal card, personal forge at version 9, employer forge at 7: `object_changed` naming 9, reads `(0, 1)`), `go_without_an_account_is_not_verifiable` (`not_verifiable`, reads `(0, 0)`, no call), `go_for_an_unassigned_repo_is_not_verifiable`.

Integration, real binary with a fake `gh` that logs the `GH_TOKEN` of every `api` call and the machine's login set to `ambient` in the child environment:
- `crates/cli/tests/source.rs`: `a_refresh_reads_with_the_environment_account_never_the_ambient_login` (tokens `["tok-alice"]`, `unread` 0), `a_gesture_whose_environment_has_no_account_is_unread_and_gh_is_not_called` (`read` 0, `unread` 1, no `gh` call). Fail now: `unread` absent, token `ambient`.
- `crates/cli/tests/agents_chantier.rs` (agents forge): `the_end_reads_the_review_with_the_environment_account_never_the_ambient_login` (every `api` token is `tok-alice`; now `["ambient", "ambient"]`), `the_end_without_an_account_does_not_read_the_forge` (no `api` call, copy kept `unreadable`; now one call with `ambient`).
- `crates/cli/tests/agents_reply.rs`: `show_names_the_repository_the_depositor_declared` (`repo` is `app`; now absent).

### Contested tests (rewritten in the red commit)
- `serve/tests_go.rs`: `card()` carries `repo` (`/repos/e`), `fx()` declares projects `e` (employer) and `p` (personal), `Ctx.forge` replaced by `forge_for` over two `Sim` forges and a `bound` list; the existing cases read through the employer forge as before.
- `wiring/sources.rs` tests: the fixture declares the two projects, `gesture()` writes `repo` (employer), `refresh()` goes through a per-environment lookup (all old cases keep their expectations).
- `tests/source.rs`: `ctx()` declares the employer project and binds `employer` to `alice`; the fake `gh` answers `auth token --user`; gestures use the copy path as `--repo`. `tests/agents_chantier.rs`: `fx()` binds the employer account, the fake `gh` answers `auth token`, `vars()` sets the ambient token.
- Not touched, still green by design: every test building `Agents::new(repo, SimForge)` (blanket `RepoForge`).

Wrong case to try (coder, then owner): make `forge_for` fall back to `Gh::new` when no account; `missing_account_is_unread_not_ambient`, `go_without_an_account_is_not_verifiable` and `the_end_without_an_account_does_not_read_the_forge` must fail.
