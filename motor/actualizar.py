"""Versiones nuevas, publicadas en GitHub Releases. No manda ningún dato: solo pregunta cuál es la última.

actualizar.py buscar <dueño/proyecto> <versión actual>
actualizar.py instalar <dueño/proyecto> <versión actual> <programa>   (si se cierra la entrada, se cancela)
actualizar.py abrir | poner <programa>

Lo que hay no se toca hasta que lo nuevo está completo y su huella coincide. En Linux se cambia el AppImage al momento, si arranca
bien. En Windows se guarda el instalador, que actúa al cerrar la ventana: «abrir» la vuelve a abrir después y «poner» no."""

import hashlib
import os
import re
import shutil
import subprocess
import sys
import threading
import time

import equipo
import requests
from eventos import Fallo, anotar, ev

API = os.environ.get("FABELIRA_GITHUB_API", "https://api.github.com")  # se cambian solo en las pruebas
WEB = os.environ.get("FABELIRA_GITHUB_WEB", "https://github.com")
ARCHIVO = "Fabelira-x86_64.exe" if equipo.WINDOWS else "Fabelira-x86_64.AppImage"
ESPERA = os.path.join(os.environ.get("FABELIRA_DATOS") or equipo.carpeta_datos(), "version-nueva")  # solo en Windows
CALLADO = ("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS")
DEL_PAQUETE = ("APPIMAGE", "APPDIR", "ARGV0", "OWD")
TOPE = 1_000_000_000


def numeros(v):
    """v1.2.10 -> (1, 2, 10). None si no es una versión normal."""
    if not re.fullmatch(r"v?\d+(\.\d+){1,3}", v or ""):
        return None
    n = [int(x) for x in v.lstrip("v").split(".")]
    return tuple(n + [0] * (4 - len(n)))


def ultima(repo, actual):
    """La última versión publicada, si es más nueva que esta y trae el paquete y su huella."""
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo):
        return None
    r = requests.get(f"{API}/repos/{repo}/releases/latest", headers={"Accept": "application/vnd.github+json"}, timeout=20)
    if r.status_code == 404:  # todavía no hay ninguna publicada
        return None
    r.raise_for_status()
    j = r.json()
    nueva, esta = numeros(j.get("tag_name")), numeros(actual)
    if not nueva or not esta or nueva <= esta:
        return None
    a = {x["name"]: x for x in j.get("assets", [])}
    if ARCHIVO not in a or ARCHIVO + ".sha256" not in a:
        return None
    base = f"{WEB}/{repo}/releases/download/"
    urls = [a[n]["browser_download_url"] for n in (ARCHIVO, ARCHIVO + ".sha256")]
    if not all(u.startswith(base) for u in urls):
        return None
    return {
        "version": j["tag_name"].lstrip("v"),
        "bytes": int(a[ARCHIVO]["size"]),
        "url": urls[0],
        "huella": urls[1],
        "novedades": novedades(j.get("body")),
    }


def novedades(notas):
    """Los puntos de las notas, sin sus marcas. Son los mismos que lee Android (android/publicar.sh)."""
    return [re.sub(r"[*`]", "", x[2:]).strip()[:400] for x in (notas or "").splitlines() if x.startswith("- ")][:8]


def entorno_limpio():
    return {k: v for k, v in os.environ.items() if k not in DEL_PAQUETE}


def arranca(ruta, version):
    try:
        r = subprocess.run([ruta, "--version"], capture_output=True, text=True, timeout=40, env=entorno_limpio(), stdin=subprocess.DEVNULL)
        return r.returncode == 0 and r.stdout.split() == ["Fabelira", version]
    except (OSError, subprocess.TimeoutExpired):
        return False


cancelada = threading.Event()
abierto = []  # Windows no deja borrar un archivo a medias sin cerrarlo antes


