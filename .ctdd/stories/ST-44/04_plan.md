# Implementation plan — ST-44: Pilot actions on gestures and return to the session (v2)

v2 folds DA iteration 1 (`05_da_review.md`, `history/`): F-1 (delivery claim, open views stay, Q4), F-2 (concurrency test in-process), F-3 (reason-specific `stale` text), F-4 (taker rule, race test), F-5 to F-8 (failing git, existing suite, docs, T-3 split). Story, specs and UX amended accordingly.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md` (UX-1 to UX-8), `02_specs.md` (RG-ST44-*, INV-ST44-*, PROP-ST44-*, D-1 to D-10), `03_archi.md` (decisions 1 to 8); frame `.ctdd/cadre/04_plan.md` v4.1 § ST-44 (M, arbitrage moyenne, 296 min), F-1, F-7, PL-14, § Collisions.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it. A catch-up session runs `cargo mutants --copy-vcs=true --jobs 1` on `crates/agents/src/{pilot,reply}.rs` (Full) at the sprint's end; tests below assert exact values and boundaries to make that cheap.
- Sum of the tasks: 350 min against 296 in the frame plan: +54 for four items the frame plan did not list (`settings set`, the gesture-aware `done`, `resolve`, the redeposit path); all four are forced by the merged code (ST-33 D-1; frozen `item.done`; RG-20.7; ST-33 replay).

## Technical context
- **Codebase**: `arbitre-core` frozen; `arbitre-agents` (ST-33) and `wiring/agents.rs`; `crates/sources` `Git`; test harness `crates/cli/tests/support/`.
- **Stack**: Rust 2024, std crates, `proptest` (shared dev-dependency), real `git` CLI in acceptance tests; **no new dependency, no new crate, no CI graph row**.
- **Patterns**: pure crate + thin `Module` impl; child wiring files by `#[path]`; one atomic `apply_items`; error ids add-only.
- **How pilot-only actions are tested**: the CLI refuses them (`pilot_only`), so the success paths run **in-process**: a `#[cfg(test)]` module in `wiring/agents_pilot.rs` builds a `Context` with `Author::UiUser` on a real `SqliteStore` and the real `Git` adapter (the pattern of the tests in `wiring/arbitre_pilot.rs`); the CLI-level tests assert only absence from help and the `pilot_only` refusal. `agents.reply` and `resolve` are real-binary acceptance tests.

## Decisions taken by this plan (within the specs' latitude)
- **P-1** Three PRs, merged in order, merge commits only: **PR 1** pure rules (`pilot.rs`, `reply.rs`, ids; no visible behaviour, 130 min); **PR 2** the pilot actions, `settings set`, `resolve`, redeposit (155 min); **PR 3** `agents.reply`, list columns, `revalidate`, docs (65 min). ST-37 needs PR 1 (`conform`, stale writer) and PR 3 (reading) before its own PR 2; ST-36 needs PR 2.
- **P-2** Tests write `executing` and `last_outcome` through the module's store view with a small helper under `cfg(any(test, feature = "sim"))` (as ST-33 P-3); ST-37 later writes them for real.
- **P-3** Field codecs are strict: an unreadable `authorized`, `stale` or `sent_back` is treated as absent plus a warning in the reading, and reported by `revalidate`; never a panic.
- **P-4** `agents.reply` output text is the foundation's `key: value` rendering with `state` first; the `next` sentences are constants in `reply.rs`, asserted literally (UX-2, UX-4).
- **P-5** The settings list validator reuses `strip_control`/`invisible` from `key.rs` (no second definition).
- **P-6** Failing git is produced without touching the process environment: in-process rows use a ten-line test `Repo` (`Agents<R>` is generic) or `SimRepo` with an injected error; real-binary rows spawn the child with `PATH` pointing to an empty directory (per-process, no race).
- **P-7** The delivery claim is tested on `agents.reply` and `resolve` only; the open views are asserted **unchanged** (RG-ST44-3.7: three yes/no columns, nothing else).

## Pre-plan analysis

### Over-engineering detected
- A persisted `stale` marker **and** a live check at reading look redundant. Alternative: live only. Rejected: a refused go has no authorization to detect live, and the session must still hear that the pilot tried (RG-25.2 "session avertie"). Kept, both are small.
- Wrapping `choose` like `done` (D-7): dropped, a blocked decision is never offered in the stack; `ponytail:` comment names the ceiling.
- A push to the session (`send_reply`) or a `--wait` long poll: not here (ST-38b; a session ends its turn rather than block).
- A chantier-wide read right: dropped (D-4), the arbitrated rule is "that session alone".

