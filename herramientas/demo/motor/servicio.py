"""Motor simulado para ver y diseñar la interfaz sin cuenta, sin internet y sin gastar Colab.

FABELIRA_PROGRAMA=herramientas/demo FABELIRA_DATOS=/tmp/fabelira-demo cargo run
DEMO_VELOCIDAD=0.5 va el doble de rápido; DEMO_FALLA=SIN_GPU termina con ese fallo;
DEMO_SIN_CUENTA=1 empieza sin sesión iniciada.
"""

import json
import os
import sys
import time

LENTO = float(os.environ.get("DEMO_VELOCIDAD", "1"))
CARPETAS = "https://drive.google.com/drive/folders/"


def ev(ev, **k):
    print(json.dumps({"ev": ev, **k}), flush=True)


def encender():
    for fase, seg in (("maquina", 4), ("instalando", 5), ("modelos", 6), ("cargando", 6)):
        ev("fase", fase=fase)
        time.sleep(seg * LENTO)


def trabajo(ruta):
    with open(ruta) as f:
        j = json.load(f)
    datos = os.path.join(os.environ["FABELIRA_DATOS"], "ultimo")
    r = j.get("repetir")
    n = 1 if r else len(j["partes"])
    for i in range(n + 1):
        ev("avance", fase="generando", hecho=i * 100, total=n * 100, parte=min(i + 1, n), partes=n)
        time.sleep(2 * LENTO)
    ev("fase", fase="guardando")
    time.sleep(3 * LENTO)
    if os.environ.get("DEMO_FALLA"):
        ev("error", cod=os.environ["DEMO_FALLA"], apagada=True)
        sys.exit()
    archivos = [{"nombre": p["archivo"] + ".wav", "seg": 9, "fid": 1} for p in j["partes"]] + [{"nombre": "00", "fid": 1}] * (
        "completo" in j
    )
    carpeta = j.get("carpeta") or {"id": "D", "raiz": "R", "nombre": j["nombre"]}
    ev("listo", carpeta=carpeta["nombre"], enlace=CARPETAS + "ejemplo", raiz=CARPETAS + "raiz", archivos=archivos, repetida=bool(r))
    if r:
        with open(datos + "/ultimo.json") as f:
            frases = json.load(f)["frases"]
        frases[r["n"]].update(dice=r["texto"], tono=r["tono"], fid=1)
    else:
        frases = [
            {"parte": i, "dice": x["texto"], "quien": x["quien"], "voz": x["voz"], "tono": x["tono"] or "normal", "fid": 1}
            for i, p in enumerate(j["partes"])
            for x in p["frases"]
        ]
    os.makedirs(datos, exist_ok=True)
    encargo = {k: j.get(k) for k in ("voces", "partes", "completo", "subtitulos")}
    with open(datos + "/ultimo.json", "w") as f:
        json.dump({"carpeta": carpeta, "encargo": encargo, "frases": frases}, f)
    ev("frases")


if sys.argv[1] == "estado":
    time.sleep(0.3)
    dentro = not os.environ.get("DEMO_SIN_CUENTA")
    ev("estado", conectado=dentro, correo="tu.cuenta@gmail.com" if dentro else "", drive=dentro)
elif sys.argv[1] == "servir":
    encender()
    if sys.argv[2] != "preparar":
        trabajo(sys.argv[2])
    ev("maquina", lista=True)
    for linea in sys.stdin:
        if not linea.startswith("generar "):
            break
        trabajo(linea[8:].strip())
        ev("maquina", lista=True)
    ev("maquina", lista=False, apagada=True)
