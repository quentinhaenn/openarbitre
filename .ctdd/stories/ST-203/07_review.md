# ST-203 review

## PR 1 (C.1a)

Reviewed: `git diff $(git merge-base HEAD origin/main)..HEAD -- crates docs/brand Makefile` at a6e04d5c (branch `story/st-203-g-tokens`). Skills run: reviewer, ponytail-review.

**Verdict: ready** (no blocker, no major; four minors and the ponytail notes below).

### Checks run

| Check | Result |
|---|---|
| `npm test` (crates/web/ui) | 663 tests, 663 pass, 0 fail |
| `npx tsc --noEmit` | clean |
| `npm run build` | ok (500 kB chunk warning only, pre-existing) |
| `npm run render` | PASS R-28, R-28b, R-39, R-42, R-67; exit 0 |
| Leftovers after render | no `anvil-render` / headless Chrome process; profile dir removed; screenshot dir kept on purpose (printed) |
| `package-lock.json` / dependencies | unchanged; `package.json` gains only the `render` script; Makefile gains `ui-render` |
| Fonts | exactly 10 woff2 + `OFL.txt` (7510 B, "SIL OPEN FONT LICENSE"); sizes and `wOF2` magic pinned by the R-36 test (224,064 B total) |
| Wrong case tried | not re-run by this review (test files are out of bounds); the guards carry their own negative fixtures (R-66 test) and the R-68 test pins every `rules.mjs` threshold, so loosening one fails `npm test` |

### Conformity

- **Palette amendment (D-2 / R-27 / pilot approval):** `docs/brand/palette.css` adds verdigris #4A7068, plates #5B4426 #3A2B17 #2C2112, term-ground #08121D, leaf-ground #ECE5D9, leaf-inset #F4EFE6, leaf-rule #D5CDC0 at `:root`, and per theme bronze, gold, inlay, rule-engraved, lintel, rule-under (parchment: inlay #B79667, rule-under #FFFFFF; forge: inlay #A18153, rule-under #08121D). Additions only; no existing key changed (diff is +20 lines, 0 removed). `palette.md` states the edge rule, verdigris as material only, and parchment=g2 / forge=g1. Test R-27 compares palette.css and index.css tokens.
- **Leaf `--rule-engraved` (T-9):** redeclared on `html[data-theme=g3] .leaf` so the leaf's `--rule` / `--rule-under` resolve locally (a custom property holding `var()` is resolved on the element that declares it). Proven in the browser by render R-28b (leaf value `0 0 0 1px #D5CDC0, 0 1px 0 1px #FFFFFF`, differs from `<html>`), and in `theme.test.ts` (R-27 leaf test). The last commit normalises Chrome's short hex in R-28b; fine.
- **Tokens R-25..R-38:** theme ids g3/g1/g2 first, old ids not migrated; every role defined per treatment; text/rim/diff/terminal/plate contrast tests use literal spec ratios with a 0.006 rounding tolerance and a floor (4.5 text, 3 rim); a negative case (g2 attention) is asserted to throw. Verdigris tested as below 4.5:1 as text (3.15 on g1) and guarded against `color: var(--verdigris*)` in CSS. Type scale, font roles with generic fallbacks, no weight above 500, no size under 13 px (12 for gutters), `font-display: swap`, no remote font: all asserted with literals.
- **R-65:** guard file list derived from `zones.toml` Gen entries (minus `theme.ts`, the data table). No hex or palette name found in any `.tsx` by grep either. Settings still reads `t.bg` / `t.accent` from `theme.ts` (data table, allowed).
- **Decisions:** font picker removed cleanly (`FONTS`, `data-font`, `"cv11"` gone, asserted by F-01 test; `Key` narrowed to `'theme'`); Settings keeps the Theme field with `flex-wrap`; `Card` is hairline (`border-rule`, no shadow) per C-AR-1; old screens compile (tsc) and Settings and Cockpit render non-blank in all treatments (R-67).
- **Render runner:** plumbing in `check.mjs`, every threshold in `rules.mjs` (named constants, pinned by R-68). CSP string `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'` and `X-Content-Type-Options: nosniff` match `crates/cli/src/serve/expose.rs:84-86`; the type table matches `routes.rs content_type()` entry for entry (including the missing `woff2` arm, so fonts are served as `application/octet-stream` exactly as in the product; Chrome accepts it, R-39 passes under that CSP). Chrome launched with `spawn(path, argv[])`, no shell, so no command injection; `--chrome` / `--url` are local operator arguments. Cleanup kills only the pid it started (SIGTERM then SIGKILL after 3 s), removes the mkdtemp profile, closes the server with `closeAllConnections`; handlers on SIGINT/SIGTERM/uncaughtException.
- **Comments:** one-line style respected in the TS/CSS; the longer header of `rules.mjs` documents the page API (acceptable, it is the contract the runner implements).

