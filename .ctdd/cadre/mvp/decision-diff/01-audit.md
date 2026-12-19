# B · Framing 1 — Audit of the existing code

[Brief](../decision-diff.md) · Read on `main` at `225e5c23`, 2026-12-19. Revision 2 adds what the devil's advocate verified ([06](06-da-review.md)).

## Pipeline today

- **Entry points.** Module actions in [wiring/diff.rs](../../../../crates/cli/src/wiring/diff.rs): `diff.summarize` (l.252), `diff.summary` (l.286), `diff.review` (l.334), `diff.hook.install`, `diff.check`. The pre-push hook ([hook.rs](../../../../crates/diff/src/hook.rs)) runs `anvil diff summarize --head`. The web UI calls the same actions (Review.tsx, ComputeSummary.tsx). PR triage only reads a decision count (`decision_count`, prs_triage.rs).
- **Core.** `summarize_with` ([lib.rs](../../../../crates/diff/src/lib.rs) l.226) reads Git trees only (`checkout::read_tree`), never the working tree.
- **Base.** The requested base defaults to `origin/main`, else `main`, in the local clone (`checkout::default_base`). The resolved base is `git merge-base <rev> <head>` (`check_report`, lib.rs l.92). The PR's own `baseRefOid` (triage snapshot, `pulls.rs` l.243) is only a zone-cache key; it never reaches summarize. The requested ref is not recorded.
- **Storage.** Store module `diff`, three tables: `summary` keyed by head alone, written only when the base is the default and the body changed (diff.rs l.79–97); `clone`; `review` keyed `pr/decision id`. A summary for a custom base is never stored.
- **Crate rules.** `anvil-diff` may depend on `anvil-core`, `anvil-codegraph`, `anvil-ctdd` only ([graph.py](../../../../scripts/lib/graph.py) l.18). Not on `anvil-memory` nor `anvil-agents`: those joins happen in CLI wiring or the UI.
- **Zones.** `crates/diff/src/{lib,summary,checkout,zones,bounds}.rs` and `crates/cli/src/serve/gate.rs` are `Full` ([full-paths.toml](../../../../scripts/full-paths.toml)).

## Extraction

[extract/mod.rs](../../../../crates/diff/src/extract/mod.rs). Five structural detectors, Rust only (one reader, lib.rs l.36):

| Detector | Emits | Location |
|---|---|---|
| Module | created/removed module names | `(file, 1)` |
| PublicApi | one decision per file: "adds a, removes r, changes c" on bare `pub` signatures | min line of changed items |
| Dependency | add/remove/spec change per manifest entry | manifest line (base line on removal) |
| Config | build settings, manifests, `.yml/.yaml/.toml/.github/*` | `(file, 1)` |
| Migration | `migrations/` or `.sql` paths | `(file, 1)` |

- `Decision` (mod.rs l.108): id `<category>:<subject>` (no content, no line), category, template summary, a line-free **substance digest** (`1:<hex>`), origin (`Structural` only), files, `locations: Vec<(file, line)>`, then risk (zones) and coverage (invariants report).
- **Invisible:** body and logic changes (`case_12_body_only_decides_nothing`, [extract_cases.rs](../../../../crates/diff/tests/extract_cases.rs) l.322), private items, removed or weakened tests, concurrency, business and authorization conditions, non-Rust code, cross-file relations. Comment-only and whitespace changes are suppressed on purpose.
- **Limits:** more than 300 changed files → `change_too_large`. One unreadable changed file → `decisions_unreadable` for the whole PR (lib.rs l.196). No per-analyzer status.
- **No interpretation, no adapter.** The CLI builds every module context with `ai: None` ([call.rs](../../../../crates/cli/src/call.rs) l.123–131); no crate implements the port; diff actions declare no network (`requires_network` empty, wiring/diff.rs l.455). The agents module already launches the `claude` binary ([adapters/claude_code.rs](../../../../crates/agents/src/adapters/claude_code.rs) l.43). No call to the `Ai` port ([core/ai.rs](../../../../crates/core/src/ai.rs): one structured request, one structured answer, errors `NotConfigured|Unreachable|KeyRefused|Timeout`). Summaries are deterministic templates.

## Summary and the review digest

- `SummaryDecision` ([summary.rs](../../../../crates/diff/src/summary.rs) l.45): id, category, summary, files, `locations (file, line)`, risk, coverage. The substance digest and origin are **dropped** in the conversion (lib.rs l.209–217).
- `SummaryDecision::digest` (l.59): first 16 hex of SHA-256 of `category`, `summary`, sorted `files`. No line, no signature, no content. Since a public-API summary only holds counts, two different changes with the same counts in the same file share a digest.
- No schema version, no evidence revision, no analyzer status. `decisions: None` + `decisions_error` means no analysis; `Some([])` means analysed and empty, but the note "no structural decision in N changed files" is not stored.
- `impact` ([radius.rs](../../../../crates/diff/src/radius.rs)): untouched callers as `{symbol, file}` and impacted test ids, no line, no relation to a decision.
- Laws: `laws/*.spec` compared base vs head via `anvil_ctdd::contract` give `untested_rules`, carried in the check report, not in the summary.

