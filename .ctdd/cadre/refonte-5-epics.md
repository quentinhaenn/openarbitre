# Refonte chantier 5: serve daemon and the business modules

Source: `.ctdd/cadre/audit-2026-12-09.md` chapters 5 and 6, Part III "Chantier 5". Rules: `docs/decisions/engine-first-refonte.md` (everything revocable, contract thawed), `docs/decisions/tests-first-coder.md` (the owner writes skeleton and red tests per task, one fresh coder makes an epic green, no test touched). Ids ST-140 to ST-149, all used. Planning only: no code, nothing compiled. Each finding was read against `origin/main` (2026-12-09). Chantiers 1 to 4 are not merged, so names from them (`Principal`, `Dispatcher`, `fill_defaults`, decisions in `diff.summary`) are those of their epic files; the owner adapts the red tests to the final names before the coder starts.

## Verdicts (file:line on main)

| Finding | Verdict | Story |
|---|---|---|
| 5.1 `POST /api/<action>` runs as `UiUser` with no Touch ID | confirmed: `serve/routes.rs:307` (non pilot-only actions; a pilot-only one is refused at `:291` and runs gated at `gate.rs:375`) | ST-140 |
| 5.1 `Host`/`Sec-Fetch-Site` everywhere | confirmed in part: both are checked on every request (`routes.rs:181-189`) but an absent `Sec-Fetch-Site` passes (`expose.rs:42-44`) and a `/api/` write needs only an own `Origin` (`expose.rs:29-31`); only the pilot route demands `same-origin` (`:37-39`) | ST-140 |
| 5.2 `seen`/fingerprint bypass on `by_hand`, `decision` | confirmed in part: the fingerprint is compared for every gesture-bound action whose card reads (`gate.rs:350-361`) but skipped when it does not read (`:57`, `:351`); the forge re-read, critical proof and production confirm run for `agents.gesture.grant` only (`:362-365`), so a by-hand or a decision (`done`, `arbitre.item.choose`, `card.ts:187-193`) never re-reads the object | ST-142 |
| 5.3 `seen_version` u64 to `Number` | confirmed: FNV-1a u64 (`sources/src/forge.rs:78-83`), `Number(...)` at `card.ts:173`; `Value::Int` is i64, so `u64::try_from` (`gate.rs:177-180`) fails from 2^63 | ST-142 (UI half: chantier 6) |
| 5.3 no `ForgeObject.state == Open` in `fresh()` | confirmed: `gate.rs:142-156` compares the version only | ST-142 |
| 5.4 WebAuthn without `signCount` | confirmed: `core/src/presence.rs:104-110` stores none, `webauthn.rs:111-135` never reads the counter; the test at `:335` pins "counter zero or seven" | ST-143 |
| 5.5 zombie PTY | confirmed on two paths: a failed supervisor thread kills without waiting (`terminal.rs:184`); after the grace the loop ends with `ended` set though the child is not reaped (`:307-314`); no `Drop` | ST-144 |
| 5.5 `WouldBlock` truncation | confirmed: the master is `O_NONBLOCK` (`:216`), `input` is `write_all` (`:97-98`): a partial write is lost and the page gets an error | ST-144 |
| 5.5 polling at 80 ms | confirmed (`TerminalDock.tsx:14`; the server answers at once, `terminal_route.rs:150`); server half here (`wait`), UI half chantier 6 | ST-144 |
| 5.5 `/api/changes` saturates the 4 workers | false: a parked request holds no worker (`serve/mod.rs:284-289`, the reply closure owns the request). The real risk is slow handlers (forge read up to 5 s, `routes.rs:59`) and the new long-poll, so the pool serves the long-poll only | ST-144 |
| 5.6 `plan.capacity.show` declares `environment` as output | confirmed: input `vec![]` (`plan/src/lib.rs:949-954`), `environment` among the output props (`dayplan.rs:253`), the handler never returns it (`:268-285`); callers send it: `GetStarted.tsx:18`, `Environments.tsx:207`, and `arbitre_forecast.rs:442` (an inter-module call that chantier 1 ST-107 starts to check) | ST-145 |
| 5.6 `memory.search` `states`; `memory.answer` `domain`/`codomain` | confirmed on main: the lists are required (`arbitre_memory.rs:170-173`, `arbitre_memory_vocab.rs:161-162`), the UI omits them (`Questions.tsx:29`); fixed at the root by chantier 1 `fill_defaults`; here: regressions on the real catalogue | ST-145 |
| 6.1 mirror never written by `environment.show` | confirmed: the `show` arm returns before `mirror_write` (`arbitre_environment.rs:487-492` vs `:500`), against the promise at `calendar.rs:225-227`; the binding is written only when a poll runs `bind_done` (`:323-340`) | ST-146 (poll loss in `Environments.tsx`: chantier 6) |
| 6.2 `<date>/daily` collision | confirmed: one key per date for all environments (`draw.rs:147`); mixed items make the block `mixed_environments` and it is never written (`calendarsync.rs:75-93`) | ST-146 |
| 6.2 `own_blocks` | confirmed: dedupe and owner map by event id alone (`calendar.rs:92-112`) | ST-146 |
| 6.2 `reconcile` on environment change | confirmed: groups by key only (`reconcile.rs:42-47`), never reads `environment`: two accounts holding the same key lose one block, a moved item is not moved | ST-146 |
| 6.3 pro meetings subtracted from personal | confirmed: union read (`calendar.rs:63-70`), `Event` has no environment (`agenda.rs:40-52`), `read_days` subtracts all (`day.rs:206-224`) | ST-147 |
| 6.3 `capacity-personal = 0` corrupt in `revalidate` | confirmed: `plan/src/lib.rs:1067` applies `decode_capacity` (1..1440) to every settings record; `personal` may be 0 (`dayplan.rs:50-56`) | ST-145 |
| 6.3 `Today.tsx` buttons overwrite the permanent capacity | confirmed in part: no per-date override exists, `plan.capacity.set` takes a weekday or the default only (`dayplan.rs:235-250`); UI half chantier 6 | ST-147 |
| 6.4 recurring blocks subtracted twice | confirmed in a narrower form: a block has no environment, so each pool deducts it (`arbitre_forecast.rs:435-452`, called per environment at `:519`; `dayplan.rs:150-164`); within one pool, once | ST-147 |
| 6.4 cycles not isolated by project | confirmed: targets and totals keyed by milestone name (`arbitre_forecast.rs:767-794`) | ST-147 |
| 6.4 `--repo` ignored on milestones | confirmed: only epics filter by repo (`:855`) | ST-147 |
| 6.4 foreign milestones in the Gantt | UI (`gantt.ts`); the data half (a `repo` on each milestone row) is in ST-147 | ST-147, chantier 6 |
| 6.5 `prs.rs` leaks the token | false: `prs.list` and `prs.merge` use the token of the account bound to the environment, "never the ambient one" (`wiring/prs.rs:233-253`, `:260`, `:416`) | none |
| 6.5 `connect.rs` leaks | false: the login child has the token variables removed (`connect.rs:92-94`) | none |
| 6.5 `sources.refresh` leaks | confirmed: reads with the ambient `gh` (`wiring/sources.rs:121`, `forge.rs:159,167`); the gate's go re-read too (`routes.rs:51`, `gate.rs:147`) | ST-148 |
| 6.5 `inbox.accept` loses `proposal_to` | confirmed gap, by design of ST-94 (the descriptor says "status stays new", `inbox/src/lib.rs:736`); the target is cleared with the proposal (`:529-585`) | ST-145 (question 4) |
| 6.6 UI bugs (`SetupPanel.tsx`, `Overview.tsx`, `xtermCsp.ts`) | not checked: UI, chantier 6 | none |
| Deferred: `UntrustedClient` to HTTP | built nowhere yet | ST-140 |
| Deferred: `LocalCli` hole | open: `reach::allowed(None, ..)` is `Ok` (`memory/src/reach.rs:14-30`); `call.rs:16-19` makes an empty variable no caller; the PTY has no `ARBITRE_*` (`terminal.rs:225-232`), so the pilot's shell and an agent that unsets the variable look the same | ST-141 |
| Deferred: pilot terminal reads threads | `agents.orchestrator.thread` is not pilot-only (`agents_orchestrator.rs:179`) and is refused to any proven session (`:351`); chantier 4 ST-136 refuses `LocalCli`, so the terminal needs a proof | ST-141 |
| Deferred: record reviews (`verdict.rs`) | confirmed dead: `Review`, `resolve`, `key` have no caller outside their tests; no action writes a review | ST-149 |
| Deferred: does `prs.merge` read `decisions` | no: the gate feeds it `decision_state`/`decision_rules` from the summary's `verdict` and `rules` only (`gate.rs:270-334`); `decisions` does not exist before chantier 2 ST-118 | ST-149 |

