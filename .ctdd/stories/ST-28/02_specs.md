# Specifications: ST-28, what changed between two iterations

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-16.4, RG-16.5, RG-17.1 to 17.5, INV-73, INV-76 to 80, CONFLIT-13 (arbitrated: signal, no reconstitution), AMB-17, AMB-20; `03_archi.md` (`ecart`, D-5); `.ctdd/stories/ST-26/02_specs.md` (RG-ST26-7: id, `summary`; "modified is a change of `summary`" is **replaced here by a digest**, A-1), `ST-64/02_specs.md` (RG-ST64-4 record `diff/summary/<head>`, add-only keys, pure read, `head_unavailable`); ST-27's merged contract (`.ctdd/stories/ST-27/02_specs.md`, "Contract with ST-28", `arbitrations.md` A-2, A-4): verdicts are store records; this is the re-spec on it.
- Code read: `crates/diff/src/{summary,zones,checkout,repo}.rs`, `src/extract/mod.rs` (`Decision`), `crates/cli/src/wiring/diff.rs` (record `SUMMARY`, `revalidate`).
- Ids: `RG-ST28-n` rules, `INV-ST28-n` invariants, `D-n` decisions within the specs' latitude.

## Glossary
| Term | Definition |
|---|---|
| iteration | one head of a PR, represented by its stored summary (`diff/summary/<head>`) |
| entry | `{id, summary, digest}` of one decision of an iteration |
| digest | `1:` followed by the lowercase hex SHA-256 of a decision's **substance** (RG-ST28-1); a new add-only key of each decision; the prefix is the format version [DA F-3] |
| review (`Review`) | the pilot's verdict on a decision: the store record `diff/verdict/<owner/repo#n>/<decision id>`, body `{state, head, digest, summary, at, reason?}`, `state` `accepted`, `rejected` or `to_review`. Type and decoder `Review::from_body` (`crates/diff/src/verdict.rs`) owned by ST-27, consumed here. Keyed by PR, never deleted (a revoke writes `to_review`) |
| reviews | map `id -> Review` of one PR, read from the store when the delta is computed (`{}` when no `pr` is given or no record); never part of a stored summary |
| valid verdict | a review with `state` `accepted` or `rejected` whose id is a current decision's id **and** whose `digest` equals that decision's current digest (ST-27: "applies") |
| stale verdict | a review with state `accepted` or `rejected` for a current decision whose digest is different (ST-27's `stale`; it absorbs what this story first called `lost` and `reopened`) |
| delta | the output of `delta(previous, current)` (RG-ST28-3) |
| line | record `diff/line/<key>`, field `heads`: the heads summarized for one key, oldest first, no duplicate (RG-ST28-6) |
| key | `branch:<name>` (the branch of the working copy) or `pr:<owner/repo#n>` |

## Rules

### RG-ST28-1: substance and digest (change to ST-26's `Decision`)
Each `extract::Decision` gains `digest: String`, `1:` plus the hex SHA-256 of its **substance**, a canonical text built where the decision is built:
- `dependency`: the sorted `section=spec` facts of the decided name on the side that decides (head; base for a removal), one per line.
- `public_api`: the sorted lines `<+|-|~> <kind> <path>: <signature>` of the items added, removed, changed (the facts RG-ST26-4 already compares).
- `module`: the empty text (the id holds the module name).
- `migration`, `config`: the normalised text the comparison uses (RG-ST26-6: blank lines, comment lines and trailing spaces removed; a TOML file: its canonical re-serialisation), added/removed: that text on the side that has it.
A shift of lines changes no substance (INV-ST28-2). Any later change to an extractor input that alters an existing substance bumps the prefix (`2:`); the tests pin literal digests so that it cannot happen by accident [DA F-3]. The digest is stored in each entry of the summary's `decisions` (add-only key `digest`) and never parsed. `sha2` is inherited from the workspace (`workspace = true`); no new shared dependency.

### RG-ST28-2: what an iteration is
`Iteration { head, entries: Vec<Entry> }`, built from a stored summary body. It is **unusable**, and the delta refuses with `decisions_unavailable` naming the head and the reason, when the body has no `decisions` (`decisions_error` set: `change_too_large`, or stored before ST-26), when an entry lacks `digest`, or, for a pair, when the digests of the two iterations do not share the same `<n>:` prefix (reason `digest_format`) [DA F-3]. Resummarizing the head (ST-64) replaces the record and cures every reason except `change_too_large`. The reviews are not part of an iteration (RG-ST28-3).

### RG-ST28-3: the delta
`delta(previous: Option<&Iteration>, current: &Iteration, reviews: &BTreeMap<String, Review>) -> Delta`, pure, total (INV-ST28-1). Let `Dp` and `Dc` be the entries, `R` the reviews of the PR at the time of the call: one set, not one per iteration (the store is not versioned with the head).
1. `first = previous.is_none()`.
2. `added` = entries of `Dc` whose id is not in `Dp` (all of `Dc` when `first`), in `Dc` order, `{id, summary}`.
3. `removed` = entries of `Dp` whose id is not in `Dc`, in `Dp` order, `{id, summary}` (empty when `first`).
4. `modified` = ids in both with a different `digest`, in `Dc` order, `{id, summary, was}`, `summary` of current, `was` the previous summary. **The summary text plays no part in the test** (A-1, AC-1.3).
5. For each entry `c` of `Dc`, with `v = R[c.id]`:
   - `v` valid verdict: **settled** (`settled` entry `{id, state}`, in `Dc` order).
   - `v` stale verdict: to review, in `stale`.
   - otherwise (no record, or `to_review`): to review.
   `why` of a to-review row, first that holds: `stale` (id in `stale`), `new` (id in `added`), `modified` (id in `modified`), else `unjudged`. Rows follow `Dc` order: `{id, summary, why}`.
6. `reappeared` = entries in `added` whose `R` state is `rejected` (valid or stale), `{id, summary}`; empty when `first` (RG-17.4, AMB-20). A reappeared rejected decision with a valid verdict stays settled **and** is listed here; with a stale verdict it is to review as well.
7. `stale` = the stale verdicts of step 5, `{id, state}` (the state of the review), in `Dc` order. A `to_review` record is not stale; a review of an id absent from `Dc` is not listed (the decision is in `removed`; the record stays, ST-27 D-6). The former `lost` (acceptances erased by a forced push) cannot happen: nothing a push does touches the store [ST-27 A-2].
Output keys: `head`, `since` (the previous head, `""` when first), `first`, `added`, `removed`, `modified`, `to_review`, `settled [{id, state}]`, `reappeared`, `stale` [DA F-9].

### RG-ST28-4: text rendering
`render(&Delta) -> String`, the block of `01b_ux.md`: first line `iteration <n>`-less form `since <7 hex> ...` as specified there, the alert line first when `stale` is not empty (`N reviews no longer apply` exactly, `1 review no longer applies`, naming `since`), then `to review (n)` rows with markers (`~!` stale, `+` new, `~` modified, blank-marked `unjudged`), `rejected, back (n)` rows for `reappeared`, `removed (n)`, and a last line `settled (n): a accepted, r rejected, unchanged`. First: `first iteration: n decisions, k new` and the rows, with the suffix `(no earlier iteration on record)` when it comes from a missing line rather than a line holding only this head [DA F-6]. Nothing moved and nothing to review: `no change since <7 hex>: n settled`. Both sides empty: `no structural decision in either iteration`. Deterministic text (INV-ST28-1). The renderer does not number iterations: the first line is `since <7 hex>` only.

### RG-ST28-5: the action `diff.delta`
Catalogue action `diff.delta`, `mutating: false`, offline, a **pure read** like `diff.summary` (INV-ST64-7: store and clone byte-identical before and after). CLI `arbitre diff delta [--head <sha>] [--since <sha>] [--pr <owner/repo#n>]`; MCP and GET route derived from the catalogue. Input: `head` optional (40 lowercase hex, default `HEAD`), `since` optional (40 lowercase hex), `pr` optional (ST-64 grammar). Output: the delta of RG-ST28-3 plus `text` (RG-ST28-4). The reviews come from the store only, as `diff.verdict.list` reads them (ST-27 RG-ST27-5).
Steps, errors in this order:
1. Input check: shapes as above, else refusal `delta_input_invalid`, nothing read. `since == head` is `delta_input_invalid`.
2. Current summary: ST-64's lookup for `head` (stored, else computed offline from the clone, never stored, never fetched); absent: `head_unavailable` (ST-64's id, unchanged). Unusable: `decisions_unavailable`.
3. Previous head: `since` if given; else the entry **before `head`** in `diff/line/<key>` (RG-ST28-6), `key` = `pr:<locator>` when `pr` is given, else `branch:<current branch of the working copy>`; `head` not in the line: the **last** entry (the head is new on the line). No entry, no branch (detached HEAD), or no line record: `previous = None` (first iteration). A given `since` is never silently dropped.
4. Previous summary: the stored record only, else computed offline when its commit is in the clone; else refusal `since_unavailable` naming the sha. Unusable: `decisions_unavailable`.
5. Reviews: with `pr`, the valid records under the prefix `<PR key>/` of the store (owner and repo lower-cased, the trailing `/` is part of the prefix: `#1/` never matches `#12/`), decoded by `Review::from_body`, the helper shared with `diff.verdict.list` (a move, not a copy); an invalid record is ignored. Without `pr`: `{}` (no verdict is keyed by a branch). **No file of the branch is read, ever** (ST-27 INV-ST27-2).
6. `delta(previous, current, reviews)`, rendered.
Errors are refusals; ids `delta_input_invalid`, `since_unavailable`, `decisions_unavailable` are new, `head_unavailable`, `not_a_repository`, `pr_not_local` are ST-64's.

