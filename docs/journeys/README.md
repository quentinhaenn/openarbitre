# Journeys

One file per journey: `screen` (a view of `crates/web/ui/src/route.ts`), `steps`, `expect`. Format and rules: `.ctdd/stories/ST-167/01_story.md`.

## Runner brief (an agent that drives a browser)

1. `arbitre sandbox init --store /tmp/sb --copy-from <real store file>` (or without `--copy-from` for an empty store). Never pass a real store to `serve`; only a directory made by `sandbox init` simulates presence.
2. `arbitre serve --store /tmp/sb/arbitre.db --port 7611`, open `http://localhost:7611/`.
3. The page opens its window itself through `POST /api/presence/open-simulated` (it answers `sandbox_only` on a real store). Calendar and GitHub writes answer `sandbox_no_write`: that is expected.
4. Run ONE journey per call: go to its `screen`, do each step, compare with `expect`, in two themes (Light, Tokyo Night), one screenshot per step.
5. Report: pass or fail per journey. Each friction goes in with `arbitre inbox add "<text> (screenshot: <path>)"`.
