# Functional specifications: ST-53, Pull requests for me (list and merge)

## Traceability
- Source: `01_story.md` (this folder); frames 05a to 05c; ST-36 specs (`gate::go`, presence window), ST-34 (`Forge`, `Gh`), ST-38a (session record, `branch`), ST-39 (work item phases).
- Code read at `368db29`: `crates/core/src/{ports,module,catalog}.rs` (`Forge` is read only: `ForgeObject` carries state, version, head, passed; no checks, no title, no mergeability), `crates/sources/src/forge.rs` (`Gh::run`, fixed argv, 5 s timeout), `crates/cli/src/serve/{routes,gate,presence,refresh}.rs`, `crates/cli/src/wiring/{agents_session,sources}.rs`, `crates/web/ui/src/{store,api,greyed,presence}.ts*`.
- Date: 2026-12-07. Status: DRAFT v3 (folds DA iteration 1, F-1 to F-13: `05_da_review.md`, and Quentin's answers of 2026-12-07: merge commit only, one account per environment). Written in English. Rule ids `RG-ST53-n.m`.
- Answers of Quentin (2026-12-07) are in `arbitrations.md`: A-1 both roles, A-2 merge commit only, A-3 refuse running and none, A-4 warn only, A-5 one account per environment, A-6 window only. A-7 stays a default.

## Glossary

| Term | Definition |
|---|---|
| pull request, PR | An open GitHub pull request, named by its **locator** `owner/repo#n` (ST-33 grammar; segments `[A-Za-z0-9._-]`, never `.`/`..`, `n` without a leading zero). |
| for me | Open PR where the reading account is an assignee **or** a requested reviewer (A-1 default). `roles` of a row: `assignee`, `review_requested`, one or both. |
| head | The commit id (40 hex) at the tip of the PR's branch. The pilot's merge is bound to the head the pilot saw. |
| checks | `none` (no check at all), `pending`, `success`, `failure` (any `failure` or `error`), from GitHub's rollup of check runs and commit statuses; `items` = each check's name and state. |
| mergeable | GitHub's own verdict: `mergeable`, `conflicting`, `unknown` (not computed yet). |
| merge state | GitHub's `mergeStateStatus`, lowercased: `clean`, `unstable`, `blocked`, `behind`, `dirty`, `draft`, `has_hooks`, `unknown`. |
| mergeability verdict | `Mergeable` or `Refused(id)`: the pure result of `decide` over a PR, the head the pilot saw and the merge input. |
| environment | `employer` or `personal` (the closed set of ST-41, `ENVIRONMENTS`). Here it picks the GitHub account; a PR is not mapped to a project. |
| account | record `prs/account/<environment>` (`login`), written by `prs.account.set`; the adapter turns it into a token with `gh auth token --user <login>` at each call and gives it to the `gh api` child as `GH_TOKEN`. Never the ambient account. |
| `PullForge` | The port of this story (`list`, `get`, `merge`; each call takes the account's token), in `arbitre-prs`; adapter `GhPulls`, simulator `SimPullForge`. Distinct from `Forge` (ST-A1), which stays read only and unchanged. |
| viewer | The GitHub login the adapter reads as (the signed-in `gh` account). |
| holder | The session whose `branch` equals the PR's head branch, for a same-repository PR only. Computed by the interface from `agents.session.list`; never stored. |
| merge record | `prs/merge/<id>`: `environment`, `locator`, `head`, `method` (`merge`), `title`, `merge_sha`, `at`; written once per successful merge. |
| pilot route | `POST /api/pilot/<action>` (ST-36); the gate is `gate::go`. |

## SPEC-US-1: The list

**RG-ST53-1.1 : The list is one bounded read** `@Property`
- **Réf AC:** AC-1.1, 1.5
- **Pre:** module `prs` enabled; input `{environment}`; the environment has an account (RG-ST53-5.1); the adapter can run `gh`.
- **Post:** `prs.list` returns `{environment, viewer, prs[], truncated, read_at}`. At most **50** PRs (`truncated = true` when GitHub reports more). One GitHub call for the whole list (GraphQL search), never one call per PR. Each PR is `{locator, url, title, author, base, head_ref, head, draft, cross_repo, mergeable, merge_state, checks{state, items[{name, state}]}, review, roles[], additions, deletions, updated_at}`.
- **External state:** GitHub; simulator `SimPullForge` (rows, per-call failure injection).
- **Formal:** `|prs| ≤ 50 ∧ (more exist ⇒ truncated)`; `prs` has no duplicate locator; `roles` non-empty.
- **Errors:** `gh` missing or unreachable → refusal `forge_unreachable`; GraphQL error or unparsable answer → refusal `forge_failed` with GitHub's message (control characters stripped); rate limit → `forge_failed`, message starts `rate limit`; timeout → `forge_failed` `timeout after N ms`. Never a partial list.

**RG-ST53-1.2 : For me** `@Invariant`
- **Réf AC:** AC-1.1
- **Formal:** a PR is listed iff `state = open ∧ (viewer ∈ assignees ∨ viewer ∈ requested reviewers)` **(A-1, decided)**; both reasons give one row with both roles (dedupe by locator). Closed and merged PRs are never listed.
- **Errors:** a search hit that is not a pull request (an issue) is skipped.

**RG-ST53-1.3 : Check rollup** `@Invariant`
- **Réf AC:** AC-1.2
- **Formal:** `checks.state` maps GitHub's rollup state: none reported = `none`; `SUCCESS` = `success`; `FAILURE`/`ERROR` = `failure`; `PENDING`/`EXPECTED` = `pending`; any other word = `pending` (never success). `items` are for display. Item names are data, truncated to 120 characters, control characters removed. At most 50 items kept; more → state computed over all, items cut.
- **Errors:** an item of unknown shape is kept with state `pending` (never counted as success).

**RG-ST53-1.4 : Why it cannot be merged yet** `@Invariant`
- **Réf AC:** AC-1.3
- **Formal:** `blocker(pr)` is the first of, in this order: `draft`, `conflicting`, `unknown` (mergeability not computed), `checks failing`, `checks running`, `no checks` **(A-3, decided)**, `behind` (`merge_state = behind`), `blocked` (`merge_state ∈ {blocked, unstable, dirty, unknown, has_hooks}`), else none. It is the same function as the merge guard (RG-ST53-3.3): the screen and the refusal never disagree.

**RG-ST53-1.5 : Viewer shown** `@Invariant`
- **Réf AC:** AC-1.4
- **Formal:** the answer always carries `viewer` (the login GitHub reports for the token) and `environment`; the interface shows "Reading as <viewer>" above each environment's list and in the merge confirmation ("Merge as <viewer> (<environment>)").

**RG-ST53-1.6 : Old list is labelled** `@Property`
- **Réf AC:** AC-1.6
- **Formal:** the interface keeps the last good answer with its `read_at`; on a refusal it shows the message and the old list marked "as of <time>"; it never merges from an old list: the merge button is disabled while the list is old and re-enabled by the next good read.

**RG-ST53-1.7 : Reading is single-flight and bounded** `@Property`
- **Réf AC:** AC-1.6 (a slow GitHub must not starve the interface; DA F-7)
- **Formal:** concurrent `prs.list` calls **for the same environment** share one run (the `refresh::joined` pattern); a flight is never shared across environments (it would hand one account's list to the other); the list timeout is 10 s. The merge has its own 8 s call timeout and is never joined.

## SPEC-US-2: The session that holds a PR

**RG-ST53-2.1 : Holder** `@Invariant`
- **Réf AC:** AC-2.1, 2.2, 2.3
- **Formal:** `holder(pr, sessions) = s` iff `s.branch = pr.head_ref ∧ ¬pr.cross_repo`, else none. `s.branch` is the ST-38a `oa/<chantier>/<id>` branch. Attribution is display only: it never grants or denies a merge on the server. Two sessions with one branch cannot occur (branch embeds the unique session id); if it happens, the most recently started wins.
- **Errors:** `agents.session.list` unavailable (agents module off, call fails) → every PR says "No session", plus a one-line notice "sessions unavailable"; the list itself is unaffected.

**RG-ST53-2.2 : Merge while the session works** `@Property`
- **Réf AC:** AC-2.4
- **Formal:** if the holder's state is `active` or `waiting_permission`, the interface asks one confirmation naming the session before calling the merge; the server does not know it (interface rule only, DA F-5).
- **Work item cycle warning (A-4 default):** if the holder's work item has a phase not `validated` (`agents.chantier.show`), the same confirmation names the first unvalidated phase. The merge is allowed; ST-39 AC-3.3 ("cycle bypassed") will fire afterwards.

## SPEC-US-3: The merge

State per PR (what `decide` reads), not a stored machine: `open → merged` is GitHub's; this story adds none.

**RG-ST53-3.1 : Pilot-only, behind presence** `@Invariant`
- **Réf AC:** AC-3.1, 3.2
- **Formal:** the action `prs.merge` is `pilot_only` (so `check_pilot` refuses every author but `UiUser`, the generic route answers `presence_required`, CLI and MCP never offer it) and runs only through `POST /api/pilot/prs.merge`, i.e. through `gate::go`, whose first check is the open presence window. No new gate branch, no proof beyond the window (A-6, decided); the action input has **no field named `id`** so the gate does not mistake it for a gesture card.
- **Errors:** window closed → `presence_required` (existing); author not `UiUser` → `pilot_only` (existing).

**RG-ST53-3.2 : Input** `@Invariant`
- **Réf AC:** AC-3.3, 3.5
- **Formal:** `prs.merge` takes `{environment, locator, head, title, message}`. `environment` is `employer` or `personal`. `locator` matches the grammar; `head` is 40 lowercase hex; `title` is 1 to 256 characters, no line break, no control character; `message` is 0 to 20000 characters, no NUL; `message` may be empty, `title` may not.
- **Errors:** any violation → usage error refusal `pr_input_invalid` before any network call (an action cannot return a usage error).

**RG-ST53-3.3 : The merge guard `decide`** `@Invariant`
- **Réf AC:** AC-3.3, 3.4
- **Pre:** `pr` read now (RG-ST53-3.4), `head` the pilot saw.
- **Post:** `Mergeable` iff all hold, else the **first failing** refusal in this order:

| # | Condition to pass | Refusal id (refusal) |
|---|---|---|
| 1 | `pr.state = open` | `pr_not_open` (merged: message says "already merged") |
| 2 | `pr.head = head` | `pr_head_moved` |
| 3 | `¬pr.draft` | `pr_draft` |
| 4 | `pr.mergeable ≠ conflicting` | `pr_conflict` |
| 5 | `pr.mergeable ≠ unknown` | `pr_mergeability_unknown` (ask again in a moment) |
| 6 | `checks.state ≠ failure` | `pr_checks_failed` |
| 7 | `checks.state ≠ pending` | `pr_checks_pending` (A-3: refused) |
| 8 | `checks.state ≠ none` | `pr_checks_missing` (A-3: refused) |
| 9 | `merge_state = clean` | `pr_behind` if `behind`, else `pr_blocked` |

  Rows 6 to 8 and 3 to 5 and 9 are exactly `blocker` of RG-ST53-1.4 (INV-ST53-2).
- **Errors:** none beyond the table. Pure: no I/O, no clock.

**RG-ST53-3.4 : Read fresh, then merge on the head** `@Property`
- **Réf AC:** AC-3.3, 3.7
- **External state:** `PullForge`; `SimPullForge` (rows mutable between calls, per-call failures).
- **Sequence** (inside the action, after the gate): (1) `get(locator)`; (2) `decide`; (3) `merge(locator, head, title, message)` with method **merge commit** (A-2, decided; no other method exists). The merge call always carries `sha = head` (GitHub then refuses if the head moved between 1 and 3: the check-then-merge race is closed on GitHub's side, not by us). The adapter sends `merge_method=merge`, `sha`, `commit_title`, `commit_message` **always**, so GitHub's default message (which would copy the PR description) is never used (DA F-3). Every step of the sequence uses the token of `environment`'s account.
- **Outcomes:** GitHub 200 → merged. 409 (sha mismatch) → `pr_head_moved`. 405 → `pr_merge_refused` with GitHub's message (the repository's rules say no: required review, required check, method not allowed, conflict found late). 422 → `pr_merge_refused`. 403 → `pr_forbidden` (the account may not merge here). 404 → `pr_not_found`. Unreachable → `forge_unreachable`, nothing known to have been merged. `get` failing at step 1 → the same ids, nothing sent.
- **Unknown outcome (RG-ST53-3.5)** below.
- **Errors:** all refusals leave **no** write.

**RG-ST53-3.5 : A lost answer is verified** `@Property`
- **Réf AC:** AC-3.7
- **Formal:** if step 3 ends with timeout or an unparsable answer (the request may have reached GitHub), the action reads the PR once more: `state = merged` → success (`merge_sha` from that read); `state = open` → refusal `pr_merge_unconfirmed` ("not merged as far as GitHub says; refresh and retry"); read fails → refusal `pr_merge_unconfirmed` ("cannot tell; check GitHub"). It never answers plain success without a `merged` read or a 200, and never answers plain failure for a timeout.

**RG-ST53-3.6 : Record of a merge** `@Invariant`
- **Réf AC:** AC-3.6
- **Post:** on success one write `prs/merge/<id>` with `environment`, `locator`, `head`, `method = merge`, `title`, `merge_sha`, `at` (author `UiUser`), in the module's namespace, never rewritten. A failure to write after a successful merge is **not** an error of the merge: the answer is success with `recorded = false`, and the message says the record is missing (GitHub is the truth, DA F-12).
- **Errors:** none for the merge; `recorded = false` otherwise.

**RG-ST53-3.7 : The shell arguments are fixed** `@Invariant`
- **Réf AC:** global rule "text is data"
- **Formal:** the adapter never builds a shell command; a token only travels in the child's `GH_TOKEN` variable, never in an argument, a log line, an error message or the store; it runs `gh api ...` with a fixed argument vector. Free text (`title`, `message`) is passed **only** with `-f key=value` (raw string), never `-F` (which would read `@path` as a file and put its content in the commit message: DA F-2). The GraphQL query is a constant; the search qualifier uses the viewer login read from the same answer or `@me`; locator parts are validated by the ST-34 `segment_ok`/`number_ok` rules.
- **Errors:** locator outside the grammar → `pr_input_invalid` before any process starts.

## SPEC-US-5: Accounts

**RG-ST53-5.1 : One account per environment, no fallback** `@Invariant`
- **Réf AC:** AC-5.1, 5.3, 5.5
- **Formal:** every `PullForge` call carries the token of exactly one environment's account, obtained by `gh auth token --user <login>` run with `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` removed; the `gh api` child gets that token as `GH_TOKEN` and the same other two variables removed. No account record for the environment: refusal `pr_account_unset`, no `gh` call. There is no code path that reads with the ambient account.
- **Errors:** `gh auth token` fails or prints nothing: `pr_account_unavailable` ("<login> is not signed in; run gh auth login"); an unknown environment word: `input_invalid`.

**RG-ST53-5.2 : Setting an account is pilot-only** `@Invariant`
- **Réf AC:** AC-5.2
- **Formal:** `prs.account.set {environment, login}` is `pilot_only` (same route and gate as the merge; input has no `id`). `login` matches GitHub's grammar: 1 to 39 characters of `[A-Za-z0-9-]`, not starting or ending with `-` (so it cannot pass for an option). It writes `prs/account/<environment>` field `login` (last write wins). An empty login is refused; removing an account is not offered.
- **Errors:** window closed: `presence_required`; login outside the grammar: refusal `pr_input_invalid`.

**RG-ST53-5.3 : The accounts are readable** `@Invariant`
- **Réf AC:** AC-5.1, 5.3
- **Formal:** `prs.account.list` (read) returns `{accounts: [{environment, login}]}` for the set ones; it never returns a token. The interface uses it to show which environment lacks an account.

## SPEC-US-6: What the frames require (interface rules, no server field beyond the above)

**RG-ST53-6.1 : Data the frames need** `@Invariant`
- **Réf AC:** AC-6.1, 6.3, 6.4
- **Formal:** the row and the panel use only fields of `prs.list` (title, `locator`, `additions`, `deletions`, `roles`, `updated_at`, `checks.items`, `merge_state`) plus the two open reads of the interface (sessions, requests). Nothing in 05a to 05c needs another server field. Role words shown: `review_requested` = "Review requested", `assignee` = "Assigned".

**RG-ST53-6.2 : Project of a row** `@Invariant`
- **Réf AC:** AC-6.2
- **Formal:** `project(pr)` = the project of `holder(pr)` (ST-49 placement of the session), else the project of the first active request whose objects cite `code_review:<locator>`, else none ("No project"). Never guessed from names. Display only.

**RG-ST53-6.3 : Exclusive merge state** `@Invariant`
- **Réf AC:** AC-6.5
- **Formal:** `agent_request(pr, requests)` = the active request of scope merge whose objects cite `code_review:<locator>`; if present the state is "Agent merge requested #<short id>", the Merge now and Hand to an agent controls are not rendered and "Open the agent's request" goes to that request; else the state is "Direct merge (by you)". Interface rule only: the server's `prs.merge` does not know it (ST-57 owns the server-side exclusion and the stale marking), recorded in A-9.

**RG-ST53-6.4 : Footer sentence and the one-touch rule** `@Property`
- **Réf AC:** AC-6.6, 6.7
- **Formal:** window closed: "Touch ID once, then the window stays open. ..."; open: "No Touch ID needed (window open). ...". A merge with the window closed runs `ensureWindow` once (the existing prompt), then the merge; no proof is attached to the merge itself.

## SPEC-US-4: Seam for the decision summary

**RG-ST53-4.1 : Keyed, greyed, never blocking** `@Invariant`
- **Réf AC:** AC-4.1, 4.2
- **Formal:** a PR row exposes `locator` and `head` and nothing else for the summary; a violated rule that blocks the merge (README 05a item 3) is the summary slice's rule and will enter `decide` as an input then, not now; the panel's two sections render through the existing `NotYet` with a greyed id `prsSummary` (story: epic 3, "Decision summary of a pull request"). `decide` takes no summary input. When epic 3 lands it adds a reader keyed `(locator, head)` and a rule of its own; no field of `prs.list` or `prs.merge` changes.

## Matrix of cases

| # | Case | Type | Input / state | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Clean PR, window open | Nominal | success, mergeable, clean, head as seen | merged, record written, `recorded = true` | 3.3, 3.4, 3.6 |
| 2 | Window closed | Error | any | `presence_required`, no GitHub call | 3.1 |
| 3 | Called from CLI or MCP | Error | author not `UiUser` | `pilot_only`; absent from `--help` and `tools/list` | 3.1 |
| 4 | Head moved after listing | Error | PR has a new commit | `pr_head_moved`, no merge | 3.3 |
| 5 | Head moves between read and merge | Race | read ok, PUT with old sha | GitHub 409 → `pr_head_moved`, no merge | 3.4 |
| 6 | Draft | Error | draft | `pr_draft` | 3.3 |
| 7 | Conflict | Error | conflicting | `pr_conflict` | 3.3 |
| 8 | Mergeability not computed | Edge | unknown | `pr_mergeability_unknown`, no merge | 3.3 |
| 9 | Checks failing | Error | failure | `pr_checks_failed` | 3.3 |
| 10 | Checks running | Error | pending | `pr_checks_pending` (A-3) | 3.3 |
| 11 | No checks | Edge | none | `pr_checks_missing` (A-3) | 3.3 |
| 12 | Required review missing | Error | merge_state blocked | `pr_blocked` | 3.3 |
| 13 | Behind base | Error | behind | `pr_behind` | 3.3 |
| 14 | Already merged (double click) | Edge | state merged | `pr_not_open` "already merged" | 3.3 |
| 15 | Closed, not merged | Error | closed | `pr_not_open` | 3.3 |
| 16 | GitHub says 405 though `decide` passed | Error | rules changed meanwhile | `pr_merge_refused` + GitHub's message | 3.4 |
| 17 | Squash not allowed on the repository | Error | GitHub 405/422 | `pr_merge_refused` + reason | 3.4 |
| 18 | Account may not merge | Error | 403 | `pr_forbidden` | 3.4 |
| 19 | Merge times out, PR then reads merged | Edge | timeout, re-read merged | success | 3.5 |
| 20 | Merge times out, PR reads open | Edge | timeout, re-read open | `pr_merge_unconfirmed` | 3.5 |
| 21 | Merge times out, re-read fails | Edge | timeout, unreachable | `pr_merge_unconfirmed` "cannot tell" | 3.5 |
| 22 | Record write fails after merge | Edge | store busy | success, `recorded = false` | 3.6 |
| 23 | Message starts with `@/etc/hosts` | Security | message `@/etc/hosts` | sent with `-f`; commit message is the literal text | 3.7 |
| 24 | Empty message | Edge | `""` | sent explicitly as empty; title only | 3.4 |
| 25 | Title with newline | Error | `a\nb` | `pr_input_invalid` | 3.2 |
| 26 | Locator `../x#1` or `a/b#01` | Error | | `pr_input_invalid` | 3.7 |
| 27 | List: PR assigned and review-requested | Edge | both | one row, two roles | 1.2 |
| 28 | List: 51 matches | Edge | | 50 rows, `truncated` | 1.1 |
| 29 | List: GitHub unreachable | Error | | `forge_unreachable`; interface keeps old list, marked | 1.1, 1.6 |
| 30 | List: three tabs poll at once | Load | | one GitHub call, three answers | 1.7 |
| 31 | Holder: same-repo PR on `oa/x/s-...` | Nominal | | session named | 2.1 |
| 32 | Holder: fork PR with that branch name | Security | cross_repo | "No session" | 2.1 |
| 33 | Holder: sessions unavailable | Error | | "No session" + notice | 2.1 |
| 34 | Merge of a PR whose session is active | Edge | | one extra confirmation | 2.2 |
| 35 | Module `prs` not enabled | Edge | | screen greyed with "enable module prs" (catalogue check) | story |
| 36 | Lock flips during the merge call | Edge | | the sent merge stands; ceiling accepted by Quentin (about 16 s) | DA F-1 |
| 37 | Environment without account | Error | `employer`, no record | `pr_account_unset`, no `gh` process, no ambient fallback | 5.1 |
| 38 | Login not signed in | Error | `gh auth token` fails | `pr_account_unavailable`, no API call | 5.1 |
| 39 | Token never in argv | Security | any list or merge | the token is only in the child's environment (`GH_TOKEN`) | 3.7, 5.1 |
| 40 | `prs.account.set` from CLI or MCP, or window closed | Error | | `pilot_only` / `presence_required`; no record | 5.2 |
| 41 | Login `-x` or 40 characters | Error | | `pr_input_invalid` | 5.2 |
| 44 | Agent merge request active on the PR | Frame 05c | request cites the PR | state "Agent merge requested #id", no Merge now, no Hand to an agent | 6.3 |
| 45 | Row project | Frame 05a | holder in project P / request in Q / neither | P / Q / none | 6.2 |
| 46 | Footer sentence by window state | Frame 05a, 05b | closed / open | the two sentences | 6.4 |
| 42 | Lists of two environments at once | Load | | two flights, each its own account | 1.7 |
| 43 | Merge started from the employer list | Nominal | `environment = employer` | employer token used; record carries `environment` | 3.4, 5.1 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| `gh` signed in on the machine of `serve` for each environment's login (`gh auth token --user`) | External | read and merge | Blocking; refusal `forge_unreachable` otherwise |
| ST-36 gate and presence | Internal | window, pilot route | Blocking, unchanged |
| `agents.session.list`, `agents.chantier.show` | Internal (open read actions) | holder and cycle warning | Non-blocking: absent = "No session" |
| `crates/agents/` | Internal | **not touched**: read through its open actions only | None |
| Epic 3 decision summary | Future | second slice | Non-blocking |

## Conflicts and ambiguities

| # | Rules | Description | Resolution proposed |
|---|---|---|---|
| CONFLIT-1 | Frame 05a ("reviewer or assignee") vs plan v4.3 ("assigned") | Which PRs are "for me" | A-1 decided: both |
| CONFLIT-2 | ST-39 AC-3.1 (merge go refused until phases validated) vs the pilot's direct merge | The gate of ST-39 covers gestures, not this route | A-4 decided: warn, allow |
| CONFLIT-3 | `Forge` "read only" (RG-STA1-11.2) vs a merge | A write cannot go through `Forge` | a separate port `PullForge`; `Forge` unchanged |
| CONFLIT-4 | Frame 05a "Touch ID once, then the window stays open" vs a critical-target proof per go (ST-36) | Whether a merge needs a fresh proof | A-6 decided: window only, as frame 05b |
| CONFLIT-5 | Environment lives on the project (ST-41) vs a PR that has no project | Which account reads a PR | A-5 decided: the screen lists per environment; account bound to the environment |

## Invariants candidates (synthesis C-TDD)

### @Invariant (stateless, blocking)
- `INV-ST53-1`: `decide(pr, head, input)` returns `Mergeable` iff every row of RG-ST53-3.3 passes, else the first failing row's id (table-driven, one literal expectation per row).
- `INV-ST53-2`: `blocker(pr)` = the refusal `decide` would give for the same PR when `head` matches (screen and refusal agree).
- `INV-ST53-3`: the check rollup follows RG-ST53-1.3 (any failure beats pending beats success; none is not success).
- `INV-ST53-4`: `holder` is none for a cross-repository PR whatever its branch name.
- `INV-ST53-5`: the merge command line contains free text only after `-f` and never `-F`, never goes through a shell; a message `@file` is a literal.
- `INV-ST53-6`: `prs.merge` has `pilot_only`, `mutating`, no input named `id`; it is absent from CLI and MCP listings (conformance check 7, existing).
- `INV-ST53-7`: every refusal of RG-ST53-3 leaves the store unchanged.
- `INV-ST53-8`: a merge request always carries `merge_method=merge`, `sha` and an explicit `commit_title` and `commit_message`.
- `INV-ST53-9`: no call reaches GitHub without a token of the requested environment's account; a missing account is `pr_account_unset` (no ambient fallback); the token is never in an argument, an error text or the store.
- `INV-ST53-10`: `prs.account.set` is `pilot_only`; a login outside GitHub's grammar is refused.

### @Property (stateful, simulator)
- `PROP-ST53-1`: with `SimPullForge`, a head change between `get` and `merge` yields `pr_head_moved` and no merged state.
- `PROP-ST53-2`: timeout then re-read yields success iff the PR reads merged (rows 19 to 21).
- `PROP-ST53-3`: for any sequence of two `prs.merge` calls on one PR, at most one merge record exists.
- `PROP-ST53-4`: concurrent `prs.list` calls for one environment make one forge call (single flight); calls for two environments make two.
- `PROP-ST53-5`: a record write failure after a merge returns success with `recorded = false`.
