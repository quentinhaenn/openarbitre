# ST-113: devil's advocate (2026-12-09)

- **Dependency on ST-111 removed.** TypeScript is pending a pilot decision and ordered last; the graph and the four queries work on Rust alone. TS ids are added only if ST-111 is kept.
- **Coder split.** A4 Sonnet (resolution through `use` paths and ambiguity are judgment-heavy), after ST-110 and ST-112; before ST-114.
- No change to the red tests; the "wrong case" line for T-4 already exists.
