#!/bin/bash
# Crea la llave que firma Fabelira para Android y se la da a GitHub para que firme cada versión. Se hace UNA sola vez.
# Sin esta llave no se puede actualizar la app a quienes ya la tienen: guarda una copia de la carpeta fuera de esta computadora.
set -euo pipefail
carpeta="${1:-$HOME/Fabelira-llave}"
repo=joaoelian204/fabelira
umask 077
if [ -e "$carpeta/fabelira.p12" ]; then
  echo "La llave ya existe en $carpeta. No la cambio."
else
  mkdir -p "$carpeta"
  head -c 32 /dev/urandom | base64 | tr -d '/+=\n' >"$carpeta/clave.txt"
  keytool -genkeypair -storetype PKCS12 -keystore "$carpeta/fabelira.p12" -alias fabelira -keyalg RSA -keysize 4096 -validity 20000 \
    -dname "CN=Fabelira" -storepass:file "$carpeta/clave.txt"
  echo "Llave creada en $carpeta"
fi
if [ "${2:-}" != sin-github ]; then
  # solo lo que ya está en main puede usar la llave
  gh api -X PUT "repos/$repo/environments/android" --input - >/dev/null \
    <<<'{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}'
  gh api -X POST "repos/$repo/environments/android/deployment-branch-policies" -f name=main >/dev/null 2>&1 || true
  base64 -w0 "$carpeta/fabelira.p12" | gh secret set LLAVE_ANDROID --env android --repo "$repo"
  gh secret set CLAVE_ANDROID --env android --repo "$repo" <"$carpeta/clave.txt"
fi
echo
echo "Para el cliente de Android en Google Cloud (paquete app.fabelira):"
keytool -list -v -keystore "$carpeta/fabelira.p12" -storepass:file "$carpeta/clave.txt" -alias fabelira | grep -E "SHA1:|SHA256:"
echo
echo "Ahora copia la carpeta $carpeta a un USB o a tu gestor de contraseñas. No la subas al repositorio."
