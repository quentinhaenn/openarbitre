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
- **Options**: (a) apply open to any caller (the log keeps the author), answer `pilot_only` (interface only); (b) both pilot-only; (c) both open.
- **Default**: (a). Applying only moves planned days, like `plan.push` and ST-12 A-8; answering decides for you (RG-G6) and can drop or retype an item, so an agent session may not. Cost: no answer from the terminal; the screen (PR 3) is the way, and the pilot-only answer waits for PR 2.
- **Recommendation**: (a). If you want to answer from the terminal, the pilot CLI route of `arbitre_pilot.rs` can carry it later.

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
- **Question**: the pass in `05_da_review.md` was applied by the cycle itself (the skill returns instructions only). ST-12's independent pass found a blocking issue the self-review missed.
- **Default**: ask for an independent read before PR 1's code starts; the cycle does not wait for it to open the docs PR.
- **Recommendation**: do it, it is cheap against a wrong foundation.
