"""La máquina de Google Colab: encenderla, prepararla, preguntarle cómo va y apagarla. Usa la herramienta oficial google-colab-cli."""

import base64
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time

import equipo
import sesion
from entorno import AQUI, limpiar_rastros, preparar_casa
from entorno import REMOTO as R
from entorno import SESION as SES
from eventos import Cancelado, Fallo, anotar, cancelado, ev

COLAB = [sys.executable, "-X", "utf8", "-B", "-c", f"import sys; sys.path.insert(0, {AQUI!r}); import llavero; llavero.colab()"]
PARTES = (
    "audio.py",
    "bajar.py",
    "director.py",
    "identidad.py",
    "idiomas.py",
    "montaje.py",
    "preparar.sh",
    "subida.py",
    "subtitulos.py",
    "texto.py",
    "trabajador.py",
)


def cli(*a, stdin="", t=90, corta=True):
    """Ejecuta un comando de colab. Sin terminal propia, para que nunca se quede esperando a que alguien escriba."""
    p = subprocess.Popen(
        [*COLAB, *a],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
        **equipo.APARTE,
        env={**os.environ, "PYTHONUNBUFFERED": "1", "COLUMNS": "400"},
    )
    sal = []

    def lee():
        for l in p.stdout:
            sal.append(l)

    h = threading.Thread(target=lee, daemon=True)
    h.start()
    fin = time.time() + t
    try:
        if stdin is not None:
            try:
                p.stdin.write(stdin)
                p.stdin.close()
            except OSError:
                pass
        while p.poll() is None:
            if corta and cancelado.is_set():
                raise Cancelado
            if time.time() > fin:
                raise Fallo("LENTO", a[0])
            time.sleep(0.1)
    finally:
        if p.poll() is None:
            equipo.matar(p)
            p.wait()
    h.join(3)
    return p.returncode, "".join(sal)


def remoto(paso, py, tiempos=(25, 40, 60)):
    """Ejecuta en la maquina la funcion _f() de `py`. A veces Colab no contesta a la primera: se repite, y como el resultado
    queda apuntado alla, repetir un paso que si se hizo no lo hace dos veces."""
    guion = f"""
import os, json, base64, fcntl
def _g():
    os.makedirs("/content/fabelira", exist_ok=True); m = "/content/fabelira/.paso_{paso}"
    with open(m + ".c", "w") as c:
        fcntl.flock(c, fcntl.LOCK_EX)
        if not os.path.exists(m):
            d = {{}}; exec({py!r}, d); r = d["_f"]()
            with open(m + ".t", "w") as f: json.dump(r, f)
            os.replace(m + ".t", m)
        return open(m).read()
print("@@" + base64.b64encode(_g().encode()).decode() + "@@")
"""
    ult = None
    for i, t in enumerate(tiempos):
        try:
            rc, s = cli("exec", "-s", SES, "--timeout", str(t), stdin=guion, t=t + 5)
            m = re.search(r"@@(.*?)@@", s, re.S)
            if m:
                return json.loads(base64.b64decode(m[1]))
            ult = Fallo("COLAB", re.sub(r"\x1b\[[0-9;]*m", "", s)[-300:])
        except Fallo as e:
            ult = e
        anotar(f"paso {paso}, intento {i + 1}: {ult.cod} {ult.det}")
        if cancelado.wait(1):
            raise Cancelado
    raise ult


def reintenta(f, n=3):
    for i in range(n):
        try:
            return f()
        except (Cancelado, KeyboardInterrupt):
            raise
        except Exception:
            if i == n - 1:
                raise
            if cancelado.wait(2 + 3 * i):
                raise Cancelado


def cliente():
    from colab_cli.common import State
    from colab_cli.contents import ContentsClient

    s = State().get_session(SES, ignore_missing_session=True)
    if s is None:
        raise Fallo("MAQUINA_PERDIDA")
    return ContentsClient(s)


def con_sesion():
    return sesion.sesion() is not None


def apagar():
    """Apaga la maquina. Se insiste: dejarla encendida gasta."""
    for i in range(4):
        try:
            rc, s = cli("stop", "-s", SES, t=40, corta=False)
            if not rc or "not found" in s.lower() or "does not exist" in s.lower() or "no session" in s.lower():
                limpiar_rastros()
                return True
        except Exception:
            pass
        time.sleep(1 + 2 * i)
    return False


