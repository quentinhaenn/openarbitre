# ST-77 phase 8: review

Verdict: **APPROVED** (no MAJOR finding; one MINOR fixed, two NITs left).

Checked: reviewer method + ponytail-review on the diff; `npm ci --ignore-scripts && npm test && npm run build` run, 186 pass, `git status crates/web/dist` empty after rebuild; no change to `package.json` / lockfile; no inline script (`index.html` loads only the module); `applyPrefs` runs in `main.tsx` before `render`.

## Findings

- R-1 MINOR (fixed). `inbox.ts` `triageKey`: the space-on-link branch (`'A'`) had no test; removing it left the suite green. Added the case in `inbox.test.ts`; verified it fails with `'A'` removed.
- R-2 NIT. `screens/Knowledge.tsx:25`: leaving `#/knowledge/<p>` for `#/knowledge` keeps the preselected project (the effect only sets, never clears). Harmless: it is a preselection, the select stays editable.
- R-3 NIT. `screens/Inbox.tsx` key handler: `s`/`b`/`d` also fire with focus on a button (only space is excluded there). Matches AC-2 as written.

## Points verified

- Keys: input, textarea, select, contentEditable and modifiers ignored (`inbox.ts` `typingIn`/`plain`); listener removed in the effect cleanup; off while the hand box is open; stale selected ids dropped by `targetsOf`; `cur` clamped (`here`).
- localStorage: `pref` accepts only ids of `THEMES`/`FONTS`, falls back to `light`/`inter`, survives a throwing storage; `setPref` ignores unknown ids. Tests use literal values.
- Routes: `#/needs`, `#/project/<p>` and unknown pages parse as before; the project segment was already parsed for every page, only `hashOf` now keeps it on `WITH_PROJECT` pages; `route.test.ts` covers round-trip and pages that drop it.
- Tests can fail: the wrong-case claims in the PR match the assertions (exact objects and strings).

## Fixes after review

- R-1: `inbox.test.ts` gained `triageKey({ key: ' ', target: { tagName: 'A' } }) === null` (fails on a handler without the `'A'` case). Source and dist unchanged.
