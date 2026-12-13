# E-1 — Devil's advocate (phase 5, iteration 2)

**Verdict: GO with fixes.** The revision closes F-1 to F-11. Four new points concern the implementation (N-1 to N-4). N-1 can quietly undo D-3, and N-2 and N-3 would turn a T-5 test red against correct code. Each is a line in the brief, not a redesign. Iteration 1 is in `history/05_da_review_v1.md`.

## Status of the v1 findings

| Finding | Status | Check |
|---|---|---|
| F-1 labels | closed | The labels come from the generator: the declaration `card.actions`, literal tables, or cardless words by construction. Every case is asserted, and the guard stays in production. REF-02 `is_some`, REF-01 fallback and alias, and REF-03 allow-one now fail (RG-E1-7). |
| F-2 INV-02 | closed by D-3, provided N-1 holds | The real `tools/list` (call.rs:96-104) goes through `listed_for`, and the tests drive it for 12 cards. |
| F-3 INV-01 | closed, minor leftover N-4 | The spec is built as production builds it (agents_session.rs:1205-1221). The label is a literal mode word, and the flag must appear exactly once. |
| F-4 REF-02 | closed, see N-3 | The acceptance map is keyed by the real `key::scoped` (key.rs:22), the key production reads (agents_session.rs:1006-1011). |
| F-5 | closed | The hollow assertions are dropped. |
| F-6 | closed | `rt_off.rs` is in T-1, and lang.md:248 and :252 are in RG-E1-8. |
| F-7 | closed | `when` panics on a bad key instead of escaping it. |
| F-8 | closed | `IDLE` is ported and kept. Only `REPEAT` and `NINE` are added. |
| F-9 | closed | The generator asserts `variant != digest` before using the `upper` kind. |
| F-10 | closed | The test needs no `required-features`, and the outcome id is stated. |
| F-11 | closed, wording in N-4 | Every mutation is now expected to give FAIL. |

## New points

**N-1 (major, T-4b brief). The rewrite of `call.rs` must not hide a leak.**
Two rewrites look the same and differ on a leak:
- Keeping the iteration over `card.actions` with a `listed_for` filter keeps the card order but can never show a foreign name. With the `listed_for` always-true mutation, INV-02 then passes and D-3 is hollow.
- Filtering `all` and then dropping names with no position (`filter_map(position)`) hides the leak the same way.

Fix: write it out in the brief as
`let mut v: Vec<_> = all.iter().copied().filter(|a| listed_for(card, &a.name)).collect(); v.sort_by_key(|a| card.actions.iter().position(|n| *n == a.name).unwrap_or(usize::MAX));`
(the sort is stable, and a leaked name stays at the end). The INV-02 run of T-7 is the proof.

**N-2 (major, T-5 INV-02). Two cases fail against correct code unless the fixture handles them.**
- The real listing contains only the actions of enabled modules (`tools::listed(&catalog)`). `code`, `law`, `diff` and `prs` are off by default (agents_card.rs:65). With the label `card.actions.contains(a)`, the card actions of those modules are labelled present but are not listed. Fix: enable every module in the fixture first (`module enable`, as agents_card.rs:93-95 does for two of them).
- `session_as(f, c, "my-agent", "")` has no card (card.rs:294) and lists nothing. Fix: the `my-agent` card is reached as `("orchestrator", "my:agent")`, and `orchestrator` with another value (`acme`).

**N-3 (minor, REF-01 and REF-02 generators).**
- REF-01: the "plain card words" control must leave out `my-agent`, because `has_card("my-agent")` is false (card.rs:294). It is in the cardless list on purpose. Otherwise the control fails against correct code.
- REF-02: make "current accepted in the other project" an explicit seventh kind, labelled refused. That is the only case that detects a `scoped` that ignores the project, and the six kinds listed do not include it. Count: 12 x 7 x 2 = 168 cases, of which 144 are activations (the `current` kind in its own project is accepted and does not activate).

**N-4 (minor, INV-01).**
- `launch_args` does not read `sandbox` (claude_code.rs:91-128), so the sandbox axis repeats identical argv. That gives 96 keys for only 48 distinct inputs. Replace it with `max_budget_usd` `Some`/`None` (read at :99), or drop it (48 cases).
- In RG-E1-7, the `tools is Some` cards are the `dontAsk` ones (setup, triager), not `auto`. The mutation that drops the flag is caught by "present exactly once"; fix the "Why FAIL" text.

Nothing else is new. Moving the card order into a sort is guarded by the existing `a_proven_session_lists_exactly_its_cards_actions_in_card_order` test. The verifier half is unchanged from iteration 1, and it holds.
