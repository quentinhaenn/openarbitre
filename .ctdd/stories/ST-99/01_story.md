# ST-99 PRs I authored, scoped to the project

Size S, zone Std, light cycle (`docs/decisions/light-cycle.md`). No contract change: `prs.list` keeps its input; its output only gains the role value `authored`. Does not touch merge authorization.

## Need
Pilot live test 2026-12-08: the PRs screen showed nothing. `prs.list` searched only `assignee:@me` and `review-requested:@me`; the pilot's open PRs are authored by him (agents work under his account). Opened from a project, the screen also listed every project's PRs.

## Acceptance criteria
- AC-1: `prs.list` also searches `author:@me` (third GraphQL search, 50 cap and `truncated` as the others); the role `authored` is merged by locator with the other roles.
- AC-2: the UI says "Yours" for that role.
- AC-3 (UI): opened from a project, the PRs screen lists only the PRs of that project's repos (`prsOfProject`, already used by the project page); the "everything is shown" notice no longer applies to it.
- AC-4: the screen path (`prs.list` -> `toPrList` -> list) was read end to end; no other defect found.

## Limit (ponytail)
Project scope matches the repo name to the last segment of a repo path (existing `prsOfProject`); a full remote match if two repos share a name.

## Tasks
- T-1: `Role::Authored`, third search, fixture, tests. Files: `crates/prs/src/model.rs`, `crates/cli/src/wiring/pulls.rs`, `prs.rs`, `pulls_tests.rs`, `fixtures/pulls_list.json`.
- T-2: UI role word, project filter. Files: `crates/web/ui/src/prs.ts`, `screens/Prs.tsx`, `App.tsx`.
