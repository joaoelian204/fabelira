"""Ejecuta el puente contra un Colab y un Drive simulados: python simulacion.py <caso>. No usa internet ni ninguna cuenta."""

import json
import os
import sys
import tempfile
import threading
import time
import types
import zipfile

MOTOR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "motor")
caso = sys.argv[1]
tmp = tempfile.mkdtemp(prefix="fabelira-prueba-")
os.environ.update(FABELIRA_ESPERA="4", FABELIRA_SESION="prueba-" + caso, FABELIRA_DATOS=tmp)
sys.path.insert(0, MOTOR)
import drive  # noqa: E402
import eventos  # noqa: E402
import maquina  # noqa: E402
import servicio  # noqa: E402
import trabajos  # noqa: E402

cuenta = {"new": 0, "gen": 0, "stop": 0}
viva = False
traidas = False
estado = {}
sucesos = []
t0 = time.time()


def ev(e, **k):
    sucesos.append((e, k))


def cli(*a, **k):
    global viva, estado
    if a[0] == "new":
        cuenta["new"] += 1
        if caso == "sin_gpu" or (caso == "espera_gpu" and cuenta["new"] < 3):
            return 1, "quota exceeded"
        viva, estado = True, {"fase": "libre", "num": 0}
    return 0, ""


def apagar():
    global viva
    cuenta["stop"] += 1
    viva = False
    return True


def recibe(encargo):
    global estado
    cuenta["gen"] += 1
    num = encargo["num"]
    if caso == "falla_siempre" or (caso == "fallo_pasajero" and cuenta["gen"] == 1):
        estado = {"fase": "error", "num": num, "error": "RuntimeError: x"}
    elif caso == "cancelar":
        estado = {"fase": "generando", "num": num, "hecho": 0, "total": 9, "parte": 1, "partes": 1, "archivos": []}
    else:
        a = [{"nombre": "año.wav", "id": "F1", "md5": "bien"}]
        estado = {"fase": "hecho", "num": num, "hecho": 9, "total": 9, "parte": 1, "partes": 1, "archivos": a}


class Cliente:
    def upload(self, local, remoto):
        global traidas
        assert os.path.exists(local), local
        traidas |= remoto.endswith("ultimo.zip")
        if not viva:
            raise ConnectionError("no hay máquina")
        if remoto.endswith("trabajo.json"):
            with open(local) as f:
                recibe(json.load(f))

    def download(self, remoto, local):
        if not viva:
            raise ConnectionError("no hay máquina")
        if "preparado.mal" in remoto:
            raise FileNotFoundError
        if caso == "sin_internet" and time.time() - t0 < 9 and cuenta["gen"]:
            raise ConnectionError("sin red")
        if remoto.endswith("ultimo.zip"):
            if caso == "sin_frases":
                raise ConnectionError("no llegaron")
            with zipfile.ZipFile(local, "w") as z:
                z.writestr("frases.json", json.dumps({"frases": [{"parte": 0, "dice": "año", "quien": "x", "voz": "v", "tono": "normal"}]}))
                z.writestr("0000.wav", b"RIFF")
            return
        with open(local, "w") as f:
            json.dump(estado, f)


def remoto(paso, py, tiempos=()):
    if not viva:
        raise eventos.Fallo("COLAB", "muerta")
    if paso.startswith("vive"):
        return not (caso == "maquina_perdida" and cuenta["gen"] == 1 and cuenta["new"] == 1)
    return True


for m in (servicio, trabajos, maquina):
    m.ev = ev
maquina.cli, maquina.apagar, maquina.remoto = cli, apagar, remoto
maquina.cliente, maquina.con_sesion, maquina.hay_local = Cliente, lambda: True, lambda: viva
drive.proyecto = lambda q="": "" if caso == "sin_drive" else "proyecto"
drive.carpeta = lambda raiz, nombre: {"id": "D", "raiz": "R", "nombre": nombre}
drive.direcciones = lambda d, nombres, tipo="": {}
drive.lista = lambda q, campos="": [{"id": "F1", "md5Checksum": "mal" if caso == "archivo_roto" else "bien"}]

# la espera de 20 s entre intentos de conseguir máquina pasa en un instante
salto = 0
espera_real = eventos.cancelado.wait


def espera(t=None):
    global salto
    if t == 20:
        salto += 70
        return eventos.cancelado.is_set()
    return espera_real(t)


eventos.cancelado.wait = espera
real = time.monotonic
maquina.time = types.SimpleNamespace(time=time.time, sleep=time.sleep, monotonic=lambda: real() + salto)


def trabajo(n, **mas):
    ruta = os.path.join(tmp, f"{n}.json")
    with open(ruta, "w") as f:
        json.dump({"refs": {"v": os.devnull}, "nombre": "x", "voces": {}, "partes": [], **mas}, f)
    return ruta


otra_vez = {
    "carpeta": {"id": "D", "raiz": "R", "nombre": "x"},
    "partes": [{"archivo": "01"}],
    "repetir": {"n": 0, "parte": 0},
    "subtitulos": "normales",
}
primero = trabajo(1, **(otra_vez if caso == "repetir_otro_dia" else {}))
segundo = trabajo(2, **(otra_vez if caso == "repetir" else {}))
if caso == "repetir_otro_dia":
    os.makedirs(trabajos.ULTIMO)
    open(trabajos.ULTIMO + "/ultimo.zip", "w").close()
r, w = os.pipe()
sys.stdin = os.fdopen(r)
entrada = os.fdopen(w, "w")


def ordena(t):
    entrada.write(t + "\n")
    entrada.flush()


def lista():
    while not any(e == "maquina" for e, _ in sucesos):
        time.sleep(0.1)


def usuario():
    if caso in ("dos_seguidos", "maquina_perdida", "repetir"):
        lista()
        ordena("generar " + segundo)
    elif caso == "preparar":
        ordena("generar " + primero)
    elif caso == "cancelar":
        time.sleep(3)
        ordena("cancelar")
    elif caso == "ventana_cerrada":
        lista()
        entrada.close()


threading.Thread(target=usuario, daemon=True).start()
servicio.main(["servir", "preparar" if caso == "preparar" else primero])
nombres = [e if e != "error" else "error:" + k["cod"] for e, k in sucesos if e not in ("avance", "fase", "red")]
print(json.dumps({**cuenta, "encendida": viva, "traidas": traidas, "sucesos": nombres, "guion_borrado": not os.path.exists(primero)}))
sys.stdout.flush()
os._exit(0)
