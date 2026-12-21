# Architecture: ST-208 (S-A1) Bound transitions

Phase 3, documents only. Inputs: `01_story.md`, `02_specs.md` (RG-208-1..52, O-1..O-17), framing `cycle/04-architecture.md` (normative), ST-199 contract (`origin/story/st-199-line-map:docs/contract/ST-199.md`), code read at `main` `c94c4998`: `crates/agents/src/{chantier,machine,refusal,lease}.rs`, `wiring/agents_{chantier,session,end,exec,pilot}.rs`, `wiring/diff.rs`, `crates/diff/src/checkout.rs`, `laws/agents.law`, `scripts/{full-paths.toml,lib/graph.py}`. `ST-199` is not on `main` yet (`crates/core/src` has no `line_map.rs`).

**Marker.** `[PILOT]` = a mandatory stop or an arbitration only the pilot can make (Full zone, merge gate, authorization, `docs/contract`, new dependency, scope or contract-row change, zone lowering). Everything else is adopted by the architect.

## 0. Findings that change the specs (read first)

1. **`GIT_DIFF_OPTS` defeats `CANON`.** Measured on a scratch repository: the exact `CANON` command gives a different output with `GIT_DIFF_OPTS=--unified=9` in the environment (md5 differs); `diff.context=9`, `diff.algorithm=patience`, `GIT_EXTERNAL_DIFF` and a subdirectory run do not. The contract pins two environment variables only. The builder therefore also does `env_remove("GIT_DIFF_OPTS")` (and the `GIT_DIR`/`GIT_WORK_TREE`/`GIT_INDEX_FILE`/`GIT_COMMON_DIR`/`GIT_PREFIX` scrub of `wiring/diff.rs::fetch_pull`). Output on a clean environment is unchanged, but B uses the same command (RB-B6): this is a gap in a frozen contract. [PILOT] A x B amendment (O-20).
2. **`anvil-agents` cannot hash.** `sha2` is a dependency of `anvil-cli` and `anvil-diff`, not of `anvil-agents` (`anvil-core` + `serde_json`; graph rule: agents depends on core only). A new dependency is a foundation amendment. Decision: the pure side returns the **normalised text** and the **anchors**; the wiring hashes (`sha256` hex, `empty` for an empty text) (O-21).
3. **`ForgeObject` has no base, target or merge sha** (`crates/core/src/ports.rs:102`: `state, version, head, passed`). The PR's target and the merge commit of a merged PR cannot come from the forge port; they come from Git (O-18, O-19). No port change.
4. **The `\transition` syntax is settled** by compiling a scratch law with `target/debug/anvil law compile` (section 9): ids are `PREFIX-NN`, so INV-A1/A2/A5 are titles of `INV-01..03`.
5. **A pure-first PR 1 leaves either dead code or a silent shim** (section 8): the old pure entry points have callers in `crates/cli`. The split below is by layer of risk, not by crate; it differs from the wording of O-3. [PILOT] (O-3).

## 1. Layout

```
crates/agents/src (pure, no store, no clock, no Git, no hash)
  transition.rs  NEW  PR1  the W table as data: At x Kind -> Cell. One source for apply(), the tests and cycle.law
  chantier.rs    EDIT PR1  Actor, Cite, Entry fields, rev(), attempt(), PilotEvent, apply(), fenced(), submit(), end_with()
  machine.rs     EDIT PR1  Launch.attempt; amended starts a launch; PR2: cite lines passed in as data
  refusal.rs     EDIT PR1/2  new ids (consts)
  change.rs      NEW  PR2  normalise(diff) -> text + anchors; Change, PrChange, Checks; validated_change(); cycle_gate()
  lib.rs         EDIT  `pub mod transition; pub mod change;`
crates/cli/src/wiring (store, Git, forge, launcher, the one lock)
  agents_chantier.rs  EDIT PR1+PR2  pilot routes with rev, submit two-step, launch_gate(attempt), merge_gate_in, rebind, show
  agents_session.rs   EDIT PR1      Rec.attempt (read, written at launch); the caller fence is one helper (below)
  agents_end.rs       EDIT PR1+PR2  end/abandon actors and rev; close_merged runs cycle_gate; end_run reads the merged patch
  agents_exec.rs      untouched (calls merge_gate_in, signature kept); agents_pilot.rs same
  git_canon.rs        NEW  PR2  the only builder of CANON; merge-base, blob id, target fetch, merge-commit lookup
  agents_change.rs    NEW  PR2  read_change(), carry_anchors(), pr_change(): glue between git_canon, line_map and change.rs
crates/core/src/line_map.rs   (ST-199) used as is: Anchor, Carried, LineMap
laws/cycle.law, laws/cycle.spec   NEW PR1 (spec written by `anvil law compile`)
crates/web/ui/src/{progress.ts,screens/Story.tsx}   EDIT PR1 (send rev, digest; show current state)
docs/contract/ST-208.md NEW PR1, extended PR2; docs/glossary.md; AGENTS.md (one line)
```

