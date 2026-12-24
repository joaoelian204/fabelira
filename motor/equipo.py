"""Lo que cambia entre Linux y Windows: procesos, cerrojos, navegador y suspensión. El resto del motor no lo distingue."""

import contextlib
import os
import subprocess

WINDOWS = os.name == "nt"
NADA = subprocess.DEVNULL

if WINDOWS:
    import ctypes
    import msvcrt

    APARTE = {"creationflags": subprocess.CREATE_NO_WINDOW}  # sin que asome una consola negra
else:
    import fcntl
    import signal

    APARTE = {"start_new_session": True}


def carpeta_datos():
    casa = os.path.expanduser("~")
    if WINDOWS:
        return os.path.join(os.environ.get("LOCALAPPDATA") or os.path.join(casa, "AppData", "Local"), "Fabelira")
    return os.path.join(os.environ.get("XDG_DATA_HOME") or casa + "/.local/share", "fabelira")


def cambiar_casa(ruta):
    """La carpeta personal que verán la herramienta de Colab y los programas que se abran desde aquí."""
    os.environ["USERPROFILE" if WINDOWS else "HOME"] = ruta


def cerrar(archivo, esperar):
    """Se queda con el cerrojo hasta que el programa termine. Falso si lo tiene otro y no se quiso esperar."""
    if not WINDOWS:
        try:
            fcntl.flock(archivo, fcntl.LOCK_EX | (0 if esperar else fcntl.LOCK_NB))
            return True
        except BlockingIOError:
            return False
    while True:
        try:
            archivo.seek(0)
            msvcrt.locking(archivo.fileno(), msvcrt.LK_LOCK if esperar else msvcrt.LK_NBLCK, 1)  # LK_LOCK se rinde a los 10 segundos
            return True
        except OSError:
            if not esperar:
                return False


def matar(p):
    """Termina un programa abierto con APARTE y todo lo que haya abierto él."""
    with contextlib.suppress(OSError):
        if WINDOWS:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], stdout=NADA, stderr=NADA, stdin=NADA, **APARTE)
            p.kill()
        else:
            os.killpg(p.pid, signal.SIGKILL)


def abrir_web(url, casa):
    """Abre el navegador de siempre, con la carpeta personal de verdad."""
    if WINDOWS:
        antes = os.environ.get("USERPROFILE", "")
        cambiar_casa(casa)
        try:
            os.startfile(url)
        finally:
            cambiar_casa(antes)
    else:
        subprocess.Popen(["xdg-open", url], stdout=NADA, stderr=NADA, env={**os.environ, "HOME": casa}, **APARTE)


@contextlib.contextmanager
def despierto():
    """Mientras dure, la computadora no se suspende sola."""
    if WINDOWS:
        continuo, sistema = 0x80000000, 0x00000001
        ctypes.windll.kernel32.SetThreadExecutionState(continuo | sistema)
        try:
            yield
        finally:
            ctypes.windll.kernel32.SetThreadExecutionState(continuo)
        return
    vigia = None
    with contextlib.suppress(OSError):
        orden = ["systemd-inhibit", "--what=idle", "--who=Fabelira", "--why=Creando audios", "--mode=block", "cat"]
        vigia = subprocess.Popen(orden, stdin=subprocess.PIPE, stdout=NADA, stderr=NADA)
    try:
        yield
    finally:
        if vigia:
            vigia.stdin.close()
            vigia.wait()
