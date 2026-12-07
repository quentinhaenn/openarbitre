# Devil's Advocate review: ST-53, Pull requests for me (list and merge)

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read to check the claims: `crates/cli/src/serve/{gate,routes,presence,refresh,mod}.rs`, `crates/sources/src/forge.rs`, `crates/core/src/{ports,catalog,module}.rs`, `crates/cli/tests/conformance.rs`, `crates/cli/src/wiring/{agents_session,sources}.rs`, `crates/web/ui/src/{store,api,greyed}.ts*`, `AGENTS.md`, `CONTRIBUTING.md`. The read was made against the first drafts of specs and plan; the files in this folder are v2 and apply what is listed under "Applied in".

## Iteration 1 (specs v1, plan v1): BLOCKED

### [BLOCKING] F-1 : The window is checked before a read and a merge that can last 16 s
- **Axe**: Sécurité & intégrité. **Source**: `gate.rs` `go` (window first; `grant` re-checks after its forge read, with the comment "the lock may have flipped while the forge was read"); specs v1 RG-ST53-3.1/3.4; `forge.rs` timeout 5 s. **Tâche**: T-3.
- **Description**: v1 put "read, decide, merge" inside the action, after one window check. A screen lock during the 5 s read plus 5 s merge leaves a merge made without presence, while the gate's own precedent re-checks the window after its network read. The plan did not say whether this is a defect or a ceiling.
- **Preuve**: AC-3.1 ("only while the presence window is open"); no matrix row for a lock mid-call.
- **Applied in**: row 36 and RG-ST53-3.4/decision 4: the ceiling is named and bounded (one 8 s read plus one 8 s merge, intent expressed while present); the merge stays last, the sha closes the data race. Residual risk accepted, to be confirmed by Quentin in the PR; a two-step gate (check, re-check window, merge) is the upgrade path and costs an extra action or a gate branch.

### [BLOCKING] F-2 : `-F` would read a local file into the commit message
- **Axe**: Sécurité. **Source**: `gh api` semantics (`-F` expands `@path`); specs v1 RG-ST53-3.4 left the flag open; the message is typed by the pilot but prefilled from the PR title, which is attacker-controlled text of a PR assigned to the pilot. **Tâche**: T-2.
- **Description**: with `-F commit_message=@/Users/.../.ssh/config` (title or message starting with `@`), the content of a local file becomes the public commit message. A title like `@/etc/hosts` is enough if the pilot confirms without reading.
- **Preuve**: the list is made of other people's PRs by construction (assigned or review-requested).
- **Applied in**: RG-ST53-3.7, INV-ST53-5, matrix row 23, T-2 test ("`-F` appears nowhere").

### [MAJOR] F-3 : GitHub's default squash message copies the PR description
- **Axe**: Cohérence avec les règles du dépôt. **Source**: `AGENTS.md` ("No AI attribution trailer"; the PR body ends with "Generated with Claude Code"); specs v1 sent only `merge_method` and `sha`. **Tâche**: T-2, T-6.
- **Description**: a merge without `commit_message` uses the repository's default, which may be the PR body; the attribution line then lands in the squash commit on `main`.
- **Preuve**: Quentin's own rule on squash messages written by hand.
- **Applied in**: AC-3.5, RG-ST53-3.4 (title and message always sent), INV-ST53-8, decision 7, R-3 (spike on whether an empty message falls back).

### [MAJOR] F-4 : A fork PR can impersonate a session
- **Axe**: Sécurité. **Source**: specs v1 RG-ST53-2.1 matched `session.branch = head_ref`. **Tâche**: T-6.
- **Description**: anyone with a fork can name a branch `oa/x/s-...`; if the attribution matches on branch alone the screen says "held by session s-...", and the pilot's trust ("an agent of mine made this") is wrong.
- **Preuve**: ST-38a branch names are predictable from the work item name; `isCrossRepository` is in the answer.
- **Applied in**: AC-2.2, RG-ST53-2.1, INV-ST53-4, row 32.

### [MAJOR] F-5 : The direct merge bypasses the enforced cycle
- **Axe**: Cohérence. **Source**: ST-39 AC-3.1 (a merge go is refused until all phases are validated) and AC-3.3 ("cycle bypassed" alert when a review is merged outside the tool); v1 said nothing. **Tâche**: T-6, T-7.
- **Description**: the pilot route merges without any look at the work item; the rule ST-39 built is silently not applied to the pilot's own merge, and the server cannot read it (`agents/` namespace) without touching `crates/agents/`.
- **Preuve**: CONFLIT-2 did not exist in v1.
- **Applied in**: RG-ST53-2.2 (warning naming the first unvalidated phase, computed in the interface), CONFLIT-2, A-4 (question for Quentin; default: warn, allow).

