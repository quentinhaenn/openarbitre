ST-46 PR 1 of 3 (stack: this, then `st-46/screens`, then `st-46/leptos`). Draft.

## What

The whole ST-45 wireframe rebuilt in React under `crates/web/ui`, built files in `crates/web/dist` (served by `arbitre serve` as before). This PR: the story files (`.ctdd/stories/ST-46/`), the build setup, the client core, the shell, **Needs you**, the **request panel**, **Touch ID** (window, critical re-prompt, typed production confirmation) and **Settings > Safety**. Everything else is a screen that says "Not implemented yet" until PR 2. Nothing ships from this PR alone.

## Real vs greyed

Real: requests (`agents.gesture.list/show`, order from `plan.list`), authorize, refuse with a reason (send back), done, choose, withdraw, re-check (`arbitre.source.refresh`), presence (`/api/presence`), enrol and remove an authenticator, window length, run limit, critical targets. Greyed with their story: also requested on the same object (ST-57), sub-steps (ST-56), session that asked and message box (ST-50, ST-51), project knowledge in the panel (ST-55), "why it asks", "Remind me", "Answer" with text (no story yet). No data file, no simulated store, nothing guessed: no risk score, no project, no age beyond the server's `modified_at`.

## Trade-offs and where to find them

- **Sources in `crates/web/ui/`** so Leptos and React coexist until PR 3 (`03_archi.md`, A-1 in `arbitrations.md`).
- **Native `<dialog>` instead of Radix**: the Radix dialog injects a `<style>` that the CSP blocked in the browser; native gives focus trap and Escape (`ui.tsx`, `Modal`).
- **Client logic ported from the Leptos `card.rs`/`refusal.rs`** (`card.ts`), tested with literal values (`card.test.ts`, `greyed.test.ts`).
- **One `show` per request on every change** (`store.tsx`, `ponytail:` comment, ceiling about 200 requests).
- **Real or greyed from the catalogue** (`greyed.ts`): a part is real iff `GET /api/actions` offers its actions.
- Devil's advocate: `05_da_review.md` (one revision applied). Open: the Linux/Mac build parity (DA F-1, A-2).

## Dependencies (exact versions, lockfile committed, `ignore-scripts=true` in `.npmrc`)

| Package | Why |
|---|---|
| `react`, `react-dom` 19.3.1 | the stack (decision ST-45) |
| `lucide-react` 1.87.0 | icons of the wireframe, tree-shaken (inline SVG would be hundreds of lines) |
| dev: `vite` 8.4.1, `@vitejs/plugin-react` 6.3.1 | build |
| dev: `typescript` 7.0.2, `@types/react`, `@types/react-dom`, `@types/node` | types; `tsc --noEmit` runs in the build; `@types/node` only for the tests |
| dev: `tailwindcss`, `@tailwindcss/vite` 4.3.5 | styles of the wireframe |

Dropped from the prototype: dnd-kit, xterm, Radix, the three font packages, oxlint. Tests need no framework: `node --test` (Node strips types).

## Checked

`scripts/ci.sh` green. Interface run for real: `arbitre serve` on a temporary store, headless Chrome with a virtual authenticator: list, panel, Touch ID prompt, critical re-prompt, typed production confirmation, refusal sentence, enrolment, settings writes, service down. Wrong cases tried (tests fail when the code is wrong): `goPlan` inverted, `availability` inverted.

No Node needed to build Rust: `cargo build` never reads `crates/web/ui`.
