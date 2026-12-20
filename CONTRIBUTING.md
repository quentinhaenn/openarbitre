# Contributing to anvil

The rules below come from ST-01 (`.ctdd/stories/ST-01/`). Changing them is a **foundation amendment**.

## AI-assisted contributions

This project was developed with generative AI, and AI-assisted contributions are welcome on three conditions:

1. The change passes every quality gate: `ci` (tests, mutation testing) and `judge`.
2. You can explain the code you submit and the main trade-offs it makes, as if you had written it yourself.
3. For critical components (zone `Full`: the merge engine, cryptography, security), you can also explain the implementation details.

You remain responsible for the code you submit, whoever or whatever wrote it.

## Branches and PRs

- `main` is protected: every change goes through a PR, `.ctdd/` included.
- A PR is verified by two checks: `ci` (`scripts/ci.sh`) and `judge` (`scripts/lib/judge.py`).

## Language

Everything public in this repository is written in English: code, comments, messages, docs. The ST-01 cycle documents in `.ctdd/` are kept in French as history; they are not translated. `docs/glossary.md` maps their terms to the names used in the code and defines the project's terms.

## Presence (ST-36)

Error ids added (refusals, add-only): `presence_required`, `proof_required`, `proof_invalid`, `proof_expired`, `confirmation_required`, `production_too_recent`, `nothing_to_name`, `object_changed`, `not_verifiable`, `gesture_changed`, `last_authenticator`, `authenticator_limit`, `not_enrolled`, `not_pilot_action`, `lock_unreadable`, `settings_invalid` (the pilot route, for `anvil.presence_minutes`). Routes: `GET /api/presence`, `POST /api/presence/{challenge,open,close,enrol,remove}`, `POST /api/pilot/<action>`. Records: `anvil/authenticator/<id>` (fields `credential_id`, `spki`, `alg`, `label`, `created_at`), setting `anvil.presence_minutes`.

## Shared memory (ST-42)

