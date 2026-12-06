# Review: ST-46, React interface (phase 8)

The `reviewer` and `ponytail:ponytail-review` skills returned instructions only; both were applied by hand to the whole diff (three PRs). Tests: `node --test` 23 pass (client mapping, greyed decision, pilot call, plan items, sessions); `scripts/ci.sh` green on the tip (see the PR bodies).

## Reviewer verdict: CHANGES REQUESTED, then APPROVED after the fixes below

| Spec | Status | Notes |
|---|---|---|
| RG-1 real or greyed from the catalogue | covered | `availability` tested; screens call `can` for the modules they need |
| RG-2 server order, active only, done in this visit | covered | checked in a browser: a done request leaves the list and shows under "Done in this visit" |
| RG-3 badges in words | covered | `levelOf` tested |
| RG-4 pilot call shape | covered | `pilotCall` tested with literal bodies; a go on a critical production request ran against a real server up to the server's refusal |
| RG-5 window, critical re-prompt, typed production confirmation | covered | all three prompts seen in a browser with a virtual authenticator |
| RG-6 service down | covered | server stopped: banner and last state kept (07b) |
| RG-7 sentences | covered | tested, unknown id prints the server message |
| INV-1 no data file, no local state | covered | no `data.ts`, no storage API in `src/` |
| INV-2 pilot actions only on the pilot route | covered | `pilotCall` names are the five pilot actions; settings go through `pilot()` |
| INV-3 greyed parts not clickable | covered | `NotYet` is `aria-disabled`, `GreyButton` is `disabled`; sidebar entries of greyed screens are links to a screen that says so |

Issues found and fixed in this review:
- **R-1 (major)** the pull request link regex (DA F-5) and the row verb had no test, and lived in `.tsx` files that `node --test` cannot load. Moved to `card.ts`, three tests added. Wrong case tried: loosening the regex to `[^#\s]+` fails `a pull request link is built only from a clean owner/repo#number`.
- **R-2 (minor)** a click while the service is down threw an unhandled rejection; the store now says "The server cannot be reached. Nothing was sent." (in PR 2).

Not covered, said plainly:
- **Session stop and start** were not run against a live session (it would start a real agent). The mapping and list are tested and the list was read from the server (empty).
- **The Linux build of `dist`** was not compared with the Mac one (DA F-1, arbitration A-2).
- PR 1 and PR 2 alone carry the review fixes only through PR 3 (the fixes sit in the last commit of the stack).

## ponytail review

- `Modal` on the native `<dialog>` replaced Radix (two packages fewer, no CSP-blocked `<style>`); dnd-kit, xterm, fonts, oxlint, themes dropped.
- `route.ts`: `href` is an alias of `hashOf`; a rename would remove one line, not worth the churn.
- `Placeholder` and `NotYet` are the one mechanism for every greyed screen; no per-screen copy.
- Nothing else to cut. net: -1 line possible.

## Checked in a browser (headless Chrome, 1440x960, temporary store, virtual authenticator)

Needs you (list, top 5, badges, quick Authorize), panel (by hand, decision, production, critical), Touch ID prompt and critical re-prompt, typed production confirmation, refusal sentence ("the pull request cannot be checked now": the forge is unreachable in that setup), enrolment, Settings Safety writes (critical targets, with the window closed it prompts Touch ID first), Today (server order, urgent and due badges), Knowledge (declare a project, search, read), Overview, greyed screens, service down. Compared with the wireframe PNGs 01b, 01c, 02a, 03b, 04, 07a, 07b: same structure and wording; differences by design are the greyed parts, no risk colour scale, no calendar, no project grouping.

## Wrong cases tried

`goPlan` scope test inverted (fails `a production go must be typed...`); `availability` filter inverted (fails 2 tests); session state fallback changed to `active` (fails `a session keeps the server state...`); pull request regex loosened (fails the link test). All restored.
