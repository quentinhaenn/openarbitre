set -euo pipefail
cd "$(dirname "$0")"
plantuml -tpng -nometadata -failfast2 *.puml </dev/null
pandoc lang.md -o lang.pdf --pdf-engine=xelatex
