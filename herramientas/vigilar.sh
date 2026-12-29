#!/bin/bash
# Comprueba lo que puede romperse sin que nadie toque el código. No usa ninguna cuenta: no crea audios.
# vigilar.sh dueño/repositorio
set -uo pipefail # sin -e: si algo falla, sigue mirando lo demás
cd "$(dirname "$(readlink -f "$0")")/.." || exit
repo=${1:?Indica el repositorio: dueño/fabelira}
mal=0

responde() { # nombre, dirección, códigos que valen
  local codigo
  codigo=$(curl -sL -o /dev/null -w '%{http_code}' -m 30 --retry 4 --retry-all-errors "$2") || true
  if [[ " $3 " == *" $codigo "* ]]; then echo "✓ $1"; else echo "✗ $1: respondió $codigo ($2)"; mal=1; fi
}

responde "Página web" https://fabelira.pages.dev 200
for a in Fabelira-x86_64.exe.sha256 Fabelira-x86_64.AppImage.sha256 Fabelira-android.json; do
  responde "Descarga $a" "https://github.com/$repo/releases/latest/download/$a" 200
done
# Sin cuenta, Drive contesta «falta la sesión»: eso ya dice que sigue ahí
responde "Google Drive" "https://www.googleapis.com/drive/v3/about?fields=user" "401 403"

modelos=$(grep -oE '=[A-Za-z0-9_-]+/[A-Za-z0-9._-]+@[0-9a-f]{40}' motor/colab/preparar.sh | cut -c2-)
[ -n "$modelos" ] || { echo "✗ No encuentro los modelos en preparar.sh"; mal=1; }
for m in $modelos; do responde "Modelo ${m%@*}" "https://huggingface.co/api/models/${m%@*}/tree/${m#*@}" 200; done

# Las bibliotecas que se instalan en la máquina de Colab: Dependabot no las ve, porque están dentro de un guion
lista=$(mktemp); trap 'rm -f "$lista"' EXIT
grep -v '^ *#' motor/colab/preparar.sh | grep -oE '[a-z0-9-]+==[0-9][0-9a-z.]*' >"$lista"
[ -s "$lista" ] || { echo "✗ No encuentro las bibliotecas en preparar.sh"; mal=1; }
revisados=(); while read -r id _; do revisados+=(--ignore-vuln "$id"); done < <(grep -vE '^(#|$)' motor/colab/avisos-revisados.txt)
if uvx pip-audit==2.10.1 --strict --disable-pip --no-deps -r "$lista" "${revisados[@]}"; then
  echo "✓ Bibliotecas de Colab"
else
  echo "✗ Bibliotecas de Colab: hay un fallo nuevo, o una versión ya no se puede bajar"; mal=1
fi
exit $mal