Dependency rules: `change.rs` and `transition.rs` use `anvil_core::line_map::{Anchor, Carried}` only (core). No edit to a `Cargo.toml`: `make graph` is not needed; stated in the PR body. `git_canon.rs` reuses `wiring/diff.rs::fetch_pull` (made `pub(super)`, plus a `fetch_ref` sibling for the target) and `diff::checkout::{default_base, commit_sha, has_commit}`; no second Git runner.

## 2. Types and signatures

### 2.1 Pure, `crates/agents` (PR 1 unless marked)

```rust
// chantier.rs
pub enum Actor { Pilot, Session, System }                      // entry.actor; old entries: from `by`
pub enum Side { Base, Head }
pub enum CiteTarget {
    Decision { decision: String, review_revision: String },
    Lines { head: String, path: String, side: Side, start: u32, end: u32 },
}
pub struct Cite { pub pr: String, pub target: CiteTarget }     // <= 20 per event (RG-208-45)

pub struct Entry {                                             // all new fields optional on disk
    pub at: u64, pub kind: String, pub phase: String, pub by: String,
    pub actor: Actor, pub event: String, pub attempt: u32,
    pub note: String, pub base: String, pub warnings: Vec<String>,
    pub head: String, pub digest: String, pub cites: Vec<Cite>,
    pub merge_base: String, pub patch: String, pub anchors: Vec<AnchorRec>,   // last three: PR 2
}
impl Chantier {
    pub fn rev(&self) -> u64;                                  // history.len()
    pub fn attempt(&self) -> u32;                              // RG-208-3, derived, never stored
    pub fn event_at(&self, key: &str) -> Option<u64>;          // 1-based position of the entry whose `event == key`
    pub fn apply(&self, ev: &PilotEvent, rev: u64, now: u64) -> Result<Applied, Refusal>;
    pub fn submit(&self, who: &Submitter, s: &Submission, now: u64) -> Result<Step, Refusal>;
    pub fn end_with(&self, merged: Option<bool>, patch_ok: Option<bool>) -> Option<End>;  // PR2 uses patch_ok
    pub fn launch_allowed(&self, role: &str) -> Result<(), Refusal>;   // + phase_waiting first
}
pub enum PilotEvent<'a> {
    Validate { digest: &'a str, confirm: Option<&'a Confirm<'a>> },
    Resume   { note: &'a str, cites: &'a [Cite], idle: bool },        // idle computed by the wiring from Rec.attempt
    Reopen   { phase: &'a str, note: &'a str, cites: &'a [Cite], back: bool },
    Amend    { list: &'a [Spec] },
    Abandon,
    End      { end: End },                                           // the wiring read the forge; PR1: Ended only
    Rebind   { head: &'a str, change: &'a Change },                  // PR2
}
impl PilotEvent<'_> { pub fn option(&self) -> String }               // "validate", "resume", "back-code", "reopen-sheet", ...
pub enum Applied { Step(Step), Replay { at: u64 } }
pub struct Submitter<'a> { pub role: &'a str, pub id: &'a str, pub attempt: Option<u32>, pub released: bool }
pub struct Submission<'a> {
    pub expected_rev: u64, pub head: &'a str, pub digest: &'a str, pub warnings: &'a [String],
    pub change: Option<&'a Change>,                                  // PR2; None in PR1
}
pub fn fenced(c: &Chantier, session_attempt: Option<u32>, released: bool) -> Result<(), Refusal>;
```

`Step` keeps `{next, open}`; the effects (closing push, launch) are derived by the wiring from the entries it sees. `decide_in`, `reopen_with`, `amend`, `submit_with`, `finish` become private bodies of `apply`/`submit` (their cli callers switch to `apply`; `Chantier::decide`/`reopen` public shorthands stay only if a pure test needs them: boy-scout, delete otherwise). Old tests that pin the old shape are rewritten, not bent (`feedback_anciens_tests_pas_autorite`).

```rust
// transition.rs  (the W table of RG-208-11 as data)
pub enum At   { InProgress, ToValidate, AllValidated, Final }
pub enum Kind { Submit, Validate, Resume, Back, Reopen, Amend, Rebind, End, Abandon, Launch }
pub enum Cell { Ok, Refuse(&'static str) }                           // Refuse carries the refusal id
pub fn at_of(c: &Chantier) -> At;
pub fn cell(at: At, k: Kind) -> Cell;                                 // exhaustive match: a missing pair does not compile
pub fn all() -> impl Iterator<Item = (At, Kind, Cell)>;               // 4 x 10, for the generated test and the law
```
`Cell::Ok` means "admitted at the table level"; the conditional guards of the cell (idle, `q` reached, `end_for`) stay in the transition, as in RG-208-11. `apply` and `submit` call `cell()` first, so the table is the executable truth and not only a test oracle.