### Under-engineering detected
- `grant` is read-check-write, not compare-and-set: concurrent identical grants converge by field identity (PROP-ST44-5); a racing grant and send-back may leave `authorized` on an agent-addressed gesture, neutralized by reading row order and by ST-37's recipient check (archi decision 6).
- The replay path of the deposit reads no git today; adding the head read changes the cost of an idempotent redeposit from 0 to one `git rev-parse` for form `authorize` only; a same-head replay still writes nothing (asserted by record count).
- The conformance run calls every non-pilot action with minimal inputs: `agents.reply` and `resolve` must refuse deterministically on a relative `--copy` before any git call (ST-33 R-2); the first step of T-3 and T-4 is a conformance run.

### Risks identified
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Conformance check 5 (same writes across subsets) trips on the stale-notice refusal that writes | Moyenne | red CI | the write is deterministic under `ARBITRE_TEST_NOW`; T-3 runs the conformance first; fallback: the notice goes into a dedicated record `agents/stale/<id>` (same reading) |
| R-2 | `#[path]` child modules cannot read `Agents`' private field | Basse | compile error | child modules are descendants, so they can; the first compile of T-3 confirms |
| R-3 | ST-36 calls `arbitre.item.done` for gestures (Q2 not honoured) | Moyenne | blocked gesture declared done | action names and the rule go in `CONTRIBUTING.md` (T-6) and the PR body; ST-36's plan must cite it |
| R-4 | ST-37 writes `executing`/`last_outcome` in another shape | Moyenne | reading shows a warning | the contract is in `02_specs.md` glossary and tested by T-2 vectors; ST-37's plan cites it |
| R-5 | Host git behaviour breaks the redeposit test | Basse | flaky | same environment as ST-33 R-4 (`GIT_CONFIG_GLOBAL=/dev/null`, `LC_ALL=C`, `init -b main`, local `user.*`) |
| R-6 | `wiring/agents.rs` edited by another lane | Basse | conflict | lane A only; rebase before each PR |
| R-7 | Reading cost: a `git status` per read of an authorized gesture | Basse | slow poll | one call per read, only for authorized authorize gestures; `ponytail:` cache by `(head, mtime)` if a session polls tightly |

## Tasks

### PR 1 — pure rules (T-1, T-2)

#### T-1 : `pilot.rs`, decisions of the pilot actions
- **Zone DDD** : Core
- **Réf specs** : RG-ST44-1.1 to 1.5, 1.7; INV-ST44-6; PROP-ST44-2, 3, 6 (rule parts)
- **Dépendances** : aucune (ST-33 merged)
- **Description** : `crates/agents/src/pilot.rs`: `Extension` (decode of the text fields), `CopyState` and `conform(revision, head, clean)`, `grant` (the eight steps in the fixed order, copy state passed as a value), `revoke`, `send_back` (note: stripped, single line, at most 200), `done`, the codecs of `authorized`, `stale`, `sent_back`, `validate_targets`. New error ids in `refusal.rs`: `gesture_unknown`, `gesture_not_authorizable`, `gesture_not_playable`, `gesture_changed`, `gesture_revision_stale`, `gesture_executing`, `gesture_not_sent_back`, `gesture_note_invalid`.
- **Livrable** : `crates/agents/src/{pilot.rs, refusal.rs, lib.rs}`, `crates/agents/tests/pilot.rs`.
- **Critère de complétion** : every row of matrix US-1 (1 to 22, 24, 25) as a pure-function case with literal ids and fields; order of checks pinned by cases violating two steps at once (changed fingerprint and blocked → `gesture_changed`; changed and stale copy → `gesture_changed`; blocked and stale copy → `gesture_not_playable`); `conform` over head moved, dirty, absent, unreadable; codecs round-trip and a malformed text decodes to `None`; note boundary 200 vs 201 characters, with U+202E and a newline; `validate_targets`: duplicate, empty, 200 vs 201, control character. Wrong case tried: swap steps 5 and 6, the two-violation case fails; `≤ 200` to `< 200`, the boundary case fails.
- **Effort estimé** : M (70 min)

