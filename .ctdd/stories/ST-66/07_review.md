# ST-66 review (phase 8)

The `reviewer` and `ponytail:ponytail-review` skills only returned instructions in this session; the session applied them itself on the diff.

## Verdict: APPROVED

## Acceptance criteria

| Criterion | Status | Notes |
|-----------|--------|-------|
| 1 sidebar link, also with no project | ok | `App.tsx`, block no longer hidden when the list is empty |
| 2 overview link | ok | `Overview.tsx`, heading row |
| 3 page with three fields | ok | `screens/NewProject.tsx`, route `new-project` |
| 4 existing action, cleaned input | ok | `arbitre.memory.project.set` via `setting`; `projectInput` unit-tested |
| 5 blank name not submitted | ok | `projectInput` returns null; tested |
| 6 Knowledge keeps a link only | ok | form moved, not duplicated |

## Wrong cases tried

- Dropped `.filter(Boolean)` on repositories: `projects.test.ts` failed.
- Dropped `.trim()` on the name: the same test failed.

## Ponytail review

Lean already. One function, one screen, no new dependency, no new server action. Minor, left: the form does not clear or navigate after saving (the toast and the sidebar entry show the result).

## Left out

No frame of ST-45 shows a "New project" control: placement is an addition, noted in the PR.