```rust
// change.rs (PR 2)
pub struct AnchorRec { pub path: String, pub anchor: Anchor }         // base path; Anchor from anvil_core::line_map
pub struct Change { pub merge_base: String, pub patch: String, pub anchors: Vec<AnchorRec> }
pub struct Normalised { pub text: String, pub anchors: Vec<AnchorRec> }
pub fn normalise(diff: &str, blob_line: &dyn Fn(&str) -> String) -> Normalised;   // RG-208-30, 32, 33; closure gives `blob <path> <old> <new>` for a binary path
pub struct PrChange { pub patch: String, pub anchors: Vec<AnchorRec>, pub carried: Vec<Carried>, pub unreadable: bool }
pub enum Check { Passed, Failed(&'static str), NotRequiredYet }
pub struct Checks { pub tests: Check, pub law: Check, pub test_lock: Check }
pub fn validated_change(c: &Chantier) -> Option<Change>;              // RG-208-36
pub fn cycle_gate(c: &Chantier, name: &str, pr: Option<&PrChange>, checks: &Checks) -> Result<(), Vec<Refusal>>;
pub fn patch_differs(c: &Chantier, pr: &PrChange) -> Option<&'static str>;   // Some("patch"|"anchors"|"unreadable"), used by rebind and cycle_gate
```
`cycle_gate` calls `Chantier::gate(name)` first (kept, RG-208-41), then the change check, then the check refusals. `Chantier::fields()/decode()` encode the new entry fields (omitted when empty); `AnchorRec` JSON is `{path, kind:"range", start, end}` or `{path, kind:"after", line}`.

### 2.2 Wiring, `crates/cli/src/wiring`

```rust
// agents_chantier.rs
struct Ask { ..., rev: u64 /* 0 = absent, never matches (history >= 1) */, digest: String, cites: Vec<Cite> }
pub(super) struct Gate { ..., pub(super) attempt: u32 }                          // PR1
pub(super) async fn launch_gate(&self, ctx, name, repo, role, expected: Option<u32>) -> Result<Gate, ActionError>;  // PR1
pub(super) fn session_fence(st: &Stored, by: &Rec) -> Result<(), ActionError>;   // PR1: the one fence helper; S-A4/S-A6 call it
// agents_session.rs
Rec { ..., pub(super) attempt: Option<u32> }                                     // text field `attempt`; absent or unparsable = None
// git_canon.rs (PR2)
pub(super) enum Renames { On, Off }
pub(super) fn canon_args(old: &str, new: &str, r: Renames) -> Vec<String>;      // pure: unit-tested against the CANON text
pub(super) fn canon_diff(root: &Path, old: &str, new: &str, r: Renames) -> Result<String, String>;
pub(super) fn merge_base(root: &Path, a: &str, b: &str) -> Result<String, String>;
pub(super) fn blob_id(root: &Path, rev: &str, path: &str) -> Option<String>;     // `rev-parse rev:path`, not a diff
pub(super) fn fetch_target(root: &Path, target: &str);                           // best effort
pub(super) fn merge_commit_of(root: &Path, target: &str, head: &str) -> Option<String>;  // first parent of the merge commit whose 2nd parent is `head`
// agents_change.rs (PR2)
pub(super) fn patch_id(n: &Normalised) -> String;                                // sha256 hex of text, "empty" for ""
pub(super) fn read_change(root: &Path, head: &str) -> Result<Change, String>;    // target = default_base(root); M = merge-base; CANON M head; normalise; patch_id
pub(super) fn carry_anchors(root: &Path, m0: &str, m1: &str, a: &[AnchorRec]) -> Vec<Carried>;   // Err anywhere = Unmapped for all
impl<R: Repo> Agents<R> { pub(super) async fn pr_change(&self, st: &Stored) -> PrChange; }        // forge head, fetch, read_change, carry
```
`canon_args` is the single place the CANON text lives. `Renames::Off` swaps `-c diff.renames=true` for `-c diff.renames=false`, adds `--no-renames`, drops `--find-renames=50%`; every other pin is identical (RG-208-29).

## 3. Data flow

Common to every pilot event on the pilot route (descriptor already `pilot(...)`, presence is checked upstream and not touched):

```
parse Ask (rev, digest, cites, note, option)  -- outside the lock: facts that need Git or the forge (PR2)
lock(data)                                    -- the global sessions.lock, exclusive, not re-entrant
  st = write_stored(...)                      -- chantier_unknown
  out = st.rec.apply(&event, ask.rev, now)    -- pure: RG-208-6 order: replay, live, rev, table, digest, specifics
  Replay{at}  -> unlock, return {chantier, current, rev: at, already: true}; no write, no launch, no push
  Step(step)  -> one store batch: record fields + decision item + withdraw + extra (note push, closing push)
unlock
launch driver (validate | resume | back | reopen | amend): launch_machine(..., Some(step.next.attempt()))   -- takes the lock itself
return moved(name, next) + {rev: next.rev(), already: false}
```