def descargar(u, destino):
    """Baja el archivo a `destino` comprobando tamaño y huella."""
    r = requests.get(u["huella"], timeout=20)
    r.raise_for_status()
    esperada = re.match(r"([0-9a-f]{64})\b", r.text.strip())
    if not esperada:
        raise Fallo("DANADA", "huella ilegible")
    h, n, visto = hashlib.sha256(), 0, 0.0
    with requests.get(u["url"], stream=True, timeout=30) as r, open(destino, "wb") as f:
        abierto.append(f)
        r.raise_for_status()
        for trozo in r.iter_content(1 << 18):
            f.write(trozo)
            h.update(trozo)
            n += len(trozo)
            if n > u["bytes"]:
                break
            if time.monotonic() - visto > 0.2:
                visto = time.monotonic()
                ev("bajando", hecho=n, total=u["bytes"])
        f.flush()
        os.fsync(f.fileno())
    if n < u["bytes"]:
        raise Fallo("RED", f"{n} de {u['bytes']}")
    if n != u["bytes"] or h.hexdigest() != esperada[1]:
        raise Fallo("DANADA", "la huella no coincide")


def instalar(repo, actual, ruta):
    ruta = os.path.join(ESPERA, ARCHIVO) if equipo.WINDOWS else os.path.realpath(ruta)
    carpeta = os.path.dirname(ruta)
    nuevo = os.path.join(carpeta, f".{os.path.basename(ruta)}.nueva")
    if equipo.WINDOWS:
        os.makedirs(carpeta, exist_ok=True)

    def vigilar():
        sys.stdin.read()  # la ventana canceló o se cerró
        cancelada.set()
        try:
            for f in abierto:
                f.close()
            os.remove(nuevo)
        except OSError:
            pass
        os._exit(3)

    threading.Thread(target=vigilar, daemon=True).start()
    try:
        if not (equipo.WINDOWS or os.path.isfile(ruta)) or not os.access(carpeta, os.W_OK):
            raise Fallo("PERMISO", carpeta)
        u = ultima(repo, actual)
        if u is None:
            raise Fallo("NADA")
        if u["bytes"] > TOPE:
            raise Fallo("DANADA", "tamaño imposible")
        if shutil.disk_usage(carpeta).free < u["bytes"] * 1.2:
            raise Fallo("ESPACIO")
        descargar(u, nuevo)
        ev("comprobando")
        if not equipo.WINDOWS:
            os.chmod(nuevo, os.stat(ruta).st_mode | 0o111)
            if not arranca(nuevo, u["version"]):
                raise Fallo("NO_ARRANCA", u["version"])
        os.replace(nuevo, ruta)  # de una vez: o queda la vieja entera, o la nueva entera
        ev("instalada", version=u["version"])
    except Exception as e:
        if cancelada.is_set():
            threading.Event().wait()  # ya está terminando por su cuenta
        if isinstance(e, Fallo):
            cod, det = e.cod, e.det
        elif isinstance(e, requests.RequestException):
            cod, det = "RED", type(e).__name__
        else:
            cod, det = ("ESPACIO" if getattr(e, "errno", 0) == 28 else "PERMISO" if isinstance(e, OSError) else "OTRO"), repr(e)[:200]
        anotar(f"{cod} {det}")
        try:
            os.remove(nuevo)
        except OSError:
            pass
        ev("error", cod=cod)


def main(args):
    if args[0] == "buscar":
        if equipo.WINDOWS:
            shutil.rmtree(ESPERA, ignore_errors=True)  # el instalador de la vez anterior
        try:
            u = ultima(args[1], args[2])
        except (requests.RequestException, ValueError, KeyError) as e:  # sin internet no se molesta a nadie
            anotar(type(e).__name__)
            return
        if u:
            ev("version", version=u["version"], bytes=u["bytes"], novedades=u["novedades"])
    elif args[0] == "instalar":
        instalar(*args[1:4])
    elif args[0] in ("abrir", "poner"):
        orden = [args[1]]
        if equipo.WINDOWS:
            orden = [os.path.join(ESPERA, ARCHIVO), *CALLADO, *(["/ABRIR=1"] if args[0] == "abrir" else [])]
        nada = subprocess.DEVNULL
        subprocess.Popen(orden, stdin=nada, stdout=nada, stderr=nada, env=entorno_limpio(), cwd=os.path.abspath(os.sep), **equipo.APARTE)


if __name__ == "__main__":
    main(sys.argv[1:])
