# ST-61 arbitrations

Each item had a reversible default. Quentin's answers are dated 2026-12-07.

## A-1: what "Check live state" does
- Options: (a) re-read the card only; (b) **settle lost runs (`agents.exec.recover`) + source refresh (`arbitre.source.refresh`) + re-read**; (c) a new action probing the deploy target.
- **Decided by Quentin: the default, (b).** Both actions exist, are not pilot-only and need no presence; no new action, nothing about authorization touched. (c) cannot be generic (a deploy script has no read side).
- Plainly: (b) cannot see inside a deploy target; the button says so.

## A-2: when an outcome is shown
- **Decided by Quentin: the default**, only while it is not older than the current go (`outcome.at >= authorized.at`), so a new go never carries an old failure.

## A-3: the session can still re-run after unknown
- After a non-critical unknown run the go is kept (`settle`, ST-37), so the session may `agents gesture run` again.
- **Decided by Quentin: (b)**, refuse `run` while `last_outcome` is unknown and not older than the go, as its own full-cycle story ST-72 "No re-run on an unknown outcome". ST-61 does not implement it; the panel copy and the PR body state the gap.
- Consequence in ST-61 (coordinator, from the ST-72 plan): Authorize is hidden on an unknown outcome only while a go stands (state authorized, where "Withdraw the go" is offered). After the go is withdrawn (state waiting) Authorize is shown again, with the unknown outcome displayed beside it: re-granting is the unlock for ST-72's rule.

## A-4: "Mark done" after verifying
- **Decided by Quentin: the default**, not offered on an unknown outcome.

## A-5: "Ask the session to check"
- **Decided by Quentin: make it real** (ST-50 merged). The button sends, through `agents.session.send` (pilot-only, behind presence, like every message box), the fixed text "Your last run of <title> (<id>) ended with an unknown outcome; check its live state and report." to the session that deposited the request (`session` field, now returned by `agents.gesture.show`). The executor does not record who ran it; the depositing session is the one the run rule allows besides the pilot and the chantier.
- Grey with a reason when the request has no verified depositor, or the session is gone from the list, or finished or not found. Also disabled with the reason when the Touch ID window is closed. Logic: `crates/web/ui/src/askCheck.ts`.

## A-6: frame 07a "Dismiss" (Quentin: the wireframe is the requirement)
- A stale request offers "Re-check" or "Dismiss", not "Send back".
- No dismiss action exists. **Mapped to the closest existing one: `agents.gesture.send-back`** with the fixed note "Dismissed by the pilot: its source changed." (`DISMISS_NOTE` in `card.ts`). Effect: the request leaves the pilot's list and the agent reads the note. It is not a close of the item: a dedicated pilot "dismiss" that closes it would be a new action (story to open if wanted).
- **Decided by Quentin, 2026-12-07**: keep the send-back with the note. A real pilot "dismiss and close" only if dismissed items come back (then its own story).
