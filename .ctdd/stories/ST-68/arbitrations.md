# ST-68: arbitrations

## A-1: the global scope is `global:personal` (assumption)

openarbitre lives under `~/Perso`, so it is a personal project and the principles go to `global:personal`. The repository declares no environment (`.arbitre/` holds only `invariants.toml`; the environment is stored with the project, `memory project list`). One variable (`GLOBAL_SCOPE`, top of `scripts/seed/seed-knowledge.sh`) changes it. To check before running: `arbitre memory project list` must show `openarbitre` with environment `personal`.

## A-2: the stable key is a tag in the statement (decided by the coordinator, option 1)

`arbitre memory assert` offers no key, so idempotence rests on a tag line, `[seed:<file>#<section>]`, found by `search --concerns`. Reversible, no new server action. Limit: a piece changed by hand loses its tag, then the script asserts a second one.

## Question for Quentin

Do you want option 2 later: a real key on `assert` (an upsert on a stable key; a new server action or contract change, so a full-cycle story)? The tag convention is enough for this seed; a real key would also remove the by-hand-edit limit and help any future seed (other repositories, other specs).
