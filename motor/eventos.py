"""Conversación con la ventana: manda sucesos como líneas JSON y recibe órdenes por la entrada."""

import json
import queue
import sys
import threading

cancelado = threading.Event()
trabajos = queue.Queue()


class Fallo(Exception):
    """Un problema con un código que la ventana sabe explicar."""

    def __init__(self, cod, det=""):
        self.cod, self.det = cod, det
        super().__init__(cod)


class Cancelado(Exception):
    pass


def ev(ev, **k):
    try:
        print(json.dumps({"ev": ev, **k}, ensure_ascii=False), flush=True)
    except OSError:  # la ventana ya no está
        cancelado.set()


def anotar(texto):
    sys.stderr.write(texto + "\n")
    sys.stderr.flush()


def leer():
    """Órdenes: generar <trabajo.json>, cancelar, apagar. Si la entrada se cierra, la ventana murió: también se apaga."""
    for linea in sys.stdin:
        linea = linea.strip()
        if linea in ("cancelar", "apagar"):
            break
        if linea.startswith("generar "):
            trabajos.put(linea[8:])
    cancelado.set()
