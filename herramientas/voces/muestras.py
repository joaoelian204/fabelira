"""en Colab: cada voz dice su frase en cada idioma, con el mismo motor que usan las aplicaciones: lo que se oye es lo que se obtiene.

Va en /content/fabelira junto a los archivos de motor/colab, frases.py, voces.json y las grabaciones voz-*.
python muestras.py [voces] [idiomas], separados por comas. Deja muestras.tar: {voz}-{idioma}.ogg para las aplicaciones, .webm y .m4a para la pagina.
"""

import json
import os
import shutil
import subprocess
import sys
import threading
import time

import trabajador
from frases import D
from trabajador import B

# igual que en src/trabajo/mod.rs
RITMO = {"Terror": (13, 0.7), "Drama": (13.5, 0.6), "Tráiler": (13.5, 0.6), "Redes": (16, 0.42)}
FORMATOS = {
    "ogg": ["-ar", "24000", "-c:a", "libvorbis", "-q:a", "2"],
    "webm": ["-c:a", "libopus", "-b:a", "40k"],
    "m4a": ["-ar", "44100", "-c:a", "aac", "-b:a", "64k"],
}


def en_disco(origen, destino):  # en vez de subirla a Drive
    shutil.copy(origen, destino)
    return {"id": destino, "md5Checksum": ""}


def grabar(ids, voces, idiomas):
    sale = B + "/muestras"
    os.makedirs(sale, exist_ok=True)
    fichas = {}
    for i in ids:
        ritmo, pausa = RITMO.get(voces[i]["estilo"], (15, 0.42))
        fichas[i] = {"ref": f"voz-{i}.wav", "texto": voces[i]["texto"], "ritmo": ritmo, "pausa": pausa}
    lista = [(f"{i}-{k}", i, k, t) for i in ids for k, t in D[i].items() if not idiomas or k in idiomas]
    encargo = {
        "num": int(time.time()),
        "voces": fichas,
        "partes": [{"archivo": n, "frases": [{"texto": t, "quien": i, "voz": i, "idioma": k}]} for n, i, k, t in lista],
        "subir": {f"{n}.wav": f"{sale}/{n}.wav" for n, *_ in lista},
    }
    with open(B + "/t.json", "w") as f:
        json.dump(encargo, f, ensure_ascii=False)
    os.replace(B + "/t.json", B + "/trabajo.json")
    while trabajador.E["fase"] not in ("hecho", "error"):
        time.sleep(2)
    if trabajador.E["fase"] == "error":
        sys.exit(trabajador.E["error"])
    for a in sorted(trabajador.E["archivos"], key=lambda a: a["fid"]):
        n = a["nombre"][:-4]
        for ext, como in FORMATOS.items():
            subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", a["id"], "-ac", "1", *como, f"{sale}/{n}.{ext}"], check=True)
        print("muestra", n, a["fid"], a["seg"], flush=True)
    subprocess.run(f"cd {sale} && tar cf ../muestras.tar *.ogg *.webm *.m4a", shell=True, check=True)


if __name__ == "__main__":
    with open(B + "/voces.json") as f:
        voces = {v["id"]: v for v in json.load(f)}
    trabajador.subir = en_disco
    threading.Thread(target=trabajador.main, daemon=True).start()
    grabar(sys.argv[1].split(",") if len(sys.argv) > 1 else list(voces), voces, sys.argv[2].split(",") if len(sys.argv) > 2 else None)
