#!/usr/bin/env bash
# Rend les diagrammes PlantUML en PNG et construit spec-formelle.pdf.
set -euo pipefail
cd "$(dirname "$0")"
plantuml -tpng -nometadata -failfast2 *.puml </dev/null
pandoc spec-formelle.md -o spec-formelle.pdf \
  --pdf-engine=xelatex \
  -V mainfont="Helvetica Neue" -V geometry:margin=2cm
echo "spec-formelle.pdf construit"
