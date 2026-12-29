#!/bin/bash
# Prepara una versión de mantenimiento si desde la última publicada cambió algo que le llega a la gente.
# Escribe el número nuevo, o nada si no hace falta. Solo cambia archivos: no guarda ni publica.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
actual=$(bash herramientas/version.sh)
aviso() { echo "$1" >&2; }

git rev-parse -q --verify "refs/tags/v$actual" >/dev/null || { aviso "La $actual todavía no se ha publicado"; exit 0; }
pendientes=$(awk '/^## \[Sin publicar\]/ { d = 1; next } /^## / { d = 0 } d && /^- /' CHANGELOG.md)

# ¿Cambiaron las bibliotecas que van dentro de la aplicación?
if ! git diff --quiet "v$actual" HEAD -- Cargo.lock android/nucleo/Cargo.lock 'android/*.gradle.kts' 'android/*.versions.toml' motor/requisitos.txt; then
  if [ "$(grep -c . <<<"$pendientes")" -lt 8 ]; then # en el aviso caben 8
    nota='- **Mejora: Fabelira por dentro está al día.** Usa versiones más nuevas y ya probadas de las bibliotecas que la hacen funcionar.'
    awk -v nota="$nota" '
      /^## \[Sin publicar\]/ && !hecho { hecho = 1; print; print ""; print nota; espera = 1; next }
      espera && /^$/ { next }
      espera { espera = 0; if (!/^- /) print "" }
      { print }' CHANGELOG.md >CHANGELOG.nuevo
    mv CHANGELOG.nuevo CHANGELOG.md
  fi
elif [ -z "$pendientes" ]; then
  aviso "Nada que publicar desde la $actual"; exit 0
fi

IFS=. read -r mayor menor arreglo <<<"$actual"
if grep -q '^- \*\*Nuevo' <<<"$pendientes"; then nueva="$mayor.$((menor + 1)).0"; else nueva="$mayor.$menor.$((arreglo + 1))"; fi
bash herramientas/version.sh "$nueva" >&2
echo "$nueva"