#### T-2 : `reply.rs`, identity and reading
- **Zone DDD** : Core
- **Réf specs** : RG-ST44-3.1 to 3.5; INV-ST44-1, 4, 5, 7; PROP-ST44-1 (rule part)
- **Dépendances** : T-1 (`Extension`, `CopyState`)
- **Description** : `crates/agents/src/reply.rs`: `allowed` (equality after `strip_control`), `reading(&Facts, Option<CopyState>) -> Reading` as the first-match table of RG-ST44-3.2 (nine rows), constants for the eight `next` sentences, `decode_outcome`, warnings.
- **Livrable** : `crates/agents/src/reply.rs`, `crates/agents/tests/reply.rs`.
- **Critère de complétion** : matrix US-3 rows 1 to 5, 10 to 19, 23 to 25 as pure cases with the literal state word and `next`; a table test: for every row a fixture matching only that row, plus fixtures matching two rows asserting the earlier wins (deleted+authorized → `withdrawn`; sent back+authorized → `sent_back`; stale marker+authorized → `stale`); every state has a non-empty `next`; the three `stale` sentences are asserted literally per reason (`head_moved`, `gesture_changed`, `tracked_modified`, `copy_missing`) and no other state contains "deposit it again"; proptest: `allowed` is true iff the three cleaned components are equal (ANSI and invisible characters inserted on one side); both empty match, empty vs non-empty do not. Wrong case tried: swap rows 6 and 7, the "marker beats live" case fails.
- **Effort estimé** : M (60 min)

### PR 2 — pilot actions, resolve, redeposit (T-3, T-5)

#### T-3 : In-process harness, `grant`, `revoke`, `settings set`
- **Zone DDD** : Supporting
- **Réf specs** : RG-ST44-1.1, 1.2, 1.5, 1.6, 1.7; INV-ST44-2, 6; PROP-ST44-2, 5
- **Dépendances** : T-1
- **Description** : `wiring/agents_pilot.rs` (child of `agents.rs`, `#[path]`): the in-process harness (`Context` with `Author::UiUser` on a real `SqliteStore`, real `Git`, `SimClock`), descriptors with the foundation's `pilot_only` pattern for `grant`, `revoke`, `settings set`; sequencing per `03_archi.md` (reads, pure decision, `Repo` outside any write, one `apply`); registered in `agents.rs` `actions()` and `execute`. First step: a conformance run (R-1).
- **Livrable** : `crates/cli/src/wiring/{agents.rs, agents_pilot.rs}`; `crates/cli/tests/agents_pilot.rs` (help and refusal level); in-process tests in `agents_pilot.rs`.
- **Critère de complétion** : in-process: matrix US-1 rows 1 to 15, 24, 25 through the module (row 9 with a failing test `Repo`, P-6); the stale refusal writes exactly one field change (`stale`) and no item op, every other refusal writes nothing (record snapshots compared); **two grants from two threads, each with its own store handle on one SQLite file**, leave one stored authorization and neither fails (PROP-ST44-5); at CLI level the five pilot actions are absent from `--help` at every level and each exits 1 `pilot_only` with nothing written (row 23); `scripts/ci.sh` green. Wrong case tried: drop the fingerprint comparison, row 3 fails.
- **Effort estimé** : M (65 min)

