# Specifications: ST-27, accept or reject each decision

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-16.4, INV-73, RG-17.2 and 17.3 (as consumers), CONFLIT-13, AMB-19; `03_archi.md` D-5; `ST-26/02_specs.md` (RG-ST26-7: `Decision`, opaque `id`, templates of `summary`; add-only `decisions` key of the summary, RG-ST26-12), `ST-64/02_specs.md` (RG-ST64-1 grammar, 4, 6: stored summary by head, pure read), `ST-44` and `ST-36` (pilot actions, gate order), `ST-35` (INV-166).
- Code read: `crates/core/src/{module,write}.rs` (`ActionDescriptor.pilot_only`, `check_pilot`, `ModuleStore::{state, records, apply}`, `Change::field`), `crates/cli/src/serve/{routes,gate}.rs` (the pilot route and the gate), `crates/cli/src/mcp/tools.rs` (`listed` hides pilot-only), `crates/cli/src/wiring/diff.rs` (store helpers, `pr_locator`, summary read), `crates/cli/src/wiring/agents_pilot.rs` (note rule), `crates/diff/src/extract/mod.rs` (`Decision`).
- Ids: `RG-ST27-n` rules, `INV-ST27-n` invariants, `D-n` decisions within the specs' latitude. **No frozen type changes**: the story adds actions, a record layout in the module's own namespace and error ids, all add-only.