### RG-ST28-6: the line
Record `diff/line/<key>` (namespace `diff`, category `line`), one field `heads`: canonical JSON list of 40-hex strings, oldest first. `summarize` (ST-64's write, **default base only**, same condition as storing the summary) appends the head it just stored when it is not already the last entry: `key` is `branch:<name>` when the head summarized is `HEAD` and the working copy is on a branch, `pr:<locator>` with `--pr`, nothing otherwise (`--head <sha>` of another commit, detached HEAD). A head already in the list but not last (an old head summarized again after a forced push back) is moved to the end. At most `LINE_MAX = 50` entries: the oldest drop. A record whose `heads` does not decode is treated as absent and replaced at the next append; `revalidate` reports it `line_unreadable`. The append happens in the same `apply` as the summary write when both change.

### RG-ST28-7: what `summarize` stores in addition (change to ST-64's record)
One add-only key of `diff/summary/<head>`: `decisions[].digest` (RG-ST28-1). **No `reviews`, no `reviews_error`**: verdicts are store records read when the delta is computed (ST-27), so the summary snapshots nothing of them and `summarize` reads no decisions file. Same inputs, same bytes (INV-ST64-1 holds).

### RG-ST28-8: refusal of a missing precondition is visible
A summary with `decisions` whose entries lack `digest` is never read as "unchanged": it is refused (RG-ST28-2), so a delta never reports `modified` or `settled` from a missing field.

## Requirements placed on other stories
- **ST-27** (merged contract, replaces the v1 assumptions): (a) a review is the store record `diff/verdict/<owner/repo#n>/<decision id>`, body `{state, head, digest, summary, at, reason?}`, `digest` mandatory, written by the pilot only (`diff.verdict.set` is pilot-only), so **authenticity** [DA F-4] is settled by the store, not by a trust rule here; (b) never deleted: a revoke writes `to_review`; the record of a vanished decision stays (AC-3.2); (c) `Review` and the pure decoder `Review::from_body` live in `crates/diff/src/verdict.rs`; the reading of a PR's records is shared with `diff.verdict.list`; (d) no branch file is a source. **Re-read gate** [DA F-12]: T-1 and T-6 start from ST-27's merged names; a gap changes these specs first.
- **ST-26**: `Decision.digest` (RG-ST28-1), and `decisions[].digest` in the stored summary; if ST-26's PR 4 has merged without it, ST-28's T-1 and T-5 add it. ST-26's note "modified is a change of `summary`" is superseded by this story.
- **ST-64**: the summary lookup (stored, else offline) is a function reusable by `diff.delta`; the `Summary` decoder (`from_body`) accepts and keeps the add-only keys.
- **ST-53 / ST-29**: consume `diff.delta` output; unknown keys ignored.

## Invariants
- INV-ST28-1: `delta` and `render` are pure and total: same inputs, same bytes, any order of the map's construction (maps are ordered), no panic on any input.
- INV-ST28-2: a shift of lines alone (same ids, summaries, digests, different `locations`) gives empty `added`, `removed`, `modified` (INV-76, INV-77).
- INV-ST28-3: a decision is `settled` only through a **valid** verdict (same id, same digest), never through the absence of a change (INV-78: acceptance binds the substance judged).
- INV-ST28-4: every current id is in exactly one of `settled` and `to_review` [DA F-8].
- INV-ST28-5: `stale` ⊆ ids of `Dc`; every stale id is in `to_review` with `why = stale`; no stale id is `settled`.
- INV-ST28-6: the result depends on the two stored summaries and the PR's store records only, not on git history nor on any file of the branch (INV-80, ST-27 INV-ST27-2); `since` and `head` swapped give the mirrored `added`/`removed`.
- INV-ST28-7: `diff.delta` writes nothing, fetches nothing (INV-ST64-7).
- INV-ST28-8: no field of the delta alters a verdict, a decision or the summary's verdict.

## Case matrix (literal; entries written `id/summary/digest`, reviews `id:state@digest`)
Base entries `D = {a/"adds dependency a"/h1, b/"adds dependency b"/h2}` unless stated. `store` = the PR's review records, read when the delta is computed (one set, no previous set): `id:state@digest`; none unless stated.

| # | Case | previous | current | Expected |
|---|---|---|---|---|
| 1 | First iteration | none | `D` | `first = true`, `added = [a, b]`, `to_review = [a new, b new]`, `since = ""` |
| 2 | One removed, one new | `D` | `{a/../h1, c/"adds dependency c"/h3}`; store `a:accepted@h1` | `added=[c]`, `removed=[b]`, `modified=[]`, `settled.accepted=1`, `to_review=[c new]` |
| 3 | Accepted unchanged | `D` | `D`; store `a:accepted@h1` | `a` settled, not in `to_review`; `b` to review `unjudged` |
| 4 | Accepted then modified | `D` | `a` digest `h1x`, summary identical; store `a:accepted@h1` | `modified=[a]`, `stale=[a accepted]`, `a` to review `stale`, not settled (INV-ST28-3) |
| 5 | Digest changed, summary identical | `a/"changes dependency regex"/h1` | same summary, digest `h9` | `modified=[a]` (AC-1.3) |
| 6 | Summary changed, digest identical | `a/"S1"/h1` | `a/"S2"/h1` | `modified=[]` (substance only) |
| 7 | Shift of lines | entries with locations 10 | same, locations 13 | no `added`, `removed`, `modified` (INV-ST28-2) |
| 8 | Rejected stays | `D` | `D`; store `a:rejected@h1` | `a` settled, `settled.rejected = 1`, `reappeared=[]` (AMB-20) |
| 9 | Rejected comes back | `{b}` | `D`; store `a:rejected@h1` | `added=[a]`, `reappeared=[a]`, `a` settled (rejected) |
| 10 | Reappeared, modified since | `{b}` | `D` with `a` digest `h5`; store `a:rejected@h1` | `reappeared=[a]`, `a` to review `stale` |
| 11 | Forced push, verdicts survive | `D` | `D` (new head); store `a:accepted@h1, b:accepted@h2` | `a`, `b` settled, `stale=[]`, no alert line (a push does not touch the store) |
| 12 | Forced push, one decision changed | `D` | `D` with `a` digest `h1x`; store `a:accepted@h1, b:rejected@h2` | `stale=[a accepted]`, `a` to review `stale`, `b` settled; text `1 review no longer applies` |
| 13 | Both states stale | `D` | `D` with `a` digest `h1x`, `b` digest `h2x`; store `a:accepted@h1, b:rejected@h2` | text `2 reviews no longer apply` |
| 14 | Explicit revoke | `D` | `D`; store `a:to_review@h1` | `stale=[]`, `a` to review `unjudged` |
| 15 | Reviewed decision removed | `D` | `{b}`; store `a:accepted@h1` | `removed=[a]`, `stale=[]`; the record stays |
| 16 | Verdict on an older digest | `D` | `D`; store `a:accepted@h0` (digest not current) | `stale=[a accepted]`, `a` to review `stale` |
| 17 | Invalid record | `D` | `D`; store record under `a` whose body lacks `digest` | record ignored (ST-27 RG-ST27-1), `a` to review `unjudged`, `stale=[]` |
| 18 | Verdict given since | `D` | `D`; store `a:accepted@h1` written after the previous head was summarized | `a` settled (the delta reads the store as it is now) |
| 19 | Mirror | cases 2 current, previous swapped | | `added`/`removed` swapped (INV-ST28-6) |
| 20 | Both empty | `{}` | `{}` | text `no structural decision in either iteration` |
| 21 | Nothing moved, all settled | `D` | same; store `a:accepted@h1, b:accepted@h2` | text `no change since <7 hex>: 2 settled` |
| 22b | Digest formats differ | previous digests `1:..`, current `2:..` | | refusal `decisions_unavailable`, reason `digest_format` |
| 22 | Unusable summary | previous without `decisions` / entry without `digest` / `decisions_error` | | refusal `decisions_unavailable`, names head and reason |
| 23 | `since` unknown | `--since <40 hex absent>` | | `since_unavailable`, nothing stored |
| 24 | Bad input | `--since ABC`, `--since` = head, `--head` uppercase, `--pr a/b#01` | | `delta_input_invalid`, each, nothing read |
| 25 | Line, forced push | summarize B1 then force-push rewrites to B2 (B1 not an ancestor), summarize B2, `delta --head B2` | | previous = B1 from the line; delta computed |
| 26 | Line, first | one summarize | | `first = true` |
| 27 | Line, branch vs `--pr` | summarize on branch `x/y`; `delta --pr o/r#7` with no line for that key | | first iteration for that key |
| 28 | Line bounds | 51 summarizes of distinct heads | | 50 entries, oldest dropped; same head twice in a row once |
| 29a | `--pr` reads the store | `delta --pr o/r#7` with records `diff/verdict/o/r#7/a` (`accepted@h1`) and `diff/verdict/o/r#71/b` | | `a` settled; the record of `#71` is not read (prefix ends with `/`); without `--pr`, no review is read |
| 29 | Detached / other `--head` | summarize with `--head <other>` | | no line record written |
| 30 | `--since` given, line has another | | | `since` wins |
| 31 | Summarize stores | head with decisions | | `decisions[].digest` present; **no** `reviews`, no `reviews_error`; `summarize` reads no decisions file |
| 38 | Branch file is no source | head whose tree holds `.arbitre/decisions/x.toml` with `a: accepted` | | `a` to review `unjudged`; nothing read from the file (ST-27 INV-ST27-2) |
| 32 | Pure read | `delta` on any case | | records, log, clone objects unchanged (INV-ST28-7), repeat identical |
| 33 | Digest | dependency `"1"` vs `"2"`: digests differ; same facts reformatted: equal; a shift of lines: equal | | |
| 34 | Property | random insertion of blank lines in the sources of cases 33's decisions | | digest, and so delta, unchanged |
| 35 | Property: partition | random iterations and reviews | | INV-ST28-4, INV-ST28-5, INV-ST28-1 hold |
| 36 | Summarize twice, same head | | | line unchanged, summary unchanged, no second write |
| 37 | Damaged line record | `heads` not JSON | | treated as first; `revalidate` reports `line_unreadable`; the next summarize replaces it |

## Dependencies
| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-26 PR 4 (`decisions` in the summary) | Internal | the entries compared | Blocking for T-5 and T-6 |
| ST-27 (`Review`, `Review::from_body`, the store records) | Internal | the verdicts compared | Blocking for T-1 (type) and T-6 (reader) |
| ST-64 | Internal, merged | record, lookup, `summarize`, hook, `diff.summary` | Available |
| `sha2` (workspace) | External, shared | the digest | Available, inherited |

## Conflicts and ambiguities
| # | Description | Resolution |
|---|---|---|
| [CONFLIT-A] | ST-26 compares `summary` under the same id; the summary text of `changes dependency "regex"` does not change when the version does, so INV-78 (accepted then modified goes back to review) would fail silently | digest of substance (A-1), a change to ST-26's `Decision` |
| [CONFLIT-B] | (v1) verdicts of a branch file differ per head | superseded by ST-27 A-2: one set of store records per PR, read at delta time, no snapshot |
| [CONFLIT-C] | (v1) a revoke and a loss look the same | gone: no loss with a store; a revoke writes `to_review`, never deletes (ST-27 D-6) |
| [AMB-A] | the previous iteration after a forced push: ancestry no longer finds it | the line (A-2) |
| [AMB-B] | modified decision with a rejection | the verdict is stale, to review (A-3) |
| [AMB-C] | the base moved between iterations | not reported; both summaries are against their own merge base |

## Invariants candidates (synthesis)
### @Invariant (stateless)
- `INV-ST28-1` to `INV-ST28-6`, `INV-ST28-8` above.
### @Property (stateful)
- `PROP-ST28-1`: `diff.delta` is a pure read (INV-ST28-7); simulator: the store and a local repository with a bare remote, as ST-64.
- `PROP-ST28-2`: after a forced push, the line still yields the previous head; simulator: a temporary repository, `git push --force` to a local bare remote.
