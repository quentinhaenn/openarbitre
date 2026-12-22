# ST-214: Plan

Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `zones.toml`. Interface only: no Rust, contract, server action or dependency.

**Validated by the pilot on 2026-12-22** (Full zone: presence, authorization) with the four conditions of `01_story.md`; the arbitrations are accepted as recommended. RG-23 to RG-25 were added for condition 3 after the two review rounds: the border review of T-3 reads them first.

## Delivery

One PR, `story/st-214-outcomes`, about four agent sessions. The first version planned two PRs and about six; `main` has since done part of the work, and the rest is fixed at its root.

## Tasks

**T-1 Red tests** (M, story session). After: the signature, and #584 and #586 merged.
- Every rule with a layer in `02_specs.md`.
- `api.test.ts`, `card.test.ts`, `setup.test.ts`, new `render/lost-answer.mjs`, the one match in `render/review-live.mjs`. Skeleton of `sent` and of the line's duration.
- Repeats the search that no server id is `unexpected` or `unreachable`. Reuse: `render/check.mjs` helpers and the stub of `review-live.mjs`.

**T-2 Green** (M, fresh coder, Sonnet). After: T-1.
- `api.ts`, `card.ts`, `store.tsx`, `setup.ts` and the screens of `03_archi.md`. No test file.
- No new module, no retry. The only new timer is the limit of RG-23.

**T-3 Checks and border review** (S, lead, then a fresh Opus reviewer). After: T-2.
- `npm test`, `npm run build`, `npm run render`, `node render/lost-answer.mjs`, `node render/review-live.mjs`, `node render/reading.mjs`; the changed files against `zones.toml`.
- The reviewer reads the store functions one by one and looks for: a second send; a write without `sent`; a read with it; an unknown go shown as authorized or refused; a prompt that can still lock the page; a wait without a limit; a screen of the "no edit" list that moves on after an unknown outcome.
- **Stop: the pilot's go before the merge.**

## Wrong cases to try

Each must fail a test, and the PR says so: (a) `sent` also used on the window step; (b) `sent` that leaves `unexpected` alone; (c) one retry on a lost answer; (d) the prompt's `run` without its helper; (e) `alone` saying "Nothing was sent" for a lost send; (f) an unknown setup item left ticked; (g) "Refused:" before the unknown words; (h) an unknown outcome changed to a success when the next read works; (i) `sent` around a read; (j) a cancelled Touch ID said as refused, or not said; (k) a form that closes, or a text that goes, on an unknown outcome; (l) "Checked" after a lost second call of `liveCheck`; (m) a date sent twice, on Enter then on leaving the field; (n) no limit on a send; (o) a limit reached while the window opens said as unknown; (p) a page still held while the state is read again after an unknown outcome.

## Not verified by this plan

The real Touch ID prompt and a real service that stops in the middle of a write. The pilot can see a lost send cheaply: with the Touch ID window open, stop the service, then click a setting.
