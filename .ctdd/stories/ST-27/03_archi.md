# Architecture: ST-27, accept or reject each decision

Crate `arbitre-diff` (one new pure file) plus one new wiring file of `arbitre` (the CLI crate), registered with the existing `diff` module. No new crate, **no new dependency**, no change to `arbitre-core`, `.github/`, `scripts/`, the interface's code. No frozen type changes: the story adds two actions, a record layout under the module's own namespace and error ids, all add-only (the frozen-contract section of `CONTRIBUTING.md` gets one line, as ST-44 and ST-63 did).

## Reuse (read before write)
- **`ActionDescriptor.pilot_only` and `check_pilot`** (core): the authorization is one flag. `check_pilot` refuses `CliUser` and `Assistant`; `mcp/tools.rs::listed` hides the action; the CLI help skips it; conformance check 7 (`GUI \ pilot_only ⊆ CLI ⊆ MCP`) already covers it. **No authorization code is written.**
- **The pilot route and its gate** (`serve/{routes,gate}.rs`): `POST /api/pilot/<action>` requires the presence window first, validates the input against the descriptor, then runs the action as `UiUser`. A pilot action needs no registration beyond the flag (`pilot_route` finds it in the catalogue). ST-27 adds nothing under `serve/`. The generic route already answers a pilot-only action with `presence_required`.
- **`diff` wiring helpers** (`wiring/diff.rs`): `present`, the `summary` read (stored, else computed offline from the registered clone, never fetched), `pr_locator`, `refusal`, `pr_invalid`, `head_ok`. The verdict file calls them; they become `pub(super)` (visibility only). The summary of a head is read by calling `summary(...)` and reading the `decisions` array of its `Value`: no second route to the same answer.
- **Record codec pattern of `summary.rs`** (`to_body` / `from_body` over `arbitre_core::encode`, a record valid only when its id and body agree, `revalidate` reporting damage). Same shape for `verdict.rs`.
- **Note rule of ST-44** (`agents_pilot.rs`, 200 characters, no control characters) for the reason: reuse the validator if it is a function that can be made `pub(super)`; else a three-line copy (duplicated twice before abstracting, `AGENTS.md`).
- **ST-26's `Decision`**: `id` and `summary` only, as `(id, digest, summary)` triples in the library; the wiring reads them out of the stored summary's Value.

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/verdict.rs` (new) | `State`, `Review`, `pr_key`, `key`/`prefix`/`parse_key`, `valid_reason`, `to_body`, `from_body`, `applies`, `resolve`, `Resolved` | Full |
| `crates/diff/src/lib.rs` | `pub mod verdict;` | Full (existing) |
| `crates/cli/src/wiring/diff_verdict.rs` (new) | descriptors and execution of `diff.verdict.set` (`pilot_only`) and `diff.verdict.list`; store read and write of `verdict` records; `revalidate` part | Std |
| `crates/cli/src/wiring/diff.rs` | `mod` of the new file (`#[path]`), the two descriptors in `actions()`, two arms in `execute`, the verdict records in `revalidate`; helpers `pub(super)` | Gen (existing) |
| `crates/diff/tests/verdict.rs`, `crates/cli/tests/diff_verdict.rs` | tests; the second one drives CLI, MCP and the serve routes | tests |
| `docs/diff-check.md`, `docs/decisions/ST-27-verdicts.md`, `CONTRIBUTING.md` | "Accept or reject" section; decision record (store not file, pilot-only, key, AMB-19); glossary rows, frozen-contract line | doc |

## Boundaries
- **`verdict.rs` is pure**: strings in, strings out; no store, no clock (the wiring passes `at`), no git, no network. The store belongs to the wiring, as `summary.rs` and `wiring/diff.rs` split it in ST-64.
- **The module stays in its namespace**: records `diff/verdict/<id>`, written through `ModuleStore` of module `diff`. Conformance check 4 (a module reaches only its own namespace) holds without change.
- **One path to a head's decisions**: `diff.summary`'s read, whether stored or computed. `diff.verdict.set` and `.list` never compute decisions themselves, never parse the repository.
- **Seam for ST-28, ST-29, ST-53, the interface**: `diff.verdict.list` is the single reading of verdicts: decisions with their state, and `stale`. ST-28 computes the iteration delta from two summaries and says "N acceptances lost" from `stale`; ST-29 renders what it has; ST-53's gate may read `state`; the panel renders the fields. None re-implements `applies`.

