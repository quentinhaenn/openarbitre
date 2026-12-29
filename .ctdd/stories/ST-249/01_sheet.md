# ST-249 — Move policy from CLI wiring to its owning domains

Full, hand-run, starting at f34404bb after ST-248. A change to a rule should have one named
owner and be executable with explicit facts, without a terminal, real credentials or a forge.

## Boundaries and acceptance

- RG-1. Keep action names, schemas, refusal codes, permissions, ordering, trace fields, record
  formats and existing successful outputs. Compare deterministic fixture outputs byte for byte.
  Document the recovery path in RG-5 separately. No relaxation for missing evidence.
- RG-2. Put pure decisions in their domain crate and use-case sequencing in its application
  module. CLI maps actions, errors and values and provides storage, environment, clock, launcher,
  filesystem and network adapters. Keep existing store generics and async boundaries. No new
  crate, dependency, cross-domain crate import, global dispatcher framework or speculative port.
- RG-3. Preserve session proof, project and role boundaries, freshness, locks, action namespaces
  and one-batch writes. A stale card, invalid proof or changed origin must never gain authority.
- RG-4. Keep test assertions intact. Move only pure tests with their subjects. Leave integration
  tests and CLI fixtures, conformance tooling, contracts and the story lock in place.
- RG-5. A confirmed remote merge and a local recording failure must remain distinguishable.
  Reconcile by reading the forge and retrying the local fact only. Never replay a merge.
  Trigger identity-checked closure only after recording, with no duplicate effect. Preserve
  the existing recorded flag, warnings, unconfirmed outcome and rejection of stale evidence.

## Plan

Paths below start in crates/. Wiring means cli/src/wiring/. Each task keeps RG-1 to RG-4.
Extract helpers before sequencing and keep the adapters usable between slices.

| Task | Owner and work | Regression evidence |
|---|---|---|
| T-1 Identity | From agents_session.rs move caller/proven/who and digest decisions to agents/src/identity.rs. Reuse session identity, role cards and orchestrator checks. Environment and store reads stay at the edge. | agents_session, agents_card, mismatched claim and stale card |
| T-2 Review | From diff_review.rs move Facts decisions to diff/src/review.rs and lineage rules where appropriate. Preserve question fate, stale and acknowledgement semantics. | diff_review_tests, carried refusals and answer lineage |
| T-3 Submit | Extract check_submit and submit_by sequencing from agents_chantier.rs into agents/src/app/submit.rs. Reuse precheck, zone rules and seal checks. Keep revision checks under the lock through atomic submission. | agents_chantier, stale document and modified sealed tests |
| T-4 Observe | Move poll_once and collect/Gathered policy from agents_session.rs and agents_chantier.rs to agents/src/app/observe.rs. Reuse plan_poll, shown and view. Preserve last successful read and blocker precedence. | agents_chantier_view_tests, shown_tests and failed polls |
| T-5 Merge | Apply RG-5. Assemble typed facts for diff/src/gate.rs from merge_verdict.rs. Move merge/confirm from prs.rs into prs/src/app.rs with PullForge. Route confirmed facts to agents/src/app/merge_close.rs from agents_end.rs. Replace call.rs action-name interception with explicit adapters for declaration, snapshot age, forge, verdict, closure and triage. Preserve sandbox checks, trailers and override limits. | diff_merge_tests, stale head/base, ambiguous owner, successful remote with failed local write, no second merge |
| T-6 Grant | Move pilot gesture sequencing from agents_pilot.rs into agents/src/app/grant.rs. Reuse pilot and gesture rules. Keep presence, target binding, expiry and consumed grants. | agents_exec, agents_reply and changed grants |
| T-7 Remaining wiring | Audit remaining policy, especially law.rs, kg.rs, calendar.rs and calendar_snapshot.rs. Extract rules to ctdd, memory and calendar or plan as owned. Leave sealed build execution, graph reads and Agenda transport in adapters. Record any residual rule with its owner and reason. | law_tests, kg_tests, calendar and snapshot tests |

## Verification

Record independent DA, red witnesses at the intended boundaries, then seal test content before
fresh implementation. Enumerate targets before filtered runs. Try a wrong case for each moved
rule and restore it. Use isolated fixtures. Run affected conformance checks, fmt, clippy and
boundary suites per AGENTS.md A–F once on the integrated candidate. Record the checked tree,
unrun checks and independent review. A passing review does not assert personal pilot validation.
