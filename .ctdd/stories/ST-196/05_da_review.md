# ST-196 — Devil's advocate review (phase 5)

Scope: `01_story.md` (D-1..D-9 taken as given), traced against `crates/agents/src/setup.rs`, `card.rs`, `crates/cli/src/wiring/agents_setup.rs`, `agents_session.rs` (`launch_setup`, `Pick::route`, quota gate), `code.rs`, `agents_limit.rs`, `crates/web/ui/src/setup.ts`, git log of `main`.

## Blocking

**DA-1 (blocking) "Unread" means "anchored", not "read": re-runs and padding follow.**
Scenario: a `code` batch reads `crates/x` and rightly submits nothing (RG-196-6 allows it), or its items wait unvalidated. RG-196-15 counts only files anchored by *active stored kg items*, so every file of that batch is still unread. "Read unread batches" (RG-196-19) starts it again at the next click, paying again and producing near-duplicates of its pending items. A batch cut by `a_session_secs` looks the same as one never run. The only way to get a file off the list is an item anchored on it, which rewards padding: exactly what D-5 forbids.
Fix: a batch has a state from its record: `never`, `running`, `done` (session ended, record exists), `cut` (ended, `final` absent). The plan's `unread_bytes` and the run-all queue count only files of `never` batches, plus files changed since the head the `done` batch read (store the head sha on the record at start). Re-running a `done` batch is an explicit per-batch gesture. The anchored set stays only as the order *inside* a batch's file list.

**DA-2 (blocking) A pending item can never be rejected.**
Scenario: the pilot unticks 40 wrong items. `setup_mark` only knows `applied`; the 40 stay `pending` forever. Effects: (a) `REPO_PENDING_MAX` fills with rejects and `setup_full` ends all future setup of the repository; (b) `drop_old` releases a copy only when `pending == 0`, so up to 60 worktree copies (one per batch) stay on disk; (c) D-9 (>50% rejected per ftype) and AC-12 (rejected share) cannot be computed: no state records a rejection; (d) RG-196-12 keeps comparing against rejected text.
Fix: `agents.setup.mark` gains `rejected` (ids → state `rejected`), same lock, same copy release rule; the group control has "reject the rest". Rejection share per ftype = rejected / (applied + rejected) from the records. Add to T-4 and T-8.

**DA-3 (blocking) Trust and revoke are keyed by the repository key, records by the new batch key.**
Scenario: RG-196-4 changes the record key for a batch. `setup_start` and `setup_submit` call `trusted(&ctx.store, key)` with the record key, so every scoped start/submit is refused `repo_not_trusted` if applied literally, or a coder "fixes" it by writing a trust record per batch. Worse, `trust_set no` (F-6) stops only the session named by the *unscoped* record: three live readers keep reading and submitting after the pilot revokes trust. `project_keys` also merges trust by key, so batch rows show `trusted: false`.
Fix: in T-4, trust is always read with `rules::key(project, repo)`; the record stores `repo_key`; submit re-checks trust with it. In `trust_set no`, stop every live setup session whose record has that `project` and `repo`. Test: revoke with two live batch sessions, both stopped; a batch submit after revoke refused.

**DA-4 (blocking) Grouped validation crosses records the mark cannot address.**
Scenario: RG-196-18 groups by unit then kind. One unit has up to five batches (ftypes), so five records, and item ids (`k1`, `k2`, …) restart at 1 in each. The UI's `ticked: Set<string>` holds bare ids, so ticking `k1` in a unit ticks `k1` of every batch. `validate` sends `agents.setup.mark {project, repo, applied}`, and `setup_mark` computes the unscoped key: scoped items can never be marked. "One mark per group of 100" is impossible as specified.
Fix: rows of `agents.setup.show` carry `key`; the UI keys items by `<record key>/<id>`; `agents.setup.mark` takes an optional `key` (checked to belong to `project`, `repo`); a group sends one mark per record it spans (at most 5). Change RG-196-18 to say so. Put the mark change in PR 1 (T-4).

## To fix in plan

**DA-5 Duplicates are only checked against pending items of the same text.**
Re-run after validation: the same text comes back and is accepted (applied items are not compared). Three parallel readers cannot see each other's pending items (`setup_show` filters to `own`). Paraphrases pass.
Fix: RG-196-12 compares against every item of every record of the repository (pending, applied, rejected) and against active kg statements of the project anchored on one of the same files (normalised text). Readers' `agents.setup.show` lists the repository's other pending items as read-only context, texts only. No fuzzy matching (YAGNI): grouped review catches paraphrases.

**DA-6 The prompt sets a target, and `structure` invites restating code.**
`ROUND_KNOWLEDGE` 70 is written into the prompt ("at most 70"); a Haiku reader treats it as the expected size. 60 batches × 70 = 4,200 candidates for a 150-400 estimate. `KINDS` still holds `structure` (`file/component`), which is exactly "restate the code map" (out of scope by D-8).
Fix: batch records accept 20 items per round (one constant) and the prompt states no number, only "submit nothing if nothing is worth keeping"; a batch candidate of kind `structure` is dropped `kind_not_here` (the unscoped session may keep it, or drop it everywhere).