| Event | Specifics |
|---|---|
| `validate` | `digest` compared to the `digest` of the latest `submitted` entry of the phase (stored at submit); sheet: `sheet_view` still read for the proposal and the `base` commit, no longer for the digest. `gesture_changed` before any table message when the pair is admitted. A non-sheet phase keeps `other` (cycle/size/digest on a non-validate is `phase_invalid`) except `digest` now goes with every `validate`. |
| `resume` | `idle` = a non-released record with `attempt == Some(current)` exists and none is live (RG-208-13). Note push (existing `note_push`, same batch). Cites validated purely (PR 1: shape, `cite_invalid`); `cite_stale` and the launch lines need Git (PR 2). |
| `back-q`, `reopen-q` | one `reopened` entry; `back-` is `Reopen{back:true}` (admitted on `to_validate`), `reopen-` on any live state. |
| `amend` | `amended`; launch owed when the list is non-empty (machine.rs: `amended` joins `validated/resumed/reopened` in `next_launch`); old sessions fenced by the attempt change. |
| `abandon`, `end` | pilot: `rev` + key; system (`close_merged`, reconciler): no `rev`, no key. A session caller: `not_pilot_action` before `rev`. `end_run` keeps `ended_state` (forge read), PR 2 adds the merged patch (below). |
| `rebind` (PR 2) | outside the lock: `pr_change` for the PR's current head; inside: `apply(Rebind{head, change})` re-checks `rev` and refuses `phase_changed` if the history grew since the read. |
| `submit` (session) | see below. |

**Submit, two steps (RG-208-21..23).**
1. Outside the lock (`submit_by`): `before = write_stored`, `rev0 = before.rec.rev()`, the session's `Rec.attempt`, `head` read once from the copy, prechecks with `rev0`/`head`. PR 2 adds here: `read_change(copy, head)`, written into `Submission.change`. PR 1: `digest = sha256(head "\n" docs)` (sheet: `sheet_view.digest` at `head`; others empty docs); the hash is computed in the wiring.
2. Inside `transition()` (lock): `Chantier::submit(&Submitter{..}, &Submission{expected_rev: rev0, head, digest, ...})` refuses in order: `session_fenced`, `phase_changed` (`history.len() != rev0`), then role and state. The `head` is the one read in step 1; nothing re-reads it.
3. The closing push is one more record in the same batch as the entry (`note_push` pattern: `new_push(key, ...)`, key `push_key(name, "handover", <rev of the submitted entry>)`, text `handed over; stop`), so it exists iff the entry exists; a replayed or double-driven submit cannot produce a second one (`phase_changed`). `closing_push_failed` is only the warning when the launcher cannot push (`can_push()` false).

**Fence.** `session_fence(st, by)` = `fenced(&st.rec, by.attempt, by.released)` mapped to the action error. It is called at the top of step 1 (so the session learns early) and re-checked by `Chantier::submit` under the lock (authoritative). The caller identity itself (`caller`/`caller_with`, token digest) is untouched; the attempt is read from the `Rec` it returns, in one place (no change to `caller`).

**Launch by attempt (RG-208-19/20).** `launch_gate(.., expected)`: after `launch_allowed`, `cur = st.rec.attempt()`; `Some(n) != cur` gives `phase_changed` (field `attempt`); `launch_exists` when a record holds `attempt == Some(cur)` (key `(item, attempt)`, replaces `(phase, round+1)`); `Gate.attempt = cur`; `Gate.round` stays the display value for the existing `("round", ...)` field; the session record is written with `("attempt", cur)` next to `("phase", ...)` and `("round", ...)` (agents_session.rs:1130). `launch_next`/the driver passes `Some(next.attempt())`, maps `launch_exists` and `phase_changed` to "nothing to do" (no `launch_refused`). Hand launches (`agents.session.launch`) pass `None`. First launch (no record): `Chantier::create` gives attempt 1.

**Merge-gate hooks (PR 2).**

| Site | Change |
|---|---|
| `merge_gate_in` (`agents_chantier.rs:2010`; called by `agents_pilot.rs:320`, `agents_exec.rs:228`) | for each tied item: `pr = self.pr_change(&st).await`; `cycle_gate(&st.rec, &tie.name, review.is_some().then_some(&pr), &Checks::NOT_REQUIRED_YET)`; first refusal to `to_error`. Signature unchanged: no edit to `agents_pilot.rs` or `agents_exec.rs`. |
| `close_merged` (`agents_end.rs:774`) | `rec.gate(name)` replaced by the same call, with the facts of the merged PR; `Err` gives `Closed::NotReady` (the existing `close_not_ready` warning). The `last_submitter() == rec.id` branch-owner rule is kept. |
| `end_run` (`agents_end.rs:514`) | before the lock: when the forge says merged, `merged_patch(head)`: `merge_commit_of(target, head)` -> first parent `P`; `read_change` with base `P` and head the forge head; fail closed (`patch_unreadable`). Under the lock: `end_with(merged, patch_ok)`; `rev0` re-checked (`phase_changed`). |
| `prs.merge`, `serve/gate.rs` | not touched (Q-B1 with B.3). Residual risk in section 7. |

