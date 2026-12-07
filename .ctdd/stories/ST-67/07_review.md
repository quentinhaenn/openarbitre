# ST-67 review (self-check by the implementing agent; the pilot runs the real review)

## Acceptance criteria
- AC-1, AC-2: `story::prompt` in `crates/agents/src/story.rs`, literal expected prompt; `agents_story_tests.rs` reads the launch spec of the simulated launcher.
- AC-3: `story::clean` (control characters removed, trimmed, 1 to 1000, closing marker refused `friction_invalid`); boundary tests at 1000/1001, blank, marker in three spellings.
- AC-4: `agents.story.draft` is `pilot_only` (descriptor test, `crates/cli/tests/pilot.rs`); the open window is the page's `run`.
- AC-5: bad text, no launcher and unknown repo leave no session and no launch.
- AC-6: the sandbox is the setting's (`launch_of` unchanged), tested with both values.
- AC-7: `HandBox` in `screens/Inbox.tsx`, rules in `inbox.ts` (`checkDraft`, `reposOf`) with tests; dist rebuilt.

## Flags of the sheet
- `launch_of`, `gesture.rs`, `pilot.rs`, `key.rs`, `reply.rs`, executor, presence, authorization: untouched. The only contract change is one additive pilot action line.
- `story.rs` stays Std (A-3). `friction?` is not an input: the page triages the item itself (A-4); add it when a session needs to name its source.
- The prompt repeats the frame (worktree, draft PR, no push to main); it does not enforce it. The launch frame and the protected `main` do.

## Wrong cases tried
- Closing-marker check removed: `the_closing_marker_is_refused_not_altered` fails (Rust); `checkDraft` test fails (page).
- Length limit loosened by one: `the_length_boundary_is_1000_characters` fails; page boundary test fails.
- Trim removed: four Rust tests fail; page test fails.
- Text moved outside the markers: two Rust tests fail (frame and prompt).

## Mutation catch-up files
`crates/agents/src/story.rs`, `crates/cli/src/wiring/agents_session.rs` (`launch_story`).

## debt (berzerk 2026-12-07)
- The marker check matches the marker as written in any case, not spaced variants (`ponytail:` in `story.rs`); the text stays data either way.
- Newlines are removed, not turned into spaces (AC-3 says removed): a multi-line friction reads joined. Revisit if drafts come out garbled.
- The page counter ignores invisible characters the server also strips; the server count can be lower by a few.
- `agents_story_tests.rs` has its own small fixture, as `agents_orchestrator_tests.rs` does; a shared one is worth it at the third copy.
