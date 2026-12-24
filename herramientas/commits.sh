#!/bin/bash
# Comprueba que los mensajes de commit sigan la plantilla (.gitmessage).
# commits.sh main..HEAD             los de una rama
# commits.sh --archivo mensaje.txt  uno que se está escribiendo
set -euo pipefail
forma='^(feat|fix|docs|test|refactor|perf|style|build|ci|deps|chore|revert)(\([a-z0-9-]+\))?!?: [^ ].*[^. ]$'
mal=0

revisa() {
  [[ $1 =~ ^(Merge|Revert|fixup!|squash!) ]] && return 0
  if ! [[ $1 =~ $forma ]]; then echo "✗ $1"; echo "  Se escribe así: tipo(área): qué hace"; mal=1
  elif [ "${#1}" -gt 72 ] && ! [[ $1 =~ ^deps ]]; then echo "✗ $1"; echo "  Son ${#1} letras y el máximo es 72"; mal=1; fi
}

if [ "${1:-}" = --archivo ]; then
  revisa "$(grep -vE '^(#|$)' "$2" | head -1)"
else
  while IFS= read -r titulo; do revisa "$titulo"; done < <(git log --format=%s "${1:?Indica qué commits: main..HEAD}")
fi
[ "$mal" = 0 ] || { echo "Tienes ejemplos en CONTRIBUTING.md"; exit 1; }