`pr_change(st)`: `ForgeObject.head` (`None` -> `unreadable`); `checkout::has_commit` else `fetch_pull(root, n)` (the PR number parsed from the locator as `diff.rs` does); `fetch_target`; `read_change`; `carry_anchors(M0, M1, validated.anchors)` only when `M0 != M1`; any failure sets `unreadable` (never "unchanged").

## 4. Where each rule lives

| Rules | Pure (`crates/agents`) | Wiring |
|---|---|---|
| RG-208-1, 2, 3, 4, 5 | `chantier.rs`: `rev`, `attempt`, entries per event, `event_at`, key text | store encode/decode in `fields`/`decode` |
| RG-208-6, 7, 8, 9, 10 | `apply` (order), `rev_stale` data, digest, replay | `Ask.rev/digest`, replay output, `show` fields (49) |
| RG-208-11, 12, 13, 14, 15 | `transition.rs` + `apply`/`launch_allowed` | `idle` by attempt (13) |
| RG-208-16, 17, 18 | `fenced` | `session_fence`, `Rec.attempt` (18) |
| RG-208-19, 20 | `Launch.attempt` (`machine.rs`) | `launch_gate`, `launch_next` driver |
| RG-208-21, 22, 23, 24 | `Chantier::submit` | two-step in `submit_by`; closing push in `write_step_with` batch |
| RG-208-25, 26 | `apply` End/Abandon actor check | `agents_end.rs` caller classification (`not_pilot_action`) |
| RG-208-27, 28 | `end_with`, `cycle_gate` | `end_run`, `close_merged` (PR 2) |
| RG-208-29, 37 | - | `git_canon.rs::canon_args/canon_diff` |
| RG-208-30, 32, 33 | `change.rs::normalise` | `agents_change.rs::patch_id/read_change`, `git_canon::blob_id` |
| RG-208-31, 34, 35 | `patch_differs` | `carry_anchors` with `LineMap` |
| RG-208-36, 40, 44 | `validated_change`, `cycle_gate`, `Checks` | `Checks::NOT_REQUIRED_YET` const at the call sites |
| RG-208-38, 39 | zone reader stays in `precheck.rs` (untouched) | `added_lines` calls `canon_diff(.., Renames::Off)`; the parser reads `+++ b/` as today |
| RG-208-41, 42, 43 | `apply(Rebind)` | `merge_gate_in`, `rebind` action, `show` diff/commits (`git log --format=%H %P`) |
| RG-208-45, 46, 47 | `Cite` shape and `cite_invalid` in `apply`; `machine.rs` message block from data | `cite_stale` (forge head), cite line text (`checkout::blob_at`) |
| RG-208-48 | `decode` defaults, `actor` from `by`, `attempt` derived | `Rec.attempt` None, lazy patch of an old submission |
| RG-208-49, 50 | - | `show_of`/`list_of`, descriptors, UI |
| RG-208-51 | `laws/cycle.law`, tags in pure tests | `anvil law compile --check` |
| RG-208-52 | - | docs |

## 5. Zones

`scripts/full-paths.toml` lists (always Full, never lowered): `chantier.rs`, `machine.rs`, `agents_session.rs`, `agents_chantier.rs`, `agents_exec.rs`, `agents_pilot.rs` (and `serve/gate.rs`, not touched). Every other path is **Full by omission** of the story's `zones.toml`. Proposal for the plan's `zones.toml` [PILOT: lowering a zone]:

| File | Zone | Reason |
|---|---|---|
| `chantier.rs`, `machine.rs`, `agents_chantier.rs`, `agents_session.rs` | Full (list) | authorization, executor |
| `transition.rs`, `change.rs`, `git_canon.rs`, `agents_change.rs`, `agents_end.rs`, `laws/cycle.law`, `laws/cycle.spec`, `lib.rs` | Full (omission, kept) | the table, the validated-change identity, the Git surface, the merge path |
| `agents_exec.rs`, `agents_pilot.rs` | Full (list), **untouched** | `merge_gate_in` keeps its signature |
| `refusal.rs` | Std (as ST-197 did) | add-only id constants; the ids are contract rows, signed in `docs/contract/ST-208.md` |
| `Story.tsx`, `progress.ts`, `docs/**`, `AGENTS.md` | Gen | send `rev`; documents |
| `*_tests.rs`, `crates/agents/tests/*.rs` | Full (omission) | the tests are the specification of the zone |

Consequence: both PRs carry Full zones, so each gets the Opus review pass and the pilot stop before merge. The merge-gate wiring is only in PR 2.

