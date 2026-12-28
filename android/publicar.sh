#!/bin/bash
# publicar.sh app-release-unsigned.apk dist/     firma el APK y escribe la ficha que leen los teléfonos para actualizarse.
# La llave llega en LLAVE_ANDROID (en base64) y su contraseña en CLAVE_ANDROID. Lo hace GitHub al publicar una versión.
set -euo pipefail
apk=$(readlink -f "$1")
mkdir -p "$2" && sale=$(readlink -f "$2")
cd "$(dirname "$(readlink -f "$0")")/.."
[ -n "${LLAVE_ANDROID:-}" ] && [ -n "${CLAVE_ANDROID:-}" ] || { echo "Falta la llave de Android. Créala con: bash android/llave.sh" >&2; exit 1; }
herramientas=$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 | sort -V | tail -1)
llave=$(mktemp) && trap 'rm -f "$llave"' EXIT
base64 -d <<<"$LLAVE_ANDROID" >"$llave"

"$herramientas/zipalign" -c -P 16 4 "$apk"
"$herramientas/apksigner" sign --ks "$llave" --ks-type PKCS12 --ks-key-alias fabelira --ks-pass env:CLAVE_ANDROID --out "$sale/Fabelira-android.apk" "$apk"
rm -f "$sale/Fabelira-android.apk.idsig"
"$herramientas/apksigner" verify --verbose --print-certs "$sale/Fabelira-android.apk" | grep -E "^Verified using v[23] |SHA-(1|256) digest" | grep -v "public key"

ficha=$("$herramientas/aapt2" dump badging "$sale/Fabelira-android.apk")
ficha=${ficha%%$'\n'*}
version=$(bash herramientas/version.sh)
[[ $ficha == *"name='app.fabelira' "* && $ficha == *"versionName='$version'"* ]] || { echo "Este APK no es Fabelira $version: $ficha" >&2; exit 1; }
cd "$sale"
sha256sum Fabelira-android.apk >Fabelira-android.apk.sha256
# las novedades, sin las marcas del CHANGELOG: las mismas que muestran Linux y Windows (motor/actualizar.py)
bash "$OLDPWD/herramientas/version.sh" notas | sed -n 's/^- //p' | tr -d '*`' | head -8 | jq -Rn \
  --arg version "$version" --argjson codigo "$(grep -oP "versionCode='\K[0-9]+" <<<"$ficha")" \
  --arg sha256 "$(cut -d' ' -f1 Fabelira-android.apk.sha256)" --argjson bytes "$(stat -c %s Fabelira-android.apk)" \
  '{$version, $codigo, $sha256, $bytes, novedades: [inputs]}' >Fabelira-android.json
cat Fabelira-android.json
