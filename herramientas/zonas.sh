#!/bin/bash
# Dice qué partes tocó un cambio, para no gastar tiempo de GitHub revisando lo que sigue igual.
# zonas.sh desde hasta   compara dos commits
# zonas.sh               lo da todo por cambiado: así se revisa una versión nueva
set -euo pipefail
desde=${1:-} hasta=${2:-HEAD}

if [ -n "$desde" ] && git cat-file -e "$desde^{commit}" 2>/dev/null; then
  cambios=$(git diff --name-only --no-renames "$desde" "$hasta")
  toca() { if grep -qE "$1" <<<"$cambios"; then echo si; else echo no; fi; }
  # Lo que no es de Android ni documentación cuenta como escritorio: ante la duda, se revisa
  resto=$(grep -vE '^(android/|LICENSE$|\.github/dependabot\.yml$)|^[^/]+\.md$|^docs/' <<<"$cambios" || true)
  if [ -n "$resto" ] || [ "$(toca '^TERMINOS\.md$')" = si ]; then escritorio=si; else escritorio=no; fi
else
  toca() { echo si; }
  escritorio=si
fi

comunes='^\.github/workflows/(revision|paquete)\.yml$|^herramientas/zonas\.sh$'
echo "escritorio=$escritorio"
echo "android=$(toca "$comunes|^android/.*[^d]$|^android/.*[^m]d$|^src/(guion|reparto)\.rs$|^motor/colab/|^recursos/|^Cargo\.toml$")"
echo "instaladores=$(toca "$comunes|^empaquetado/|^recursos/|^Cargo\.|^build\.rs$|^motor/requisitos")"
echo "apk=$(toca "$comunes|^android/.*(\.kts|\.toml|\.lock|\.pro|\.properties|AndroidManifest\.xml)$|^Cargo\.toml$")"
echo "rust=$(toca '\.rs$|(^|/)Cargo\.(toml|lock)$|^\.github/workflows/seguridad\.yml$')"
echo "python=$(toca '\.py$|^\.github/workflows/seguridad\.yml$')"
echo "actions=$(toca '^\.github/')"
