#!/bin/bash
# Crea dist/Fabelira-x86_64.AppImage: un solo archivo con todo dentro (programa, voces y Python).
# Necesita: rust, uv, curl y rsvg-convert o ffmpeg con librsvg.   Uso: bash empaquetado/appimage.sh
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
RAIZ=$PWD
CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/fabelira-build; APP=$CACHE/AppDir; mkdir -p "$CACHE" dist
HERRAMIENTA=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
MOTOR=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

baja() { # dirección, archivo, huella: solo se usa si es exactamente el esperado
  echo "$3  $2" | sha256sum -c --status 2>/dev/null || curl -fsSL -o "$2" "$1"
  echo "$3  $2" | sha256sum -c --quiet
}

echo "1/4 Compilando"
# Se compila para glibc 2.31 (Ubuntu 20.04 o posterior) y sin dejar dentro las rutas de quien lo compila.
export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo/registry/src=deps --remap-path-prefix=$HOME/.rustup=rust --remap-path-prefix=$RAIZ=fabelira --remap-path-prefix=$HOME=casa"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$RAIZ/target}
uvx -q --from cargo-zigbuild==0.25.1 --with ziglang==0.15.2 cargo-zigbuild zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.31

echo "2/4 Python con la herramienta de Colab"
if ! cmp -s motor/requisitos.txt "$CACHE/python/requisitos.txt"; then
  rm -rf "$CACHE/python" "$CACHE/uv"
  UV_PYTHON_INSTALL_DIR=$CACHE/uv uv python install -q --no-bin 3.13
  mv "$(readlink -f "$CACHE"/uv/cpython-3.13.*-linux-x86_64-gnu | head -1)" "$CACHE/python"
  uv pip install -q --python "$CACHE/python/bin/python3" --break-system-packages --no-compile --require-hashes -r motor/requisitos.txt
  ( cd "$CACHE/python"; L=lib/python3.13
    rm -rf include share lib/pkgconfig lib/tcl* lib/tk* lib/itcl* lib/thread* lib/libtcl* lib/libtk* "$L"/{test,idlelib,tkinter,turtledemo,ensurepip,lib2to3,pydoc_data} "$L"/config-3.13* "$L"/site-packages/pip*
    find bin -mindepth 1 ! -name 'python3*' -delete; find bin -name '*config' -delete )
  grep -rIlF "$HOME" "$CACHE/python" | xargs -r sed -i "s#$CACHE/uv/[^/'\" ]*#/python#g; s#$CACHE/python#/python#g"
  cp motor/requisitos.txt "$CACHE/python/"
fi

echo "3/4 Juntando las piezas"
rm -rf "$APP"; mkdir -p "$APP"/usr/{bin,share/{fabelira,applications,icons/hicolor/{scalable,256x256}/apps}}
cp "$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/fabelira" "$APP/usr/bin/"
cp -R "$CACHE/python" "$APP/usr/python"
cp -R motor recursos "$APP/usr/share/fabelira/"; cp LICENSE CREDITOS.md TERMINOS.md "$APP/usr/share/fabelira/"
cp empaquetado/fabelira.desktop "$APP/usr/share/applications/"; cp empaquetado/fabelira.desktop "$APP/"
cp recursos/fabelira.svg "$APP/usr/share/icons/hicolor/scalable/apps/"
cp recursos/fabelira.png "$APP/usr/share/icons/hicolor/256x256/apps/"; cp recursos/fabelira.png "$APP/fabelira.png"; ln -s fabelira.png "$APP/.DirIcon"
ln -s usr/bin/fabelira "$APP/AppRun"
find "$APP" -name __pycache__ -prune -exec rm -rf {} +
# Con -B, Python no guarda por su cuenta archivos con la ruta de esta máquina.
"$APP/usr/python/bin/python3" -B -m compileall -q --invalidation-mode unchecked-hash -s "$APP" -p /fabelira "$APP/usr/python/lib/python3.13" "$APP/usr/share/fabelira/motor/"*.py >/dev/null || true
# Las fichas "sboms" vienen así de sus autores, que también usan GitHub: allí su ruta coincide con la de quien compila.
if grep -rIlF --exclude-dir=sboms -e "$HOME" "$APP" || LC_ALL=C grep -rlaF --exclude-dir=sboms -e "$HOME" "$APP"; then echo "Quedaron rutas personales en esos archivos" >&2; exit 1; fi

echo "4/4 Empaquetando"
baja https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage "$CACHE/appimagetool" $HERRAMIENTA
baja https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 "$CACHE/runtime" $MOTOR
chmod +x "$CACHE/appimagetool"
SALIDA=dist/Fabelira-x86_64.AppImage # sin la versión: al actualizarse, el archivo conserva su nombre
ARCH=x86_64 "$CACHE/appimagetool" --appimage-extract-and-run --no-appstream --runtime-file "$CACHE/runtime" "$APP" "$SALIDA.nuevo" >"$CACHE/appimagetool.log" 2>&1 || { tail "$CACHE/appimagetool.log"; exit 1; }
mv -f "$SALIDA.nuevo" "$SALIDA" # de una vez: si estaba abierto, esa ventana sigue con el anterior
( cd dist; sha256sum "$(basename "$SALIDA")" > "$(basename "$SALIDA").sha256" )
ls -lh "$SALIDA"
