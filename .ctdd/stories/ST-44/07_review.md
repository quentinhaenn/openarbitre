# Code review: ST-44 Pilot actions on gestures and return to the session

## Verdict: APPROVED

Reviewed `origin/main...HEAD` (after merging `origin/main` with ST-07 MCP and #103) against `02_specs.md`, `04_plan.md` with its arbitrations (Q1 b, Q2 a, Q3 a, Q4 a), and ST-36 D-9 (`agents.gesture.show`). Mutation testing is suspended this sprint; catch-up list: `crates/agents/src/{pilot,reply}.rs` (Full).

## Spec conformance

| Rule | Status | Notes |
|---|---|---|
| RG-ST44-1.1 (`grant`) | ✅ Covered | Pure order in `pilot.rs::grant_checks`, pinned by `go_checks_run_in_the_fixed_order`; `copy_state` read outside any write; only step 7 writes `stale` |
| RG-ST44-1.2 (`revoke`) | ✅ Covered | `pilot.rs::revoke`; clears `authorized`, preserves `stale`, refuses `executing` and closed items |
| RG-ST44-1.3 (`send-back`) | ✅ Covered | Single atomic `apply_items` (`SetRecipient::Agent`, `sent_back`, cleared `authorized`); 200/201 and newline boundaries tested |
| RG-ST44-1.4 (`done`) | ✅ Covered | `pilot.rs::done`; refuses `blocked` (`gesture_not_playable` with blockers) and `executing` |
| RG-ST44-1.5 (first answer wins) | ✅ Covered | Idempotent repeats return `changed = false`; `two_grants_on_two_handles_converge` tests concurrent store handles |
| RG-ST44-1.6 (`pilot_only`) | ✅ Covered | 5 pilot actions marked `pilot_only ∧ mutating`; hidden from CLI `--help` and MCP `tools/list`; CLI refuses with `pilot_only` |
| RG-ST44-1.7 (`settings.set`) | ✅ Covered | `validate_targets`; round-trips through `Settings::from_text` |
| RG-ST44-2.1, 2.2 (`resolve`, `--as withdrawn`) | ✅ Covered | Identity checked first; `--as withdrawn` sets `Deleted`, clears `authorized`, reads `withdrawn` |
| RG-ST44-3.1, 3.3, 3.4 (`reply`, identity, read-only) | ✅ Covered | `Carrier`/`allowed` proptest + 3-session binary test; identical refusal bytes for stranger and unknown id; 50 reads write nothing |
| RG-ST44-3.2, 3.5 (`reading`, `last_outcome`) | ✅ Covered | First-match 9-row table, ordered tie tests, reason-specific `stale` sentences, `Outcome::decode` vectors |
| RG-ST44-3.6 (redeposit) | ✅ Covered | Refreezes on moved head for `authorize`, updates `modified_at` on fingerprint change, clears `authorized` and `stale`; grant-vs-redeposit race tested in both orders |
| RG-ST44-3.7 (list columns) | ✅ Covered | `authorization` and `stale` yes/no columns added; `item list|show` unchanged |
| Added scope: `agents.gesture.show` (ST-36 Q1 a, D-9) | ✅ Covered | Read-only, not `pilot_only`; returns `id`, `form`, `title`, `recipient`, `status`, `state`, `playable`, `blockers`, `verified`, `critical`, `modified_at`, `objects` (`kind`, `locator`, optional `seen_version`), `steps`, `options`, `authorization`, `stale`, plus optional command/target/scope/category/fingerprint/revision/copy/directory/address/question/authorized_at/stale_reason/stale_instruction/executing_since/answer/note`. `modified_at` written on create and updated on redeposit only when `fingerprint` changes |

## Plan conformance

T-1, T-2, T-3, T-3b, T-3c, T-4, T-5, T-6 delivered in the planned files. T-3 to T-3c success paths run in-process with `Author::UiUser` (P-6).

## Findings (minor, accepted)

### [MINEUR] R-1: `state:` is not the first text line (P-4 / UX-2)
The foundation text renderer sorts keys alphabetically, so `state` is not first in human text. JSON and text carry the exact same `state` word.

### [MINEUR] R-2: `blocked: yes` on done and withdrawn gestures
`blocked = id not in playable` (RG-ST44-3.2, literal), and `playable` holds active items only, so done/withdrawn gestures read `blocked: yes`. Faithfully follows the spec; ST-36 card view uses `state` first.

### [MINEUR] R-3: skeleton phase skipped
Recorded in `state.json` (pure rules and tests written test-first per file).

### [MINEUR] R-4: grant is read-check-write, not compare-and-set
Documented in `04_plan.md` ("Under-engineering", PROP-ST44-5/7); neutralized by reading row order and ST-37's taker rule.

### [MINEUR] R-5: `agents.gesture.list` omits duplicate `to` column
`recipient` is already present in `agents.gesture.list`; kept without duplicating the key.

### [MINEUR] R-6: `objects[].seen_version` in `agents.gesture.show`
`arbitre-core::catalog` reserves `version` as a property name globally (for `--version`), even inside nested output objects. Named `seen_version` (string); ST-36 `card.rs` aligns to `form` and `seen_version`.

### Tests & DA reservations
- No hollow test found: literal assertions, boundaries (`200`/`201`, newlines, U+202E), two-violation check order, proptests, real git repository, concurrent store handles, and `agents.gesture.show` snapshot/state coverage.
- DA iteration 2 reservations (F-9, F-10) addressed in `CONTRIBUTING.md` and `agents_reply.rs` assertions.

## Ponytail review
- `crates/agents/src/gesture.rs`: extracted `is_critical` and `parse_object` so `agents_reply.rs` reuses them instead of duplicating token matching or object parsing.
- `crates/cli/src/wiring/agents.rs`: extracted `active_blockers` shared by `agents_pilot.rs::load` and `agents_reply.rs::show`.
- `crates/cli/src/wiring/agents_pilot.rs`: `refused`, `fields`, `pilot_load` are small call-site readability helpers; `redeposit` vs `replay` missing-edges builder is 2 copies (below 3-copy bar).
- `crates/cli/src/wiring/agents_reply.rs`: `show` reuses `Extension::read`, `reading`, `Settings::from_text`, `super::yes`.
- net: Lean already. Ship.
