"""Puente entre la ventana (Rust) y Google.   servicio.py estado | esperar-drive | olvidar | servir preparar | servir trabajo.json
"servir" enciende la máquina una vez y la reutiliza: después de cada trabajo espera otro un rato y, si no llega, la apaga y termina."""

import signal
import sys
import threading

import drive
import equipo
import maquina
import sesion
import trabajos
from eventos import Cancelado, Fallo, anotar, cancelado, ev, leer


def esperar_drive():
    """Mientras se activa Drive en la página de Google."""
    threading.Thread(target=leer, daemon=True).start()
    while not cancelado.wait(3):
        try:
            if drive.proyecto():
                ev("drive")
                return
        except Fallo:
            pass


def estado():
    ok = maquina.con_sesion()
    c = sesion.correo() if ok else ""
    ev("estado", conectado=ok, correo=c, drive=bool(ok and drive.proyecto(c)))
    with open(trabajos.CERROJO, "w") as f:  # una máquina que quedó de un cierre brusco
        if equipo.cerrar(f, esperar=False) and ok and maquina.hay_local():
            maquina.apagar()


def servir(que):
    for s in ("SIGTERM", "SIGINT", "SIGHUP", "SIGBREAK"):  # cada sistema tiene las suyas
        if hasattr(signal, s):
            signal.signal(getattr(signal, s), lambda *_: cancelado.set())
    threading.Thread(target=leer, daemon=True).start()
    try:
        trabajos.servir(que)
        ev("maquina", lista=False, apagada=maquina.apagar())
    except Cancelado:
        ev("apagando")
        ev("cancelado", apagada=maquina.apagar())
    except BaseException as e:
        if isinstance(e, Fallo):
            cod, det = e.cod, e.det
        else:
            cod, det = (
                ("RED" if any(x in type(e).__name__ for x in ("Connection", "Timeout", "SSL", "Transport")) else "OTRO"),
                f"{type(e).__name__}: {e}"[:300],
            )
        anotar(f"{cod} {det}")
        ok = cod in ("SIN_SESION", "LLAVERO", "SIN_DRIVE") or maquina.apagar()
        ev("error", cod=cod, detalle=det, apagada=ok)


def main(args):
    if args[0] == "estado":
        estado()
    elif args[0] == "esperar-drive":
        esperar_drive()
    elif args[0] == "olvidar":
        sesion.olvidar()
        ev("olvidada")
    elif args[0] == "servir":
        servir(args[1])


if __name__ == "__main__":
    main(sys.argv[1:])
