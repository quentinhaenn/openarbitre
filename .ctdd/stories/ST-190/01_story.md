# ST-190: Only declared repositories on the PR screen and in the GitHub counts

Light cycle (size S, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched). Follows ST-185.

## Origin

Decided: the PR screen and GitHub counters show only declared repositories, with no toggle. Ghost repositories (not attached to any declared project) still appear today; remove them from both views.

## Need

The pilot sees only the pull requests of repositories attached to a declared project. Today the list is filtered by repository only when a project is selected (`reviewRows`, `src/review.ts`); with no project selected, every pull request of the GitHub account is listed and counted.

## Terms

- **Declared repository**: a `repos` entry of any declared project.
- **Ghost pull request**: one whose repository matches no declared repository. Matching is the rule already used per project (`prsOfProject`, `src/prs.ts`): repository name against the last segment of the declared path, case ignored, owner ignored.

## Acceptance criteria

- AC-1 With no project selected, the Review list holds only pull requests of declared repositories, under each environment filter and each sort. With two declared projects, both repositories' pull requests are listed.
- AC-2 With a project selected, the list is what it is today.
- AC-3 The Review badge (both numbers and its label) and the Cockpit review count leave ghost pull requests out: they equal what the list holds (ST-185 AC-1).
- AC-4 No toggle, setting or link shows the ghost pull requests.
- AC-5 With no declared repository, the list is empty and says to declare a repository in a project; the badge and the count show no pull request.
- AC-6 While the projects have not been read yet, the Review screen shows its loading state, never the empty state of AC-5.

## Tasks

- T-1 `src/review.ts`, `reviewRows`: with `scope.project === null`, filter with `prsOfProject` over the repositories of all projects. The signature must then give it all of them; `reviewCounts` (`src/counters.ts`) and its caller `useReviewCounts` (`src/store.tsx`) follow. Tests first in `review.test.ts` and `counters.test.ts`, each with a ghost pull request that must be absent.
- T-2 `src/screens/Review.tsx`: pass the repositories of all projects; loading state until the projects are read (AC-6); empty text of AC-5.

## Out of scope

- The engine: `prs.list` (also read by CLI and MCP) and `prs.refresh` still carry every pull request. `prs.merge` is unchanged.
- The project page, already filtered.

## Open point for the pilot

Matching is by name, and there is no toggle, so a mismatch is silent:

- a clone whose directory name differs from the GitHub repository name (a rename of the repository on GitHub, for example) **hides** all its pull requests;
- another owner's repository with the same name as a declared one **stays visible**.

The story keeps the existing rule (smallest change). The alternative is to match `owner/name` read from each declared clone's `origin` (`anvil_diff::checkout::origin_repo` exists); it needs the engine to expose it, so size M and no longer interface only.
