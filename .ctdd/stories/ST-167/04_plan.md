# ST-167: plan

Full cycle (presence). Tests first, one fresh coder. Checks: fmt, clippy workspace `-D warnings`, `cargo test -q -p arbitre --all-features --bin arbitre` and `--test sandbox`.

## T-1 Marker and `sandbox init` (RG-167-1)
Files: `crates/cli/src/sandbox.rs` (new: `run(args)`, `is_sandbox(store_file: &Path) -> bool`), `main.rs` (dispatch `sandbox`, like `calendar`). Tests `crates/cli/tests/sandbox.rs`:
- `init_writes_the_marker`; `copy_equals_the_source_and_leaves_it_untouched`; `existing_non_empty_target_is_refused` (`store_not_empty`, exit 1, unchanged); `no_command_marks_an_existing_store` (`sandbox mark` exit 2).

## T-2 Simulated presence (RG-167-2)
Files: `serve/presence.rs` (`open_simulated`), `serve/routes.rs` (verb `open-simulated`). Marker check = `sandbox::is_sandbox(&ctx.store)`, evaluated per call.
- `simulated_presence_refused_on_a_real_store` (`sandbox_only`, store bytes unchanged, a pilot call with any secret then fails); `simulated_presence_opens_on_a_sandbox_store` (secret works on a pilot call); `a_wrong_secret_is_still_refused` (`presence_secret`); `the_real_route_is_unchanged` (`presence/open` without proof on a sandbox store is refused, no window); `marker_without_the_exact_content_is_not_a_sandbox`; `marker_must_be_next_to_the_served_file`: a store in a sibling directory of a sandbox is refused.

## T-3 Write cut (RG-167-3)
Files: `call.rs` (`execute`: refusal before the module runs), `sqlite/src/lib.rs` (`SqliteStore::path`). Network observer count 0.
- `writes_are_refused_without_network` (three actions, via serve with the simulated secret); `reads_still_work`; `a_real_store_is_not_affected`.

## T-4 Journeys and brief (RG-167-4)
Files: `docs/journeys/*.toml`, `docs/journeys/README.md`.
- `journeys_parse`; `journey_screens_are_known_views` (PAGES read from `route.ts` as data); `journey_names_are_the_six`.

## T-5 UI-input guard (RG-167-5)
File: `crates/cli/src/ui_inputs_tests.rs` (bin unit test; needs the in-binary catalogue).
- `ui_inputs_conform_to_the_catalogue`: lists every failing `action: message`.

Wrong case: make `open_simulated` ignore the marker; `simulated_presence_refused_on_a_real_store` must fail.

## Devil's advocate (Sonnet) and what changed
- Forged marker (1, 3, 6): a local process can write a file, so the marker alone is not enough. Added: the sandbox flag is also fixed once at `serve` start (`Ctx.sandbox`), and `open-simulated` needs flag AND per-call marker. A marker forged after the real server started opens nothing; forging before start is the stated ceiling (a local writer can also edit the database) and carries a `ponytail:` comment. Test `marker_forged_after_start_is_refused`.
- Paths (2): `is_sandbox` canonicalizes the store file, refuses a symlinked db or marker, reads the marker beside the canonical file. Tests: symlinked marker, symlinked db.
- Route (4): `open-simulated` is dispatched before the `keyed`/secret branches and needs no prior secret; cross-site POST refused (`a_cross_site_post_cannot_open_simulated_presence`).
- Write cut (5): one check in `call::execute`, per call, fail closed (unreadable store path = cut).