**DA-7 Staleness: digest taken at acceptance, keyed to the wrong thing, and not tied to the kg node.**
(a) RG-196-24 stores the digest "when accepted": if the document changed between the reader's read and the pilot's click (days, with 60 batches), the new digest is stored and the item, built on the old text, is never flagged. Take the digest at submit (the read). (b) The reader reads its *copy* (a worktree on the session branch); `stale` compares to the repository head, possibly another branch: always stale while the pilot works on a branch that edits docs. Store the git blob id of `<head the session started from>:<path>` (`git rev-parse`, no `sha2` needed) and compare with `HEAD:<path>` of the default branch. (c) `stale` returns "active decision items" but the setup record never learns the kg node id (`validate` marks ids only), so a withdrawn or superseded decision stays "to re-read" forever, and a pilot-edited text is not what is shown. Fix: `mark` takes `nodes: {id: node_id}`; `stale` joins on it and filters on the node being active. (d) A renamed doc reads `missing`: acceptable, say so in the spec.

**DA-8 Evidence proves existence, not support.**
A reader can cite `README.md` for an invented decision, or `HEAD`'s sha for any trap; both pass. `git cat-file -e <7 hex>` also accepts a tree or blob prefix and fails on an ambiguous short sha.
Fix: show evidence as "cites" (never "verified"); `commit` checked with `git cat-file -e <sha>^{commit}`, at least 7 hex, ambiguity = `evidence_unknown`; a `decision`'s `doc` must be of ftype `docs` or `specs` (else `evidence_kind`). Keep "a bad verifiable evidence drops the item".

**DA-9 The shown total undercounts and nothing stops a batch at it.**
`estimate = 12k + bytes/4` counts each file once. A session re-sends its whole context at every turn: a 300 KB batch read in ~20 `Read` calls carries tens of thousands of tokens per turn, so measured input (cache reads included) can exceed the estimate by an order of magnitude. `max_budget_usd` is `None` in `launch_of`, so "the existing budget" of AC-10 does not exist; only `a_session_secs` stops a session. Anvil records quota percent, not tokens per session, so AC-12 has no named source.
Fix: `UNIT_BYTES_MAX` 100,000 per batch (smaller contexts, more batches, lower cumulative cost); T-11 names the source of per-batch tokens (usage sums of the session transcript) and reports estimate vs measured *including* cache reads; the confirmation shows a range (estimate to 3× estimate) until AC-12 recalibrates.

**DA-10 Run-all bypasses the quota gate.**
`router::gate` returns `Ok` for any pilot gesture; every start the run-all queue sends from the UI is a pilot request, so at 90% of the 5-hour window it keeps launching. `PARALLEL_MAX` is per project while the quota is per account.
Fix: the queue reads the existing usage reading and pauses at economy (75%), showing "paused: quota"; the pilot resumes by hand. No change to the gate.

**DA-11 Haiku readers need a change in the launch path the zones call untouched.**
`Pick::route` forces `sonnet` for any `ask.setup` without a pin; the pin is per role, so pinning `setup` to Haiku also moves the unscoped session to Haiku, and D-9's "one constant per ftype" has no home. Fix: `launch_setup` sets `ask.model` from a `READER_MODEL: [(ftype, model)]` constant in `setup.rs` for batch starts; `route` honours a non-empty `ask.model` for setup. List `agents_session.rs` (`launch_setup`, `route`) in T-6 as Full.

**DA-12 The unscoped session's role is unclear and uncosted.**
The architecture says it "starts from the plan", but `agents.setup.plan` is not on the card (RG-196-7). It still runs on Sonnet with 70 knowledge items over the whole repository, outside the shown total and duplicating the readers. Fix: the unscoped session submits epics only (`ROUND_KNOWLEDGE` 0 for the unscoped key, prompt changed); the plan stays off the card.

**DA-13 Reader confinement for the new reads.**
`history` and `unread` take `project`, `repo` and `scope` as input; the card is per role, so the handler must bind them to the caller's record (as `setup_show` does with `own`), else a reader reads another project's git history. The wiring checks (listing, codegraph) must use the record's `repo`, never `current_dir()` as `code.rs` `execute` does, because the pilot route runs from wherever `anvil serve` started. Test both in T-4/T-5 (a reader asking another repo: refused `setup_forbidden`).

**DA-14 Hollow tests in the plan.**
"A test that the module's public items expose no ratio" (T-1) and "a test asserts that no component renders one" (RG-196-20) assert on source shape or absence of text: rejected by AGENTS.md. D-5 is held by the output schemas having no such field. Delete both.

## Notes

**DA-15 YAGNI in history.** `main` has 0 reverts in 1,578 subjects and commits are named `ST-xx:`, rarely `fix`. Ship hot files with shas only; add `reverts` and `fix_chains` when a repository shows them.
**DA-16 PR order.** PR 2 enables batch starts whose items only PR 3 can validate; with DA-4 moved into PR 1, merge PR 2 and PR 3 back to back, or keep scoped starts CLI-only until PR 3 lands.
**DA-17** An item dropped for one bad commit sha loses its good text; keep the rule (a hallucinated sha signals a hallucinated item) but count `evidence_unknown` per ftype in AC-12.
**DA-18** Removal after acceptance exists (`anvil.kg.withdraw`); name it in the Project screen next to "to re-read", nothing to build.

## Verdict

**Go with corrections.** DA-1 to DA-4 must be written into the specs and the T-4/T-8 briefs before the skeleton; DA-5 to DA-14 go into the plan in the same pass; DA-15 to DA-18 are the planner's call.
