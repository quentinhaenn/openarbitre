# ST-111: devil's advocate (2026-12-09)

- **YAGNI.** No Rust-side story needs TypeScript: ST-112 to ST-114 run on Rust only, and the web UI has no consumer of `code.*` before chantier 6. The only cost of keeping it is a new dependency (`tree-sitter-typescript`, foundation amendment) and three tasks.
- **Decision (pending, the pilot's):** defer to chantier 6, or keep. Either way it is ordered LAST in E2-A and no other story of the chantier may depend on it.
- Consequence applied: ST-112 and ST-113 no longer list ST-111 as a dependency; the dispatch `extract(path, text)` starts Rust-only in ST-110 and ST-111 extends it.
