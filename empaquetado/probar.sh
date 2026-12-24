#!/bin/bash
# Comprueba el AppImage recién creado: huella, versión, Python incluido y que la ventana abra y siga abierta.
# Usa una pantalla virtual y una carpeta temporal: no toca la sesión ni los datos de nadie. Necesita xvfb.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
app=$PWD/dist/Fabelira-x86_64.AppImage; version=$(bash herramientas/version.sh)
tmp=$(mktemp -d); trap 'rm -rf "${tmp:?}"' EXIT
export APPIMAGE_EXTRACT_AND_RUN=1 FABELIRA_REPO="" FABELIRA_DATOS="$tmp/datos/fabelira" PYTHON_KEYRING_BACKEND=keyring.backends.null.Keyring

(cd dist && sha256sum -c --quiet ./*.sha256)
echo "✓ huella"
[ "$("$app" --version)" = "Fabelira $version" ] || { echo "✗ no dice que es la $version"; exit 1; }
echo "✓ versión $version"

(cd "$tmp" && "$app" --appimage-extract >/dev/null)
"$tmp/squashfs-root/usr/python/bin/python3" -B -s -c "
import sys; sys.path.insert(0, '$tmp/squashfs-root/usr/share/fabelira/motor')
import actualizar, conectar, servicio, colab_cli.cli"
echo "✓ motor"

codigo=0
SLINT_BACKEND=winit-software WAYLAND_DISPLAY="" timeout 12 xvfb-run -a -s "-screen 0 1120x760x24" "$app" >"$tmp/salida.txt" 2>&1 || codigo=$?
[ "$codigo" = 124 ] || { echo "✗ la ventana se cerró sola (código $codigo)"; tail -20 "$tmp/salida.txt"; exit 1; }
[ -s "$tmp/datos/applications/fabelira.desktop" ] || { echo "✗ no creó su acceso directo"; exit 1; }
echo "✓ ventana y acceso directo"