Count: 24 confirmed (7 in part), 3 false, 1 by design (the `inbox.accept` descriptor, also counted confirmed as a gap), 5 UI halves deferred, of which 3 not checked.

## The HTTP principal table (ST-140; question 1)

| Request | Evidence | Principal |
|---|---|---|
| `POST /api/pilot/<a>` | pilot origin, gate passed (window, proof where required) | `Pilot` |
| `GET /api/<read>` | `Sec-Fetch-Site: same-origin`, own `Host` | `Pilot`, reads only: a GET cannot run a mutating action (`routes.rs:288`) |
| `POST /api/<write>` | own `Origin` and `Sec-Fetch-Site: same-origin` | `LocalCli` |
| any other `/api/` request that passed `Host` | no page evidence (curl, script) | `UntrustedClient`: reads allowed, every write refused `principal_forbidden` |
| CLI, no session, no proof | n/a | `LocalCli`; memory refuses it (ST-141) |
| CLI in a PTY opened by `serve` | token digest matches | `Pilot` for reads; the CLI never admits `pilot_only` |

Ceiling, stated in the code with `ponytail:`: every header is free for a local process; Touch ID is the only real boundary for pilot actions.

## Epics, stories, tasks

### E5-A Serve daemon (audit chapter 5)
- ST-140 HTTP principal split (full, M). T-1 `principal_of_request` pure, T-2 `/api/` through the Dispatcher with it, T-3 gate and presence calls as `Pilot`. Needs chantier 1 ST-105 and ST-107.
- ST-141 `LocalCli` hole and the pilot terminal (full, M). T-1 terminal token, T-2 CLI builds `Pilot` from it, T-3 CLI never admits `pilot_only`, T-4 flip the memory pin, T-5 thread read rule. Needs ST-140, ST-144 (same file), chantier 3 ST-120, chantier 4 ST-136.
- ST-142 gate hardening (full, M). T-1 version as string, T-2 `Open`, T-3 re-read for by-hand and decision, T-4 unreadable card refused. No dependency.
- ST-143 WebAuthn `signCount` (full, S-M). T-1 field, T-2 check, T-3 persist. No dependency.
- ST-144 terminals: long-poll, writes, reaping (std, M). T-1 `Condvar` and `out(wait)`, T-2 route and pool, T-3 write loop, T-4 reaping. No dependency.

