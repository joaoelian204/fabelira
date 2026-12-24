"""Los trabajos: manda un guion a la máquina, comprueba en Drive que todo llegó y reutiliza la máquina para el siguiente."""

import json
import os
import queue
import shutil
import tempfile
import time
import zipfile

import drive
import equipo
import maquina
from entorno import DATOS, ESPERA, RAIZ, SESION
from entorno import REMOTO as R
from eventos import Fallo, anotar, cancelado, ev, trabajos
from maquina import VIVE, reintenta

CERROJO = os.path.join(os.environ.get("XDG_RUNTIME_DIR") or tempfile.gettempdir(), SESION + ".lock")
ULTIMO = os.path.join(DATOS, "ultimo")  # las frases del último guion: para escucharlas y poder repetir una sola
usos = 0  # cada paso remoto se apunta con su número, para poder repetirlo en la misma máquina
en_maquina = ""  # de qué carpeta son las frases que recuerda la máquina encendida


def nombres(J):
    """Los archivos que van a salir de un encargo."""
    if "repetir" in J:
        partes = J["partes"][J["repetir"]["parte"]]["archivo"]
        L = [partes]
    else:
        L = [p["archivo"] for p in J["partes"]]
    L += [J["completo"]] if J.get("completo") else []
    return [n + ".wav" for n in L], [n + ".srt" for n in L] if J.get("subtitulos") else []


def guardar_ultimo(carp, J):
    """Trae las frases sueltas a esta computadora. Si no se puede, solo se pierde el poder repetir una: los audios ya están en Drive."""
    nuevo = ULTIMO + ".nuevo"
    try:
        shutil.rmtree(nuevo, ignore_errors=True)
        os.makedirs(nuevo)
        reintenta(lambda: maquina.cliente().download(R + "ultimo.zip", nuevo + "/ultimo.zip"))
        with zipfile.ZipFile(nuevo + "/ultimo.zip") as z:
            U = json.loads(z.read("frases.json"))
            for i in range(len(U["frases"])):
                with open(f"{nuevo}/{i:04}.wav", "wb") as f:
                    f.write(z.read(f"{i:04}.wav"))
        frases = [{k: f.get(k) for k in ("parte", "dice", "quien", "voz", "tono", "fid")} for f in U["frases"]]
        guardar = {"carpeta": carp, "encargo": {k: J.get(k) for k in ("voces", "partes", "completo", "subtitulos")}, "frases": frases}
        with open(nuevo + "/ultimo.json", "w", encoding="utf-8") as f:
            json.dump(guardar, f, ensure_ascii=False)
        shutil.rmtree(ULTIMO, ignore_errors=True)
        os.replace(nuevo, ULTIMO)
        ev("frases")
    except Exception as e:
        anotar(f"no se pudieron traer las frases: {e!r}")
        shutil.rmtree(nuevo, ignore_errors=True)


def trabajar(J, refs, carp):
    global usos, en_maquina
    usos += 1
    num = J["num"] = usos
    c = reintenta(maquina.cliente)
    audios, textos = nombres(J)
    J["subir"] = drive.direcciones(carp["id"], audios)
    if textos:
        J["subir"].update(drive.direcciones(carp["id"], textos, "application/x-subrip"))
    J["traido"] = "repetir" in J and en_maquina != carp["id"]
    tmp = tempfile.mkdtemp(prefix="voces-")
    t = tmp + "/t.json"
    try:
        with open(t, "w") as f:
            json.dump(J, f, ensure_ascii=False)
        if J["traido"]:
            reintenta(lambda: c.upload(ULTIMO + "/ultimo.zip", R + "ultimo.zip"))
        for n, p in refs.items():
            reintenta(lambda: c.upload(p, R + n))
        en_maquina = ""
        reintenta(lambda: c.upload(t, R + "trabajo.json"))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    E = maquina.seguir(num)
    ev("fase", fase="guardando")
    en_maquina = carp["id"]
    if J.get("texto"):
        drive.subir_texto(carp["id"], "Guion.txt", J["texto"])
    hay = {
        x["id"]: x for x in drive.lista(f"'{carp['id']}' in parents and trashed = false")
    }  # lo que Drive dice que tiene, no lo que creemos
    faltan = [a["nombre"] for a in E["archivos"] if hay.get(a["id"], {}).get("md5Checksum") != a["md5"]]
    if faltan:
        raise Fallo("GUARDAR", ", ".join(faltan)[:200])
    u = "https://drive.google.com/drive/folders/"
    return {"carpeta": carp["nombre"], "enlace": u + carp["id"], "raiz": u + carp["raiz"], "archivos": E["archivos"]}


def generar(ruta, encendida):
    """Hace un trabajo. Si falla algo que no es culpa del usuario, empieza otra vez con una maquina nueva antes de quejarse."""
    global usos, en_maquina
    with open(ruta, encoding="utf-8") as f:
        J = json.load(f)
    os.remove(ruta)  # el guion no se queda guardado en otro archivo
    refs = J.pop("refs")
    nombre = J.pop("nombre", "")
    carp = J.pop("carpeta", None)  # al repetir una frase, la carpeta es la que ya existe
    with equipo.despierto():
        for vez in range(3):
            try:
                if not maquina.con_sesion():
                    raise Fallo("SIN_SESION")
                if not drive.proyecto():
                    raise Fallo("SIN_DRIVE")  # antes de encender nada
                if encendida:
                    try:
                        ok = maquina.remoto(f"vive{time.time_ns()}", VIVE, (15, 20))
                    except Fallo:
                        ok = False
                    if not ok:
                        encendida = False
                        ev("de-nuevo")
                if not encendida:
                    usos = 0
                    en_maquina = ""
                    maquina.encender()
                    encendida = True
                carp = carp or drive.carpeta(RAIZ, nombre)
                ev("listo", repetida="repetir" in J, **trabajar(J, refs, carp))
                guardar_ultimo(carp, J)
                return
            except (Fallo, OSError) as e:
                if (
                    isinstance(e, Fallo)
                    and e.cod in ("SIN_DRIVE", "LLENO", "SIN_SESION", "LLAVERO", "SIN_GPU", "SIN_TEXTO", "RED")
                    or vez == 2
                ):
                    raise e
                anotar(f"intento {vez + 1}: {e!r} {getattr(e, 'det', '')}")
                maquina.apagar()
                encendida = False
                ev("de-nuevo")


def servir(primero):
    # una sola a la vez: si la anterior todavia esta apagando su maquina, se la espera
    cerrojo = open(CERROJO, "w")
    equipo.cerrar(cerrojo, esperar=True)
    if primero == "preparar":
        maquina.encender()
        maquina.seguir(0)
    else:
        generar(primero, False)
    while True:
        ev("maquina", lista=True)
        fin = time.monotonic() + ESPERA
        mirar = time.monotonic() + 90
        ruta = None
        while ruta is None:
            if cancelado.is_set():
                return
            if time.monotonic() > fin and trabajos.empty():
                return
            if time.monotonic() > mirar:  # sigue viva? asi Colab tampoco la da por abandonada
                mirar = time.monotonic() + 90
                try:
                    if not maquina.remoto(f"vive{time.time_ns()}", VIVE, (15, 20)) and trabajos.empty():
                        return
                except Fallo:
                    if trabajos.empty():
                        return
            try:
                ruta = trabajos.get(timeout=0.3)
            except queue.Empty:
                pass
        generar(ruta, True)