## 6. Concurrency and locking

- **One lock, kept**: `wiring/agents_session.rs::lock(data)`, an exclusive `flock` on `sessions.lock`, not re-entrant, taken by `decide_write`, `transition`, `end_run`, `close_merged`, the launch. Framing keeps it (04 §3: one device writes the store; `ponytail:` comment on the helper names the upgrade path: a lock per work item when several devices write). A lock per work item would have to be ordered against the launch's global count (RG-ST38a-1.1), and `law.save`'s per-item lock is S-A5 PR 2: no per-item lock here.
- **Rules**: (1) Git and forge reads happen outside the lock and are bound to `rev0`; the transition under the lock re-checks it (`phase_changed`). (2) The launch is never started under the lock (existing: `decide_write` releases it, the driver takes it). (3) The pure `apply` is the only thing that decides under the lock; replay is its first check, so a duplicate request racing a first one returns `already` after the first commits. (4) The closing push and the note push ride in the transition's batch: no half state. (5) `merge_gate_in` takes no lock (read-only); a push landing between the gate and the merge is B's `merge_verdict(pr, head)` at Q-B1 **for `prs.merge` only, from B.3** (amended after DA O-7: gesture merges never pass B's gate; `cycle_gate` returns the validated head and the merge is pinned to it, or the gap is stated). `close_merged` reads Git and the forge before the lock (amended after DA O-6).
- **Crash between the write and the driver launch**: the entry is committed, no session exists, a replay does nothing; the launch is owed. The reconciler that closes it is S-A2 (`owed`). Until then the pilot's hand launch (`attempt = None`) takes it.

## 7. Failure modes

| Failure | Behaviour |
|---|---|
| Stale `rev`, wrong digest, unknown pair | refused (`rev_stale` with `{rev, state}`, `gesture_changed`, `phase_transition_refused`); nothing written, nothing launched. |
| Replay of a recorded key | recorded outcome, `already: true`; payload not compared; a key whose first attempt was refused is re-evaluated. |
| Fenced session, `end` by a session | `session_fenced`, `not_pilot_action`; no entry, no push. |
| Record without `attempt` (old session) | fenced (`None != Some(cur)`) and never counted as holding the attempt; deployment step: no live session (O-5). |
| `launch_gate` with an old `expected` attempt | `phase_changed`, which the driver treats as superseded. |
| Target ref missing, `git` absent, head not fetchable, `line_map` `Err` | PR 2: submit refused `precheck_failed` (fail closed, O-13); gate `pr_patch_changed` detail `unreadable`; anchors all `Unmapped`; `end` gives `outside_cycle` with warning `patch_unreadable`. Never "unchanged". |
| Stale local `origin/main` | `fetch_target` is best effort (`--no-tags --quiet`, `GIT_TERMINAL_PROMPT=0`, deadline as `fetch_pull`); a stale ref makes M0/M1 older and can only cause a false `pr_patch_changed` (safe side, `rebind`); the submit warns `target_not_refreshed`. |
| Criss-cross history (several merge-bases) | `git merge-base` returns one; ceiling noted in a `ponytail:` comment (RG-208-31). |
| Merge commit not found (squash/rebase merge) | `outside_cycle` (fail closed); the repository policy is merge commits (`feedback_merge_commit_jamais_squash`). |
| Push after the gate, before the merge | out of A's reach until B's `merge_verdict(pr, head)` (Q-B1, B.3). Stated in the PR 2 body. |
| UI sends no `rev` | `rev_stale`; the UI change is in PR 1, same PR as the requirement. |

## 8. Two PRs, exact boundaries

The specs recommend "pure core and law first, wiring second". Reading the callers shows `Chantier::{decide_in, reopen, amend, submit_with}` are called from `agents_chantier.rs`/`agents_end.rs` and that `launch_gate` is the only writer of the session key. A PR that changes only `crates/agents` either leaves dead public API next to the old (two paths to test) or forces a shim in the wiring that passes the record's own `rev` and `attempt` back to the guards, which is a guard that never fires. The split below keeps each PR whole: no shim, no dead code.

**PR 1 "Bound transitions" (no Git, no merge path)**
- Pure: `transition.rs`, `chantier.rs` (all of section 2.1 except `Change`/`Rebind`/`patch`/`anchors`/`merge_base`), `machine.rs` (`Launch.attempt`, `amended`), `refusal.rs` ids of PR 1.
- Wiring: pilot routes with `rev`, `digest`, replay and `already`; `submit_by` two-step and closing push; `session_fence`; `Rec.attempt`; `launch_gate(expected)` and the driver; `end`/`abandon` actors; `cites` shape, `cite_invalid`, stored on entries; `show`/`list` `rev`, `attempt`, `digest`; old-record defaults.
- `laws/cycle.law`+`.spec`; UI `rev`/`digest` and the stale display (`npm test`); `docs/contract/ST-208.md` (PR 1 rows), glossary, `AGENTS.md` line.
- Covers AC-1..11, 21 (shape and `cite_invalid`), 22, 23, 24, 25 (PR 1 part), 26 (merge order). Needs F-STORE (old-shape records), not `line_map`, not F-ATLAS. Pilot stop: Full zones and the contract signature; no merge-gate wiring.

**PR 2 "Validated change" (Git and merge gate)**
- Pure: `change.rs`, `Entry.{merge_base,patch,anchors}`, `PilotEvent::Rebind`, `end_with`, `refusal.rs` ids of PR 2.
- Wiring: `git_canon.rs`, `agents_change.rs`; `submit_by` records the change; `added_lines` through `canon_diff(.., Off)` (T-6); `rebind`; `merge_gate_in`, `close_merged`, `end_run`; `cite_stale`, launch cite lines; `show` `diff`/`commits`.
- Contract rows of PR 2; hostile-config, rename/copy, PD-3 and F-ATLAS tests.
- Covers AC-12..20, 21 (rest), 25 (rest). Needs ST-199 merged (`line_map`, F-AB04), F-ATLAS, and the A x B amendment of O-20. Pilot stop: Full zones, merge gate, contract signature.
- Order: PR 1 merges first (`agents_chantier.rs` first in A's order, AC-26), PR 2 rebases on it; S-A5 PR 1 runs beside either.

## 9. `laws/cycle.law`

Checked with `target/debug/anvil law compile` on a scratch repository (scratch copy only, no file written in the worktree):

```
\domain cycle
\rigor Full
\transition TR-01 "Life of a phase"
\forall phase \in chantier.phases
\initial phase.state = Closed
\allow phase.state Closed \becomes InProgress
\allow phase.state InProgress \becomes ToValidate        % one \allow line per allowed move
...
\invariant INV-01 "INV-A2: a pilot-gated phase is validated only by a pilot event at the record's rev"
\forall phase \in chantier.phases
\ensure ...
\invariant INV-02 "INV-A1: at most one session record holds an attempt of a work item"
\invariant INV-03 "INV-A5: no session exit, death or silence changes W"
\refusal REF-01 "A session of a past attempt cannot submit"  \when ... \reject \with session_fenced
```
- Syntax rules found: a rule id is `PREFIX-NN` (`INV-A2` is a syntax error: the A-numbers go in the title); a transition is `\transition ID "title"`, `\forall x \in y.z`, optional `\initial`, then `\allow x.field A \becomes B` lines; `\reject \with` takes a constant (`session_fenced` resolves to `SESSION_FENCED`).
- `compile --check` fails on a name not in the code (`missing`) and on a rule with no tagged test (`no_check`). So the vocabulary is `chantier`, `phase`, `State::{Closed,InProgress,ToValidate,Validated}` (all exist today) and the tags go on the pure tests of RG-208-5, 10, 11, 16 in PR 1: the exact tag form and entity resolution (`phase` against `Phase`, `chantier` against `Chantier`) are confirmed at skeleton time, not here.
- The one-line header says the file is `Vacuous` until S-A5 PR 1. `transition.rs::all()` is the data the law's allowed moves and the generated test both read.

## 10. Decisions on O-1..O-17 (and new O-18..O-22)

| Id | Decision | Why | Pilot |
|---|---|---|---|
| O-1 | Adopt: `CANON` (renames on) for patch, anchors, carry; normalised text keeps `rename from/to`, drops `similarity index` | one command, a pure rename changes the patch, same gate result as the alternative | [PILOT] (PD-1 consequence, the story said "needed before the plan") |
| O-2 | Adopt: `added_lines` keeps no rename detection via `canon_args(.., Off)`; PD-3 test on the `added_lines` path and a second test showing the `On` text has no `+++` for a pure rename | the zone check sees the new path with all its lines, as today; today's reader also lacks four pins | [PILOT] (PD-4) |
| O-3 | Two PRs, but split as in section 8 (transitions then validated change), not "pure then wiring" | a pure-only PR has dead code or a shim; PR 2 alone carries Git, `line_map` and the merge gate | [PILOT] |
| O-4 | Adopt: `Checks` input, wiring passes `NOT_REQUIRED_YET`, `ponytail:` comment naming S-A5 PR 2 | S-A5 owns the checks; rigour is not lowered, it is not yet wired | [PILOT] (merge gate, stated at PR 2's stop) |
| O-5 | Adopt: documented deployment step plus defaults, no code guard | framing DA-A31; a guard would add a start-up path for a one-time event | no |
| O-6 | Adopt: remove the `AGENTS.md` line, add one pointer line | as framed | [PILOT] signs (AGENTS.md) |
| O-7 | Adopt, per PR: `docs/contract/ST-208.md` created in PR 1 (rows wired there), extended in PR 2, each signed before its merge | add-only rows land with the code that wires them | [PILOT] (contract) |
| O-8 | Binary change MUST change the hash: full blob ids kept in the text for binary sections (`index` line from `canon-2`'s `--full-index`, or `blob <path> <old> <new>` lines from `rev-parse` through a closure injected into `normalise`, T-13) | `canon-2` has `--full-index` but no `--binary`; no change to the command | inform |
| O-9 | Adopt: `docs` = sheet digest for `sheet`, empty otherwise until S-A4 | no document store yet | no |
| O-10 | Adopt: keep `chantier_ended` and `session_fenced` on a final record (the table's Final row) | no id churn | no (contract row) |
| O-11 | Adopt with a mechanism: base = first parent of the merge commit whose second parent is the forge head (`merge_commit_of`), unknown gives `outside_cycle` | the forge port has no merge sha (finding 3) | no |
| O-12 | Adopt: `phase_changed` (field `attempt`), driver reads it as superseded | one id for "the record moved" | no |
| O-13 | Adopt: unreadable change at submit is `precheck_failed` | fail closed | no |
| O-14 | Adopt: `merge_base` on `submitted` and `rebound` | needed to carry M0 to M1 | no (contract row) |
| O-15 | Adopt: `resume` on `in_progress` needs a non-released record of the current attempt and none live | today's rule re-keyed; the no-session case is S-A2 | no |
| O-16 | Adopt: `{chantier, current, rev, already: true}`, `rev` = position of the keyed entry | the UI needs the position | no |
| O-17 | Adopt: `agents.chantier.review` is not fenced | once-only rule (`review_set`) | no |
| O-18 | New: the target ref is `checkout::default_base(root)` (`origin/main`, else `main`), refreshed by a best-effort fetch; PRs onto other branches are out of the MVP (`ponytail:`) | no target on the forge port; a stale ref fails on the safe side | [PILOT] (scope: one target) |
| O-19 | New: see O-11 | | no |
| O-20 | New: scrub `GIT_DIFF_OPTS` (measured) in the single builder and tell B; amend ST-199's contract text (add one env var to the protections list) | finding 1 | [PILOT] (contract amendment A x B, signature) |
| O-21 | New: hashing in the wiring (`sha2` of `anvil-cli`); `anvil-agents` keeps core + serde_json | avoids a foundation amendment | [PILOT] only if refused (new dependency) |
| O-22 | New: zones as section 5 (`refusal.rs` Std; UI, docs Gen) | as ST-197 | [PILOT] (zone lowering) |

## 11. What the plan must still settle

- The exact test names per rule and the order of tasks T-1..T-10 across the two PRs (PR 1: T-1..T-4, T-8 shape, T-9, T-10; PR 2: T-5..T-8 rest).
- The grep of every Git diff invocation for AC-17 (`added_lines` is the only production `diff` in A's crates: `agents_chantier.rs:1238`; `wiring/diff.rs:399` is `rev-parse`, `wiring/law.rs:358` is `head`; `crates/diff/src/repo.rs:203` is B's), repeated in the plan.
- Whether `Chantier::decide`/`reopen` pure shorthands are deleted (their pure tests in `crates/agents/tests/chantier.rs` are rewritten through `apply`).
- Mutation suspended during sprint v4.1 (AGENTS.md): "wrong case tried" is manual, listed per test in the PR body.

## Amended after DA (`05_da_review.md`)

- `canon_diff` returns bytes (`Vec<u8>`) and `normalise` takes `&[u8]` (O-3); the replay key carries a payload digest (O-4); `Checks`/`Check::Failed` are replaced by a minimal `CheckFact` slice that S-A5 extends (O-16); `cycle_gate` returns the head it validated (O-7); `patch_id` uses `session::hex` (O-16); `CANON` and its env scrub live in ST-199's contract, one helper shared with `fetch_pull` (O-2). Details in `04_plan.md`.


## Amended for canon-2 (ST-199 amendment A1, signed 2026-12-20, merged)

- Finding 1 (`GIT_DIFF_OPTS`) and O-20 are closed by the signed amendment (duty 7: no `GIT_*` in the child but the three that `CANON` sets). No local scrub list, no contract edit from A; the stop on the A x B amendment is lifted.
- `git_canon.rs` builds `<old> <new> --` around the shared `CANON_ARGS` of ST-206 B.1 (merged before PR 2 starts); `canon_args(.., Off)` is derived from it by three token edits, never a copy. It also runs `preflight(root)` (git version floor 2.45.0, `info/attributes` of the common git directory) and maps `unsafe_attributes`, `git_unsupported`, `canon_failed` to `precheck_failed` (submit) and `patch_unreadable` (gate, `close_merged`, `end_run`).
- Partial clones: no detection; `--no-lazy-fetch` makes a missing object a failed run; `fetch_target` stays the only explicit fetch.
- The test suite needs a git >= 2.45.0: a `floor_git()` helper that fails with a diagnostic (plan, open decision 9).