### Findings

- **[MINOR] M-1 static server path check** (`render/check.mjs`, `serveDist`): `file.startsWith(normalize(distDir))` has no trailing separator, so a sibling such as `dist-x/` would pass the prefix test; `decodeURIComponent` on a malformed `%` escape throws inside the request handler (hits `uncaughtException`, aborting the run); a directory path passes `existsSync` and then `readFileSync` throws EISDIR. Traversal out of `dist` itself is not possible (`normalize` collapses `..` and the prefix holds) and the server binds 127.0.0.1 on an ephemeral port, serving only during a run, so this is a dev tool robustness point, not a vulnerability. Fix when next touched: compare with `normalize(distDir) + sep`, wrap decode in try/catch to 404, and test `statSync(file).isFile()`. Not changed here (file is the story session's; no blocker).
- **[MINOR] M-2 `--rule-under` on the four non-story themes** (`index.css` `:root`): `light`, `tokyo`, `dracula`, `solarized` inherit the g1 default `--rule-under: #08121D`, so on `light` and `solarized` an engraved rule would draw a dark lower line. No component uses `--rule-engraved` yet (grep: none outside `index.css`), so nothing renders wrong today. Before PR 2 uses it, either give those themes a `--rule-under` (the ground colour of the theme) or confirm the engraved rule is g1/g2/g3 only.
- **[MINOR] M-3 render screenshots accumulate** in `$TMPDIR/anvil-render-shots-*` (printed, deliberately kept, never removed). Acceptable; mention in the PR body.
- **[MINOR] M-4 no direct test of `check.mjs` helpers** (`serveDist` headers, `findChrome` order, `cleanup`). The CSP/MIME mirroring is verified only by R-39 passing and by this review; nothing fails if `CSP` drifts from `expose.rs`. Consider one `node --test` that spawns `serveDist` and asserts the three headers and a `.wasm` type (PR 2, or follow-up).

### Ponytail findings

- `theme.ts:L36 setPref`: shrink: `CHOICES[key]?.some(...)` — the `?.` is dead now that `Key` is only `'theme'`; drop it (and `CHOICES`/`Key` generality: `THEMES` can be used directly), -3 lines.
- `motion.ts`, `glyphs.ts`, `hallmark.ts`, `registers.ts`: yagni by the letter: four new modules with no importer in PR 1 (only their tests). They are plan tasks consumed by PR 2 screens (04_plan), so kept; check PR 2 actually imports each, otherwise delete.
- `index.css` `:root` carries the g1 values as "material defaults" and `html[data-theme=g1], html[data-theme=g3]` repeats the dark set: the `.leaf` block restates 20 literals. Acceptable (spec R-26 wants literal roles, tests read them), no change.
- `check.mjs`: lean for what it does; 148 lines, no dependency, global `WebSocket`. Nothing to cut.

net: -3 lines possible.

### Specs coverage (PR 1 rules)

R-25..R-38, R-36/R-37 (fonts), R-39, R-42, R-65..R-68 are each covered by a test or render rule that fails on a wrong value (literal hex and ratios, byte sizes, face count, negative fixtures). Rules R-01..R-09 and R-22/R-41 modules (registers, hallmark, glyphs, motion) have their own tests (63 tests in those files within the 663). PR 2 rules (R-43, R-52, R-56, R-62, leaf and frame renders) are out of scope here.
