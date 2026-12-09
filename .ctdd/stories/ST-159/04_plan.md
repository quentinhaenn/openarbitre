# ST-159: plan

Full cycle (presence, serve): specs, architecture and devil's advocate by Opus at effort medium before the skeleton; the pilot approves the presence rule (RG-159-2) before code. Tests first, one fresh coder. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q -p arbitre --all-features` (test file `sandbox.rs`); `arbitre diff summarize`.

## T-1 Sandbox store
- Rules: RG-159-1, INV-159-1. Files: `crates/cli/src/sandbox.rs` (new), `crates/cli/src/main.rs` (subcommand), `crates/cli/tests/sandbox.rs`. Reuse: store open helpers in `support`.
- Red tests (`sandbox.rs`, real store built by `support`):
  - `init_writes_the_marker`: `sandbox init --store D` leaves `D/sandbox` present and the store opens.
  - `copy_equals_the_source_and_leaves_it_untouched`: with `--copy-from S`, the copy's records equal `S`'s; the bytes of `S` are identical before and after.
  - `existing_non_empty_target_is_refused`: `sandbox init --store D` where `D` holds a store prints `store_not_empty`, exit code 1, `D` unchanged.
  - `no_command_marks_an_existing_store`: `arbitre sandbox mark` is an unknown command (exit 2).

## T-2 Simulated presence
- Rules: RG-159-2. Files: `crates/cli/src/serve/presence.rs` (route), `crates/cli/tests/sandbox.rs`.
- Red tests:
  - `simulated_presence_refused_on_a_real_store`: POST `presence/open-simulated` on a real store gives `{ok:false, error:{id:'sandbox_only'}}` and the store bytes are unchanged.
  - `simulated_presence_opens_on_a_sandbox_store`: gives `ok:true` with a `secret`; a pilot call with that secret in `X-Arbitre-Presence` succeeds.
  - `a_wrong_secret_is_still_refused`: same sandbox store, a different secret gives `presence_secret`.
  - `the_real_route_is_unchanged`: `presence/open` on a sandbox store without a credential still gives `presence_required` (simulation is a separate route, not a flag).

## T-3 Google cut
- Rules: RG-159-3. Files: `crates/cli/src/wiring/arbitre_calendar.rs`, `crates/cli/src/wiring/prs.rs`. Reuse: the network `Observer` of `support/network.rs`.
- Red tests (sandbox store, network observer counting calls):
  - `calendar_apply_is_refused_without_network`: `plan.blocks.apply` gives `sandbox_no_write`; observer count `0`.
  - `calendar_connect_and_github_connect_are_refused`: `arbitre.calendar.connect` and `prs.account.connect` give `sandbox_no_write`, count `0`.
  - `reads_still_work`: `plan.list` and `arbitre.roadmap.forecast` on the copy return `ok`.
  - `a_real_store_is_not_affected`: the same writes on a non-sandbox store are not refused with `sandbox_no_write`.

## T-4 Journeys and runner brief
- Rules: RG-159-4. Files: `docs/journeys/{setup,triage,forecast,calendar-sync,gantt}.toml`, `crates/cli/tests/sandbox.rs` (parse test), `docs/journeys/README.md` (the agent brief: `arbitre sandbox init --copy-from`, `serve --store D --port 7611`, open the page, `presence/open-simulated`, run the journey, report).
- Red tests:
  - `journeys_parse`: the five files exist, each with a non-empty `screen`, `steps` and `expect`.
  - `journey_screens_are_known_pages`: every `screen` is one of `PAGES` in `crates/web/ui/src/route.ts`, read as data (`overview, needs, today, sessions, prs, knowledge, progress, inbox, settings, project, new-project`).
  - `journey_names_are_the_five`: file stems equal `['calendar-sync','forecast','gantt','setup','triage']`.

Wrong case: make `open-simulated` ignore the marker; `simulated_presence_refused_on_a_real_store` must fail.

Coder brief: see `refonte-6-epics.md`, E6-E (a Rust coder, separate from the UI coder of the same epic).
