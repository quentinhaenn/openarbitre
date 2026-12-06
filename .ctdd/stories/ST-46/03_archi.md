# Architecture: ST-46

## Where it lives

`crates/web/ui/`: `package.json`, `package-lock.json`, `.npmrc` (`ignore-scripts=true`, `save-exact=true`), `vite.config.ts`, `src/`, `public/` (manifest, icons). `npm run build` writes **`crates/web/dist/`**, committed and served unchanged by `arbitre serve` (`serve install` default `crates/web/dist`, copied to `<data>/web/`). The sources sit in a subfolder so the Leptos crate and the React app coexist until the last PR; the folder stays after the removal (no move).

`cargo build` never reads `ui/` or Node: `dist/` is plain files.

## Modules (`src/`)

| File | Role |
|---|---|
| `api.ts` | result documents, `read` (GET), `post`, `pilot`, `changes` long poll; `Unreachable` |
| `card.ts` | port of Leptos `card.rs` and `refusal.rs`: show data to card, pilot call, go plan, plain sentences |
| `presence.ts` | `/api/presence` view, chip text, WebAuthn glue (port of the Leptos inline JS) |
| `greyed.ts` | catalogue to availability; the greyed registry with stories |
| `store.tsx` | one provider: catalogue, requests, presence, prompts, `act`; `useRead` re-reads on each change |
| `route.ts` | hash routes, Back works |
| `ui.tsx`, `screens/*` | primitives (native `<dialog>`), one file per screen |

Logic is server side. Tested without a DOM by `node --test` (Node strips types): `card.test.ts`, `greyed.test.ts`.

## Dependencies kept (each justified in the PR)

`react`, `react-dom` (the stack, ST-45); `lucide-react` (icons, tree-shaken); dev: `vite`, `@vitejs/plugin-react` (build), `typescript`, `@types/*` (types, `tsc --noEmit` in the build), `tailwindcss`, `@tailwindcss/vite` (styles of the wireframe). Dropped from the prototype: dnd-kit (up/down buttons are keyboard native), xterm (terminals greyed), Radix (native `<dialog>`), fonts (system stack), oxlint, `@types/node` kept for the tests only.

## Serving and security

Files are served by the existing `static_file` (js, css, png, ico, webmanifest handled). The page loads one module script and one stylesheet, no inline script: the CSP `script-src 'unsafe-inline' 'wasm-unsafe-eval'` was for Trunk and is tightened in the Leptos-removal PR. React sets styles through the CSSOM (allowed by `default-src 'self'`); no `<style>` is injected (the Radix dialog did, and the CSP blocked it, hence the native dialog). Hash routing needs no server fallback.

## Leptos removal (last PR)

Delete `crates/web/src/*.rs`, `Cargo.toml`, `Trunk.toml`, old `index.html`/`style.css`/icons at the crate root; remove the Leptos/wasm-bindgen workspace dependencies from the root `Cargo.toml`, add `exclude = ["crates/web"]` (the `crates/*` glob would otherwise look for a manifest there), refresh `Cargo.lock`; the `serve install` hint and its test name `npm run build`; tighten the CSP; `62-sta1-wasm.sh` already skips an absent `arbitre-web`.

## CI

Separate `ci-change` PR (no path under `crates/`): `scripts/ci.d/63-st46-web-build.sh` runs `npm ci`, tests, build, and `git diff --exit-code crates/web/dist`; `ci.yml` gets Node setup; `TRUNK_VERSION` and the trunk install go away once Leptos is gone. Node version pinned in `scripts/tools.env`.
