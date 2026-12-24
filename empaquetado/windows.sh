#!/bin/bash
# Crea dist/Fabelira-x86_64.exe: el instalador de Windows, con todo dentro (programa, voces y Python).
# Se ejecuta en Windows, con Git Bash. Necesita: rust, uv e Inno Setup 6.   Uso: bash empaquetado/windows.sh
set -euo pipefail
cd "$(dirname "$0")/.."
RAIZ=$PWD; CACHE=$RAIZ/target/instalador; APP=$CACHE/piezas; mkdir -p "$CACHE" dist
VERSION=$(bash herramientas/version.sh)
INNO=${INNO:-"/c/Program Files (x86)/Inno Setup 6/ISCC.exe"}

echo "1/4 Compilando"
# Sin depender de otras instalaciones de Microsoft y sin dejar dentro las rutas de quien lo compila.
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$(cygpath -w "$RAIZ")=fabelira --remap-path-prefix=$(cygpath -w "$HOME")=casa" \
  cargo build --release --locked

echo "2/4 Python con la herramienta de Colab"
rm -rf "${CACHE:?}/uv" "${APP:?}"; mkdir -p "$APP"
UV_PYTHON_INSTALL_DIR=$(cygpath -m "$CACHE/uv") uv python install -q --no-bin 3.13
cp -R "$(find "$CACHE/uv" -maxdepth 1 -type d -name 'cpython-3.13.*-windows-x86_64-none' | head -1)" "$APP/python"
uv pip install -q --python "$(cygpath -m "$APP/python/python.exe")" --break-system-packages --no-compile --require-hashes -r motor/requisitos.txt
( cd "$APP/python"
  rm -rf include libs tcl Scripts share Lib/{test,idlelib,tkinter,turtledemo,ensurepip,lib2to3,pydoc_data} Lib/site-packages/pip* DLLs/{_tkinter.pyd,tcl*,tk*} )

echo "3/4 Juntando las piezas"
cp target/release/fabelira.exe "$APP/Fabelira.exe"
cp -R motor recursos LICENSE CREDITOS.md TERMINOS.md "$APP/"
find "$APP" -name __pycache__ -prune -exec rm -rf {} +
"$APP/python/python.exe" -B -m compileall -q --invalidation-mode unchecked-hash -s "$(cygpath -w "$APP")" -p fabelira "$(cygpath -w "$APP/python/Lib")" "$(cygpath -w "$APP/motor")" >/dev/null || true
for carpeta in "$(cygpath -w "$HOME")" "$(cygpath -m "$HOME")"; do
  if grep -aqF "$carpeta" "$APP/Fabelira.exe"; then echo "Quedaron rutas personales en el programa" >&2; exit 1; fi
done

echo "4/4 Creando el instalador"
MSYS2_ARG_CONV_EXCL='*' "$INNO" /Q "/DVersion=$VERSION" "/DRaiz=$(cygpath -w "$RAIZ")" "/DPiezas=$(cygpath -w "$APP")" "/DSalida=$(cygpath -w "$RAIZ/dist")" "$(cygpath -w "$RAIZ/empaquetado/fabelira.iss")"
( cd dist; sha256sum --text Fabelira-x86_64.exe > Fabelira-x86_64.exe.sha256 )
ls -lh dist/Fabelira-x86_64.exe
