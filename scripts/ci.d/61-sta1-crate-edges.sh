#!/usr/bin/env bash
# Check: module crates keep off other modules, sqlite, sources, memory (RG-STA1-13.1).
set -uo pipefail
python3 scripts/lib/graph.py module-edges