### E5-B Action parity and small repairs
- ST-145 conforms and small repairs (light, S). T-1 `capacity.show` input, T-2 HTTP regressions for memory, T-3 `revalidate` per record, T-4 `inbox.accept` target. T-1 must merge no later than chantier 1 ST-107 (its inter-module check refuses the forecast call at `arbitre_forecast.rs:442` otherwise).

### E5-C Environment isolation (audit chapter 6)
- ST-146 calendar and Google mirror (full, M). T-1 mirror and bind on show, T-2 key with environment, T-3 `own_blocks` by account, T-4 `reconcile` by environment. No dependency.
- ST-147 capacity and forecast (std, L; two coder runs: T-1 to T-3, then T-4). T-1 events carry an environment, T-2 day override, T-3 block environment, T-4 forecast keys and repo filter. After ST-145 and ST-146 (same files).
- ST-148 forge reads bound to the environment account (full, M). T-1 account forge, T-2 `sources.refresh`, T-3 gate re-read. No dependency.

### E5-D Decision review
- ST-149 review recording and the merge read (full, M). T-1 digest, T-2 `diff.review`, T-3 `diff.summary` resolves, T-4 gate fails on a rejected decision. Hard: chantier 2 ST-118. After ST-142 (`gate.rs`).

## Order and dependencies