## Glossary
| Term | Definition |
|---|---|
| verdict | the record of the pilot's judgement of one decision of one PR: `state`, optional `reason`, the `head` it was given on, the decision's `digest` and `summary` at that moment, `at`; the type is `Review` (`arbitre-diff`, shared with ST-28) |
| state | `accepted`, `rejected`, `to_review`; no record = `to_review` |
| PR key | `<owner>/<repo>#<n>` with owner and repo lower-cased (grammar of ST-64 RG-ST64-1) |
| applies | verdict `v` applies to decision `d` iff `v.decision = d.id` and `v.digest = d.digest` (ST-28 RG-ST28-1: `1:<hex>` of the decision's substance; **not** the summary text, which a dependency bump leaves unchanged) |
| stale | a verdict of the PR, whatever its state, that applies to no decision of the head read |

## Rules

### RG-ST27-1: key and record
Namespace `diff`, category `verdict`, record id `<owner>/<repo>#<n>/<decision id>`: the PR key (owner and repo lower-cased, `n` as in the locator), one `/`, the decision `id` **verbatim** (it may itself contain `/`, `:`, `#`, `::`). The prefix of a PR is `<PR key>/`; the trailing `/` is part of it (`#1/` never matches `#12/`). One field `body` = `arbitre_core::encode` of `{state, head, digest, summary, at, reason?}` (keys in the core's canonical order; no null: an absent reason has no key). `head`: 40 lowercase hex, the head the pilot was shown. `at`: milliseconds from the module's clock. A record is valid iff `body` decodes with exactly these keys, `state` is one of the three, `head` is 40 hex, and its id parses (a PR key then `/` then a non-empty decision id); any other record is ignored, never answered (as ST-64 INV-ST64-6), and reported by `Module::revalidate` as problem `verdict_unreadable`. One record per decision per PR: a second write replaces the first (field `body` is one value; last write wins), the older body stays in the log.

### RG-ST27-2: reason
Optional string. Valid iff at most 200 characters and no control character (U+0000 to U+001F, U+007F). Not trimmed. An empty string is invalid (omit it). Kept for `accepted` and `rejected`; with `state = to_review` a given reason is refused (`verdict_invalid`: a reset carries none), so a reset clears the old one by writing a body without it.

### RG-ST27-3: applies and resolve (pure)
`resolve(decisions: &[(id, digest, summary)], reviews: &[Review]) -> Resolved { decisions: Vec<(id, summary, state, reason?, reviewed_head?)>, stale: Vec<Review> }`: the decisions as `(id, summary)` pairs, the two fields of ST-26's `Decision` this story reads (the wiring reads them from the summary's `decisions` array, so the library needs neither `Decision` nor the extractor).
1. For each decision of the head, in the order given: if a verdict applies (RG-ST27 glossary), its `state` and `reason` and `head` (as `reviewed_head`); else `to_review`, no reason.
2. `stale` = every verdict that applies to no decision of `decisions`, sorted by decision id (UTF-8 byte order), **whatever its state, `to_review` included**.
3. A verdict whose decision is judged `to_review` applies like any other (`state = to_review`, no reason).
Pure: no I/O, no clock. Nothing is dropped: `|applied verdicts| + |stale| = |verdicts|`.

### RG-ST27-4: `diff.verdict.set` (write, pilot-only)
Catalogue action `diff.verdict.set`, `mutating: true`, **`pilot_only: true`**, `logged_as: None`, offline. Command path `diff verdict set` (never offered on CLI or MCP). Input, all strings: `pr` (locator, RG-ST64-1), `head` (40 lowercase hex), `decision` (non-empty id), `state` (`accepted`, `rejected`, `to_review`), `reason` optional. The field is named **`decision`, never `id`**: the gate of the pilot route reads an `id` input as a gesture id (D-1). Output `{pr, decision, state, head, written, reason?}` (`pr` as keyed, lower-cased).
Order, first failure wins and nothing is written:
1. authorization: `check_pilot` (core) then the route's gate (RG-ST27-6);
2. input grammar: `pr`, `head` (`pr_input_invalid`), `state` is an enum of the input schema (`input_invalid`, usage), `reason` and a non-empty `decision` (`verdict_invalid`);
3. the summary of `head`, read as `diff.summary` reads it (stored, else computed offline from the clone, never fetched): `head_unavailable`, `pr_not_local`, `check_failed_unreadable` as there;
4. the summary has no `decisions` (`decisions_error` or an older summary), or an entry lacks `digest`: `decisions_unavailable` (reason named);
5. `decision` is not the `id` of a decision of that summary: `decision_unknown`;
6. build the review with the decision's `digest` and `summary` **as stored in that head's summary**, never as sent by the caller (the input has neither);
7. if a valid record of the key holds the same `state`, `reason`, `head`, `digest` and `summary`: no write, `written: false` (`at` is not compared); else one `apply` of `body`, `written: true`.
`to_review` on a decision with no record writes a record with `state = to_review` (an explicit "I looked and left it"), `written: true`.

### RG-ST27-5: `diff.verdict.list` (read)
Catalogue action `diff.verdict.list`, `mutating: false`, offline. Command path `diff verdict list`. Input `pr`, `head` (RG-ST64-1 grammar). A **pure read** (INV-166): no store write, no fetch. Output `{pr, head, decisions: [{decision, summary, state, reviewed_head?, reason?}], stale: [{decision, summary, state, head, reason?}]}` from `resolve` (RG-ST27-3). The summary of `head` is read as in RG-ST27-4 steps 3 and 4 (same errors). The verdicts read are the valid records under the PR prefix.

### RG-ST27-6: who and when
`diff.verdict.set` runs only (a) from `POST /api/pilot/diff.verdict.set`, whose gate (ST-36 RG-ST36-4.1) requires the presence window open **before anything is read**, then runs the action as `UiUser`; (b) never from CLI (`CliUser`) or MCP (`Assistant`): `check_pilot` refuses with `pilot_only`, nothing written; (c) not from `POST /api/diff.verdict.set` nor `GET`: the generic route refuses a pilot-only action with `presence_required`. No per-action proof (no `proof`, no `confirm`, no `seen`): a verdict is neither critical nor production (D-2). `diff.verdict.list` is open on every surface.

### RG-ST27-7: nothing outside the store
No file of the repository is read or written as a verdict. `.arbitre/decisions/**` stays excluded from decisions (ST-26 RG-ST26-2) and is not a source of verdicts: a file there changes no state (INV-ST27-2).

### RG-ST27-8: error ids (add-only)
Refusals: `decision_unknown`, `decisions_unavailable`, `verdict_invalid`. Reused: `pr_input_invalid`, `head_unavailable`, `pr_not_local`, `pilot_only`, `presence_required`; tool error `check_failed_unreadable`. Problem: `verdict_unreadable`.

## Invariants
- INV-ST27-1: `resolve` is pure and total: every verdict is either applied to exactly one decision or in `stale`; a decision has at most one verdict (ids are unique, ST-26 INV-ST26-6).
- INV-ST27-2: the set of verdicts is a function of the store's `diff/verdict/*` records alone, never of the repository's files (RG-16.5; AC-3.2).
- INV-ST27-3: a verdict applies only to the decision of the same `id` **and** `digest` (AC-3.1): any change of either makes the decision `to_review` and the verdict `stale`.
- INV-ST27-4: `diff.verdict.set` writes at most one record, only after steps 1 to 6; any refusal leaves the store byte-identical.
- INV-ST27-5: `diff.verdict.list` and every call refused on authorization leave the store byte-identical (INV-166).
- INV-ST27-6: no caller but the interface's pilot route, window open, ever changes a verdict (INV-73, reworded: RG-16.4 "acceptance by the pilot").
- INV-ST27-7: a verdict never changes the summary, a decision, `verdict` or `rules` of the check (INV-72).

## Case matrix (literal; ids and summaries as ST-26's templates)

Fixture: summary of head `a`x40 for PR `acme/app#7` with decisions `D1 = dependency:Cargo.toml:serde` ("adds dependency \"serde\" to Cargo.toml"), `D2 = public_api:src/lib.rs` ("changes the public API of src/lib.rs: adds 1, removes 0, changes 0"), `D3 = module:rust:app::x` ("creates module rust:app::x").

| # | Case | Input | Expected |
|---|---|---|---|
| 1 | Accept | route, window open, `set D1 accepted` | record `diff/verdict/acme/app#7/dependency:Cargo.toml:serde`, body `{"at":T,"head":"aaaa…","state":"accepted","summary":"adds dependency \"serde\" to Cargo.toml"}`, `written: true` |
| 2 | Reject with reason | `set D2 rejected reason "breaks the contract"` | body has `"reason":"breaks the contract"`, `state: rejected` |
| 3 | Same again | case 1 twice | second `written: false`, store unchanged, log has one write |
| 4 | Overwrite | accept D1 then reject D1 | one record, `state: rejected`, log has two writes |
| 5 | Reset | accept D1 then `to_review` | `state: to_review`, no `reason` key; list shows `to_review` |
| 6 | Reset with a reason | `to_review` + reason | refusal `verdict_invalid`, nothing written |
| 7 | Window closed | route, window closed | `presence_required`, store unchanged |
| 8 | CLI | `arbitre diff verdict set ...` | not offered; by name `pilot_only`, store unchanged |
| 9 | MCP | `tools/call diff.verdict.set` | not in `tools/list`; by name `pilot_only`, store unchanged |
| 10 | Generic route | `POST /api/diff.verdict.set`, `GET` same | `presence_required` refusal, store unchanged |
| 11 | Unknown decision | `decision "nope"` | `decision_unknown`, nothing written |
| 12 | Decision of another head | D3 given with head `b`x40 whose summary lacks D3 | `decision_unknown` |
| 13 | No decisions | summary with `decisions_error = "change_too_large"` | `decisions_unavailable`, nothing written |
| 14 | Older summary | stored summary without `decisions` | `decisions_unavailable` |
| 15 | Head unknown | head neither stored nor in a clone | `head_unavailable` |
| 16 | Bad locator | `pr "acme/app#07"` | `pr_input_invalid` |
| 17 | Bad state | `state "maybe"` | `input_invalid` (usage, by the input schema: `state` is an enum), nothing written |
| 18 | Reason boundary | 200 characters, then 201 | 200 accepted, 201 `verdict_invalid` |
| 19 | Reason control char | `"a\u0007b"`, and `""` | both `verdict_invalid` |
| 20 | Summary not taken from the caller | input carries an extra `summary` key | refused by the input schema (`input_invalid`), nothing written |
| 21 | Case of the key | `pr "Acme/App#7"` | stored under `acme/app#7/...`; output `pr: "acme/app#7"` |
| 22 | Decision id with `/` and `#` | decision `config:.github/workflows/ci.yml#x` (fixture) | stored verbatim, listed back with the same id |
| 23 | Prefix | verdicts for `acme/app#1` and `acme/app#12`, list for `#1` | only `#1`'s; `#12`'s absent |
| 24 | List: judged | after cases 1 and 2, list head `a` | `D1 accepted`, `D2 rejected`+reason, `D3 to_review`, `reviewed_head` = `aaaa…` on the first two, `stale: []` |
| 25 | Forced push, unchanged | new head `c`x40 with D1, D2, D3 identical | same states, `reviewed_head` still `aaaa…`, `stale: []` |
| 26 | Forced push, changed | head `c` where D2's digest changed (its summary now says `adds 2`) | D2 `to_review`; `stale` = [D2 verdict, `state rejected`, old summary, head `aaaa…`] |
| 27 | Forced push, removed | head `c` without D1 | D1 absent from `decisions`; `stale` has D1's verdict |
| 28 | Comes back | head `d` with D1 as in `a` again | D1 `accepted` again, `stale` no longer lists it |
| 29 | Stale sorted, all states | three stale verdicts (`to_review`, `accepted`, `rejected`) | sorted by decision id, all three listed |
| 30 | Damaged record | record body `{"state":"ok"}`; body with extra key; id without decision part | ignored by `list`, `revalidate` reports `verdict_unreadable` for each |
| 31 | Pure read | `diff.verdict.list` through `GET /api/diff.verdict.list` | store byte-identical, same document as CLI and MCP |
| 32 | A file as verdict | `.arbitre/decisions/x.toml` in the repository says `accepted` for D1 | list shows D1 `to_review` (INV-ST27-2) |
| 33 | Input named `id` | pilot route with `{"input": {"id": "D1", ...}}` | refused by the input schema, no gesture lookup attempted; with `decision` and a live gesture whose id equals `D1`: written, no `gesture_changed` |
| 35 | Digest, not summary | head `c` where D1's digest differs and its summary text is identical (a bumped dependency) | D1 `to_review`, its review `stale` (ST-28 case 5) |
| 36 | Summary, not digest | head `c` where D1's summary text differs and its digest is identical | D1 still `accepted`, `stale: []` (ST-28 case 6) |
| 37 | Digest missing | stored summary whose entries have no `digest` | `set` and `list` refused `decisions_unavailable`, nothing written |
| 34 | Property | any set of decisions and verdicts | `|applied| + |stale| = |verdicts|` (INV-ST27-1) |

## Decisions within the specs' latitude
- **D-1: `decision`, not `id`.** The gate reads `input.id` as a gesture id and compares a card fingerprint (`gate.rs`); an input called `id` would be looked up as a gesture. Cheapest fix: another name.
- **D-2: presence yes, proof no.** Every pilot action needs the window (the route's gate, free). The per-action proof of ST-36 is for critical targets and productions; a verdict is reversible, local, and a signal (A-3).
- **D-3: one `body` field.** Per-field last-writer-wins could mix the state of one write with the reason of another across two devices; one value is atomic, and it is what ST-64 does.
- **D-4: digest and summary stored with the review**, both taken from the head's summary. The digest decides "applies" (the summary text of `changes dependency "regex"` is the same for 2 and for 3: a summary binding would keep an acceptance on a changed decision, ST-28 A-1); the summary is kept only to show a stale review. A caller cannot claim another meaning.
- **D-5: `stale` includes `to_review` verdicts**, so the sum in INV-ST27-1 holds; a consumer that only wants acceptances filters on `state`.
- **D-6: nothing is deleted.** Reappearing decisions regain their verdict for free; the store is small (one record per judged decision).

## Contract with ST-28 (coordinated 2026-12-07; ST-28's specs, #247, assumed a branch file: superseded here)
- **Authority**: the review of a decision is the store's record, written by the pilot. **No file of the branch is a source of reviews** (INV-ST27-2), so ST-28's A-5 option (a) is the rule, not a filter: the `.arbitre/decisions/**` reader and the `reviews` snapshot inside the stored summary (ST-28 RG-ST28-7) are not needed. A file mirroring the store, if ST-29 wants one for publication, is derived output and never read back as input.
- **Names kept from ST-28**: states `accepted`, `rejected`, `to_review`; `digest` (`1:<hex>`, added by ST-28 to ST-26's `Decision`), stored at judgement time; the type `Review`; a revoke writes `to_review` and never deletes (D-6); a review of a vanished decision stays.
- **Names changed, with the reason**: (1) the reader is `resolve(decisions, reviews)` over the **records** of the PR, not `reviews(text)` over a file: the source is a store, there is no text; the pure decoder is `Review::from_body`. (2) The key of a review is the PR (`<owner>/<repo>#<n>`), not a branch: a branch means nothing for a fork's PR. (3) What ST-28 calls `lost` (acceptances erased by a forced push) **cannot happen** here: nothing a push does touches the store. What remains is a review that **no longer applies** (decision gone, or digest changed), called `stale`, a superset of ST-28's "stale verdict". ST-28's "N acceptances lost" becomes "N reviews no longer apply", from `stale`; its rows `lost` and `reopened` merge into `stale`. Its line of heads (A-2) is still needed for added, removed and modified, not for reviews.
- **ST-28 to re-spec** (a follow-up of its own, named here, not edited by this story): RG-ST28-7 (`reviews` in the summary), the refusal on a missing `reviews` in RG-ST28-2, case rows 11, 14, 16, 17, 18, 22 and 29a, its A-5. It reads reviews from `diff.verdict.list`.
