# Epic: Chantier 1, core (refonte, audit 2026-12-09 chapter 1)

Source: `docs/decisions/engine-first-refonte.md`; verdicts of the audit findings in `stories/ST-106/01_story.md` and `ST-108/01_story.md` (each finding checked against the code on 2026-12-09). Rules: `AGENTS.md`, `docs/decisions/tests-first-coder.md`. CI is off: each PR lists its scoped checks.

## Goal
`crates/core`, `crates/sqlite` and the call path stop losing records, misreading data and trusting an absent value as "the pilot". One coder agent turns the whole epic green; the owner session writes the skeleton and the red tests first, in their own commit per story.

## Acceptance list (pilot Definition of Done, verbatim)
1. **Principal** keeps all FOUR variants: Pilot, LocalCli, AgentSession, UntrustedClient. RESTORE `UntrustedClient`, with a red test that it is refused `pilot_only` and every write. Nothing has to build it from HTTP yet: chantier 5 wires it. Keep `pilot_only` = Pilot only; MCP is always an agent principal.
2. **Item ids:** HLC-monotonic with no collision (`reserve_stamp`), plus `parents_to_confirm`, `due` validated as YYYY-MM-DD in `decode_item` and `valid`, and a value Parser that follows RFC 8259 with no duplicate keys (surrogate pairs too).
3. **Dispatcher:** unified `conforms` across CLI, MCP, HTTP AND inter-module calls. Include the inter-module path explicitly, and test it.
4. **SqliteStore:** no-ops write no WAL frame; `open(create:false)` forces no write; `check_all` poisons; TextIndex FTS5 is Unicode-aware and joins words with OR. For `open(create:false)`, the DoD is a red test that the bytes and the WAL are unchanged when an up-to-date store is opened. If that test fails, make each `ensure`/`advance` step write only when needed. Do NOT skip `index::ensure`/`facet::ensure` on that path: an index version bump must still rebuild. The DoD is met by the test either way.

Note: the variant the DoD calls AgentSession is `Principal::Agent { session: Option<String> }` (pilot decision: MCP is always an agent, session or not).

### DoD to red test (each item has at least one)
| DoD item | Red tests |
|---|---|
| 1 four variants | ST-105 `principal_author_mapping`, `principal_session_only_for_agent_with_one` |
| 1 `UntrustedClient` refused `pilot_only` and every write | ST-105 `check_pilot_admits_pilot_only`, `untrusted_client_refused_every_write`; ST-107 `untrusted_client_write_refused_no_store_change` |
| 1 `pilot_only` = Pilot only, MCP always agent | ST-105 `check_pilot_admits_pilot_only`, `principal_of_maps_surfaces`, `cli_without_session_is_refused_pilot_only`, `mcp_without_session_is_refused_pilot_only` |
| 2 HLC-monotonic, no collision | ST-106 `reserve_stamp_increases`, `reserve_stamp_exhausted`, `reserve_stamp_unique_across_handles`, `reserve_stamp_persists`, `two_creates_same_now_get_two_ids`, `two_adds_same_ms_get_two_ids` |
| 2 `parents_to_confirm` | ST-106 `parents_to_confirm_only_deleted_child` and its three siblings |
| 2 `due` YYYY-MM-DD in `decode_item` and `valid` | ST-106 `decode_dated_commitment_without_due_is_bad`, `decode_rejects_bad_due`, `decode_accepts_good_due`, `decode_gesture_due_soon_is_bad` |
| 2 RFC 8259, no duplicate keys, surrogate pairs | ST-106 `decode_surrogate_pair`, `decode_lone_surrogates_refused`, `decode_duplicate_key_refused`, `roundtrip_values` |
| 3 unified `conforms`: CLI, MCP, HTTP | ST-107 `fill_defaults_*`, `same_raw_input_same_output_all_principals_paths`, `output_mismatch_is_typed`, `http_fills_omitted_list` |
| 3 inter-module path | ST-107 `inner_call_inherits_agent_principal`, `inner_call_input_checked`, `inner_call_untrusted_write_refused` |
| 4 no-ops write no WAL frame | ST-108 `noop_apply_changes_no_byte`, `noop_advance_watermark_changes_no_byte`, `noop_apply_and_advance_succeed_on_full_disk` |
| 4 `open(create:false)` forces no write; version bump still rebuilds | ST-108 `open_up_to_date_store_changes_no_byte`, `index_version_bump_rebuilds_on_open` |
| 4 `check_all` poisons | ST-108 `check_all_poisons_on_corrupted_marker` |
| 4 FTS5 Unicode, OR | ST-108 `short_words_only_match_any`, `unicode_lowercase_matches`, `fts_path_unicode_and_or` |

