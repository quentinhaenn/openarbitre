# Follow-up of ST-203: serve `.woff2` as `font/woff2`

Light-cycle sheet (`docs/decisions/light-cycle.md`). Zone: **Full** (`crates/cli/src/serve/routes.rs`); the pilot authorized the use of the light-cycle approach explicitly because the change is one match arm.

## Need

`content_type()` has no arm for `.woff2`, so the server answers `application/octet-stream`. Combined with `X-Content-Type-Options: nosniff` this is a latent failure mode for fonts (a browser may refuse them). PR 1 of ST-203 vendored 10 `.woff2` files.

## Acceptance criteria

- A request for a `.woff2` path under the served UI returns `Content-Type: font/woff2`, with `X-Content-Type-Options: nosniff` and the CSP header unchanged.
- Boundary: an unknown extension (`.xyz`) still gets `application/octet-stream`; `.woff` is not added and stays `application/octet-stream`.

## Tasks

- T-1 (done, red): tests `a_woff2_file_is_served_as_font_woff2`, `an_unknown_extension_stays_octet_stream` in `routes.rs` (through `static_file`, the real reply path).
- T-2 (coder): add `Some("woff2") => "font/woff2"` to `content_type()`.
- T-3 (coder): mirror it in the render runner, `TYPES` in `crates/web/ui/render/check.mjs` (`'.woff2': 'font/woff2'`), in the same PR so R-39 stays truthful (the runner hand-mirrors this table).

## Out of scope

`.woff`, `.ttf`, `.otf`: no such file is vendored.
