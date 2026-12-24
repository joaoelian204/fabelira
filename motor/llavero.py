"""Guarda la sesión donde lo hace la herramienta de Colab: en la cartera de contraseñas del sistema.
La de Windows solo admite unas 1200 letras. Si no cabe, se deja fuera la llave de una hora, que se vuelve a pedir sola."""

import json

from colab_cli import auth
from equipo import WINDOWS

leer = auth._get_token_from_keyring
borrar = auth._delete_token_from_keyring
_guardar = auth._save_token_to_keyring


def guardar(sesion):
    try:
        _guardar(sesion)
    except Exception:
        if not WINDOWS:
            raise
        _guardar(json.dumps({k: v for k, v in json.loads(sesion).items() if k not in ("token", "expiry")}))


auth._save_token_to_keyring = guardar  # también cuando la renueva la propia herramienta


def colab():
    """La herramienta de Colab, con este cambio puesto."""
    from colab_cli.cli import main

    main()