Error ids added (refusals, add-only): `memory_entry_frozen`, `memory_entry_exists`, `memory_entry_unknown`, `memory_vocab_unknown_end`, `memory_question_unknown`, `memory_question_closed`, `memory_option_invalid`, `memory_withdrawn`, `memory_path_absent`, `memory_no_copy`, `memory_scope_forbidden`, `memory_no_project`, `memory_no_alert`, `use_memory_answer`. Actions: `anvil.memory.vocabulary` (`at_version`), `.confirm`, `.correct`, `.reconcile`, and `pilot_only` `anvil.memory.vocabulary.set`, `.vocabulary.remove`, `.answer`, `.question.list`, `.question.show` (the last two read only; the contract makes `pilot_only` imply `mutating`), `.seen`. `.question.show` outputs, add-only, per `examples` entry: `first` and `second`, the statements of the side that `.answer` `keep_first` / `keep_second` keeps (first is the pair's smaller id; both empty for a promotion). Records: `anvil/tbox-version`, `anvil/compatible`, `anvil/memory-question`, `anvil/alert-seen`. A launched session is bound to the project of its repository (`memory_scope_forbidden`, `memory_no_project`); the launcher capability `Capability::Memory` gives its launch message one line about the memory tools.

## `Cargo.lock`

On a `Cargo.lock` conflict, never merge it by hand: take `main`'s (`git checkout origin/main -- Cargo.lock`), then run `cargo check --workspace` to regenerate it.

## Dependencies

- Shared dependencies and their declaration are in `docs/decisions/ST-01-dependencies.md`. A component inherits them with `workspace = true`, without repeating the version.
- A new shared dependency, or a tool version bump (`scripts/tools.env`, `rust-toolchain.toml`), is a foundation amendment.
- **Amendment 2026-12-07 (ST-51, granted by the pilot)**: the interface gains `@xterm/xterm` 6.0.0 (npm, MIT, exact pin, core package only: no add-on), imported by `crates/web/ui/src/screens/TerminalDock.tsx` only. It draws the output of a real shell (cursor moves, colours, full-screen programs), which plain text cannot show. No Rust dependency is added (`libc` and `getrandom` are already there). Why and the alternatives: `docs/decisions/ST-51-terminals.md`.

## Verification: `scripts/ci.sh`

- Single entry point, locally and in CI. It runs every `scripts/ci.d/*.sh`, sorted bytewise (`LC_COLLATE=C`). A failing check makes the verdict `red`.
- **Adding a check**: a file `scripts/ci.d/NN-stxx-<subject>.sh`, with `NN ≥ 60`. Its helper code goes in `scripts/lib/`, never in `ci.d/`. The `*-st01-*` files and `ci.sh` do not change.
- Such an addition goes through **a dedicated PR with the `ci-change` label** (accepted deviation from AC-6.6, see the judge).
- **Lint (`60-st02-lint.sh`)**: `cargo fmt --check`, `clippy -D warnings` on every target, and a cognitive-complexity gate (threshold in `clippy.toml`) on production code only. There is deliberately no function-length limit: a clean 80-line function beats three unreadable 20-line ones.
- **Interface build (`63-st46-web-build.sh`)**: when `crates/web/ui` changes, CI runs `npm ci --ignore-scripts`, the client tests and the build, and fails if any of them fails. `crates/web/dist` is not committed (ST-89): build it with `scripts/build-ui.sh`. Node's major version is pinned in `scripts/tools.env`.
- **Mutation** runs 3 mutants in parallel (`--jobs 3`, the CI runner has 4 cores).

## The judge (`judge.yml`)

- It runs on `pull_request_target`, from `main`'s code. It reads the PR as data (`git diff`, `git show`) and executes none of it. **`judge.yml` never checks out the PR head** into the working tree: otherwise PR code would run with the base's privileges.
- It returns `red` if the PR:
  - touches a path under `.github/`, `scripts/` or `.anvil/` (the import-boundary invariants), whether added, modified or deleted;
  - lowers the effective zone of an existing `.rs` file (see "Zones").
- One exception, data only: the judge builds `anvil` from `main`, adds a worktree of the head in `$RUNNER_TEMP/head` (hooks off, LFS smudge off) and runs `anvil diff check` there with a throwaway store. Nothing is built or run from the head; a boundary violation fails the job, label or not. The binary comes from `judge-binary.yml` (push on `main`, cache keyed by the base sha; on a miss the judge waits up to 30 min for that build, never builds itself). `labeled`/`unlabeled` events skip the build and the check.
- With the `ci-change` label, these lists are only displayed, but the PR must not touch any path under `crates/`.
- **The `ci-change` label is set by Quentin alone, never by an agent.**

## Zones: `.ctdd/stories/ST-xx/zones.toml`

```toml
Full = ["crates/core/src/hlc.rs"]   # mutation threshold 85%
Std  = ["crates/core/src/clock.rs"] # threshold 70%
Gen  = ["crates/cli/src/**"]        # not mutated in CI, no threshold
```

- Top-level keys: `Full`, `Std`, `Gen`, each a list of patterns. Any other key, another type or unreadable TOML ⇒ `red`.
- Patterns are relative to the root, with `PurePosixPath.full_match` semantics (Python ≥ 3.13): `*` stays within a segment, `**` covers zero or more segments.
- All declarations of all stories are read. A file's zone is the strictest that covers it (`Full > Std > Gen`); an uncovered file gets `Full`.
- A file of `crates/core/` or `crates/plan/` in `Gen` ⇒ `red`.
- `Gen` files are not mutated in CI: `50-st01-mutation.sh` excludes them (same resolution as the judge). Local run: `cargo mutants --all-features --copy-vcs=true -f 'crates/sqlite/src/**'`.

## Equivalent mutants: `.ctdd/stories/ST-xx/mutants_equivalents.toml`

```toml
[[equivalent]]
mutant = "crates/core/src/hlc.rs:42:9: replace < with <= in HybridClock::issue"
justification = "why no observable behaviour changes"
```

- `mutant` is the exact name given by cargo-mutants, copied from `mutants.out`. If the mutant moves to another line, the entry no longer matches and CI goes red: update it.
- Empty or missing justification, or unknown key ⇒ `red`.
- **This is the only exclusion channel**, besides the automatic exclusion of `Gen` files (see "Zones"). Forbidden, and making `50-st01-mutation.sh` red: the `mutants::skip` attribute in `crates/**/*.rs`, any `mutants.toml` file in the repository (hence `exclude_re` and `exclude_globs`), and `--exclude` outside the command line of `50-st01-mutation.sh`.

## Secret false positives: `.gitleaksignore`

Native gitleaks format, one fingerprint per line, **each preceded by a `# justification` line**. A fingerprint without justification ⇒ `red`.

## Merge engine (`anvil-core`)

- `anvil-core` is `#![no_std]` + `alloc`: no system time, no I/O.
- A local write goes **only** through `Log::write`, which computes `seen` and stamps the write. `Log::merge` is reserved for received batches.
- **Deserialization contract (ST-02 onwards)**: the round trip of a `Write` is exact, `seen` included. Otherwise a re-emitted copy is an identity with two contents, hence an anomaly.

## Frozen contract (ST-04)

> **Thawed during the engine-first rebuild** (`docs/decisions/engine-first-refonte.md`): a change states itself and its migration in its PR; the contract is frozen again as v2 when the engine is stable.

Since ST-04 (RG-ST04-G.2), changing any of the following is a **foundation amendment**:

- Rust types: `ActionDescriptor`, `Schema`, `Property`, `Value`, `Output`, `Category`, `ActionError`, `Module`, `Context`, `ModuleStore`, `Problem`, `Ai`, `AiError`, `Store`, `StoreError`, `Clock`; since ST-A1 also `Item`, `Edge`, `ItemOp`, `ItemType`, `StoredStatus`, `ItemStatus`, `Recipient`, `Creator`, `Actor`, `SourceFreshness`, `BadRecord`, `ItemApplyError`, `Repo`, `PortError`, `Place`, `Context.caller` and the `ModuleStore` methods `item`, `items`, `edges`, `apply_items`. `Clock::timezone` returns a `jiff::tz::TimeZone`, so `jiff` 0.2 is part of the contract: a major `jiff` upgrade is an amendment.
- Record layouts: the enabled state `anvil/module-state/<device hex>`, the signal `anvil/signal/<device hex>-<ms>-<source>`, and since ST-A1 `anvil/item/<id>` and `anvil/edge/<id>` (see `docs/glossary.md`).
- Test tooling under `crates/cli/tests/support/` and `crates/cli/tests/conformance.rs`: the observer API (`Observer::start(Mode::{Open, Cut})`, `env()`, `take()` returning the `Attempt { host, port }` seen since the last call), the surface contract (`Env`, `Called`, `Surface`), the conformance helpers and checks, and the fake module. They change only as described in "Adding a surface" and "Network clients".
- ST-44 adds `gesture_unknown`, `gesture_not_authorizable`, `gesture_not_playable`, `gesture_changed`, `gesture_revision_stale`, `gesture_executing`, `gesture_not_sent_back`, `gesture_note_invalid`, `settings_invalid`, and the problem id `gesture_field_unreadable`.
- ST-65 adds the pilot-only foundation action `anvil.module.switch` (`{module, enabled}`, GUI only; `enable` and `disable` unchanged) and amends `DEFAULT_ON` to `plan`, `agents` (`inbox` joins when its crate lands).
- Since ST-89, new additions are written one file per story in `docs/contract/` (see its `README.md`), not in this list.
- Error ids may be added, never removed. ST-A1 adds `item_invalid`, `item_not_found`, `creator_invalid`, `edge_invalid`, `edge_loop`, `edge_not_found`, `parent_invalid`, `actor_forbidden`, `status_final`, `option_invalid` (refusals).
- ST-A1 PR 2 adds: `ActionDescriptor.pilot_only` (`pilot_only ⇒ mutating`), `check_pilot`, error ids `pilot_only` and `setting_invalid`, record `anvil/settings/pilot` (fields `<owner>.<name>`), `Forge`, `SimForge`, `Surface::pilot()` and conformance check 7 as `GUI \ pilot_only ⊆ CLI ⊆ MCP`, item transition `done → deleted`, generated item ids `<8 hex>-<device>-<time>-<index>`.
- ST-34 amendment: `ForgeObject.passed` (a finished CI run succeeded), so a failed run is not done (Q2 (b)); also a foundation command word `source` (actions `source refresh`, `status`, `suspect`, `answer`) and the disposition `anvil/source` (readings `o:<kind:locator>`, gesture facts `g:<item id>`; see `docs/glossary.md`).
- ST-37 adds error ids `gesture_not_authorized`, `gesture_not_yours`, `gesture_running`, `gesture_not_running`, `gesture_starting`, `gesture_copy_unreadable`, `gesture_exec_unavailable`, `gesture_outcome_recovered` (refusals), `exec_unavailable` (tool error), the actions listed in `docs/glossary.md`, and the hidden `exec-envelope` first word of the binary.
- ST-72 adds the error id `gesture_outcome_unknown` (refusal of `agents.gesture.run` while a go is held and the last outcome is unknown and not older than it).
- ST-38a adds error ids `launcher_cannot_launch`, `sandbox_unsupported`, `sandbox_downgrade`, `session_cap_reached`, `chantier_invalid`, `base_unsupported`, `copy_failed`, `launch_refused`, `repo_not_trusted`, `identity_mismatch`, `session_not_live`, `stop_not_allowed`, `copy_in_use` (refusals), `launch_failed`, `stop_failed`, `session_read_failed`, `session_lock_failed`, `random_unavailable` (tool errors); the actions listed in `docs/glossary.md`; records `agents/session/<id>` and the settings fields `n_sessions`, `a_session_secs`, `default_sandbox` of `agents/settings/pilot`; the variables `ANVIL_SESSION_TOKEN` (read by the agents wiring only), `ANVIL_CLAUDE` and `ANVIL_CLAUDE_BUDGET_USD` (the adapter); a normal dependency of `anvil-agents` on `serde_json` (already shared). The ignored local test `agents_session_live` starts one real Claude Code session: run it by hand (`cargo test -p anvil --all-features --test agents_session_live -- --ignored --nocapture`), never in CI.
- ST-58 adds the action `agents.gesture.defer` (`pilot_only`, added to the pilot action list), the field `deferred_until` of `agents/gesture/<id>` and the optional field `deferred_until` of `agents.gesture.show`. No error id (`gesture_not_authorizable` is reused), no Rust type, record or state word changed.
- ST-60 and ST-56 add the optional input `why` and the repeatable flag `sub` of the three gesture deposits, the fields `why`, `subs` and `subs_done` of `agents/gesture/<id>`, the optional outputs `why` and `subs` of `agents.gesture.show` (and `subs` of `agents.reply`), and the actions `agents.gesture.tick` and `agents.gesture.sub-add` (`pilot_only`, added to the pilot action list). Errors reuse `gesture_form_invalid`, `gesture_unknown` and `gesture_not_authorizable`; no Rust type, record layout or state word changed.
- ST-39 adds error ids `phase_role_refused`, `phase_not_validated`, `phase_invalid`, `phase_transition_refused`, `chantier_unknown`, `chantier_ended`, `chantier_not_ended`, `review_set`, `use_chantier_decide` (refusals), `chantier_record_invalid` (tool error), `phase_cycle_invalid` (problem id of a stored cycle that no longer satisfies RG-ST39-1.2); the actions listed in `docs/glossary.md`; records `agents/chantier/<name>` and `agents/cycle/<id>`; the field `released` of `agents/session/<id>`; `scope` and `verified` read from `agents/gesture/<id>` by the gate; the port `Docker` (`CliDocker`, `SimDocker`) and the real `Git::is_ancestor`; `Agents::new(repo, forge)`. The ignored local tests `down_by_name_removes_a_project_started_from_a_file_it_no_longer_has` (needs Docker) and `timing_of_resources_on_a_copy_with_a_build_directory` run by hand, never in CI.
- ST-38b (roles, models, sandbox) adds error ids `role_invalid`, `model_invalid`, `effort_invalid` (refusals); the actions listed in `docs/glossary.md`; the record `agents/role/<role>`; the variable `ANVIL_CLAUDE_HOME` (the adapter's transcript read, tests only). The effective model is read from the last 64 KB of `<claude home>/projects/*/<conversation id>.jsonl` (undocumented format, fail-soft: no value keeps the last one).
- ST-38b (resume, attach, push) adds error ids `launcher_cannot_resume`, `session_unknown`, `session_running`, `session_no_reference`, `copy_missing`, `resume_not_allowed`, `resume_refused`, `prompt_invalid`, `tool_ref_unknown`, `tool_ref_claimed`, `launcher_cannot_push`, `text_invalid` (refusals), `resume_failed` (tool error); the actions listed in `docs/glossary.md`; the records `agents/push/<key>`, `agents/push-since/device` and the session fields `links`, `resuming`; the launcher capability `ReplyToBusy` (declared by no launcher). The ignored local test `agents_wake_live` starts at most three real Claude Code sessions: run it by hand (`cargo test -p anvil --all-features --test agents_wake_live -- --ignored --nocapture`), never in CI.
- ST-51 (terminals) adds error ids `terminal_dir_invalid`, `terminal_failed`, `terminal_unknown` (refusals); the routes listed in the glossary.
- ST-50 (orchestrator per project) adds error ids `project_invalid`, `orchestrator_exists`, `use_orchestrator_start`, `not_orchestrator`, `say_invalid`, `thread_forbidden`, `orchestrator_no_merge`, `orchestrator_unknown` (refusals), `release_failed` (tool error); `chantier_invalid` also refuses a name starting `orch-`; the actions and records listed in `docs/glossary.md`. The ignored test `timing_of_a_thread_of_1000_messages` runs by hand (`cargo test -p anvil --all-features --bin anvil -- --ignored --nocapture timing_of_a_thread`).
- ST-71 (my agent) adds error ids `relay_unknown`, `relay_done`, `my_agent_no_launch` (refusals); the reserved label `my:agent` of `orchestrates`; `agents.orchestrator.say` inputs `cites` (list), `relay_project`, `relay_text` and `.thread` rows `cites`, `relay_project`, `relay_text`, `relay_push`, `relay_state`, `relay_waiting_on`; the chat record fields `cites`, `relay_project`, `relay_text`; the push key `push-relay-<message id>`. The session whose `orchestrates` is `my:agent` reads every memory scope (one per call) and writes none (`docs/decisions/ST-71-my-agent.md`).
- ST-43 adds the error id `usage_invalid` (refusal); the actions listed in `docs/glossary.md`; the records `agents/usage/<provider>` and `agents/usage-alert/<key>`; the record `agents/limit/<key>` and its `limit` column on `agents.session.list` (limit hits, read from the transcript); the launcher capability `UsageReport`; the first word `status-line` of the binary (reserved with `mcp`, `serve`).
- ST-41 adds error ids `memory_invalid`, `memory_scope_required`, `memory_project_unknown`, `memory_target_unknown`, `memory_scope_mismatch`, `memory_edge_forbidden`, `memory_repo_outside_project`, `memory_repo_taken`, `memory_locator_invalid`, `memory_not_found`, `memory_state_unchanged`, `memory_state_unavailable`, `memory_page_invalid` (refusals), the dispositions `anvil/knowledge`, `anvil/knowledge-edge`, `anvil/attestation`, `anvil/project`, the port `TextIndex` (frozen with this story: partition filtered inside the query) and the foundation actions `anvil.memory.*` (the word `memory` was already reserved).
- ST-49 adds the foundation command word `project` and the read-only action `anvil.project.list` (add-only result; no error id, no stored record, no frozen type changed).
- ST-53 adds the module `prs` and the crate `anvil-prs` (port `PullForge`, simulator `SimPullForge`; adapter `GhPulls` in `crates/cli/src/wiring/pulls.rs`; `anvil` now depends on it): actions `prs.list`, `prs.account.list` (read), `prs.merge`, `prs.account.set` (`pilot_only`); records `prs/account/<environment>` (`login`) and `prs/merge/<environment>/<locator>@<head>` (`environment`, `locator`, `head`, `method`, `title`, `merge_sha`, `at`, and `override_reason`, `override_check` when overridden); error ids `pr_input_invalid`, `pr_not_found`, `pr_not_open`, `pr_head_moved`, `pr_draft`, `pr_conflict`, `pr_mergeability_unknown`, `pr_checks_failed`, `pr_checks_pending`, `pr_checks_missing`, `pr_blocked`, `pr_behind`, `pr_merge_refused`, `pr_forbidden`, `pr_merge_unconfirmed`, `pr_account_unset`, `pr_account_unavailable`, `pr_decision_failed`, `pr_decision_unreadable`, `pr_override_reason_invalid` (refusals), `forge_unreachable`, `forge_failed` (tool errors); the gate reads `diff.summary` when the catalogue has it. `prs.list` makes a `gh` call without a declared network (`Network` has no forge member; outcome of the conformance run in `docs/decisions/ST-53-pull-requests.md`).
- ST-79 adds to `prs` the actions `prs.account.connect` (`pilot_only`; starts `gh auth login --web` as a child, killed after 5 minutes, after 20 s without a code line, or with the server) and `prs.account.connection` (`pilot_only`, read through the pilot route: it exposes the device code; `state`, `code`, `url`, `login`, `refusal`, `reason`); binding stays `prs.account.set`; refusal ids `login_running`, `login_gh_missing`, `login_timeout`, `login_no_code`, `login_failed`, `login_no_account`, `login_invalid`, `login_other_environment`; no record of its own, the token stays in gh; the previously active gh account is restored after a successful login.
- ST-84 (Google per environment, PR 1) adds, all add-only: the foundation actions `anvil.calendar.connect` (`pilot_only`; runs the Google consent on a thread, one at a time, 180 s, killed with the server), `anvil.calendar.connection` (`pilot_only`, read through the pilot route: it exposes the consent URL; `state` none, running, done or failed, `environment`, `url`, `account`, `refusal`, `reason`), `anvil.calendar.disconnect` (`pilot_only`; deletes the credential first, clears the binding only once it is gone), `anvil.environment.calendars.set` (`pilot_only`; 1 to 10 calendar ids, `primary` by default) and `anvil.environment.show` (open; per environment `account`, `calendars`, `connected`, `implicit`); the record `anvil/environment/<environment>` (`account`, `calendars`); the error ids `calendar_client_missing`, `calendar_connect_running`, `calendar_other_environment`, `calendar_environment_bound`, `calendar_invalid`, `environment_unbound`, `calendar_store_unavailable`, `calendar_account_rejected`, `calendar_credential_not_deleted` and the consent failures `calendar_<ConnectError id>`. The consent scope is `openid email https://www.googleapis.com/auth/calendar.events` (no readonly scope); the client comes from `ANVIL_GOOGLE_CLIENT_ID` / `_SECRET` or `<config_dir>/anvil/google-client.json` (read only if a regular file, mode 0600, owned by the user, not a symlink); sessions do not inherit `ANVIL_GOOGLE_CLIENT_SECRET`. The agenda handed to `plan` is the union over the connected environments (an environment failing leaves the others answering; every one failing is an error), a lone account bound to nobody being `employer`'s. Rust: `CalEvent` gains `title` (carried to `plan::Event.title` by the wiring); `oauth::connect_with` takes an `accept` guard called before anything is stored. `crates/core/` untouched.
- ST-63 adds error ids `epic_invalid`, `epic_repo_mismatch`, `epic_unknown` (refusals); the actions `agents.epic.open`, `agents.epic.list` and `agents.epic.drop` (`pilot_only`, added to the pilot action list); the record `agents/epic/<name>` in the `agents` namespace. No Rust type, port, `ItemType` or `Item` field changes; `crates/agents/` and `crates/core/` are untouched.
- ST-70 adds no error id, no record and no frozen type: two add-only fields on `agents.session.list` rows, the port method `Launcher::last_sign` (default body, so no other launcher changes), and the terms in `docs/glossary.md`.
- ST-13 (questions of the day) adds error ids `not_a_question`, `question_closed`, `question_stale`, `use_item_answer` (refusals; `option_invalid`, `proposal_changed`, `pilot_only` exist); the actions `plan.arbitrate`, `plan.arbitrate.apply` (open) and `anvil.item.answer` (`pilot_only`, added to the pilot action list; under `item` because a first word `plan` would reserve the module id). A question = an existing `pending_decision` item created by `plan` (id `plan-q-<urgent|overflow>-<YYYY-MM-DD>-<item id>`, `origin_object` = the item, options `plan:<date>`); no new record, field, type or port; `crates/core/` untouched.
- ST-11 (recalculate overnight) adds the action `plan.recompute` (open, mutating, no input; output `{agenda, asked, day, retired, skipped}`): it stores the derived questions, as `plan.arbitrate.apply` does, and plans no day; no error id, no record, no frozen type changed.
- ST-10 (timeline of Today) adds the read-only action `plan.day.timeline` (open, no input; output `{agenda, date, events: [{all_day, from, to, kind}], now}`, minutes local to the day; each event gains `title` with ST-84); no error id, no record, no frozen type changed.
- ST-84 (PR 2) adds, all add-only: the optional input `environment` (`employer` default, `personal`) of `plan.capacity.set` and `plan.capacity.show` (absent reads and writes `employer`; the day capacity is the sum over the environments, `personal` unset counting 0); the plan record `settings/capacity-personal` (same fields as `settings/capacity`); the refusal id `environment_invalid`; the field `title` of `plan.day.timeline` events and of `plan::Event` (empty when the calendar gives none, stored nowhere). The Google and binding items of ST-84 are listed by its PR 1. ST-84 PR 3 (the Settings > Environments page) adds no contract item: it calls the actions above and the ST-79 `prs.account.*` ones.
- ST-76 (deterministic cycle) adds, all add-only (terms in `docs/glossary.md`): the session record fields `phase` and `round`; the work item `alert` values `cap_reached`, `cycle_lightened` (with `cycle_bypassed`, kept), in the schemas of `agents.chantier.list` and `show`; the inputs `cycle`, `size`, `sheet_digest`, `extend_cap` (`true`: with `resume` or `back-<phase>`, restarts that phase's cap count) of `agents.chantier.decide` (pilot route, behind presence), `back-<phase>` accepting a `note`, and `resume` accepted on an `in_progress` phase whose sessions all ended (it launches a new round); the outputs `proposal`, `sheet_digest`, `sheet_commit`, `warnings` of `agents.chantier.show` and the history fields `base`, `warnings` of submit entries; the record fields `lightened`, `cap_da`, `cap_code` of `agents/chantier/<name>`; the error ids `precheck_failed`, `cycle_cap_reached`, `launch_exists` (refusals; `gesture_changed` is reused) and the precheck rule id `file_not_planned`; the proposal reason ids `size_l`, `no_file`, `zone_not_on_base`, `zone_full`, `full_path`, `frozen_contract`; the method `Repo::worktree_add_at(repo, path, branch, start)` with a default body (the ST-70 `Launcher::last_sign` pattern), so existing implementations compile unchanged; the outputs `launched` and `launch_refused` of `agents.chantier.decide` and `reopen` (the session the machine started on the pilot's decision, or the refusal id) and `warnings` of `agents.chantier.submit`. `scripts/full-paths.toml` and the judge rule are not contract.
- ST-78 (project setup: trust, launch gate, confinement, proposal) adds, all add-only (terms in `docs/glossary.md`): the actions `agents.trust.set`, `agents.setup.start` and `agents.setup.mark` (`pilot_only`, added to the pilot action list), `agents.setup.submit` (session caller only) and `agents.setup.show` (read); the drop reasons of a proposal (not errors) `kind_unknown`, `text_invalid`, `file_outside`, `files_missing`, `epic_invalid`; the provenance link `setup:<key>` on asserted knowledge; the records `agents/trust/<key>` and `agents/setup/<key>` in the `agents` namespace and the session record field `setup`; the error ids `setup_invalid`, `setup_final`, `setup_unknown`, `setup_forbidden`, `setup_no_resume`, `setup_full`, `trust_invalid` (refusals; `repo_not_trusted`, `launch_exists`, `chantier_invalid`, `project_invalid` are reused); the field `LaunchSpec.tools` (`Option<String>`, `Default` `None`, so existing launches are unchanged); the role word `setup` (data, `agents.role.set`) and the reserved work item prefix `setup-`. A verified session of role `setup` reaches only `setup::ALLOWED` through `anvil mcp`. No `Launcher` or `Repo` method and no frozen Rust type changed. The ignored local test `agents_setup_live` starts one real Claude Code session: run it by hand (`cargo test -p anvil --all-features --test agents_setup_live -- --ignored --nocapture`), never in CI.
- ST-86 PR 1 (what's left) adds the read-only action `agents.roadmap.left` (inputs `repo`, `milestone`; terms in `docs/glossary.md`) and the error ids `milestone_unknown` and `repo_unknown` (refusals, add-only). No record, field, type or port changed.
- ST-78 (project setup, PR 1: trust, launch gate, confinement) adds, all add-only (terms in `docs/glossary.md`): the actions `agents.trust.set` and `agents.setup.start` (`pilot_only`, added to the pilot action list); the records `agents/trust/<key>` and `agents/setup/<key>` in the `agents` namespace and the session record field `setup`; the error ids `setup_invalid`, `setup_final`, `setup_unknown`, `setup_forbidden`, `setup_no_resume`, `setup_full`, `trust_invalid` (refusals; `repo_not_trusted`, `launch_exists`, `chantier_invalid`, `project_invalid` are reused); the field `LaunchSpec.tools` (`Option<String>`, `Default` `None`, so existing launches are unchanged); the role word `setup` (data, `agents.role.set`) and the reserved work item prefix `setup-`. A verified session of role `setup` reaches only `setup::ALLOWED` through `anvil mcp`. No `Launcher` or `Repo` method and no frozen Rust type changed. The ignored local test `agents_setup_live` starts one real Claude Code session: run it by hand (`cargo test -p anvil --all-features --test agents_setup_live -- --ignored --nocapture`), never in CI.
- Reserved module ids: the foundation's command words (now including `settings`) and `memory`, `item`, `serve`, `mcp`.
- Conformance check 4 admits writes to `anvil/item` and `anvil/edge` besides the module's namespace; check 5 compares them too.

- Amendment (first-use comfort): `plan` is on by default in the enabled state: a module id in `DEFAULT_ON` with no field in `anvil/module-state/<device hex>` counts as enabled; an explicit `0` still disables. The derived CLI (ST-03) accepts the title of `plan.add` as first positional argument as well as `--title` (`POSITIONAL` in `crates/cli/src/cli/mod.rs`; no schema change).

Other public items of `anvil-core` (`pre_scan`, `enabled_from`, `state_change`, `state_record`, `unread`, `line`) are not frozen.

## Adding a module

1. One file `crates/cli/src/wiring/<id>.rs` that implements `Module<SqliteStore>` (`wiring/fake.rs` is the example).
2. One line in `all()` of `crates/cli/src/modules.rs` that adds it, plus its `mod` declaration.
3. A module in its own crate (`anvil-diff`) also adds one dependency line to `crates/cli/Cargo.toml`.

A module may instead be a crate `crates/<id>` that implements `Module<S: Store>` for any store (`anvil-plan` is the example): then there is no wiring file, only the dependency in `crates/cli/Cargo.toml` and the line in `all()`.

Nothing else: the help, `module enable`'s choices, `module list` and the conformance test pick it up. The id has the name-segment form and must not be `anvil`, `module` or `test` (the foundation's id and command words); the whole build is checked at every start and a bad id exits 3 `catalog_invalid`. A module reaches only its own namespace, through `ctx.store`.

## Adding a surface

One file `crates/cli/tests/support/surfaces/<name>.rs` that implements `Surface`, and one line in `all()` of `surfaces/mod.rs`. `actions()` must read what the user sees (CLI: `--help`; MCP: `tools/list`), not the catalogue. No other test file changes.

A surface that is the GUI overrides `pilot()` to `true`: it alone may offer the pilot-only actions (names from `anvil.test.pilot-actions`); every other surface must not.

The conformance test then runs, per surface, checks 1 and 2 (actions visible when enabled, gone when disabled) and 7 (same actions and same result document as the other surfaces). Checks 3 to 6 and the explicit call of a disabled module (exit 4) run on the CLI only.

## Pinned time: `ANVIL_TEST_NOW`

In a build with `test-actions`, `ANVIL_TEST_NOW=<ms since the epoch>` replaces the system time of the binary's clock; the time zone still comes from the system (`TZ`). The conformance test sets it in `Env.vars` so that comparisons between runs and surfaces are byte-exact. Shipped builds ignore it.

## Network clients

- Tests observe the network through `Observer` (`crates/cli/tests/support/network.rs`): a local proxy that every spawned process reaches through `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY` (both cases), with `NO_PROXY` empty. It records each attempt (host, port); call `take()` after each command to get that command's attempts.
- **Cut mode refuses connections at the proxy; it does not cut the network.** A client that ignores the proxy variables (raw TCP, its own DNS, some WebSocket stacks) goes around the observer and is neither recorded nor refused. Such a client needs its own observation support before its story can pass.
- **Open mode records and stubs; it does not forward outside.** It records each attempt, then completes a CONNECT to a **local stub** for any target that is not loopback (the literal `localhost`, an IP literal in `127.0.0.0/8` or `::1`, or the IPv4-mapped form of one; no other name is resolved to decide): reply `200 Connection Established`, then the tunnel is closed; a plain absolute-URI request gets `502 Bad Gateway`. The observer never resolves nor contacts the outside host, so for the traffic it sees the default suite does not depend on the network and sends nothing to a third party. **The observer is a proxy, not a network barrier, and this is not network isolation of the suite**: it sees only traffic that honours the proxy variables; a client that ignores them goes around it, and the proxy alone proves nothing about it. The guarantees are: the observer opens no outside connection for the traffic it sees, the suite also runs with outside networking cut (offline run), and reaching outside needs the live switch below. Loopback targets are forwarded for real, to the address decided (never re-resolved); a loopback listener is trusted not to forward outside, and a test that binds one is responsible for that. A client therefore sees a closed tunnel (a TLS client fails its handshake): a test asserts which hosts are tried, never what they answer.
- A test that truly needs an outside host sits behind `ANVIL_LIVE_NETWORK=1` (set by the person running it in the shell, read by the observer from the test process environment and nowhere else, only the exact value `1`; no test sets it to `1`) and carries `#[ignore = "<reason>"]` and a story id; it runs by hand, in no pipeline.
- So no network client may disable the proxy settings, and each adapter story asserts in its own `tests/<adapter>.rs`, through `Observer`, that its traffic **is** recorded.
- In open mode, the conformance test accepts only hosts listed in `ALLOWED` (`crates/cli/tests/conformance.rs`) for a network kind the action declares: the hosts an action may **try** (seen at the proxy), not hosts it reaches. An adapter story adds its `(kind, host)` rows there; that is the only change it makes to the file.