| Story | Needs | Kind |
|---|---|---|
| ST-145 T-1 | none; before chantier 1 ST-107 | free, urgent |
| ST-143, ST-144, ST-142 | none | free |
| ST-140 | chantier 1 ST-105, ST-107 | hard |
| ST-141 | ST-140, ST-144; chantier 3 ST-120; chantier 4 ST-136 | hard |
| ST-146 | none | free |
| ST-147 | ST-145, ST-146 | same files |
| ST-148 | none (calls `owner` of `arbitre_forecast.rs`, unchanged) | free |
| ST-149 | chantier 2 ST-118; ST-142 | hard, same file |

Suggested order: 145, 143, 144, 142, 146, 147, 148; then 140, 141 once chantiers 1, 3, 4 are on main; then 149 once chantier 2 is.

## Coder briefs

- **E5-A**: the owner's red-test commit (skeletons and tests of ST-142, 143, 144, then ST-140, 141 when unblocked) and the five `04_plan.md`; nothing else. Order 142, 143, 144, 140, 141. "Make green, touch no test"; the owner runs `git diff --name-only <start>..HEAD` on return. ST-140 and ST-141 test names depend on chantier 1 and 4: the owner adapts them first.
- **E5-B**: the ST-145 red tests and plan. One coder.
- **E5-C**: red tests and plans of ST-146, ST-147, ST-148 in that order. ST-147 in two runs (T-1 to T-3, then T-4), the diff checked between runs.
- **E5-D**: the ST-149 red tests and plan, once chantier 2 ST-118 and ST-142 are on main; the coder reads `crates/diff/src/verdict.rs`, `summary.rs` (as ST-118 left it), `wiring/diff.rs` and `serve/gate.rs` only.

