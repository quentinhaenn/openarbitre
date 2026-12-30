# ST-252 · A work item runs its C-TDD cycle by itself

Hand-run Full at d7a4baf3. The pilot delegated technical decisions and reviews for this work on
2026-12-30 and allowed the repository's code, tests and docs to be sent to Mistral through Vibe (no
secrets, credentials, personal data, documents outside the repository, or real store content).

**Need.** Today every phase waits for a click, a session that ends without handing over leaves the
item stuck, and nothing keeps the intention. The pilot wants to state an intention, validate the
sheet, leave, and find the work done, checked and waiting for his final acceptance.

**What exists and stays.** The cycle and its W table (`chantier.rs`, `transition.rs`), the owed launch
(`machine.rs`), `agents.reconcile` every 10 s as System (`reconcile.rs`), one session per attempt and its
fence, the pushes that wake a session (`agents_wake.rs`), the Vibe launcher (ST-251). No second state
machine, no new background action, no new loop.

## Rules

**RG-252-1 Delegation.** The pilot alone grants or withdraws it on a work item:
`agents.chantier.delegate {chantier, rev, on}` (`pilot_only`, `on` is `true` or `false`), event `PilotEvent::Delegate { on }`,
table kind `Kind::Delegate`: admitted `InProgress` and `ToValidate`, refused `phase_transition_refused` on `AllValidated`,
`chantier_ended` on `Final`. It appends one entry `delegated` or `undelegated` by `pilot`; phases, attempt and alert do
not move. `Chantier::delegated()` is true when the item is live and the latest of these two kinds is
`delegated`. Granting twice, or withdrawing without a grant, is refused `phase_transition_refused`. It decides nothing
that already waits. The view serves the verb `delegate` (label `Delegate`) or `undelegate` (`Withdraw the delegation`), with `on` in its input.

**RG-252-2 Verdict.** `agents.chantier.submit` takes two optional inputs: `verdict` (`validate`, `back-<phase>`,
`pilot`) and `note` (500 characters, cleaned like a pilot's note). Both are stored on the `submitted` entry (`verdict` is a new
field, absent when empty; an old entry decodes with none). `back-<phase>` names an earlier phase of the cycle.
`back-<phase>` and `pilot` need a note. Anything else is `input_invalid`. Under a delegation `da` and `review`
need a verdict (`input_invalid`, field `verdict`). Without a delegation a verdict changes nothing: the pilot decides.

**RG-252-3 Decision by delegation.** Under a delegation, `submit_as` appends the system's decision right after
the `submitted` entry, in the same write; when it decides, no decision item is opened. Pure, table
(first row that holds; `v` is the verdict, `validate` when empty):

| Case | Outcome |
|---|---|
| the cycle has no `skeleton` phase | pilot |
| phase `sheet`, first or revised | pilot |
| `v` = `pilot` | pilot |
| `v` = `validate`, last phase | pilot |
| `v` = `validate` | `validated` by `system`; the next phase opens |
| `code` → `skeleton`, `review` → `code` or `skeleton`, fewer than 3 `reopened` entries of the target by `system` since the last pilot decision (any pilot entry but `delegated` and `undelegated`) | `reopened` by `system`, with the verdict's note |
| any other `back-<phase>`, so every return to `sheet` | pilot |

"Pilot" leaves the phase `to_validate` with its decision item, as today. A system entry has `by` and `actor`
`system`, `event` `<rev>:delegated:<option>` where `<rev>` is the revision before the submit. It is never written as the pilot's. A pilot
decision still works at any time.

**RG-252-4 The sheet is the pilot's.** The system never validates nor reopens `sheet`: what the pilot validated is what is
built. The devil's advocate gives `validate` with amendments that correct, tighten or clarify; its document then
has authority over the sheet for the phases after it. An amendment never removes a rule nor adds a file: that
needs `back-sheet`, which waits for the pilot.