## Deferred (out of scope, strict chantier order)
- Audit 5.6 input fixes (`plan.capacity.show` declares `environment`; `memory.search` `states`; `memory.answer` `domain` and `codomain`): chantier 5.
- UI-input guard (wrap `fetch` in `crates/web/ui/src/api.ts`, dump each `(action, input)` to JSON, a Rust test runs `fill_defaults` plus `conforms`; it will not claim to catch #371): chantier 6.
- Building `UntrustedClient` from HTTP, `/api/` vs `/api/pilot/`: chantier 5. Flipping `LocalCli` in memory: chantier 5.
- Nothing under `crates/web/ui` changes in chantier 1.

## Order (pilot decision) and one PR per story
| Story | Name | Zone | Size | Tasks |
|---|---|---|---|---|
| ST-105 | Identity: a typed `Principal` | Full | M (wide, mechanical) | T-1 type and `check_pilot`, T-2 surfaces build it, T-3 `Context` migrated in one commit, T-4 readers, T-5 `LocalCli` pin |
| ST-106 | Item ids and decoded records | Full | M | T-1 `reserve_stamp` and ids, T-2 `parents_to_confirm`, T-3 `valid` on decode and `due`, T-4 value parser, T-5 real-store check |
| ST-107 | Dispatcher (CLI, MCP, HTTP, inter-module) | Full | M-L | T-1 `fill_defaults`, T-2 `Dispatcher`, T-3 surfaces and inter-module calls |
| ST-108 | SqliteStore repairs | Full | S-M | T-1 no-op writes, T-2 `check_all` poison, T-3 FTS5 short words |

ST-105 first (ST-107 builds on `Principal`). ST-106 T-1 adds `reserve_stamp` to `sqlite/src/lib.rs` and ST-108 T-1 edits `apply` in the same file: merge ST-106 before ST-108.

## Coder sizing
- ST-105: one coder, one session. About 60 `Context { .. }` literals change in a single commit; mechanical, but it must not be split (the tree does not compile halfway).
- ST-106, ST-108: one coder each.
- ST-107 is the heaviest (call path on CLI, MCP, HTTP, `status_line`, two inter-module sites). Proposed split if one run is too long, same PR: run A = T-1 and T-2 (`fill_defaults`, `Dispatcher`), run B = T-3 (surfaces and inter-module). The owner checks `git diff --name-only <start>..HEAD` after each run.

## Checks per story (scoped, listed in each PR body)
`cargo fmt --check`; `cargo clippy -p <crates> --all-targets --all-features -- -D warnings`; `cargo test -q -p <crates> --all-features`; `arbitre diff summarize` before the push. Crates: ST-105 core, cli, plan, memory, agents, inbox; ST-106 core, sqlite, plan, memory (test doubles); ST-107 core, cli, plan, memory; ST-108 sqlite, core. `arbitre-inbox` and `arbitre-memory` are listed wherever touched. Once, before the final push of the epic: `cargo test -q --workspace --all-features`.

## Devil's advocate
Findings applied are recorded in each story's `05_devil.md`. Cut as YAGNI: `peek_stamp`, the rival-store double, the retry. (`UntrustedClient` was cut, then restored by the Definition of Done.)

## Also out of scope
Touch ID, `gate.rs`, `setup_gate`/`triage_gate` inside the Dispatcher (chantiers 4 and 5); memory scoping and freshness (chantier 3).

## Known open hole (stated, not fixed here)
An empty or unset `ARBITRE_SESSION` is `LocalCli`, which memory reads as unbounded (`reach::allowed(None, ..)`). A process that clears the variable still escapes a memory scope. ST-105 pins this with a test so chantier 5 has to flip it.
