# Arbitrations for Quentin: ST-13

Defaults below are taken and the work continues; a different answer is cheap to apply before the code starts (most are one rule in `arbitrate.rs` or `question.rs`).

## A-1: Times inside the day?
- **Question**: does the proposal place items at times (timeline around calendar events and blocks, frame 04's day calendar)?
- **Options**: (a) no, days only; (b) yes, now.
- **Default**: (a). The proposal needs only capacities; times come with the block plan (ST-14, ST-15a, ST-16). Frame 04's calendar stays greyed.
- **Recommendation**: (a).

## A-2: Interface in a separate PR?
- **Options**: (a) third PR, Gen zone, after the questions PR; (b) with the server.
- **Default**: (a), as ST-12 A-7: a mutation-gated Rust change should not share a PR with a screen.
- **Recommendation**: (a).

## A-3: Which items stay: the prefix or first fit?
- **Question**: ST-12 places by first fit; ST-59's push keeps the top of the list and sends the tail.
- **Options**: (a) prefix (urgent first, then the stack top), so the day matches `plan.overflow` and the wireframe ("from the bottom of the list"); (b) first fit: a small low-ranked item may stay while a bigger higher-ranked one goes.
- **Default**: (a). Moves follow your ranking; first fit would reorder your priorities silently. Later days still take pushed items by first fit (as the week plan).
- **Recommendation**: (a).

## A-4: Who may apply a proposal, who may answer a question?
- **Options**: (a) apply open to any caller (the log keeps the author), answer `pilot_only` (interface only); (b) both pilot-only; (c) both open; (d) as (a), plus a way to answer from the terminal.
- **Default**: (a). Applying only moves planned days, like `plan.push` and ST-12 A-8; answering decides for you (RG-G6) and can drop or retype an item, so an agent session may not. The action is `arbitre.item.answer`, `pilot_only`: every other pilot decision (`arbitre.item.choose`, `memory answer`, the sources answer) already works this way, runs on `POST /api/pilot/<action>` and needs the presence window (Touch ID) like them. No frozen type, presence code or gate changes.
- **Cost, verified in the code**: there is no terminal route. `serve/routes.rs` refuses a `pilot_only` action on the generic route and conformance check 7 keeps `pilot_only` out of CLI and MCP; the earlier sentence "the pilot CLI route of `arbitre_pilot.rs` can carry it later" was wrong (the file says no surface offers them but the GUI). A terminal answer therefore means a foundation amendment (a new author or route), which this story does not make. Meanwhile the terminal user settles the situation with existing open actions (`plan.edit` shortens an item, `plan.move`, `plan.push`): the question then retires itself. What he cannot do from the terminal is "today anyway" on an urgent item that does not fit.
- **Gap between PR 2 and PR 3**: PR 2 creates questions that nothing can answer until PR 3 puts them on the Today screen. Merge PR 2 and PR 3 back to back (or hold PR 2's question creation behind PR 3).
- **Recommendation**: (a). Answer from the terminal only if it hurts in use, as its own foundation story.
- **Default taken 2026-12-07**: (a), pilot-only answer; PR 2 and PR 3 merge back to back. The CONTRIBUTING frozen-contract line goes in PR 2 (no `ci-change` label: it is for `scripts/ci.d/`, `scripts/lib/`, `.github/`).


## A-5: When capacity grows, pull work forward?
- **Options**: (a) no: show `free` minutes, you move items by hand; (b) propose pulling items from later days.
- **Default**: (a). Pulling moves planned days you chose (INV-54); YAGNI until you ask.
- **Recommendation**: (a).

## A-6: One question per item, or grouped?
- **Options**: (a) one per item and day: its own two options and effect; (b) one per overflowing day listing every item (v3 RG-13.4); (c) one grouped question (as "already done?", ST-34).
- **Default**: (a): the options of a grouped question cannot say per item what moves where. Five overflowing items give five questions.
- **Recommendation**: (a); revisit if the volume hurts (RENVOI-6 ordering and grouping deferred).

## A-7: Keep `plan.overflow` and `plan.push` (ST-59)?
- **Default**: yes, untouched. They push to tomorrow; the day proposal pushes within the week. A later cleanup can fold them in.
- **Recommendation**: keep for now.

## A-8: Size and roadmap sheet
- **Question**: the roadmap lists "Questions" at ≈ 2.5 h; the widened story is a day algorithm, three question kinds, the invalid scan, a pilot-only answer and a screen.
- **Default taken**: size L, ≈ 6 h of active session in three PRs (≈ 2 + 2.5 + 1.5), full cycle. The v4.3 sheet is not edited by this pass.
- **Recommendation**: amend the sheet; split off the `invalid` question into its own story only if the budget is tight (it is the v3 completion criterion, CONFLIT-1).

## A-9: Warn about an urgent item planned after today or after its due date?
- **Options**: (a) no: a day you chose stays (Known consequence); (b) a `late` warning, display only.
- **Default**: (a), YAGNI.
- **Recommendation**: (a); (b) is one line in `arbitrate.rs` when you want it.

## A-10: Question expiry and order (RENVOI-6)
- **Options**: (a) none: a question stays open until answered or retired because its situation is gone; all shown, by key; (b) expire after N days.
- **Default**: (a). v3 case 8 (two days unanswered: nothing moves, question visible) holds; a stale question retires itself when the day passes.
- **Recommendation**: (a).

## A-11: Second independent devil's advocate pass
- **Done** (second pass, "Independent read" in `05_da_review.md`): it found a blocking issue the self-review missed again (the action name, below). Nothing left to decide here.

## A-12: Friday: five questions for items that obviously go to Monday?
- **Question**: your framing asks when an overflowing item has "no room left in the week". The week window ends on Sunday (ST-12), so on a Friday every pushed item has no room in it (the weekend is closed) and Monday is outside: one `overflow` question per pushed item, each "keep today over capacity" or "Monday".
- **Options**: (a) keep the rule as written (window = rest of the week; asks every Friday); (b) look for room in the next 7 days (T+1 to T+7): a Friday item goes to Monday as a plain move; a question only when no day of those 7 has room but one later in the 14 does.
- **Default**: (a), because it is your wording.
- **Recommendation**: (b). It keeps the question for a real overload and is one constant in `arbitrate.rs`.
- **Default taken 2026-12-07**: (b). Pushed items look for room in `T+1` to `T+7` (a Friday item goes to Monday as a plain move); an `overflow` question only when none of those has room and a day in `T+8` to `T+13` does. Specs RG-ST13-2 and 4, cases 19, 19b, 40.


## A-13: Order the questions: urgent first, the rest later?
- **Question**: the story is size L and carries three question kinds. `overflow` is the Friday case above; `invalid` is the only one that edits a foreign item (type, title, drop) and needs `core::valid` scanning; `urgent` needs only `plan:<date>` answers.
- **Options**: (a) all three in PR 2 as written; (b) PR 2 carries the `urgent` question only (answers `plan:<date>`, no foreign-item edit); `overflow` and `invalid` follow as their own small stories, and until then an overflowing item with no room is a warning, an invalid item stays out of the day silently; (c) as (b) with `overflow` kept (it is the same answer shape).
- **Default**: (a) (the v3 completion criterion CONFLIT-1 is `invalid`).
- **Recommendation**: (c) if the budget is tight: PR 1 (the proposal) is the value and ships first anyway; `invalid` is the only part that brings the foreign-item edits, and the answer action is much simpler without them.
- **Default taken 2026-12-07**: the `invalid` question is cut (RG-ST13-7 deferred, cases 50 to 53 removed, AC-3.3 deferred); `urgent` and `overflow` stay. The answer's only option shape is `plan:<date>`: no foreign-item edit remains. The `invalid` question is a later story.

## A-14: PR 2 details taken without asking (reversible)
- **Answer on a question whose item is gone** (done, deleted, missing): refused `question_stale`, nothing written. Alternative: write the planned day anyway.
- **Unknown id** on `arbitre.item.answer`: `item_not_found` (existing id); `not_a_question` is for an existing item that is not a question of the day.
- **Predicate**: a public free function `arbitre_plan::is_plan_question(&Item)` (the wiring guard needs it); no `Pile` method, nothing else needs one.
- **`plan.arbitrate` lists** `new`, `open` and `closed` derived questions; an open question the situation no longer derives appears only in `retire`.
- **Reopened question** (active with a choice): treated as closed, never retired, never recreated.

## Decision (pilot)
- **Decision (Quentin, 2026-12-07):** all defaults kept (A-4, A-12, A-13, A-14 and every other item); nothing changes in the specs or the plan.
