"""Rutas y ajustes comunes. Todo lo que se guarda queda en esta computadora, en la carpeta de la aplicación."""

import os

import equipo

HOME_REAL = os.path.expanduser("~")
AQUI = os.path.dirname(os.path.abspath(__file__))
DATOS = os.environ.get("FABELIRA_DATOS") or equipo.carpeta_datos()
SESION = os.environ.get("FABELIRA_SESION", "fabelira")  # nombre de la máquina en Colab
RAIZ = os.environ.get("FABELIRA_RAIZ", "Fabelira")  # carpeta principal en Drive
ESPERA = int(os.environ.get("FABELIRA_ESPERA", 720))  # segundos que la máquina espera otro guion antes de apagarse
REMOTO = "content/fabelira/"

# La herramienta de Colab escribe sus registros en ~/.config: se le da una carpeta propia para poder borrarlos.
CASA_COLAB = os.path.join(DATOS, "colab")
equipo.cambiar_casa(CASA_COLAB)


def preparar_casa():
    """Crea la carpeta privada y desactiva la búsqueda de versiones nuevas (no se avisa a nadie de que se usa)."""
    import json

    d = os.path.join(CASA_COLAB, ".config", "colab-cli")
    os.makedirs(d, mode=0o700, exist_ok=True)
    f = os.path.join(d, "settings.json")
    if not os.path.exists(f):
        with open(f, "w") as h:
            json.dump({"enable_update_check": False}, h)


def limpiar_rastros():
    """Borra el historial y el registro que deja la herramienta de Colab."""
    import shutil

    d = os.path.join(CASA_COLAB, ".config", "colab-cli")
    shutil.rmtree(os.path.join(d, "history"), ignore_errors=True)
    try:
        os.remove(os.path.join(d, "colab.log"))
    except OSError:
        pass
