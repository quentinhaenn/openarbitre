# ST-148: specs

- RG-148-1 `AccountForge { gh: Gh, token: String }` implements `Forge`: `read` runs `gh api <argv>` through `run_as(.., &Auth::Token(token))`; `Gh` itself keeps `Ambient` for nothing in production (its only user, ST-34, moves to the account forge).
- RG-148-2 Environment of an object: the environment of the citing gesture's repository (`owner(repo, projects)` of `arbitre_forecast.rs`); `unassigned` or absent gives none.
- RG-148-3 Token of an environment: login of record `prs/account/<env>`, then `PullForge::token(login)` (the prs accounts port); an error gives none.
- RG-148-4 `source.refresh` reads each environment's objects with its forge, keeps one `select` budget across them, and reports `unread` for objects with no forge.
- RG-148-5 `Ctx` holds `forge_for(environment) -> Option<Box<dyn Forge>>`; `fresh` asks it with the gesture's environment (from the card's repository, as RG-148-2).
- INV-148-1 No code path builds a `Gh` with `Auth::Ambient` for a read of a cited object.
- CASE-148-1 employer gesture, personal gesture, tokens `tok-e`, `tok-p`: the fake `gh` sees `GH_TOKEN=tok-e` for the first and `tok-p` for the second, `GITHUB_TOKEN` unset in both. CASE-148-2 unassigned gesture: no `gh` call, `unread 1`.
