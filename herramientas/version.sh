#!/bin/bash
# version.sh          dice el número actual
# version.sh notas    dice las novedades de esa versión, sacadas de CHANGELOG.md
# version.sh 1.2.0    prepara esa versión: cambia el número y cierra sus novedades. Al llegar a main se publica sola.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
actual=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

notas() { # lo que hay bajo el título de una versión
  awk -v v="## [$1]" 'index($0, v) == 1 { d = 1; next } /^## / { d = 0 } d' CHANGELOG.md | sed '/./,$!d'
}
falla() { echo "$1" >&2; exit 1; }

case "${1:-}" in
  "") echo "$actual" ;;
  notas)
    texto=$(notas "$actual")
    [ -n "$texto" ] || falla "Faltan las novedades de la versión $actual en CHANGELOG.md"
    echo "$texto" ;;
  *)
    [[ $1 =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || falla "La versión se escribe así: 1.2.0"
    [ "$1" != "$actual" ] && [ "$(printf '%s\n%s\n' "$actual" "$1" | sort -V | tail -1)" = "$1" ] || falla "$1 no es mayor que la actual, $actual"
    [ -n "$(notas "Sin publicar")" ] || falla "Escribe primero las novedades en CHANGELOG.md, bajo «Sin publicar»"
    # el aviso de versión nueva los muestra tal cual en Linux, Windows y Android
    ! notas "Sin publicar" | grep '^- ' | grep -vE '^- \*\*(Nuevo|Cambia|Mejora): ' || falla "Cada novedad empieza por «- **Nuevo: », «- **Cambia: » o «- **Mejora: »"
    [ "$(notas "Sin publicar" | grep -c '^- ')" -le 8 ] || falla "En el aviso caben 8 novedades: junta algunas"
    sed -i "0,/^version = \"$actual\"/s//version = \"$1\"/" Cargo.toml
    sed -i "/^name = \"fabelira\"$/{n;s/\"$actual\"/\"$1\"/}" Cargo.lock
    sed -i "s/^## \[Sin publicar\].*/&\n\n## [$1] - $(date +%F)/" CHANGELOG.md
    echo "Lista la versión $1. Guárdala y súbela: cuando llegue a main se publicará sola." ;;
esac