## Data model

```
State    = Accepted | Rejected | ToReview                       // snake_case in JSON
Review   { pr: String (lower-cased "<owner>/<repo>#<n>"), decision: String, state, reason: Option<String>,
           head: String (40 hex), digest: String ("1:<hex>", ST-28), summary: String, at: u64 }
record   diff / verdict / "<pr>/<decision>"   field body = encode({state, head, digest, summary, at, reason?})
Resolved { decisions: Vec<(id, summary, state, reason?, reviewed_head?)>, stale: Vec<Review> }
```

## Flows

**set** (route): presence window (gate) → `check_pilot` → input grammar → `summary(pr, head)` → `decisions` present → decision in it (take its `summary`) → build verdict → compare with the stored one (without `at`) → `apply` body.
**list**: grammar → `summary(pr, head)` → `decisions` → `records("verdict")` filtered by the PR prefix, decoded, invalid ignored → `resolve` → document.

## Key decisions
- **Store, not file** (A-2): the cadre's file in the branch is written by whoever commits to the branch, so the PR's agent could write its own acceptance, and a forced push erases it. The pilot-only record has neither problem and ends CONFLIT-13's reconstruction question: nothing is erased, `stale` says what no longer applies. The price is paid in ST-29 (a CI Action has no store); named, not hidden.
- **Pilot-only, read everywhere** (A-1): the one way to make the accept mean "a human judged it" with the tool's existing machinery, at zero authorization code. The sheet's "identical by CLI and MCP" becomes "reading is identical on CLI, MCP and the route; writing is refused identically on CLI and MCP".
- **Key by PR, bound by `id` and `digest`** (A-4): the only defence against an accept silently covering a changed decision; the digest (ST-28) and not the summary, because a dependency bump leaves the summary text unchanged.
- **One `body` field**: atomic across devices (the same call as ST-64's summary).
- **A `decision` input, not `id`**: the gate reads `input.id` as a gesture id.
- **`stale` computed at read, never stored**: a function of two stored things (summary, reviews); storing it would make a third source that can disagree.
- **Summary of the decision taken from the head's summary**, not from the caller: the caller names what it judged by id and the stored text says what that was.

## Alternatives rejected
- A verdict file in the repository (D-5): forgeable, erased by a forced push, written by `git`, unreadable to the Action in a useful way anyway (A-2).
- An open action with the author recorded (A-1 b): a session could accept its own decisions through MCP or the CLI.
- One record per PR with a field per decision: per-field last-writer-wins would let two devices interleave reasons and states; and the PR record would grow with every decision; one record per judged decision keeps every write atomic.
- Deleting a verdict that stops applying: loses the AC-17.3 signal for free that "a rejected decision came back".
- Putting `review` inside `diff.summary`'s decisions: changes ST-64's agreed contract for a value that is a function of the PR and not of the head.
- A `proof` per verdict (Touch ID each time): the presence window is the guard for reversible local actions (ST-36); the per-action proof is for critical targets.

## Risks
- **ST-26 PR 4 not merged** (the summary has no `decisions` yet): `set` and `list` cannot work end to end. PR 1 (library) does not wait; PR 2 does. Fixture summaries with a `decisions` array let the wiring be tested before.
- **Quentin answers A-1 (b) or A-2 (c)**: the library codec and `resolve` survive; the wiring changes (a flag; or a file reader plus a trust rule: a different story).
- **The interface control does not exist**: until it does, verdicts can only be set through the route by hand (`curl` with the window open). Honest: ST-27 delivers the verdict, not the click.
- **`summary(...)` recomputes** when the head is not stored (one checkout and one check per call, ST-64 D-5): `set` pays it once; the panel calls `list` often. The summarize hook makes the stored path the normal one.
- **Reason is the pilot's text read by agents**: data, not an instruction; stated in the doc.