### [MAJOR] F-6 : A merge that times out has an unknown outcome
- **Axe**: Cas d'erreur. **Source**: `forge.rs` `run` kills the child at the timeout; the PUT may have been applied. v1 mapped timeout to "forge failed". **Tâche**: T-2, T-3.
- **Description**: reporting failure invites a retry that answers `pr_not_open`, or a hand merge; reporting success is a guess. ST-37's `unknown` outcome and frame 02b exist for the same reason.
- **Preuve**: AC-3.7.
- **Applied in**: RG-ST53-3.5, rows 19 to 21, `MergeError::Unknown`, PROP-ST53-2.

### [MAJOR] F-7 : The list can starve the server
- **Axe**: Over/Under-engineering, Régressions. **Source**: `serve/mod.rs` (`WORKERS = 4`, blocking `gh`); v1 had the interface poll the list from every open tab. **Tâche**: T-3, T-6.
- **Description**: four tabs polling a slow `gh` hold every worker, including the presence and pilot routes.
- **Preuve**: `refresh.rs` already needed `joined` for the same reason.
- **Applied in**: RG-ST53-1.7, PROP-ST53-4, decision 9, R-5, 60 s poll only while visible.

### [MAJOR] F-8 : A write failure after a merge must not look like a failed merge
- **Axe**: Cas d'erreur. **Source**: v1 RG-3.6 returned the store error. **Tâche**: T-3.
- **Description**: merged on GitHub, error shown, pilot retries, `pr_not_open` confusion; ST-57 would lack the record.
- **Applied in**: RG-ST53-3.6 (`recorded = false`), row 22, PROP-ST53-5.

### [MAJOR] F-9 : The conformance suite calls `prs.list` for real
- **Axe**: Régressions. **Source**: `crates/cli/tests/conformance.rs` `check_6_network_cut` (an action without `requires_network` must not be seen on the network; `Network` has no forge variant: `Calendar`, `Relay`, `Ai`).
- **Description**: on a machine with `gh` signed in, the minimal-input call of `prs.list` may go through the observer's proxy and turn the suite red, or force a frozen-enum change late.
- **Applied in**: R-2, T-3 first step, A-7.

### [MINEUR] F-10 : "More than 50" was not an acceptance criterion in v1
- **Applied in**: AC-1.5, RG-ST53-1.1 (`truncated`), row 28.

### [MINEUR] F-11 : `mergeable = unknown` is common on first read
- **Applied in**: RG-ST53-3.3 row 5, R-4; no sleep or retry loop in the server.

### [MINEUR] F-12 : Which account merges was implicit
- **Applied in**: AC-1.4, RG-ST53-1.5 ("Reading as", "Merge as"), A-5, R-6.

### [MINEUR] F-13 : The seam for the decision summary could grow fields
- **Applied in**: RG-ST53-4.1 (only `(locator, head)`), `prsSummary` greyed id, T-6.

## Axes sans faille détectée
- Complétude: after v2, every RG-ST53 has a task (T-1 rules; T-2 adapter; T-3 action, record, single flight; T-6/T-7 interface rules) and a matrix row.
- Régressions (frozen contract): no frozen type changes; additive ids and one record category; `gate.rs` and `crates/agents/` untouched.

## Verdict iteration 1
BLOQUÉ (F-1, F-2). Both applied above.

## Iteration 2 (specs v2, plan v2): PASSE AVEC RÉSERVES

Re-read of the v2 files against F-1 to F-13: each is applied or explicitly accepted with its ceiling. New findings:

### [MINEUR] F-14 : The 60 s poll hits GraphQL rate budget only if many tabs are open; single flight covers one server, not two serves
- Accepted: one pilot, one `serve`.

### [MINEUR] F-15 : `serve` tests need a PR source without GitHub
- T-7's "seeded by the simulator" needs a hook; the plan allows a `gh` shim on `PATH` as the fallback. Decide at T-7, no spec change.

### [MINEUR] F-16 : The residual of F-1
- Reservation to confirm with Quentin in the PR body: merge may complete up to about 16 s after a lock. Alternative costs listed under F-1.

No iteration 3 needed.