## Review and gate

- **Verdict record** ([verdict.rs](../../../../crates/diff/src/verdict.rs) l.36, 101): `REVIEW/<pr>/<decision id>` = `{state, head, digest, summary, at[, reason]}`. No actor. One record per (PR, decision), overwritten: no history.
- **Write check.** `diff.review` refuses `review_stale` unless the stored summary of that head has the same id and digest.
- **Resolution.** `applies` (verdict.rs l.160) = same id and same digest; the head is ignored. `resolve` (l.167) carries an approval to any head where the pair recurs; reviews matching nothing become `stale_reviews`, shown as a banner.
- **Consequence, the B case.** Same files, same summary, condition changed on a new head: same digest, the old approval resolves as `accepted`. Nothing detects it, and the change produces no decision anyway when it is body-only. The A case (line shift) keeps the approval only because the digest ignores lines.
- **Gate recomputes.** Before a merge, `with_decision` (gate.rs l.405–423) calls `diff.summarize` for the PR and the head shown.
- **C-TDD verdicts** are `Pass`, `Fail`, `Vacuous`, `Missing`, `Drift` ([ctdd verdict.rs](../../../../crates/ctdd/src/verdict.rs) l.29–35); invariant rules are `respected`, `weakened`, `violated`.
- **Gate** ([gate.rs](../../../../crates/cli/src/serve/gate.rs) l.316, 362–405): "unreadable" if the summary's head differs from the head shown; only `rejected` decisions and violated rules block the merge. `to_review` does not block. "Merge anyway" with a reason exists in the UI.
- **No clarify or rework path** bound to a decision. `grep -i clarif crates/agents/src` is empty. Existing pilot paths are phase-level (`chantier.rs` decide/reopen), question replies (`reply.rs`) and a link "Open the agent's request" to the cockpit.

## Interface

- [review.ts](../../../../crates/web/ui/src/review.ts) `toReview` (l.90–114) keeps id, category, summary, files, risk, coverage, digest, review, reason. **Drops `locations` and `reviewed_head`.** Impact becomes two counts.
- [Review.tsx](../../../../crates/web/ui/src/screens/Review.tsx): summary, `files.join(', ')` (l.217), badges; actions Accept and Reject with a one-line reason (l.226); Merge, Merge anyway, Open the agent's request. `diff.review` accepts `to_review` (reset) but no button sends it.
- Memory notes come from a UI-side call `anvil.kg.context-for` on decision files, not from the report.

## Reusable inputs

- **Code graph** (rebuild 2): `impact()` (reverse closure), `slice()` (body, callers, tests, notes, rules), `ids_in_file` + node byte spans, `is_test`. No direct "changed line range → symbol" function: it is `ids_in_file` plus span.
- **Memory** (rebuild 3): `context_for` with freshness, anchors `sym:`/`file:`; no range anchor. Reachable from wiring only.
- **Rules and laws:** `anvil-ctdd` (`trace::is_law_id`, `lock`, `contract`, `verdict`). Rule ids like `RG-ST04-5.2` appear in code comments and `.ctdd` specs.
- **Eval** ([ST-25](../../../../docs/decisions/ST-25-eval-set.md)): 40 cases in `eval/extractor/cases/*.toml`, harness `crates/diff/src/eval/*` and `diff-eval` bin, split on head hex digit. **0 of 40 cases are labelled** (`labelled = true` nowhere). Granularity `(category, file)`, structural categories only. [ST-26](../../../stories/ST-26/state.json): T-1..T-5 done, T-6..T-8 waiting on the labels (task G-3). No result recorded.
- **Story ids:** highest is ST-197; ST-198+ free on `main` (recheck open branches before allocating).

## Replaying the worked case (#476, `87f4fefe..2ee6b939`)

Eight hunks in five files with `-U0` (six with Git's default three lines of context: the block count depends on the diff options). What today's extractor would report, by reading the detectors: one `config` decision for the new `.config/nextest.toml`; the `subsets` change is a body-only change of a function whose signature is unchanged, so **no decision**. The removed doc comment cited `RG-ST04-5.2 item 5`; [ST-04 specs](../../../stories/ST-04/02_specs.md) l.205 (rule heading l.199) still require "each subset of the toggleable modules … pairs only above 6". The change contradicts a recorded `@Invariant` and nothing says so.

## Identical hunks (#478, `3d25983b`)

`crates/cli/src/wiring/agents_setup_tests.rs` holds two hunks with the same path, old text and new text (`["k1"]` → `["e1"]`, l.794 and l.804, same test function) and several more identical pairs (`f.mark(&["k1"])`). Content alone cannot identify a hunk.