#### T-3b : `send-back`, `done`, `resolve`
- **Zone DDD** : Supporting
- **Réf specs** : RG-ST44-1.3, 1.4, 2.1; UX journey 4; INV-ST44-8; PROP-ST44-3, 6
- **Dépendances** : T-3 (harness)
- **Description** : same file; `send-back` (one `apply_items`), `done` (guarded), `resolve` (not pilot-only; identity from T-2's `allowed`; `--tool` and `--copy` required, a relative `--copy` refused before any git call).
- **Livrable** : `wiring/agents_pilot.rs`, tests.
- **Critère de complétion** : in-process matrix US-1 rows 16 to 22; `send-back` is one apply (recipient, `sent_back` and cleared `authorized` appear together); `executing` and `blockers` cases with the P-2 helper; matrix US-2 rows 1 to 4 through the real binary with `--tool/--copy` and `ARBITRE_SESSION`. Wrong case tried: clear `authorized` in a second apply after `SetRecipient`, the atomicity test fails.
- **Effort estimé** : M (50 min)

#### T-3c : Withdraw one's own gesture (Q1 (b))
- **Zone DDD** : Supporting (rule in `pilot.rs`, Full)
- **Réf specs** : RG-ST44-2.2; matrix US-2 rows 5, 6
- **Dépendances** : T-3b (`resolve`)
- **Description** : `resolve` gains `as` (`resolved` default, `withdrawn`); pure `withdraw` in `pilot.rs`; one apply `SetStatus deleted` + cleared `authorized`.
- **Critère de complétion** : pure cases (pilot-addressed, authorized, deleted, done, executing) and real-binary rows 5, 6; the reading is `withdrawn`. Wrong case tried: withdraw as `done`, the reading test fails.
- **Effort estimé** : S (30 min)

#### T-5 : Redeposit after a stale revision
- **Zone DDD** : Supporting
- **Réf specs** : RG-ST44-3.6; UX journey 3, UX-7; PROP-ST44-3, 4
- **Dépendances** : T-1, T-3b
- **Description** : in `Agents::deposit`'s replay branch, form `authorize` only: read `head(copy)`; equal to the stored revision → ST-33 behaviour; else `facts` + `seal`, then one `apply_items` (missing edges, `revision`, `fingerprint`, cleared `authorized` and `stale`) and result `redeposited`; `executing` non-empty → `gesture_executing`. The word `redeposited` is added to the documented deposit results.
- **Livrable** : `wiring/agents.rs` (replay branch), additions to `crates/cli/tests/agents_deposit.rs`.
- **Critère de complétion** : real temporary git repository: deposit, commit, deposit again → `redeposited`, same id, one item, `revision` equal to `git rev-parse HEAD`, no authorization; same-head replay → `already deposited` with the record count unchanged and the authorization kept; dirty copy at the new head → `gesture_copy_invalid`, extension unchanged; executing → `gesture_executing`; a go on the new fingerprint succeeds (matrix US-3 rows 6 to 9); **race** (PROP-ST44-7, matrix row 30): two store handles on one file, a grant on F1 interleaved with a redeposit to F2 in both orders, the final reading is never `authorized`; **the whole existing ST-33 suite (`agents_deposit.rs`, `agents_report.rs`) passes unchanged**. Wrong case tried: skip clearing `authorized`, the "no authorization survives" test fails.
- **Effort estimé** : M (40 min)

### PR 3 — reading, list columns, docs (T-4, T-6)

#### T-4 : `agents.reply` and list columns
- **Zone DDD** : Supporting
- **Réf specs** : RG-ST44-3.1 to 3.5; UX journeys 1, 2; UX-1 to UX-5, UX-8; INV-ST44-1, 3, 4, 5; PROP-ST44-1
- **Dépendances** : T-2, T-3
- **Description** : `wiring/agents_reply.rs`: action `agents.reply` (`--gesture` optional, `--tool`, `--copy` required, not mutating): reads items, edges, extension; `allowed`; `Repo` only for rows 7 and 8; output with `state` first and `next`; list mode; an empty identity list is a success. `agents.gesture.list` rows gain exactly `to`, `authorization` (yes/no), `stale` (yes/no) from stored fields (RG-ST44-3.7).
- **Livrable** : `wiring/{agents.rs, agents_reply.rs}`, `crates/cli/tests/agents_reply.rs`.
- **Critère de complétion** : real binary on a real git repository: matrix US-3 rows 1 to 5, 10 to 29, 31 (row 18 and 29 with `PATH` emptied or the copy deleted, P-6; pilot-side states produced by in-process pilot actions on the same store file; `executing` and `last_outcome` by the P-2 helper); **three sessions** (`ARBITRE_SESSION` s1, s2, none) with one gesture each: each reads only its own in every state and gets `gesture_unknown` for the others, with bytes (stdout, stderr, exit code) identical to those of an unknown id; record snapshot identical after 50 reads; `--json` and text carry the same state word; tool-server equivalence by conformance check 7; the list rows have no other new key (P-7); the existing ST-33 list assertions pass unchanged. Wrong case tried: compare only `tool` and `copy`, the session-isolation test fails.
- **Effort estimé** : M (45 min)

#### T-6 : `revalidate`, docs, PR bodies
- **Zone DDD** : Generic
- **Réf specs** : glossary; UX table; `CONTRIBUTING.md`
- **Dépendances** : T-4, T-5
- **Description** : `revalidate` reports unreadable `authorized`, `stale`, `sent_back`, `executing`, `last_outcome`; `CONTRIBUTING.md`: the eight error ids, glossary rows (pilot action, authorization, stale, reading, carrier identity), the extension fields and the ST-37 contract, the rule "the interface calls `agents.gesture.done` for gestures"; **the taker rule for ST-37** (valid only if `authorized.fingerprint` equals the stored one, recipient pilot, no `stale`); the accepted same-account imitation risk (AC-4.4) and the open observation views (AC-4.5); a handover line that ST-37 edits the `authorized` and `executing` `next` constants in `reply.rs`; README command list; `pr_body.md` per PR with trade-offs and "wrong case tried".
- **Livrable** : `wiring/agents.rs` revalidate, docs, `.ctdd/stories/ST-44/pr_body.md`.
- **Critère de complétion** : a hand-corrupted `authorized` is reported, never fatal; docs list every new id and action; `scripts/ci.sh` green.
- **Effort estimé** : S (20 min)

## Execution order

```
PR 1: T-1 → T-2        PR 2: T-3 → T-3b → T-5        PR 3: T-4 → T-6
```
130 + 155 + 65 = 350 min, +30 for T-3c (Q1 (b)) = 380 min. ST-37 can start on PR 1 + PR 3; ST-36 on PR 2.

## Dependencies
- **In**: ST-33 (merged, `0bc8d33`), ST-A1 PR 2 (merged). No CI table change.
- **Out**: ST-37 (`conform`, stale writer, reading of `executing`/`last_outcome`, the extension contract), ST-36 (five action names, `agents.gesture.done` for gestures, list columns, fingerprint passed back verbatim), ST-38a (verified identity strengthens `allowed`), ST-38b (`send_reply` pushes what this reading pulls), ST-07 (reply and resolve derived, no code).
- **Collisions**: `wiring/agents.rs` (lane A only, sequential), `CONTRIBUTING.md` (add-only rows), `crates/agents/src/refusal.rs` (add-only ids).

## Invariants and properties to verify

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST44-1 (identity equality, unknown = not yours) | T-2, T-4 | proptest; identical bytes of the two refusals through the binary |
| INV-ST44-2 (pilot-only set) | T-3 | catalogue assertion, CLI refusal, absent from help |
| INV-ST44-3 (reading writes nothing) | T-4 | record snapshot after 50 reads |
| INV-ST44-4 (closed state table, `next`) | T-2 | table test, ordered ties |
| INV-ST44-5 (list = allowed set) | T-2, T-4 | three sessions |
| INV-ST44-6 (settings round trip) | T-1, T-3 | `Settings::from_text` after `settings set` |
| INV-ST44-7 (outcome decode) | T-2, T-4 | vectors, helper-written fields |
| INV-ST44-8 (resolve never closes a pilot gesture) | T-3 | matrix US-2 row 2 |
| PROP-ST44-1 (PROP-33 read route) | T-2, T-4 | sessions simulated by `ARBITRE_SESSION`, real store |
| PROP-ST44-2 (go order, writes) | T-1, T-3 | `SimRepo` cases, real git |
| PROP-ST44-3 (authorization does not survive) | T-1, T-3, T-5 | send-back, redeposit, moved head |
| PROP-ST44-4 (redeposit) | T-5 | real repository with a commit between |
| PROP-ST44-5 (concurrent grants) | T-3 | two processes, one SQLite file, counts only |
| PROP-ST44-6 (executing guards) | T-3b | extension written by the P-2 helper |
| PROP-ST44-7 (grant vs redeposit race) | T-5 | two store handles on one file, both orders |

Mutation: none in this plan; catch-up session at the sprint's end on `pilot.rs` and `reply.rs`.

## Questions for Quentin
- **Q1** (`02_specs.md`): a session withdrawing its own gesture: (a) not here, recommended; (b) add `--as withdrawn`, about 30 min.
- **Q2** (`02_specs.md`): the interface declares a gesture done through `agents.gesture.done`: (a) as specified, recommended; (b) amend the frozen foundation; (c) unguarded.
- **Q3** (`02_specs.md`): a resumed session under a new id reads only after ST-38b: (a) accept, recommended; (b) also allow other sessions of the work stream.
- **Q4** (`02_specs.md`): the observation views (`item show`, `gesture list`) stay open to every session: (a) accept, delivery claim only, recommended; (b) make them identity-aware (foundation amendment).

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (b)** add now: a session may withdraw its own gesture; it shows as "withdrawn by the agent", never as decided (cadre 05b, N-3).
- **Q2: (a)** the interface marks a gesture done through the guarded `agents.gesture.done`.
- **Q3: (a)** a resumed session reads its answers once ST-38b re-attaches it.
- **Q4: (a)** list views stay open to every session; the guarantee is delivery, not secrecy (threat model).