**RG-252-5 Contested test.** A `code` submit with verdict `back-skeleton` skips the code prechecks and the clean
copy check, and stores no commit (`base` and `head` empty). `skeleton` always starts on the latest non-empty commit
handed over by `sheet`, `da` or `skeleton`, not on the branch tip: a review's commit holds the implementation, and a
sheet revised later wins (amended at the coder's hand-over). Every other phase starts on the tip, as today.

**RG-252-6 Proof at the code submit.** After the lock check, the sealed tests run in the copy: each must pass.
`anvil_ctdd::lock::check_green` gives `test_not_green` for a failed one, `not_compiling`, `not_run`; any finding refuses the submit.
`skeleton` and `code` submits refuse a copy with any uncommitted or untracked file (ignored files excepted):
`copy_not_clean`. Under a delegation a skeleton that seals no test is refused `nothing_sealed`.
Amended after the review: the hash of a sealed test covers its attributes, its signature and its body, so an `#[ignore]` or a `#[cfg]` added above it is `sealed_changed`; an `ignored` line is not a pass, whatever a same-named neighbour prints.

**RG-252-7 Running a sealed test.** `run_sealed` runs with `--all-features`. A test under `src/` runs with `--lib` when the
package has `src/lib.rs`, else `--bins`. A test under `tests/` runs with `--test <file>` when the package gives that file its
own program, else `--test all`. The outcome is read from the lines of the tests whose path ends with the
sealed symbol, not from the whole run: a same-named neighbour does not decide.

**RG-252-8 A session that ends without handing over.** For a delegated item whose current phase is `in_progress`
and whose attempt is held by a session with a report (`Read::Seen`), pure function
`delegation::after_run(end, continued, stopped_by_pilot, waiting)`:

| Fact (first that holds) | Outcome |
|---|---|
| `end` is `working` | nothing |
| a question of this session waits for an answer, or a push to it is pending | nothing |
| stopped by the pilot | hold `stopped` |
| `end` is `quota` | hold `quota` |
| 2 continuations already queued for this session whatever became of them, or the last one `failed` or `unconfirmed` | hold `runs` |
| `finished`, `budget`, `interrupted`, `failed`, `undetermined` | continue |

To continue is to queue one push (kind `continue`, key made of the session and its number of runs) to that same
session: it keeps its context, copy and uncommitted work. An `undetermined` run is first marked stopped through the
launcher, which never signals on a free lease. One push per run, whatever the number of reconciliations. Each run has the limits of ST-251, so an attempt has at most three
times those limits. A `continue` push is delivered only while the session's number of runs is still the one it was queued
for; otherwise it is `skipped` (the server died after the start and before the record).
A session without a report (Claude Code) is left as today.

**RG-252-9 What the pilot sees.** `agents.chantier.show` and `.list` serve `delegated` (boolean) and `hold` (the word of
RG-252-8, absent otherwise). `no_live_session` (owner `pilot`) is raised on a hold even when the session record is still
`Running`, and `working` is not. When a continuation is due, `launch_pending` (owner `system`) is raised, not `no_live_session`.
`needs.ts` asks for a hold in its own words. No other screen changes.

**RG-252-10 Intention.** `agents.chantier.open {chantier, intention, repo}` creates a work item with no session: a story name
(`st-<n>`), 1 to 4000 characters, control characters stripped except line breaks. Refused for an existing item (`launch_exists`) and for a session
(`not_pilot_action`). It grants nothing more than `agents.session.launch` does today; the delegation stays the pilot's.
The intention is a field of the work item (`Chantier::intent`), never changed afterwards, served by `show`. The first
session is the owed launch of the reconciliation.

**RG-252-11 Mandate of each phase.** For an item with an intention or a delegation, the launch message gives, after the
lines of today: the intention; what the phase must produce and its exact form (sheet: `**RG-<n>-<m> …**`, `**T-<k> …**`
with `- Rules:`, `- Files:`, `- Reuse:`, and `zones.toml` committed; skeleton: stubs and red tests tagged `// CTDD: RG-…`; code: no sealed test
touched, how to contest one; da and review: read only, how to give a verdict); how to hand over (commit, then
`agents.chantier.submit` with `verdict` and `note`). A note written by `system` is announced as the note of the session that gave
it, never as the pilot's.  Without intention nor delegation, messages are unchanged byte for byte.

**RG-252-12 Long submits.** The Anvil server given to Vibe carries `tool_timeout_sec` 1800 (Vibe's default is 60 s and a submit
compiles). An accepted hand-over queues no closing push to a Vibe session: it ends by itself, and a push would start it again.

**RG-252-13 Interruption.** Killing the server at any point between two writes loses nothing and repeats nothing: a decision is in the
submit's write; the launch is owed (ST-216); a continuation is one record per run. Two reconciliations at once start one session.

## Tasks

**T-1 Cycle rules**
- Rules: RG-252-1, RG-252-2, RG-252-3, RG-252-4
- Files: crates/agents/src/chantier.rs, crates/agents/src/transition.rs, crates/agents/src/view.rs, crates/agents/tests/delegation.rs, crates/agents/tests/transition.rs, crates/agents/tests/bound.rs, crates/agents/tests/view_props.rs, crates/agents/Cargo.toml, laws/cycle.law
- Reuse: `validate_at`, `log_note`, `clean_note`, `cell`

**T-2 Ended runs and what is shown**
- Rules: RG-252-8, RG-252-9
- Files: crates/agents/src/delegation.rs, crates/agents/src/lib.rs, crates/agents/src/reconcile.rs, crates/agents/src/view.rs, crates/agents/src/wake.rs, crates/agents/tests/delegation.rs, crates/web/ui/src/needs.ts, crates/web/ui/src/needs.test.ts
- Reuse: `RunEnd`, `plan_reconcile`, `push_text`

**T-3 Mandates**
- Rules: RG-252-5, RG-252-10, RG-252-11, RG-252-12
- Files: crates/agents/src/machine.rs, crates/agents/src/adapters/vibe.rs, crates/agents/tests/adapter_vibe.rs
- Reuse: `owed_launch`, `mcp_servers`

**T-4 Proof at the submit**
- Rules: RG-252-6, RG-252-7
- Files: crates/ctdd/src/lock.rs, crates/agents/src/app/submit.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_chantier_tests.rs
- Reuse: `check_red` (`check_green` is new, beside it), `seal_at`, `code_violations`

**T-5 Wiring**
- Rules: RG-252-1, RG-252-2, RG-252-5, RG-252-8, RG-252-9, RG-252-10, RG-252-12, RG-252-13
- Files: crates/cli/src/wiring/agents_delegation.rs, crates/cli/src/wiring/agents_delegation_tests.rs, crates/cli/src/wiring/agents.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/cli/src/wiring/agents_wake.rs, crates/cli/tests/pilot_only.rs
- Reuse: `pilot_event`, `launch_gate`, `write_step_with`, `new_push`

**T-6 Documents**
- Rules: RG-252-1
- Files: docs/contract/ST-252.md, docs/decisions/delegated-decisions.md, docs/decisions/authorization-model.md, docs/product-direction.md
- Reuse: docs/contract/ST-251.md

## Out of scope

Choice of model by difficulty and retry by kind of error (ST-253). Machine resources and several items at once
(ST-254). Pushing the branch and opening the pull request: a session may not push; the item ends at the pilot's
final acceptance. Splitting a sheet between several coders.

## Acceptance

1. Pure tests of every row of the tables above, each seen red, each with a wrong case tried.
2. On a throwaway store and repository, with real Mistral sessions: `open` with a one-sentence intention, `delegate`,
   one validation of the sheet, and nothing else until `review` waits for the pilot. The pilot's gestures are played by
   the orchestrator and recorded as such.
3. The same with the server killed during a phase, and with a session cut before its hand-over.
