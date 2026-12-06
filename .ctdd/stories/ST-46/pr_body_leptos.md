ST-46 PR 3 of 3, on top of `st-46/screens`. Draft.

## What

Removes the Leptos crate (`crates/web/src`, `Cargo.toml`, `Trunk.toml`, old root files), the Leptos and wasm-bindgen workspace dependencies, and refreshes `Cargo.lock`. `crates/web` keeps `ui/` (sources) and `dist/` (built files); the workspace gets `exclude = ["crates/web"]` because the `crates/*` glob would look for a manifest there. Adjusted: the `serve install` hint and its test (`npm run build` in `crates/web/ui`), README, `ST-01-dependencies.md`, `ST-35-serve.md`. Also the review fixes of phase 8 (`07_review.md`).

## Trade-off: the CSP

The CSP loses `'unsafe-inline'` and `'wasm-unsafe-eval'` (they were for Trunk's loader): now `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`. The `headers` unit test asserts no `unsafe` keyword and that `default-src 'self'` leads.

## Not done here (CI paths, separate PR)

`scripts/lib/graph.py` still lists the absent `arbitre-web` in its allowed edges (harmless), and `TRUNK_VERSION` / the trunk install in `ci.yml` remain until the `ci-change` PR (`st-46/ci`), which also adds the check "committed build = sources".

## Checked

`scripts/ci.sh` green; the wasm check skips the absent crate; `serve install` test passes with the new hint.
