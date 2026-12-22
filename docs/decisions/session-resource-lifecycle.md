# Decision: resources are released after a work item ends, by the existing end pass

- Date: 2026-12-22 · Status: **accepted in principle (pilot, 2026-12-22); contract deltas signed at implementation.** The pilot's amendments to Q-1, Q-2, Q-5 and Q-7 are folded in below.
- Read with: [event waits](event-waits.md), [ST-39 end of a work item](ST-39-chantier.md), [ST-70 session states](ST-70-session-states.md), [store isolation](store-isolation.md), ST-216 (S-A2 recovery, `.ctdd/stories/ST-216/`), ST-197 PR 3 (close at merge).
- Guiding principle (pilot, 2026-12-22): **no optimisation of time, memory or storage may degrade the validity of evidence.** Every rule below yields to it.

## Context

The pilot wants a merge observed by Anvil to free, with no human in ordinary cases, what the finished work held exclusively: copies (worktrees), local branches, build directories, temporary directories, auxiliary processes. History, decisions, evidence and useful documents stay.

Most of the machinery exists:

- **The release pass** (ST-39): `crates/agents/src/resource.rs` has the `Kind` port (`inventory`, `verdict`, idempotent `release`), the copy truth table `copy_verdict`, `shared`, `space` and `release_pass` (one failure never stops the others). `crates/cli/src/wiring/agents_end.rs` implements three kinds (compose, copy, session), runs them in that order under the launch lock, adds the bytes to the work item's `freed` field and opens the end question `cl-<item>-<n>` when something is kept.
- **The end on merge**: `close_merged(head_ref)` (`agents_end.rs`, ST-197 RG-197-13) ends the work item whose last submitter's branch was merged, as the system, when `Chantier::gate` passes. It runs only after `prs.merge` (`with_close`, `crates/cli/src/call.rs`) and deliberately runs **no** release pass.
- **Reconciliation**: `agents.reconcile` (`agents_reconcile.rs`, pure plan `plan_reconcile` in `crates/agents/src/reconcile.rs`) runs at `serve` start and after every session poll (`crates/cli/src/serve/refresh.rs`). It reads the forge only for a pilot run and the start run (ST-216 D-3) and reports a merged live item as `merged_outside`, never followed by a write (RG-216-27).
- **Forge seam**: the `Forge` port (`anvil_core::ports`, `ForgeState::{Open, Closed, Merged}` plus the review head), already the only reader of merge state for `end` and the copy verdict. `close_merged` keys on a branch name, not on a GitHub object.
- **Process ownership**: the lease files (`crates/agents/src/lease.rs`): a kernel-held lock inherited by the command and its descendants, signalled only while held, so a recycled process id is never hit.