def hay_local():
    from colab_cli.common import State

    return State().store.get(SES) is not None


LANZAR = """
import subprocess
def _f():
    subprocess.Popen(%s, shell=True, executable="/bin/bash", start_new_session=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); return True
"""
PREPARAR = "cd /content/fabelira; bash preparar.sh > preparar.log 2>&1"
VIVE = """
import subprocess
def _f(): return subprocess.run(["pgrep", "-f", "trabajador.py"], stdout=subprocess.DEVNULL).returncode == 0
"""


def encender():
    if not con_sesion():
        raise Fallo("SIN_SESION")
    ev("fase", fase="maquina")
    preparar_casa()
    if hay_local():
        apagar()
    fin = time.monotonic() + 300
    n = 1
    while True:
        rc, s = cli("new", "-s", SES, "--gpu", "T4", t=150, corta=False)  # sin cortarlo a medias: dejaria una maquina encendida sin dueño
        if cancelado.is_set():
            raise Cancelado
        if not rc:
            break
        b = s.lower()
        lleno = any(x in b for x in ("refused", "quota", "rejected", "unavailable", "timed out", "limit"))
        if not lleno:
            raise Fallo("COLAB", s[-300:])
        anotar(f"sin maquina, intento {n}: {s.strip()[:160]}")
        if time.monotonic() > fin:
            raise Fallo("SIN_GPU", s[-300:])
        n += 1
        ev("espera", intento=n)  # suele ser cosa de un rato: se sigue buscando
        if cancelado.wait(20):
            raise Cancelado
    ev("fase", fase="instalando")
    remoto("inicio", "def _f(): return True")
    c = reintenta(cliente)
    for n in PARTES:
        reintenta(lambda: c.upload(f"{AQUI}/colab/{n}", R + n))
    remoto("preparar", LANZAR % json.dumps(PREPARAR))
    ev("fase", fase="modelos")


def seguir(num, tope_quieto=480):
    """Mira como va la maquina hasta que termine el trabajo `num` (0 = solo que quede lista para trabajar)."""
    ult = None
    mal = 0
    cambio = time.monotonic()
    n = 0
    c = reintenta(cliente)
    tmp = tempfile.mkdtemp(prefix="fabelira-")
    t = tmp + "/e"
    try:
        while True:
            if cancelado.wait(1.2):
                raise Cancelado
            n += 1
            try:
                if mal or n % 40 == 0:
                    c = cliente()
                try:
                    c.download(R + "estado.json", t)
                    E = json.load(open(t))
                except FileNotFoundError:
                    E = {}
                if n % 4 == 0 and E.get("fase", "cargando") == "cargando":
                    try:
                        c.download(R + "preparado.mal", t)
                        raise Fallo("INSTALAR")
                    except FileNotFoundError:
                        pass
                if mal:
                    ev("red", bien=True)
                mal = 0
            except (Fallo, Cancelado):
                raise
            except Exception as e:  # sin internet, o Colab tarda: el trabajo sigue alla, se vuelve a preguntar
                if not mal:
                    mal = time.monotonic()
                elif time.monotonic() - mal > 6:
                    ev("red", bien=False)
                if time.monotonic() - mal > 600:
                    raise Fallo("RED", type(e).__name__)
                continue
            k = json.dumps(E)
            if k != ult:
                ult = k
                cambio = time.monotonic()
            elif time.monotonic() - cambio > tope_quieto:
                raise Fallo("PARADO")
            f = E.get("fase")
            if f == "error" and E.get("num", 0) in (0, num):
                raise Fallo(next((x for x in ("SIN_TEXTO", "SIN_GPU", "LLENO") if x in E["error"]), "GENERAR"), E["error"])
            if f == "cargando":
                ev("fase", fase="cargando")
            if not num:
                if f == "libre":
                    return E
            elif E.get("num") == num:
                ev("avance", **{x: E[x] for x in ("fase", "hecho", "total", "parte", "partes")})
                if f == "hecho":
                    return E
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
