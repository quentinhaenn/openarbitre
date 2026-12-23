# Functional specifications: ST-37, Executor and lease

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` RG-25.2, 25.4, 25.8, 27.1, INV-117, INV-122, PROP-37, PROP-50, AMB-29; `05b_da_specs_v4.md` N-4, N3-2, N3-4, N3-5, Q2, Q3, Q6 (b); `03_archi.md` "Exécuteur et bail". Contract of ST-44 read from `st-44/story` (not merged).
- Code read at `c33ec50`: `crates/agents` (ST-33), `crates/sources` `Git` (head, tracked_clean), `crates/cli/src/wiring/agents.rs`, `serve/` of ST-35 (a refresh seam, empty by rule).
- Date: 2026-12-05. Status: DRAFT v2 (folds DA iteration 1, F-1 to F-9; v1 in `history/`). Written in English.

## Glossary

| Term | Definition |
|---|---|
| take | The atomic step `Authorized -> Running` of one gesture: lease acquired and checks passed. |
| lease | Exclusive advisory lock on the gesture's output file `<data>/exec/<g>.log`, inherited by every process of the command's process group; held while any of them lives. |
| envelope | The short-lived process `arbitre agents exec <g>` that takes the lease, launches the command, waits and writes the outcome. Not a daemon. |
| group | The process group the command runs in (created at launch); the unit stopped at `D_exec` or by an interrupt. |
| outcome | `last_outcome` = `{result: success|failure|unknown, at, copy_changed, ...}`; `unknown` = ended with no reliable exit status (timeout, interrupt, lost envelope). |
| critical target | Target listed in the pilot's setting `critical_targets` (ST-44). |
| taker rule | ST-44: take valid only if `authorized` present, `authorized.fingerprint = fingerprint`, recipient = pilot, `stale` empty. |
| `D_exec` | Maximum duration of a run. Setting `agents/settings/pilot.d_exec_secs`, default 1800. |

Extension fields (add-only, canonical JSON, empty = absent; record `agents/gesture/<id>`):
`executing` = `{"started", "pgid"}` (envelope; `pgid` written right after launch; ST-44 reads `started`); `interrupt` = `{"at"}` (pilot action only, so the two writers never share a field); `last_outcome` = `{"result","at","copy_changed","cause","code"}` where `cause` in `exited|timeout|interrupted|lost`, `code` the exit code or absent (ST-44's three keys are kept, two added). `pending_source_read`: owned by ST-34, read and cleared here.

## SPEC-US-1: Run an authorized command, once, as authorized

#### RG-ST37-1.1 : Order of the take `@Property`
- **Ref:** US-1/AC-1.1 to 1.6, US-2/AC-2.4; RG-25.2, 25.4, 25.8 (N3-2)
- **External state:** git working copy; store; clock.
- **Simulator:** real temporary git repository, real store; `SimRepo` only for failing-git rows.
- **Formal:** the envelope for `g` does, in this order, stopping at the first refusal:
  1. take the lease (RG-ST37-2.1); refuse `gesture_running` if held;
  2. if `executing` is non-empty while the lease was free: close it as lost (RG-ST37-3.4) and **refuse this request** `gesture_outcome_recovered` ("the previous run's outcome was lost and is now `unknown`; ask again to rerun"); the request never launches in the same call (DA F-1);
  3. caller allowed (RG-ST37-1.2); else `gesture_not_yours`;
  4. taker rule; else `gesture_not_authorized` (reason named: absent, fingerprint, recipient, stale, closed);
  5. `playable(g)` from the live items and edges; else `gesture_not_playable` with blockers, authorization kept, `unknown` blockers count (INV-122);
  6. copy conforms (ST-44 `conform(revision, head, tracked_clean)`): `Missing`, `HeadMoved`, `TrackedModified` -> ST-44 stale writer (marker written, `authorized` cleared), refuse `gesture_revision_stale`; unreadable copy (git failing) -> refuse `gesture_copy_unreadable`, nothing decided, authorization kept;
  7. write `executing = {started}`, then **re-read** `authorized`, `stale`, `fingerprint`, recipient and status: any of them no longer valid -> clear `executing`, release, refuse `gesture_not_authorized` (DA F-2); only then launch and write `pgid`. A revoke that reads `executing` empty and writes after the recheck is the residual window of ST-44's field-level last-writer-wins (`ponytail:` store-level compare-and-set when it matters).
  Refusals 3 to 7 release the lease before answering. Nothing runs on any refusal.
- **Input** (`agents.gesture.run`): `--gesture <id>` (required), `--chantier <name>` (optional, the caller's declared work stream). The action checks that the id has the allowed charset and that the gesture exists **before** spawning the envelope (DA F-6, conformance). It then waits at most 10 s for the envelope's first line; past that it answers `taking: read the outcome with agents reply` (DA F-9).
- **Errors:** the explicit executable path outside the repository was refused at deposit (ST-33); not rechecked here.

#### RG-ST37-1.2 : Who may ask `@Invariant`
- **Ref:** US-1/AC-1.1, 1.5; RG-25.4 "Qui"
- **Formal:** `allowed(caller, g) <=> caller = pilot (UiUser) ∨ caller.session = g.session ∨ declared_chantier(caller) = g.chantier` (control characters stripped on both sides, as ST-44's identity rule). A gesture with no chantier (unverified depositor): any caller citing `g`. Declared, not proven (threat model).
- **Amended 2026-12-22**: names are never compared; work items are, by record key, `p-<hash>/<name>`.
  - The gesture's work item is one of three. **Key**: that of its proven depositor, else the one its copy's path names, else its declared chantier in the project that owns its checkout, when that project holds it. **None**: it declares no chantier and nothing ties it to one. **Unresolved**: it has one that no project can be found for (a name no project holds, a checkout gone or owned by no project, a session record gone).
  - The caller's: that of the session it proves; declaring another `chantier` or `project` is refused `gesture_identity_contradicted`. Without a proven session, the one its declared name designates: `name_ambiguous` when two projects hold it and no `project` is given; with `project`, that project's, held or not; none when no project holds the name.
  - The pilot may ask in all three cases, the depositing session in the first two (pilot, 2026-12-22: a declared identity, even the depositor's, does not open an unresolved gesture). Another caller: Key, the same key, else `gesture_not_yours`; None, a caller that designates none, else `gesture_not_yours`; Unresolved, `gesture_identity_unresolved`, the depositing session included.
  - Being allowed to ask is no go. The go holds for the order it sealed (command, scope, target, repository, copy, commit, directory; else `gesture_not_authorized`) and for the origin it sealed: the work item above and the project that owns the repository. Another origin, whoever asks, a caller step 3 refuses included: stale, reason `origin_changed`, the marker is written and the go cleared as for a moved head (step 6), refused `gesture_revision_stale`. A go sealed without an origin holds for none. An origin that cannot be read decides nothing: refused `gesture_copy_unreadable`, the go is kept. A gesture sealed again between the checks and the launch does not run (step 7).
  - `agents.reply`, `agents.gesture.show`, `agents.gesture.grant` and the wake notice apply the same origin rule: none of them presents such a go as valid.

#### RG-ST37-1.3 : Where and how the command runs `@Invariant`
- **Ref:** US-1/AC-1.1, 1.3; RG-25.2 (Q6 b), RG-25.4
- **Formal:** the command text of the gesture, byte for byte, is run by `sh -c`, working directory = the copy plus the stored relative directory; standard input `/dev/null`; standard output and error = the lease file (append); new process group; environment = the requesting process's environment **minus every `ARBITRE_*` variable**, plus `GIT_TERMINAL_PROMPT=0`, `GH_PROMPT_DISABLED=1`, `TF_INPUT=0` (DA F-4; which environment is a product question, Q-ST37-3). The command is never read from anything but the gesture whose fingerprint was authorized.

#### Case matrix: US-1

| # | Case | Type | State | Expected | Rule |
|---|---|---|---|---|---|
| 1 | B asks, A blocked, copy unchanged | Nominal | authorized | runs in A's copy, no new go | 1.1, 1.3 |
| 2 | session commits after go | Edge | head moved | refused stale, marker written, authorization cleared, playable | 1.1(6) |
| 3 | tracked file edited after go | Edge | dirty | same, reason `tracked_modified` | 1.1(6) |
| 4 | untracked or ignored file edited | Edge | dirty ignored | runs (residual risk accepted) | 1.1(6) |
| 5 | copy deleted | Error | absent | refused, authorization cleared | 1.1(6) |
| 6 | not authorized / fingerprint changed / recipient agent / stale marker | Error | each | `gesture_not_authorized`, nothing runs | 1.1(4) |
| 7 | other chantier asks | Error | | `gesture_not_yours` | 1.2 |
| 8 | blocker reopened since go | Error | not playable | refused, authorization kept, blockers listed | 1.1(5) |
| 9 | git failing | Error | | `gesture_copy_unreadable`, nothing changed | 1.1(6) |
| 10 | command waits for input | Edge | | stdin closed, ends or hits `D_exec` | 1.3, 3.1 |
| 11 | command text altered in the store after the go | Error | fingerprint differs | refused (taker rule) | 1.1(4) |
| 11b | revoke, send-back or redeposit between check and `executing` write | Edge | interleaved | recheck refuses, nothing runs | 1.1(7) |
| 11c | request recovers a lost run | Edge | lease free, `executing`, no outcome | outcome `unknown`/`lost` written, **this request refused `gesture_outcome_recovered`, no launch** | 1.1(2), 3.4 |

## SPEC-US-2: One run at a time

#### RG-ST37-2.1 : Lease `@Property`
- **Ref:** US-2/AC-2.1 to 2.3; RG-25.4; PROP-50, PROP-37
- **State:** concurrent requests, processes surviving their envelope, restarts. **Simulator:** real `sh` commands; envelope killed with `SIGKILL`; N parallel `exec` processes.
- **Formal:** `held(g) <=> try_lock(log(g))` fails. The lock belongs to the open file description shared by the command and its descendants (inheritance), so `held(g) <=> some process of the group lives (and still has the file open)`. At most one take succeeds per gesture at any time. The lease is released by the kernel when the last holder exits: no heartbeat, no PID guess.
- **Errors:** log file unopenable (permissions, full disk) -> `gesture_exec_unavailable`, nothing runs; a second take during a run -> `gesture_running`.

#### RG-ST37-2.2 : Restart and recovery `@Property`
- **Ref:** US-2/AC-2.3; RG-27.1
- **Formal:** `recover(g)` for a gesture with `executing` non-empty: lease held -> nothing (still running, lease kept); lease free and no `last_outcome` newer than `executing.started` -> outcome `unknown`, cause `lost`, then RG-ST37-3.2. Triggers: the start of every take (step 2, which then refuses, RG-ST37-1.1), the action `agents.exec.recover` (all gestures with `executing`), and the end of `interrupt` (RG-ST37-5.1). The reading of ST-44 derives "outcome lost, run `agents exec recover`" live from `executing` + free lease + no outcome (read-only, a `Probe` value, one added row in `reply.rs`). `serve` start and the go screen call the action: requirement on ST-36 and ST-38a (Dependencies). Idempotent.
- **Hook:** `serve` start calls the action through the refresh seam: one line, owned by ST-38a/ST-36 (the seam of `serve/refresh.rs`; ST-37 does not touch `serve/`).

#### Case matrix: US-2

| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 12 | two simultaneous requests | Edge | one `taken`, one `gesture_running` | 2.1 |
| 13 | envelope killed, command alive | Edge | lease still held; take refused; later outcome from recovery after the command ends | 2.1, 2.2 |
| 14 | envelope and command both gone | Edge | recovery: `unknown`/`lost` | 2.2 |
| 15 | recovery twice | Edge | one outcome | 2.2 |
| 16 | command forks a child that keeps running after the shell exits | Edge | lease held until the child ends | 2.1 |
| 17 | command redirects its own output away and daemonizes | Edge | lease may be free while the daemon lives: **documented ceiling** | 2.1 |

## SPEC-US-3: Outcome

#### RG-ST37-3.1 : Duration bound `@Property`
- **Ref:** US-3/AC-3.1; RG-25.4
- **Formal:** the envelope waits for the command and for the lease to be free (descendants). When `now - started >= D_exec`: stop the group (`SIGTERM`, then `SIGKILL` after a fixed grace of 5 s), outcome `unknown`, cause `timeout`. The stop is by group, only while the lease is held (a free lease means the group is gone, so a recycled group id is never signalled).
- **Clock:** the machine's clock; the tests use a short `D_exec` setting.

#### RG-ST37-3.2 : Settling rule `@Invariant`
- **Ref:** US-3/AC-3.2 to 3.4; AMB-29; PROP-50
- **Formal:** `settle(result, critical)`:
  - `success` -> authorization consumed, item `done` (author System), alert none;
  - `failure ∨ unknown` ∧ `critical` -> authorization consumed, item stays active and playable, alert;
  - `failure ∨ unknown` ∧ ¬`critical` -> authorization kept (`authorized` untouched), alert.
  `critical` = the target of the gesture is in `critical_targets`; an unreadable setting counts as critical (the safe side).
- **Write:** one atomic apply: `last_outcome`, `executing` cleared, `authorized` per the rule, status per the rule. Order: the outcome is written even when the copy check (3.3) fails to run.
- **Exit status:** a group stopped by us (timeout, interrupt) is `unknown` **whatever the shell's own exit status** (DA F-5); otherwise `0` -> success; any other, including death by signal not caused by us -> failure; stopped by us (timeout, interrupt) or no status (lost) -> unknown.

#### RG-ST37-3.3 : Copy after the outcome `@Property`
- **Ref:** US-3/AC-3.5; N3-5
- **Formal:** after the command, `conform(revision, head, tracked_clean)`; not `Conforming` -> `copy_changed = true`. No other effect (no cancellation, no stale marker).

#### RG-ST37-3.4 : Lost envelope `@Property`
- **Ref:** US-2/AC-2.3; RG-27.1
- **Formal:** lease free ∧ `executing` present ∧ outcome missing -> `result = unknown, cause = lost, copy_changed` computed as 3.3 if the copy is readable, else `false`; then 3.2.

#### RG-ST37-3.5 : Output file `@Invariant`
- **Ref:** US-3/AC-3.7
- **Formal:** `<data>/exec/<g>.log`, mode `0600`, created beside the store, appended across runs of the same gesture, one header line per run (`--- run <started> ---`); gesture id must match `[A-Za-z0-9._-]+` before use as a file name, else refusal.

#### Case matrix: US-3

| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 18 | `exit 0` | Nominal | success, done, consumed | 3.2 |
| 19 | `exit 3`, non-critical | Edge | failure, still authorized, alert | 3.2 |
| 20 | `exit 3`, critical | Edge | failure, consumed, playable, alert | 3.2 |
| 21 | `sleep` beyond `D_exec`, critical | Edge | group stopped, unknown, consumed | 3.1, 3.2 |
| 22 | same, non-critical | Edge | unknown, authorized, asked again later | 3.1, 3.2 |
| 23 | commit during the run | Edge | outcome kept, `copy_changed = true` | 3.3 |
| 24 | settings unreadable | Error | treated as critical | 3.2 |
| 25 | process killed by an outside signal | Edge | failure | 3.2 |
| 26 | outcome visible after restart | Nominal | `agents reply` shows it | 3.2 |

## SPEC-US-4: Nothing changes under a running command

#### RG-ST37-4.1 : Guards while `executing` `@Invariant`
- **Ref:** US-4/AC-4.1; RG-25.4; PROP-ST44-6
- **Formal:** while `executing` is non-empty ∧ lease held: withdraw, `done`, send-back, choose, redeposit are refused `gesture_executing` (ST-44 already tests `executing`; this story makes the field real). The field is the guard; the lease is the truth for recovery only.

#### RG-ST37-4.2 : Source read during a run `@Property`
- **Ref:** US-4/AC-4.2; RG-25.4; case 34 of the frame matrix
- **Formal:** a read that would close or reopen `principal(g)` while `executing` is set is stored in `pending_source_read` (ST-34's writer). After RG-ST37-3.2 the envelope applies it (ST-34's reconcile function) once, then clears it; no "done outside the executor" alert.
- **Dependency:** ST-34 contract not yet written; see Dependencies.

#### RG-ST37-4.3 : Copy in use `@Invariant`
- **Ref:** US-4/AC-4.3; N3-5
- **Formal:** `copy_in_use(copy) <=> ∃ gesture with that copy, authorized ∨ executing non-empty` (ST-39's `recoverable` calls it); a held lease also counts.

## SPEC-US-5: Interrupt

#### RG-ST37-5.1 : Interrupt `@Property`
- **Ref:** US-5/AC-5.1, 5.2; RG-25.12; Q3 iteration 3
- **Formal:** action `agents.gesture.interrupt` is `pilot_only` (absent from the CLI and MCP catalogues; accepted in `UiUser` context). Steps: `executing` empty or lease free -> refuse `gesture_not_running`; write `interrupt = {at}`; stop the group by `pgid` (as 3.1); the envelope, seeing `interrupt`, writes outcome `unknown`, cause `interrupted`, then 3.2. When the envelope is dead (lease held by survivors, or free), the action runs `recover(g)` after the stop so the outcome is written without waiting for a later take. `pgid` missing (take in progress) -> refuse `gesture_starting`, retry.
- **Not through `serve`:** the action itself signals the group from the recorded `pgid`; `serve` only dispatches the catalogue action (plan v4.1 collisions row).

#### Case matrix: US-5

| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 27 | interrupt a running critical gesture | Nominal | group gone, unknown, consumed, pilot decides | 5.1, 3.2 |
| 28 | interrupt when nothing runs | Error | refused with reason | 5.1 |
| 29 | interrupt from the CLI | Error | absent from the catalogue | 5.1 |
| 30 | command ignores `SIGTERM` | Edge | `SIGKILL` after 5 s | 3.1 |
| 31 | interrupt while envelope dead, command alive | Edge | group stopped; recovery writes `unknown` | 5.1, 2.2 |

## Dependencies

| Dependency | Type | Impact |
|---|---|---|
| ST-44 PR 1 (`conform`, `Extension`, `Outcome`, stale writer) and PR 3 (`agents.reply`) | Internal | Blocking: reused, not copied |
| ST-33 (deposit, `Settings.critical_targets`, `Repo`) | Internal | Blocking, merged |
| ST-34 (`pending_source_read`, reconcile) | Internal | Non-blocking until the last PR (RG-ST37-4.2); contract to agree |
| ST-36 (the go) | Internal | Not needed for tests (authorization created in `UiUser` context); **requirement on ST-36 and ST-38a: call `agents.exec.recover` at `serve` start and when the go screen opens** |
| ST-35 `serve` refresh seam | Internal | Recovery on start is one line owned by ST-38a/ST-36 |
| Foundation `Repo` (`head`, `tracked_clean`) | Internal | Merged; `worktree_*` not used |
| `libc` (workspace-declared) or the `kill` binary | External | Decision D-3 |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| CONFLIT-1 | archi "`serve` sends the signal" vs plan v4.1 "never by `serve`" | Who signals on interrupt | The plan wins: the pilot action signals from the recorded `pgid`; `serve` is only the dispatcher |
| CONFLIT-2 | archi "Reprise au démarrage de `serve`" vs plan "ST-37 does not touch `serve/`" | Where start-up recovery is wired | Recovery is an action plus a take-time step; the one-line hook belongs to the owner of `serve/refresh.rs` (ST-38a) |
| AMB-1 | RG-25.4 "`D_exec(scope)`" | Per scope or global | One setting (Q-ST37-1), recommendation recorded |
| AMB-2 | RG-25.4 "relançable sans le pilote" | Relaunch by whom | Stays `Authorized`; a session or the pilot asks again; never automatic |

## Decisions taken by the specifier (minor, reversible)

- **D-1** Interrupt writes its own field `interrupt` so no field has two writers.
- **D-2** Recipient/chantier check is by declared identity (no session registry before ST-38a).
- **D-3** Signalling a group: `libc::killpg` would add a use of an already declared dependency in `arbitre-agents`; the alternative is the `kill` binary with `-- -<pgid>` (archi wording, no dependency, a spawn per stop). Recommendation: the `kill` binary (no amendment; two calls per run at most).
- **D-4** Prompt-disabling variables: three fixed ones (RG-ST37-1.3); no user list.
- **D-6** `gesture_outcome_recovered` is a refusal, not a success: the session reads the new outcome by `agents reply` and asks again if it wants a rerun.
- **D-5** Log kept forever in V1, removed by ST-39 with the chantier (Q-ST37-2); `ponytail:` no rotation.

## Candidate invariants (C-TDD summary)

### @Invariant
- `INV-ST37-1` : `settle` is a total function of `(result, critical)` with the table of RG-ST37-3.2 — RG-ST37-3.2
- `INV-ST37-2` : the command run is byte-equal to the authorized gesture's command; the working directory is copy + stored relative directory — RG-ST37-1.3
- `INV-ST37-3` : `allowed(caller, g)` as RG-ST37-1.2 — RG-ST37-1.2
- `INV-ST37-4` : while `executing`, withdraw, done, send-back, choose, redeposit are refused — RG-ST37-4.1
- `INV-ST37-5` : `copy_in_use` true for authorized or executing gestures — RG-ST37-4.3
- `INV-ST37-6` : log file mode `0600`; id charset checked before use — RG-ST37-3.5
- `INV-ST37-7` : `interrupt` absent from CLI and MCP catalogues, accepted for `UiUser` — RG-ST37-5.1

### @Property
- `PROP-ST37-1` : N parallel takes of one gesture give exactly one run — real processes — RG-ST37-2.1
- `PROP-ST37-2` : lease held iff a process of the group lives, also after the envelope is killed — `SIGKILL` of the envelope — RG-ST37-2.1
- `PROP-ST37-3` : recovery after restart: held lease -> still running; free lease without outcome -> `unknown`/`lost`; idempotent — RG-ST37-2.2, 3.4
- `PROP-ST37-4` : every run ends with exactly one outcome written, whatever the end (exit, timeout, interrupt, lost) — RG-ST37-3.1 to 3.4
- `PROP-ST37-5` : order of the take: no refusal of steps 3 to 6 leaves the lease held or `executing` set; refusals 6 write the stale marker, refusal 5 and 9 keep the authorization — RG-ST37-1.1
- `PROP-ST37-6` : a source read received while running is applied once after the outcome — RG-ST37-4.2
- `PROP-ST37-8` : a request that recovers a lost run never launches in the same call — real processes, envelope killed — RG-ST37-1.1(2)
- `PROP-ST37-9` : an authorization withdrawn between check and `executing` write never leads to a launch — injected interleaving (a hook between steps 6 and 7) — RG-ST37-1.1(7)
- `PROP-ST37-7` : the group is stopped only while the lease is held — RG-ST37-3.1