What is missing: (1) nothing releases after a merge made outside `prs.merge` (the forge's web page, another tool, another forge); (2) nothing releases automatically: `agents.chantier.end` is a pilot gesture; (3) a squash-merged branch stays (ST-39 ceiling); (4) build and temporary directories are not Anvil resources: agents pick `target-a/b/c` by convention (AGENTS.md, policy D) and write temp files wherever their tool does; (5) which resources were released is in an action's output only, not in a record.

## Decision

**Release follows a final transition of the work item; it never causes one and never runs on any other event.** The system runs the existing ST-39 pass, without the pilot's accord, right after the work item reaches a final state, and again at reconciliation until nothing recoverable remains. No hook registry, no rule language, no new loop: one function called from three existing places.

### Four events, four effects

| Event | What it is | Resources |
|---|---|---|
| PR merged | A forge fact read through the `Forge` port. An input to the work item's end, never an authorization (event waits). Closed without merge satisfies nothing. | None by itself. |
| Task done | A plan task (`tasks`, store records after S-A4). | None. |
| Session ended | `Lifecycle::Ended(_)`. The work item may still launch a fix round on the same copy. | Only what dies with its processes (the kernel frees the lease). Copy, branch, build and private files stay. |
| Work item finished | `End::Ended` or `End::OutsideCycle`, written by `close_merged`, `end_run` or the reconcile below. | The release pass. `Abandoned` runs it too; with no merge every copy is `kept(not_proven)` and goes to the end question, as today. |

### Ownership: what proves a resource is held by one work item alone

Anvil releases only what it can prove it allocated for this work item **and** proves idle now. Anything it cannot attribute with certainty is listed apart (like the compose projects in `resources.outside`) and never touched. Both conditions hold for every kind: copies, branches, build directories, private temporary directories, Compose projects and session files.

| Resource | Proof of exclusive ownership | Never released |
|---|---|---|
| Copy | Path under `<data>/worktrees/[p-<hex>/]<item>/` (`scoped_chantier_of_path`) **and** listed by `git worktree list` of the item's repository (`Env::copies`). | A worktree anywhere else, the main checkout. |
| Local branch | Name is `branch_name(item, session)` of a session record of this item, and the branch is checked out nowhere. | Any other branch, the default branch. |
| Build directory | Default: the copy's own `target/` (ignored by git, removed with the copy): owned by construction. A pool slot (`target-a/b/c`): a claim file in the slot naming exactly one canonical copy path and session, written at allocation (mechanism owned by ST-228/229). | No claim, an unreadable claim, or a claim naming another copy: uncertain, untouched. `target/` of the main checkout (signed release binary), `target-b/git245`. |
| Temporary directory | `<data>/sessions/<id>/tmp`, given to the session as `TMPDIR` at launch: inside the private directory that `release_session` already removes. | The shared system temp dir: ownership is uncertain there (ST-228 handles test temporaries). |
| Auxiliary process | Compose project named after one of the item's copies (exists). Executor groups: their gesture lease. The session's own descendants: the session lease `<data>/sessions/<id>.lease`, if it is inherited like the executor's (to verify, Q-7). | No process found by name, cwd or pid scan. A held lease is never broken by the release: it keeps the copy (`go_running`, `session_live`). |
| Session private files | Existing: record of this item, `Ended` or `Released` (`session_verdict`). | The conversation (the tool's retention, ST-39 A-1). |

**Inactivity must be established, not assumed (pilot, Q-7).** A resource is released automatically only when Anvil proves that no user process uses it. If that cannot be established, the automatic release is refused (kept, `unreadable`, never covered by the accord in the automatic pass); a documented limit is not enough. The proof, read at the verdict, for the resource's path:

1. every lease of the work item is free: its sessions' leases `<data>/sessions/<id>.lease` and its gestures' executor leases (`lease::probe`; an unreadable lease counts as held, as today);
2. no terminal of the interface (`serve/terminal.rs`) has its working directory under the path;
3. no process of the account has its working directory under the path (one system read, used only to refuse, never to attribute or to signal); a failed read refuses;
4. per kind: a build directory's build lock (ST-228/229) is free; a Compose project's copy passes 1 to 3 and its containers were created from that copy (compose labels `com.docker.compose.project` and working directory); a private temporary directory passes 1 to 3.

Point 1 covers the session's descendants only if the session lease is inherited by the tool and every process it starts, like the executor's. Q-7 verifies it before the plan; if it does not hold, the launch is changed to pass the lease to the tool, and until then copies, temporary directories and builds of Anvil sessions are never released automatically.

**Build directories (pilot rule, 2026-12-22).** A build directory belongs to one worktree for its whole life. Reassignment requires a prior purge of its artefacts, or a sharing mechanism whose isolation has been demonstrated. Reason: two worktrees on one `CARGO_TARGET_DIR` let cargo reuse the other worktree's artefacts (it judges local sources by file dates), so a test can run on the wrong code. Two concerns stay apart: **concurrency control** (one build at a time on a directory: a lock, like `lease.rs`) and **artefact sharing** (none across worktrees until a content-addressed mechanism is proven). This record covers ownership and release; the durable fix (claim, purge, regression test of two worktrees differing only in a function body with adverse timestamps) is built by ST-228/229. The 2026-12-21 rule "delete a session's build dir once its unit merges, at most two alive" stays manual until the pass below exists.

**Always kept**: store records (work item history and decisions, gestures, diff reports and summaries, knowledge), executor logs `<data>/exec/<id>.log`, the PR on the forge, committed documents, and every commit a record cites (see branches below).

### Release conditions and order

| Order | Kind | Recoverable when | Release | If refused |
|---|---|---|---|---|
| 1 | compose | Named after a copy of the item (exists), containers created from that copy, and the copy's inactivity proof. | `docker compose -p <name> down`, never `-v`. | `unreadable`, retried. |
| 2 | build (pool slot) | Its copy's verdict is `recoverable` (read first, not after) and its build lock is free. | Purge the slot's contents, then delete the claim. | Kept with its copy's reason. |
| 3 | copy | `copy_verdict` (exists): clean, review merged per the forge, copy head equal to or an ancestor of the review head, no authorized or executing go, no live session; plus not `shared` and the inactivity proof above. | `git worktree remove`, no force (the in-copy `target/` goes with it). | `changes`, `go_running`, `session_live`, `shared`, `unreadable`: hard, never overridden. |
| 4 | branch | Its copy is gone, and the evidence check below passes. | `branch -d` when the tip is reachable from the default branch (exists inside `worktree_remove`); otherwise (squash or rebase merge) the keep-ref, then the deletion. | Any failure of the evidence check: kept, `not_proven`. |
| 5 | session | `Ended` or `Released` (exists), and its private `tmp` passes the inactivity proof. | `release_session`: removes `<data>/sessions/<id>` (private files and `tmp`), marks the record `released`. | `session_live`. |

**Evidence check before any branch deletion (pilot, Q-2).** Chantier history stores submitted commits (`base`), ST-208 stores patch digests on them, diff reports and summaries name heads. After a squash or rebase merge those commits are reachable only from the branch; deleting it would let `git gc` prune them. Before deleting, in this order, under the launch lock:

1. Collect the cited commits: every non-empty `base` of the work item's history, the heads named by its stored diff reports and summaries for its review, and the branch tip.
2. If any cited commit is not reachable from the default branch: write `refs/anvil/kept/<project>/<item>/<session>` at the tip (no overwrite if it exists with another value: then kept, `not_proven`).
3. Verify, for each cited commit: the object exists (`git cat-file -e <c>^{commit}`) and is an ancestor of the default branch or of a `refs/anvil/kept/` ref (`Repo::is_ancestor`, exists). Read the keep-ref back and compare it with the tip.
4. Delete the branch only if every check passed; any failure, unreadable result or missing object keeps it.

A cited commit that is already missing before the release is reported (diagnostics) and keeps the branch. The keep-ref is local: no forge ref (`refs/pull/...`) is relied on, since other forges differ. Refs survive `git gc` and cost a few bytes.

### The pass, and where it runs

```
after_end(item):                        # under the launch lock, as end_run
  if item.end not in {Ended, OutsideCycle, Abandoned}: return
  if end question of item is open: return          # the pilot owns it
  out = pass(env(item), accord = false)            # existing kinds + build + branch
  transient = out.kept where reason == unreadable, plus out.unavailable
  hard_or_soft = out.kept minus transient
  write item: freed += space(out.released); history += released(out) if out.released
  if hard_or_soft: open the end question (existing record_pass)
  if transient: item.release_retry = {tries+1, not_before = now + backoff_ms(tries)}
```

Callers, all existing:

1. `close_merged` (after `prs.merge`): `Closed::Ended(name)` → `after_end(name)`, with the identity check below. **Not before the merged revision is verified (pilot, 2026-12-22)**: today `close_merged` does not compare the merged commit with the submitted one, so nothing may release resources automatically on its word.
2. `end_run` and `abandon` (pilot): already run the pass; they switch to `after_end` so both paths share one function.
3. `agents.reconcile`: (a) the start run and pilot runs already read the forge (D-3); a live item with a merged review and a passing gate is ended by the system with the same code as `close_merged` (today only reported as `merged_outside`, Q-1); (b) every run calls `after_end` for each finished item that still has a known resource and whose retry is due. Ticks read the forge only through the copy verdict of those items, so an idle machine with nothing pending reads nothing.

**Identity before any automatic end (pilot, Q-1).** No work item is ended on the sole match of a branch name. The system end (from `close_merged` or from reconcile) requires all of:

- **project and repository**: the merged review's repository is that of the last submitter's session (a project may hold several, so not `st.repo`), and the work item is read in the project that session was started for, even if the repository moved to another project since (pilot, 2026-12-22); the work item key is the scoped `p-<hex>/<name>`, so a homonymous work item of another project never matches;
- **work item and session**: the head branch is the `branch` of a session record of **this** work item and project, not released, whose id is the work item's last submitter (`last_submitter`);
- **revision**: the forge's merged head equals the commit of the work item's last `submitted` entry, or that commit is an ancestor of it (a fix pushed after the submit and merged is not enough: the phases must have validated what merged);
- **review**: when the work item stores a review locator, the merged object is that one.

`close_merged` checks the repository (target and source of the merge told apart), the work item, the session and the review (RG-197-13 as amended); the story adds the revision and extends the checks to reconcile. A reused branch name (a branch deleted and recreated, or a released session's name) fails the revision or the session check. Any mismatch ends nothing and is reported (`close_not_ready` or `merged_outside` with a reason in diagnostics); the pilot's `end` stays available.

**Idempotence and resumption.** No progress marker: each pass re-inventories reality (worktree list, compose list, claims, session directories) and each `release` treats absent as done. A cut at any point leaves a state the next pass completes: purge done but claim left → purged again (empty), claim removed; copy removed but branch left → branch step next pass; session files gone but record not marked → `release_session` again. Ceiling: bytes measured by a cut pass before its record write are not counted in `freed`.

**Startup and offline.** The `serve` start run is the catch-up: it reads the forge for live items (merges that happened while Anvil or the machine was off), ends those that pass the identity check, then releases. Forge unreachable: `unreadable`, nothing released, nothing asked, retried with `backoff_ms` (`reconcile.rs`).

**Transient failures (pilot, Q-5): silent in Needs you, visible in diagnostics.** A transient refusal opens no question and no request. It stays observable: the work item's `release_retry` (tries, next attempt, last reason) in Work's detail and in `agents.chantier.resources`; the reconcile output lists it; the `serve` log writes it once per change (the `to_log` pattern of `refresh.rs`). A retry that keeps failing past `MAX_TRIES` becomes a hard keep and opens the end question. When event waits land, the merge of a work item's review becomes a persisted wait; its resume calls the same `after_end`, and the start-run forge sweep reduces to the reconciliation event waits already require.

### Session polling: from a fixed tick to events plus reconciliation (pilot, 2026-12-22)

Today the `session` thread of `serve` (`spawn_sessions`, `crates/cli/src/serve/refresh.rs`) runs `agents.session.refresh` every `P_SESSION_SECS` = 10 s, which reads the tool's session list (`claude agents --json --all`, bounded by `T_READ_SECS` = 8 s), then `agents.reconcile`. A read that takes 8 s of every 10 s, whatever is happening, is the source of the `session poll failed: Timeout` log lines.

Direction, no story opened now, existing contractual limits kept (`P_SESSION_SECS`, `T_READ_SECS`, the five-minute observation threshold of ST-216):

1. **Events first, where a provider gives a usable one.** Signals Anvil already owns are events, not polls: a session's lease freeing (the kernel tells, `lease::probe`), a launch or stop through Anvil, a gesture's outcome, an agent's deposit or report through the tool server, the transcript's modification time (ST-70 last sign). Each marks the concerned session for re-reading instead of re-reading all.
2. **Periodic reconciliation stays** as the safety net, as event waits already require: it catches what no event reported (a session started or killed outside Anvil, a missed signal).
3. **Adaptive polling when the provider offers nothing usable:** the interval follows activity: short while a session of Anvil is `Reserved`, launching, or was active in the last minutes; longer when every session is idle or ended; paused when the store holds no live session record and nothing waits. A read failure backs off rather than retrying at the same pace. Reuse `backoff_ms` and the shared flights of `refresh.rs`.
4. **Instrumentation first:** the duration and timestamps of each poll and reconcile run are enough for the immediate diagnosis of the timeouts; the adaptive interval is designed from those measurements, not before.

The release pass rides on this: it runs at the start run, on the transitions above, and at the reconciliation cadence, never on its own timer.

### Traceability

Existing: the work item's `freed` (cumulative bytes), its history (`ended`, `cycle_bypassed`), the end question with one line per kept resource, the action output (`released`, `kept`, `freed`). Added: one history entry `released` per pass that freed something, note `copy <path> <bytes>; build <slot> <bytes>; branch <name> kept-ref <ref>; session <id>`. The Work view reads it; no new record kind.

### Forge independence

Merge state comes only from the `Forge` port (`state`, `head`); the end keys on the branch name; the keep-ref is plain git. A forge adapter that cannot give the merged head yields `Head::Unreadable`, so nothing is released. The `prs` snapshot (`prs.refresh`) is GitHub-shaped and environment-scoped: not used.

## Not done

- No generic hook, trigger table or automation engine; no new thread or loop.
- No release on a session end, a task end or a PR event alone.
- No force (`worktree remove --force`, `branch -D` without the evidence check, `compose down -v`), no killing of a held lease, no process found by scan ever attributed or signalled (the working-directory read only refuses).
- No purge of conversations, logs, records, documents or forge objects.
- No change to ST-228's temp-leak fix or to the build-directory mechanism of ST-228/229: this record states what they must expose (a claim naming one copy, a purge), not how.
- No shared build cache across worktrees.
- No change to the session poll's limits now; no story for it now.

## Risks

- **A wrong verdict deletes work.** Mitigated by reuse: the copy truth table and no-force removal are tested since ST-39 (git itself refuses a copy with untracked files). The automatic pass adds no override; the accord stays a pilot gesture.
- **Forge cost.** One read per copy of a finished item per due pass; bounded by the backoff and by stopping once nothing is recoverable.
- **Fresh builds cost time.** In-copy `target/` means each copy builds from scratch. Accepted under the guiding principle; ST-228/229 may later prove a sharing mechanism.
- **Keep-refs accumulate.** A few bytes each; pruning them would be a pilot decision on evidence retention, not part of this record.
- **A process outside Anvil's knowledge uses a resource** (a shell of the pilot, an editor). The inactivity proof refuses when a process's working directory is under the path; a process holding only an open file there, with its working directory elsewhere, is not seen. Accepted: such a process does not lose data when a clean copy is removed (no-force removal), and the copy verdict already requires a clean tree. **Limit, kept explicit (pilot, 2026-12-22):** a clean git worktree does not prove that no file in it is open. "Clean" covers only unsaved work under git's view. The inactivity proof is a separate condition, and this gap belongs to it, not to the clean-tree check.
- **A slower poll hides a session started outside Anvil longer.** Bounded by the reconciliation cadence; the interface shows the observation age (ST-216).

## Pilot answers (2026-12-22)

- **Q-1** Accepted, amended: the start run and pilot reconcile runs end a merged live item as the system, only after the identity check above (project, repository, work item, session, merged revision; homonyms and reused branches covered). Changes RG-216-27.
- **Q-2** Accepted, amended: keep-ref, then deletion only after the evidence check verifies every cited commit is kept, after squash and rebase included.
- **Q-3** Accepted: `TMPDIR=<data>/sessions/<id>/tmp`, released with `release_session` once its inactivity is proven.
- **Q-4** Accepted: in-copy `target/` by default; pool slots only through the ST-228/229 claim, purge and build lock.
- **Q-5** Accepted, amended: transient failures silent in Needs you, observable in diagnostics.
- **Q-6** Accepted: a `released` history entry.
- **Q-7** Amended into a rule: no proof of inactivity, no automatic release. The technical check (lease inheritance) runs before the plan; its outcome decides whether the launch must change first.

## Placement

The pilot's order holds: Review performance fixes, build integrity, the engaged work items and the ST-197 switch come first; no new product work before R6; nothing here delays ST-228.

| Step | When | Depends on |
|---|---|---|
| This record and the event-waits amendment | Now (docs only). | None. |
| ST-228/229 build ownership (claim, purge, regression test) | Running, independent. | None; this record only names its interface. |
| Poll and reconcile instrumentation (durations, timestamps) | With the timeout diagnosis already asked for; not a story. | None. |
| One story, full cycle (destructive action, Full zone): `after_end`, build and branch kinds, keep-ref, `TMPDIR`, reconcile ending merged items, `released` history. **Obligation carried by this story (pilot, 2026-12-22):** it verifies the merged revision (Q-1) before any automatic release relies on a close at merge, and replaces the test `a_merge_that_closes_a_work_item_releases_none_of_its_resources` | First after R6, before Polish; serves U2 ("close my terminals without losing the thread") and the P3 attention line. Size M to L. | ST-208 PR 2 (S-A1 merged: actors and replay of `end`), ST-216 merged (reconcile, backoff), ST-197 PR 3 (`close_merged`, merged) and S-A4 PR 1 (task state in the store, for the task and work item distinction), ST-228/229 for pool slots (in-copy builds do not wait). |
| Event-driven session observation and adaptive polling; event-wait resume calls `after_end` | With the event waits story. | The instrumentation measurements; the story above. |

Until then the pilot's `agents.chantier.end` gesture and the manual build-dir rule remain the release path.

## Contract delta, pilot stop

Each item needs signed contract rows or a foundation amendment before code:

1. `agents.reconcile`: ends a merged live item (behaviour change of RG-216-27) and its output gains `ended: [chantier]` and `released: [{chantier, released, freed}]`.
2. Work item history: new entry kind `released` (note format above) and field `release_retry` (add-only).
3. `agents.chantier.resources` and `end` outputs: new resource kinds `build` and `branch`.
4. `Repo` port (foundation, `anvil_core::ports`): methods to check that a commit object exists, write a ref without overwrite, and delete a branch whose tip a kept ref holds; the git adapter and `SimRepo` follow.
5. Session launch: `TMPDIR` in the launched tool's environment (ST-38a launch rules).
6. Copy, compose, build and session verdicts: the inactivity proof as an input of RG-ST39-4.1, and its refusal mapped to `unreadable`.
7. `close_merged` and the reconcile end: the identity check (RG-197-13 and RG-216-27 rewritten); diagnostics reasons for a refused end.
8. Session launch, if Q-7 fails: the session lease passed to the tool.
9. Later, adaptive session polling: any change to `P_SESSION_SECS`, `T_READ_SECS` or the observation threshold of ST-216 is a contract row; none is proposed now.
