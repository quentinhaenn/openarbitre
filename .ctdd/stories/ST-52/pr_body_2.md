## C-TDD progress and task status: the interface (2/2)

Branch `st-52/pr2`, on top of `st-52/pr1` (#178, rebase onto `main` once it merges). Plan: `.ctdd/stories/ST-52/04_plan.md` (PR 2: T-5 to T-7, amended). The frozen ST-45 wireframe (journeys 6 and 9, frame 01b) is the target.

### What changes
- **T-5 server, add-only** `crates/cli/src/wiring/agents_progress.rs`: the row gains `kind` (strongest listed zone of the story's `zones.toml`), `title` (`feature`), `repo` (store stories) and `plan {effort, delivery, watch}` (optional `plan` object of `state.json`, documented in `AGENTS.md` next to `pr`). Tests in `agents_progress_tests.rs`.
- **T-5 pure rules** `crates/web/ui/src/progress.ts` (+ `progress.test.ts`): eight columns and six cell states, kind words (Critical / Normal / Generic), story state, summary, tasks grouped as `Planned PR 1 of 2: T-1 to T-2`, waiting strip, Needs you entries, buttons and window message, project filter.
- **T-6** `screens/Progress.tsx`: Progress page (09.1 strip, 09.2 table with tabs and legend, 06 plan review with Approve / Request changes through `store.decide` -> pilot `agents.chantier.decide`), menu and route made real (`App.tsx`, `greyed.ts`).
- **T-7** `screens/Project.tsx`: stories section (01b) and a "Plan review" entry merged into the project's Needs you list. `crates/web/dist` rebuilt.
- Specs/plan amended: AC-4.1 to 4.7, RG-ST52-6 to 8, plan PR 2 table.

### Trade-offs and where to find them
- **Kind is the strongest listed zone**, not the real effect of "unlisted = Full" (`zone_kind`, `ponytail:`): ST-39 reads Normal although part of its code is Full by omission. A line scan, not a TOML parser (no new dependency).
- **Window rule (A-6 (a))**: buttons disabled with a message while `presence.open` is false; no Touch ID prompt from the button (`Progress.tsx` `PlanReview`, `store.tsx` `decide`).
- **Request changes has no note yet**; the screen says so. The note comes in PR 3 (`crates/agents`, once ST-38b frees the crate).
- Store stories on a project home are matched by the work item's `repo` field; one with no `repo` shows on the Progress page only.
- The Progress page reads the repos of all declared projects; only absolute paths are sent (the server refuses the whole call otherwise).
- The "Plan review" entry is merged into the project's Needs you card only, not the global Needs page.
- Store `code` fills columns 6 and 7; steps the cycle lacks read "not required".

### Frames covered / left out
Covered: 09.1, 09.2 (kind, 8 columns, 6 states, tabs, legend, summary), 06.1 to 06.4, 06.3 (Needs you entry), 01b stories section.
Left out: the **Pull request column** and "Open PR #n" of 09 (needs a forge read, ST-53); the "Session" and PR columns of the 06 task table (not in `state.json`); a title/header progress bar on 01b (text summary instead); the "New story" button.

### Phase 8 review and visual check
`07_review.md` ("PR 2"). Real screens seen (built binary, temp store, headless Chrome): Progress page, project home, plan review; they match the frames except the gaps listed there. Applied: loading state until the catalogue is read (the page flashed "server does not offer"), header progress bar of 09 and 01b (`SummaryBar`). Kind: kept as "strongest listed zone" with the unlisted-is-Full limit justified in the review. PR 3 (request-changes note) remains, the story issue stays open. The story's `state.json` closes phases 7 and 8 for PR 1 and 2.

Left out now: also the Session column of 06 and the project filter of 09 (see the review table).

### Wrong cases tried
Each broken once, a named test failed: store `code` slot, "not required" reason match, group count in the header, default PR 1, waiting strip also taking any `to_validate`, Needs you title prefix, `canReview` without the store check, window message inverted, kind words swapped, relative repos kept, project filter dropping repo stories, `OPTION.approve` (survived, test added). Server: zone order inverted, plan keys swapped, `feature` read from `title`, comment stripping removed (survived, test added). Checked on this repository: 25 stories read, none unreadable, kinds full / std / empty.

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_progress.rs` (`zone_kind`, `kind_in`, `store_copy`), `crates/web/ui/src/progress.ts` is outside cargo-mutants.

### Checks
`cargo fmt --check`, `cargo clippy -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -p arbitre --all-features --bin arbitre --test agents_progress`, `npm test` (47), `npm ci && npm run build`. Not run: the full `scripts/ci.sh` (GitHub CI is the gate).
