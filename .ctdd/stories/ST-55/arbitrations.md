# Arbitrations: ST-55, Global memory

Each question: options, recommendation, the reversible default taken. Answer in the PR.

## A-1 : One global scope or one per environment
- Options: (a) one global scope; (b) one per environment (`global/employer`, `global/personal`).
- Recommendation and default: **(b)**. The environment is the isolation key of the memory (RG-35.2); one global scope would let a personal lesson show in an employer reading. Cost: the action input takes an `environment` for `global`.

## A-2 : May a launched session read the global scope
- Options: (a) no, only its own project (RG-26.7 as written); (b) read-only on global.
- **Decided by Quentin, 2026-12-07: (b), amended.** A launched session may read the global scope of its own environment, read-only, so cross-cutting knowledge (SOLID, KISS, DRY, code principles, transverse conventions) reaches every session without being restated. It never writes into global and never reads another project's scope.

## A-3 : Where the notes of a gesture without project live
- Options: (a) the global scope; (b) none, the panel shows nothing.
- Recommendation and default: **(a)**, with the environment asked of the pilot (A-5).

## A-4 : Should an unproven caller (plain CLI) still read any project
- Options: (a) keep ST-42 D-3 (any name accepted); (b) require the pilot's interface or the pilot's agent identity (`ui`/`assistant`) for any scope but the caller's own.
- Recommendation and default: **(a) now**. (b) breaks scripts and the CLI use by the pilot himself, and the CLI cannot prove it is the pilot's agent without a credential that does not exist (the `assistant` author is declared, not proven). AC-10.5 is therefore enforced on bound sessions, which are the only callers OpenArbitre can identify. If a proven pilot's-agent credential appears (ST-50), (b) becomes possible.

## A-5 : Which environment does the interface use for `global`
- Options: (a) the Knowledge screen asks (a two-value choice, remembered); the request panel of a project-less gesture shows both global scopes; (b) a global "current environment" setting.
- Recommendation and default: **(a)**, no new setting.