Checks per story, listed in each PR body: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q` for each touched crate (cli, core, plan, memory, inbox, diff, sources); `arbitre diff summarize` before the push. Once before the last push of the epic: `cargo test -q --workspace --all-features`.

## Deferred

- **Deferred to chantier 6** (nothing under `crates/web/ui` changes here): `card.ts:173,198` sends `seen.version` as a string (the server accepts both until then); `TerminalDock.tsx` calls `out` with `wait` instead of polling at 80 ms; `Environments.tsx` polling after the OAuth return; `Today.tsx` `- / +` call `plan.capacity.set` with `date` and show base against net; `gantt.ts` filters milestones by the new `repo` field; `SetupPanel.tsx`, `Overview.tsx`, `xtermCsp.ts` (6.6, not checked); the UI-input guard (chantier 1 deferred); `Prs.tsx` shows `diff.review` and sends it through `/api/pilot/`; every UI write that needs the pilot's identity (formerly `UiUser`, now `LocalCli`, authored `cli`) moves to `/api/pilot/`: list them when chantier 6 starts.
- A persistent proof for terminals outside `serve`: not planned.
- A review tied to a symbol rather than a digest (`Locator::Symbol`): after chantiers 2 and 3.
- A real-store check of ST-146 and ST-147 on a read-only copy of the pilot's store, like ST-106 T-5: before merge, not a test.

## Open questions for the pilot

1. **GET from the page as `Pilot`.** The UI reads threads and memory through `GET /api/`; as `LocalCli` the strict memory rule and chantier 4 ST-136 would blind it. Default: same-origin GET is `Pilot` (reads only). Alternative: `LocalCli` everywhere and the thread read moves behind `/api/pilot/` (Touch ID to read a chat).
2. **Strict `LocalCli`.** Default: a no-proof CLI is refused every memory scope (closes the hole; the pilot uses memory from a terminal opened in the interface). Alternative: read any scope, write none. A persistent proof outside `serve` is not offered (same user, an agent could read it).
3. **Decisions and the merge.** Default: a `rejected` decision fails `prs.merge`; `to_review` does not. The critical-target proof stays on `grant` only.
4. **`inbox.accept` target.** Default: it also sets the status to `proposal_to` (`story`, `backlog`, `drop`) like `inbox.triage`. Alternative: keep "status stays new".
5. **Environment of a recurring block.** Default: absent means `employer`; a personal block says so. Legacy blocks then stop being deducted from `personal`.
6. **Terminal writes in memory.** A terminal-proven `Pilot` writes memory authored `user`, verified. Say if it should be `cli`, unverified.
7. **Authorship of page writes.** Writes from the page are stored as `cli`, not `ui`: accepted?

## Pilot decisions (2026-12-11), after the devil's advocate against main 863d6b47

Chantiers 1 to 4 are merged: every hard dependency above is met. The devil's advocate re-read every plan against main; its findings are applied in each `04_plan.md` (amendment section) and summed up here.

1. **`Pilot` over HTTP rests on the presence window secret**, never on `Sec-Fetch-Site` (any local process can send it). A request carrying a valid `X-Arbitre-Presence` is `Pilot` (reads and writes, kg `by: pilot`). Without it: `LocalCli` when the page evidence holds (own `Origin`/`Sec-Fetch-Site`), `UntrustedClient` otherwise (reads only). Questions 1 and 7 closed.
2. **`LocalCli` keeps the chantier 3 rule** (`refonte-3-epics.md:10`: it reads the whole environment). No terminal token: it would leak to any agent started by hand in that terminal. ST-141 shrinks to closing `exec-envelope --as-pilot` (a hidden flag any local process can pass) and stating the residual hole with `ponytail:`. Questions 2 and 6 closed.
3. **A `rejected` decision fails `prs.merge`**, `to_review` does not (already in `gate.rs:336-345`; ST-149 makes it reachable by resolving reviews in `diff.summarize`).
4. **`inbox.accept` applies `proposal_to`** as the status, like `inbox.triage`.
5. **A recurring block with no environment counts for `employer`**; a personal block says so. An account bound to both environments deducts its events from both pools. A mirror block carries its environment in its key, never inferred from the account.
6. **`card.ts` string version stays in chantier 6**; the server accepts both forms meanwhile.

Scope changes from the devil's advocate: ST-145 T-2 dropped (memory v1 actions removed by chantier 3) and T-1 reduced to the output schema; ST-141 T-1 to T-5 replaced (see 2); ST-142 requires a fingerprint for the `authorize` form only and re-reads on `arbitre.item.choose` only (a `done` after a by-hand merge must pass); ST-144 parks the `out` reply on the terminal like `changes.rs` (no new pool) and reaps on the EOF path too; ST-146 keys every mirror block with its environment; ST-148 also binds the agents forge (`agents_end.rs`) and the exec envelope; ST-149 resolves reviews in `diff.summarize` and keeps T-4 to the reason suffix.

Order: 145, 143, 144, 142, 148, 149, 146, 147, 140, 141. Pull requests: E5-B repairs (145), E5-A1 serve hardening (143, 144, 142), E5-C environments (148, 146, 147), E5-D review (149), E5-A2 principals (140, 141).
