# ST-197 — Independent devil's advocate on the MVP re-plan (S-A4)

Scope: the section "Re-planned for the MVP (S-A4)" of `01_story.md`, `state.json`, `zones.toml` at `d1e36356`. Baseline: the 2026-12-13 plan (RG-197-1..17, T-1..T-19), `05_da_review.md` (DA-1..21), `docs/contract/ST-197.md`. Checked against `origin/main` `8599c5e9`, S-A1 `origin/story/st-208-bound-transitions` `dedd6d70`, ST-204, ST-206, ST-209, ST-211 branches, `AGENTS.md`, `CONTRIBUTING.md`, `docs/decisions/{light-cycle,tests-first-coder}.md`, `.ctdd/cadre/mvp/{execution,contracts,README}.md`, `cycle/03..06`. Fresh reviewer; the plan was not edited.

Counts: **2 blockers, 9 majors, 8 minors.**

## Blockers

**I-1 (blocker) — Hand-run stories are not work items; the plan cuts the MVP's own execution off the app and contradicts `execution.md`.** Rules: RG-197-15, RG-197-24, T-3, T-10, T-22 (section 8 rows 1, 3), P-2, exit "no production reader of `state.json`".
Attack: the whole MVP runs by hand (`execution.md` §2, pilot decision 2026-12-20: stream leads, one fresh subagent per phase, "Task status lives in each story's `state.json`", the orchestrator rebuilds its view from each open story's `state.json`, review needs `07_review.md`). These stories (ST-204..ST-212, and wave 3: S-A5 PR 2, S-A6, B.3, C.3) have no `agents/chantier` record, so the `docs` flag never applies to them. Today the app shows them only through `repo_rows` (`agents_progress.rs` l.345, `rows` l.492 adds the `state.json` stories the store does not know). T-3 deletes `repo_rows`: every MVP story leaves the progress screen and C.5's Work screen (ST-211 builds on `agents.progress.list`) mid-sprint. T-22 then tells every agent that documents and tasks live in the store through `plan.set`/`task.set`/`doc.submit`, which need a work item (unknown work item otherwise); row 3's "stories in flight before the cutover finish with `state.json` by hand" does not cover hand-run stories **started after** the cutover (all of wave 3). `execution.md` is not in the touched list. P-2's premise ("strict cutover: never true in wave 2") counts hand-run stories as in flight, but the flag cannot reach them.
Fix: state the scope in RG-197-24 and section 8: S-A4 moves **machine work items** to the store; a hand-run story keeps `.ctdd/stories/<id>/` files and `state.json` until the MVP ends (or until it runs as a work item). New arbitration P-7 for the pilot: (a) keep `repo_rows` read-only for hand-run stories until R6, the exit becoming "no reader for a work item created after the cutover" (RA-K3's own wording), or (b) accept that the app shows no hand-run story during waves 3 and 4. Rewrite AGENTS.md rows 1 and 3 with the two paths (work item: store; hand-run: files read by the orchestrator), and leave `execution.md` §2 unchanged or amend it in the same PR with the pilot's signature. Recommendation: **accept**; recommend P-7 (a).

**I-2 (blocker) — One flag, two cutovers.** Rules: RG-197-24, RG-197-22, RG-197-20, T-2 (PR 1) vs T-8..T-11 (PR 2).
Attack: `docs = store` is written at record creation from PR 1's deployment, and RG-197-24 says a store item reads "tasks, sheet text, lock and documents from the store only". PR 1 has no `doc.submit` and no sheet revisions (T-8..T-11 are PR 2; DA-5's `sheet_view` from the revision is T-11). Either (i) a work item created between the two deploys reads its sheet from the store, finds none, and every sheet submit fails `sheet_missing`, or (ii) PR 1 keeps reading `01_story.md` for it, and PR 2's deploy flips it to store-only documents mid-story, which is what the flag was introduced to prevent; `cycle_doc_in_repo` then refuses its committed `01_story.md`.
Fix: one integer, not a word: `store: 1` written from PR 1's deploy (tasks, plan meta, lock), `store: 2` from PR 2's (documents too); `store_item` becomes `store_level(&Chantier) -> u8`. [F] a work item created under level 1 submits its sheet from the file after PR 2 is deployed; a level-2 item without a sheet revision gets `sheet_missing`. Lazier alternative if I-11 finds no work item in flight: deploy PR 1 and PR 2 together and drop the flag. Recommendation: **accept**.

## Majors

**I-3 (major) — The legacy path drops a Full gate it can keep without `state.json`.** Rules: RG-197-24 (`lock_unchecked`), RG-197-26, T-5.
Attack: a Full work item in flight that has already sealed its lock at `skeleton` loses the test lock at `code` submit, which becomes a warning. But the seal is deterministic: `seal_skeleton` (S-A1 `agents_chantier.rs` l.1340) is `anvil_ctdd::lock::seal(cited, tests_at(copy, head), domains at head)`; the red run is only a check. Code submit already finds the validated skeleton entry's `base` (l.2271). Recomputing the lock at that base keeps the gate for legacy items without reading `state.json`. It works the same for store items, so no lock has to be written between step 1 and step 2. Also, S-A5 PR 2's RA-G4 test lock (base-derived) will replace this mechanism; the plan does not say what happens to `story_lock` then.
Fix: at code submit, recompute the lock from the skeleton-validated base for every item; keep `story_lock` only as the index `law::locked_by` reads (written in the `submitted` batch as planned), and drop `lock_unchecked`. Add a line under RG-197-26: "S-A5 PR 2 replaces or reuses `story_lock`". Recommendation: **accept**.

**I-4 (major) — The fence reads session authority outside the lock.** Rules: RG-197-19, T-2, T-9; ST-208 M-3 (pilot, 2026-12-21).
Attack: RG-197-19 reads the work item under `lock(&data)`, but `by.attempt` and `by.released` come from `caller()` before the lock (as in S-A1's `submit_by`, which reads `by` before `let _lock`). A `release` or session end between `caller` and the lock is not caught: the planned seam covers `resume`, which changes the work item, not `release`, which changes the session record. The pilot asked exactly this of ST-208: re-read the session's authority under the lock, test a release between the two steps, and on refusal write no record and send no notification.
Fix: re-read the session record under the lock (`caller_with` inside the guarded section) and fence on that copy. [F] seam: release lands between parsing and the lock → `session_fenced`, `story_task` bytes unchanged, no push. Check that `release` writes under the same `lock(&data)`; if it does not, name the remaining window. Follow S-A1's fix once it is merged; do not copy it. Recommendation: **accept**.

**I-5 (major) — Law id collisions are certain, not a risk to check at skeleton time.** Rules: RG-197-17, T-1, T-8, risk table row 6.
Attack: `crates/ctdd/src/trace.rs` l.66-77 keys rule ids across all laws (`ids: BTreeMap<&str, _>`, error `duplicate_id`). `task.law` at `3abf5d7a` defines `INV-01`, `REF-01`, and `document.law` defines `INV-02`, `REF-02`; `agents.law` on `main` already has `INV-01..03` and `REF-01..03`. A restore "from `3abf5d7a`" fails `duplicate_id`, and a test tagged `INV-01` would count for two domains. `TR-01` and `TR-02` are free: `cycle.law` (S-A1) uses `TR-04` only, and ST-209 adds no law.
Fix: decide now. task: `TR-01`, `INV-04`, `REF-04`; document: `TR-02`, `INV-05`, `REF-05`. Restore, then renumber in the same commit, and update the RG-197-17 tags. `anvil law compile --check` and the tag scan are T-1's exit. Recommendation: **accept**.

**I-6 (major) — The fixture migration in T-7 breaks tests-first-coder and sits in the wrong PR.** Rules: T-3, T-4, T-5, T-7, T-10; `docs/decisions/tests-first-coder.md` 1-4.
Attack: T-3, T-4 and T-5 delete readers, so the existing tests built on `state.json` go red (`agents_progress_tests` 12, `agents_chantier_tests` 14, `precheck.rs` inline 11, `law_tests`, `anvil_forecast_tests`, …). The fresh coder may not touch a test: it either stalls or edits tests, and the guard then sends the work back. T-7 (PR 1) also migrates `agents_phase_docs_tests` (9), whose reader goes only in PR 2 (T-10). In PR 1 those tests still exercise the file path.
Fix: fixtures move in each task's red-test step, written by the story session. T-3: progress, forecast, epic, roadmap, triage, scope and `crates/cli/tests/agents_progress.rs`. T-4: `precheck.rs` inline. T-5: the lock parts of `agents_chantier_tests` and `law_tests`. T-10 (PR 2): `agents_phase_docs_tests`. The shared record helper comes with T-2's red tests. T-7 shrinks to contract and glossary (S). Recommendation: **accept**.

**I-7 (major) — The restore drill cannot run as written and its isolation is incomplete.** Rules: section 7, T-20, P-5.
Attack, verified in code:
- `anvil.store.backup` is `pilot_only` (`anvil_backup.rs` l.2, 12), and `anvil --store …` runs as `LocalCli`, so `check_principal` refuses it `pilot_only` (`crates/core/src/module.rs` l.227; early exit in `main.rs` `pilot_called`). Step 4's "second backup of the copy" needs `serve`, which the drill forbids.
- "Code submit gate degrades … checked with the sim launcher on the copy": the binary has no sim launcher, and `submit` needs a proven session caller. That step cannot run.
- Records carry absolute paths of the live repository and session copies (`Stored.repo`, `Rec.copy`). Actions that follow them (`chantier.show` → `sheet_docs`/`checkout::blob_at`, `default_base`, S-A3's view) run git in the live checkouts. "Nothing but the copy is touched" holds only for store-only actions. An inherited `ANVIL_SESSION` turns the principal into a scoped agent (`call.rs` `principal_of`).
- Counting `phase_verdict` and `gesture` rows "through existing list actions": no such list action exists.
- The drill proves that a backup **opens**. It does not rehearse a **restore**: no restore command exists, and nothing says to move the old `-wal`/`-shm` aside before putting a `.bak` in place, which is the classic corruption.
- The fallback `file:<store>?mode=ro` on a live WAL database still writes reader marks to the live `-shm`.
Fix: run only store-only actions (`agents.chantier.list`, `agents.progress.list` after T-3), with `env -u ANVIL_SESSION`. Take counts with `sqlite3 <pristine copy> "select …"` (read-only, on the copy). Replace the second backup with `sqlite3 <copy> "VACUUM INTO …"`, drop the sim-launcher step (RG-197-24's [F] tests cover it), and write the restore runbook in the decision record and rehearse it on a copy directory (stop serve, move store, `-wal`, `-shm` aside, place the `.bak`, open). State that the fallback touches the live `-shm`. Recommendation: **accept**.

**I-8 (major) — C's consumers are not migrated.** Rules: T-10 (removes the `repo` path of `agents.story.documents`), T-3 (`source: repo`), risk table.
Attack: ST-204 (C.6) T-3 lists phase documents per story through `agents.story.documents` for repository stories (archived and hand-run). After PR 2 these answer `found: false`, and Documents is empty for every existing story. ST-204 T-6 reads only store documents, and D-4 says those stories have none. ST-211 (C.5) reads `agents.progress.list` (I-1). The risk table names only B; the pilot asked ST-208 to check consumer migration, and the same applies here.
Fix: add rows to the PR 1 and PR 2 bodies and to `contracts.md`: C.6 reads repository stories' documents through `repo.file` (B.1), and C.5 takes the progress shape without `source: repo` and with `docs`. Tell C's lead before PR 2's skeleton. Recommendation: **accept**.

**I-9 (major) — The rules documents still contradict each other after T-22.** Rules: section 8, AR-A9.
Attack: tests-first-coder Decision 5 becomes "one session per phase", but AGENTS.md l.53 ("Judgment work stays in one session per story") is not in the before/after table and stays. Row 2 (Light) says the red tests "are committed with" the sheet. Nothing shows that the Light `sheet` submit accepts test files in its commit; the plan quotes no precheck. The original role-call list (`01_story.md` l.153, 157) still has the planner call `doc.submit {kind: zones}` and says "no prompt writes a `.ctdd` file any more", while RG-197-22 has the planner commit `zones.toml`.
Fix: add AGENTS.md row 7 for l.53 ("one session per phase, launched by the machine; hand-run: one session per story"). Cite or test the Light sheet precheck on a commit that adds a test file. Amend l.153 and l.157. Recommendation: **accept**.

**I-10 (major) — The digest snapshot is not the precheck snapshot.** Rules: RG-197-20, T-11.
Attack: step 1 computes `docs_digest` and the prechecks read the sheet revision text in separate reads. A revision landing between those two reads (the session's own `doc.submit` racing its `submit`, or a retry) binds a digest to text the prechecks never saw. Step 2 compares only with step 1, so this passes.
Fix: one read of the latest revisions in step 1, whose text feeds the prechecks and whose digests feed `docs_digest` (one `SheetView`-like value). Add a seam between the precheck read and the digest read; with one read it cannot exist, and the test proves it. Recommendation: **accept**.

**I-11 (major) — P-2 amends RA-K3 silently and is chosen without counting what it protects.** Rules: RG-197-24, P-2, RA-K3, mandatory stop 3.
Attack: RA-K3 (A's framing, validated) says in-flight stories "keep the old path until they end". RG-197-24 removes that path and degrades their gates, which changes a framed requirement. P-2 does not say so. The plan never counts the work items in flight in the real store. If there are none, which is likely since the MVP runs by hand (I-1), `story_legacy`, `tasks_unchecked`, `lock_unchecked` and the flag are compatibility code for nothing (D-14: "no compatibility code").
Fix: P-2 states "amends RA-K3", and `03-requirements.md` is updated in the PR. Before the pilot chooses, count the non-ended `agents/chantier` records on a copy of the newest `.bak` (one `sqlite3` read; pilot's go as for T-20). Zero means a strict cutover, with RG-197-24's legacy branch and I-2's flag dropped and PR 1 and PR 2 deployed together. Recommendation: **accept**.

## Minors

**I-12 (minor) — `zone` on `plan.set` gives the zone two sources.** RG-197-23. The planner's word and the story's `zones.toml` can diverge, and the forecast calibrates on the word without any check. `check_submit` already parses the story's own `zones.toml` at the sheet head (`own`, S-A1 l.2188). Fix: the server stores the strongest zone at sheet submit; drop the input and `plan_invalid` for it. Recommendation: accept.

**I-13 (minor) — The pilot twins are unguarded.** T-2. S-A1 requires `rev` on every pilot write (`5f39cf8a`). The plan does not say whether the twins of `plan.set` and `task.set` carry it, so a stale pilot replan can overwrite a task a session just moved. They are pilot routes (presence), which section 9 stop 2 does not list. Fix: the twins take the work item's `rev` (`rev_stale` otherwise); add presence to stop 2. Recommendation: accept.

**I-14 (minor) — Too many pilot stops.** Section 9 stop 2 puts one stop after the red tests of each of T-2, T-4, T-5, T-9 and T-11, plus the PR stops. `execution.md` requires the stop, not one per task. Fix: one stop per PR, after the red tests of all its Full tasks and before any coder is dispatched. Recommendation: accept.

**I-15 (minor) — `cycle_doc_revision` answers existence only.** RG-197-21. B's freshness (`04-architecture.md` §5.3 item 3: a new sheet revision makes decisions stale) needs the latest revision of `(story, kind)`, and the ref carries no project. Fix: add `latest_doc_ref(view, project, story, kind) -> Result<Option<DocRef>, String>`, and state that B's wiring maps the PR's repository to its project. Recommendation: accept.

**I-16 (minor) — An RG-197-27 assertion cannot fail.** "The copy's tree has no `state.json` and no `01_story.md`": nothing writes them once `store_lock` is gone, and the sim agent writes nothing. Fix: plant a `state.json` in the copy with other tasks and assert the row shows the store's tasks. Recommendation: accept.

**I-17 (minor) — Stale anchors.** Section 6 cites `5f39cf8a` and `8df0351b`. The heads are now `dedd6d70` (validate requires a 64-hex digest; `session_fence` at l.1177) and `8599c5e9`. `write_step_with` already takes `extra: Vec<(String, String, Change)>` (S-A1 l.2022), so Q-A3 is answered yes. Fix: refresh section 6 and close Q-A3. Recommendation: accept.

**I-18 (minor) — `Chantier.docs` collides with S-A1's `docs`.** In `agents_chantier.rs`, S-A1's `docs` already means the sheet-digest text (`docs_of`, `sheet_docs`, `digest_text(head, docs)`). Fix: name the field `store` (the integer of I-2). Recommendation: accept.

**I-19 (minor) — RG ids without a test hook.** RG-197-21 [U] `DocRef::id` only tests string formatting; the [F] wrong-digest case carries the rule. Section 10's `anvil law verify` is vacuous for `task` and `document` until S-A5's engine, so a renumbering error (I-5) would surface only at S-A5 PR 2. Fix: T-1 and T-8 exits include `anvil law compile --check` with zero `duplicate_id`, plus one tagged test per restored rule. Recommendation: accept.

## Checked and holding

- Dependency names exist at `dedd6d70`: `fenced` (chantier.rs l.966), `rev`, `attempt`, `Submitter`, `Submission {expected_rev, head, digest, warnings}`, `submit_as` (l.1131), `session_fence`, `Stored`, `write_stored`, `last_submitted`, `digest_text`, `digest_of`, `sheet_docs`, `docs_of`, `write_step_with`, `caller`, `Rec.attempt`/`released`, `Launch.attempt`, `next_launch` with `amended`.
- `store_lock` writes into the copy from `check_submit` (main l.1021, l.1802), as the plan says. `_lock` lives until `submit_by` returns (Q-A7: yes).
- `data_dir` is the parent of `--store` (`agents_exec.rs` l.93), so a copy in its own folder does not share the live lock file or the session copies.
- The merge order (after S-A3, PR 2 before S-A5 PR 2) matches `execution.md`. No `Cargo.toml` change is planned. The skill files outside the repo carry no `state.json`.

## Verdict

**Go with corrections, not yet ready for the pilot's wave-2 validation.**
- I-1 and I-2 must be resolved first. I-1 needs a pilot arbitration (P-7); I-11's count can settle I-2 and the whole legacy branch at once.
- I-3 to I-10 are plan edits in the same pass.
- The minors can be folded at skeleton time.

## Disposition of the independent pass

Folded 2026-12-21 into `01_story.md` (section "Re-planned for the MVP (S-A4)"), `state.json`, `zones.toml`. Claims were checked against the sources: `crates/ctdd/src/trace.rs` (`duplicate_id` is global; confirmed), `laws/agents.law` on `main` (`INV-01..03`, `REF-01..03`) and `3abf5d7a:laws/{task,document}.law` (`INV-01/02`, `REF-01/02` collide; `TR-01`, `TR-02` free; `cycle.law` of ST-208 uses `TR-04`), `crates/cli/src/main.rs` (`pilot_only` early exit), `AGENTS.md` l.53, `execution.md` section 2 (`state.json` per story, orchestrator rebuilds from it), ST-208 `dedd6d70` (`write_step_with` takes `extra`; `submit_by` locks after `caller`). Sources not re-read line by line (taken from the DA, to re-verify at skeleton time): `seal_skeleton` determinism from the base (I-3), `agents_progress.rs` line numbers, the `sqlite3` table names (I-11).

Result: **19 accepted, 0 rejected**; 2 raise a pilot arbitration (I-1 -> P-7, I-11 -> P-2 amended) and 1 a question for A (I-12 -> Q-A6).

| I-n | Disposition | Where applied or reason |
|---|---|---|
| I-1 | accept, **arbitrate** (new P-7) | RG-197-24 scope paragraph; P-7 default (a) keep `repo_rows` read-only for hand-run stories until R6; exit, T-3, T-22 (`execution.md` only under (b)), section 8 rows 1 and 3, section 1 exit, risks |
| I-2 | accept, integer level | RG-197-24: `store` 0/1/2 written at creation (1 from PR 1's deploy, 2 from PR 2's); level-1 items submit the sheet from the file after PR 2; level-2 without a sheet -> `sheet_missing`. Deploying together is better only if the count is zero (I-11): then the field is dropped. Section 10 |
| I-3 | accept | RG-197-24, RG-197-26, T-5: lock recomputed from the validated skeleton base for every item, `lock_unchecked` removed, `story_lock` only the `locked_by` index; Q-A10 for S-A5 PR 2 |
| I-4 | accept | RG-197-19: session re-read under the lock, release-between-check-and-submit [F], no record or notification on refusal (aligned with ST-208 M-3), `release` lock to check; T-2, T-9 |
| I-5 | accept | RG-197-28: task `TR-01/INV-04/REF-04`, document `TR-02/INV-05/REF-05`, renumbered in the restore commit; earlier references (RG-197-17, lines for AC-2, AC-3 and the task table) edited in place; T-1/T-8 exit `compile --check` |
| I-6 | accept | Fixtures migrate in each task's red-test step (T-3, T-4, T-5, T-10); T-7 shrinks to contract and glossary (S); sections 1, 2, 5 |
| I-7 | accept | Section 7 rewritten: store-only actions, `env -u ANVIL_SESSION`, no git on live checkouts, `sqlite3` counts on the copies, `VACUUM INTO` second backup, sim-launcher step dropped, restore rehearsal moving `-wal`/`-shm` aside, fallback touches the live `-shm`; still a pilot stop |
| I-8 | accept | Consumer rows (C.6 via `repo.file`, C.5 without `source: repo`) in T-7, T-21, risks, `contracts.md`; new Q-A9 (A relays to C's lead before PR 2's skeleton) |
| I-9 | accept | AGENTS.md row 7 (l.53); Light sheet precheck tested in T-23 or row 2 rewritten; role-call lines of the 2026-12-13 plan amended (no `zones` kind) |
| I-10 | accept | RG-197-20: one read of the revisions feeds prechecks and digest; T-11 |
| I-11 | accept, **arbitrate** (P-2 amended) | P-2 says it amends RA-K3 and `03-requirements.md` is updated in PR 1; count of in-flight work items is step 2 of section 7 and T-20's first step; zero -> legacy branch deleted and PRs deployable together |
| I-12 | accept, **question** (Q-A6) | RG-197-23: no `zone` input; the server stores the strongest zone at sheet submit; the unsigned `zone` row is dropped from section 9 stop 4 |
| I-13 | accept | RG-197-29: twins take `rev` (`rev_stale`); presence added to stop 2; T-2 |
| I-14 | accept | Section 9 stop 2: one stop per PR, after the red tests of all its Full tasks |
| I-15 | accept | RG-197-21: `latest_doc_ref`; T-21 |
| I-16 | accept | RG-197-27: seeded `state.json` and stale `01_story.md`, the row shows the store's tasks |
| I-17 | accept | Section 6 anchors refreshed to `dedd6d70`; Q-A3 closed |
| I-18 | accept | Field named `store` (level), no `docs` |
| I-19 | accept | T-1/T-8 exit `compile --check` with zero `duplicate_id` plus one tagged test per rule; section 10 |

Open for the pilot: P-7 (new), P-2 (amended, decided after the count), plus the standing P-1, P-3..P-6. Open for A: Q-A6 (amended), Q-A9, Q-A10 (new); Q-A3 closed.

## Disposition of stream A's review of the plan (2026-12-21)

Go with amendments F-1..F-6, folded in place into `01_story.md` (RG-197-19, 23, 24 context, 26, 28, tasks T-3/T-4/T-5, order paragraph, sections 6, 10, 12), `state.json` and `zones.toml`; each checked against `origin/main` `8599c5e9`:

| F | Disposition | Where / finding |
|---|---|---|
| F-1 | accepted, **with a correction**: the M-3 block is not on `main`, it is on S-A1's branch (PR #505, `2fb56803`, `submit_by` step 2) | RG-197-19: lifted into one function by T-2 after S-A1 PR 1 merges |
| F-2 | accepted | RG-197-26, T-5, section 6 and 10: ST-209 rewrites `law.rs`, merge after ST-209 PR 1; `locked_by(store, project, domain)` |
| F-3 | accepted (my RG-197-23 was wrong: `check_submit` returns `(String, Vec<String>)`, `zone_kind` is a line scan) | RG-197-23, T-3/T-4: `CheckedSubmit`, strongest-zone helper on `Zones::zone_of`/`covered_zone`, zone write in the step-2 batch, zone tests move |
| F-4 | accepted | RG-197-26, T-4: `ctx` added to `check_submit`, tasks read in step 1 |
| F-5 | accepted | RG-197-26, T-5: pure `seal_at`; cited rules from the sheet at the skeleton base (revision at level 2, file at level 1) |
| F-6 | accepted | Order paragraph: T-20 first |

Answers recorded in section 12 (Q-A2, Q-A6, Q-A9, Q-A10); law ids in RG-197-28.

