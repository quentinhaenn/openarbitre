#!/usr/bin/env bash
# Lists dangerous `tmp(` / `tmp_guard(` call sites of the CLI tests (ST-218 RG-ST218-11, 13).
# Usage: check-tmp-guard.sh [--list FILE] [--allow FILE] DIR...
#   output `file:line: category: text`, sorted by file then line number, exit 1 when non-empty.
#   categories: chained, discarded, moved, returned, outside-unlisted, outside-missing
#   --list  tmp-outside-repo.txt (`file::function reason`, none = empty); --allow  same format, rules a-d.
#   Prunes directories named `fixtures`; rule e ignores files under `support/` (the constructors).
# SKELETON (T-0): prints nothing; the coder implements the rules.
exit 0
