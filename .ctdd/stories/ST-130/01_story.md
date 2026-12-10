# ST-130: ctdd, the `.law` front end (lexer, parser, AST, hashes)

Specs: `.ctdd/cadre/ctdd-lang/lang.md` sections 3 to 6 and decisions L-1 to L-24. Spike laws: `.ctdd/cadre/ctdd-lang/spike/*.law`. Epic: `.ctdd/cadre/refonte-4-epics.md` E4.1.

## Need
A `.law` file is read into one typed tree, with every error located where the human sees it, and every rule gets a hash that only its meaning changes.

## Acceptance criteria
- AC-1 New crate `crates/ctdd` (`arbitre-ctdd`), `#![no_std]` with `alloc`; its only dependency is `sha2` (workspace). It depends on no other crate of the repository (foundation level: modules may use it, it uses none).
- AC-2 Lexer (lang 3): a line starting with `%` is a comment and is dropped; elsewhere `%` is the percent sign. Keywords are the 44 of lang 5; any other `\word` is `unknown_keyword`. Terms (lowercase, `_`), values (capitalized), literals (`12`, `1.50`, `50%`, `500ms`, `5s`, `15min`, `2h`, `30d`), operators (`=`, `!=`, `<`, `<=`, `>`, `>=`, `-`, `:`, `,`, `.`, brackets), ids, the title (double-quoted, one line, no `"` inside), `count`, `first`, `length`, `empty` as reserved words. Every token keeps `(line, column)`, 1-based, counted on the raw file.
- AC-3 Parser (lang 4.1 with L-15, L-18, L-20, L-21, L-23): a primitive starts at a primitive keyword at the start of a line and ends at the next one or at the end of the file. The id prefix matches the primitive (`INV`, `REF`, `POL`, `TR`, `TMP`, `PROP`, `DEG`): else `id_prefix`. Ids are unique in a file: else `duplicate_id`, naming both lines. The tree is the one of `ast.png` extended by L-15 and L-23 (binders, `count`, compound moves).
- AC-4 Errors do not stop the parse: after an error the parser skips to the next primitive and goes on; `parse` returns the law (rules that parsed) and every diagnostic, sorted by `(line, column)`. A diagnostic is `{code, line, column, message}`.
- AC-5 Canonical form and hashes (lang 6): the canonical text of a rule leaves out title and comments, prints tokens in grammar order with one space, and normalizes durations to milliseconds (`2h` and `120min` give `7200000ms`), keeping decimal precision (`0.50` is not `0.5`). `rule_hash` is the lowercase sha256 hex of the canonical text; `law_hash` the sha256 of the rule hashes sorted and joined by `\n`. Reformatting, editing a title, adding comments or reordering rules changes no hash.

## Out of scope
Sorts and model checking (ST-131), names and `.spec` (ST-132), runtime and verdicts (ST-133), lock and contract (ST-163).
