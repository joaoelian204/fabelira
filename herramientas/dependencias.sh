#!/bin/bash
# Vuelve a fijar las bibliotecas de Python (versión y huella exactas) a partir de motor/requisitos.in.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
uv pip compile -q --upgrade --generate-hashes --python-version 3.13 --universal \
  --custom-compile-command "bash herramientas/dependencias.sh" -o motor/requisitos.txt motor/requisitos.in
