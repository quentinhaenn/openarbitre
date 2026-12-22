# ST-214: Plan

Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `zones.toml`. Interface only: no Rust, contract, server action or dependency.

**The pilot signs this plan before T-1** (Full zone: presence, authorization), and answers the arbitrations of `02_specs.md` or accepts the recommendations.

## Delivery

One PR, `story/st-214-outcomes`, about three agent sessions (S, S, S). The first version planned two PRs and about six sessions; `main` has since done part of the work, and the rest is fixed at its root.

## Tasks

**T-1 Red tests** (S, story session). After: the signature.
- Rules RG-01 to 14, 16 to 18, 20.
- `api.test.ts`, `card.test.ts`, `setup.test.ts`, new `render/lost-answer.mjs`, the one match in `render/review-live.mjs`. Skeleton of `sent` and of the line's duration.
- Repeats the search that no server id is `unexpected` or `unreachable`. Reuse: `render/check.mjs` helpers and the stub of `review-live.mjs`.

**T-2 Green** (S, fresh coder, Sonnet). After: T-1.
- `api.ts`, `card.ts`, `store.tsx`, `setup.ts` and the screens of `03_archi.md`. No test file.
- More lines should go than come. No new module, no retry, no timer.

**T-3 Checks and border review** (S, lead, then a fresh Opus reviewer). After: T-2.
- `npm test`, `npm run build`, `npm run render`, `node render/lost-answer.mjs`, `node render/review-live.mjs`, `node render/reading.mjs`; the changed files against `zones.toml`.
- The reviewer reads the store functions one by one and looks for: a second send; a write without `sent`; a read with it; an unknown go shown as authorized or refused; a prompt that can still lock the page; a screen of the "no edit" list that moves on after an unknown outcome.
- **Stop: the pilot's go before the merge.**

## Wrong cases to try

Each must fail a test, and the PR says so: (a) `sent` also used on the window step; (b) `sent` that leaves `unexpected` alone; (c) one retry on a lost answer; (d) the prompt's `run` without its helper; (e) `alone` still saying "Nothing was sent"; (f) an unknown setup item left ticked; (g) "Refused:" before the unknown words; (h) an unknown outcome changed to a success when the next read works; (i) `sent` around a read.

## Not verified by this plan

The real Touch ID prompt and a real service that stops in the middle of a write. The pilot can see the second one cheaply: stop the service, click a setting, start it again.
