"""Baja modelos de Hugging Face por trozos en paralelo (unas 10 veces mas rapido que una sola conexion). Version fija y tamaño comprobado.
bajar.py destino repo@version [repo@version ...]     cada uno queda en destino/<nombre despues de =>, ej: voz=Qwen/X@abc"""

import json
import os
import sys
import threading
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import requests

T = 48 << 20
loc = threading.local()
WEB = "https://huggingface.co/"


def ses():
    if not hasattr(loc, "s"):
        loc.s = requests.Session()
    return loc.s


def trozo(x):
    url, ruta, a, b = x
    for i in range(6):
        try:
            with ses().get(url, headers={"Range": f"bytes={a}-{b}"}, stream=True, timeout=(10, 20)) as r:
                if r.status_code != 206:
                    raise OSError(f"respuesta {r.status_code}")
                p = a
                with open(ruta, "r+b") as f:
                    f.seek(a)
                    for c in r.iter_content(1 << 20):
                        f.write(c)
                        p += len(c)
                if p != b + 1:
                    raise OSError("trozo incompleto")
                return p - a
        except Exception:
            if i == 5:
                raise
            time.sleep(1 + 2 * i)


def main():
    dest = sys.argv[1]
    t0 = time.time()
    L = []
    fin = []
    for x in sys.argv[2:]:
        nom, repo = x.split("=")
        repo, ver = repo.split("@")
        for i in range(6):
            try:
                arch = json.load(urllib.request.urlopen(f"{WEB}api/models/{repo}/tree/{ver}?recursive=true", timeout=20))
                break
            except Exception:
                if i == 5:
                    raise
                time.sleep(1 + 2 * i)
        for a in arch:
            if a["type"] != "file" or a["path"].startswith(".") or a["path"].endswith(".md"):
                continue
            f = f"{dest}/{nom}/{a['path']}"
            n = a["size"]
            os.makedirs(os.path.dirname(f), exist_ok=True)
            if os.path.exists(f) and os.path.getsize(f) == n:
                continue
            with open(f + ".baja", "wb") as h:
                h.truncate(n)
            fin.append((f, n))
            L += [(f"{WEB}{repo}/resolve/{ver}/{a['path']}", f + ".baja", i, min(i + T, n) - 1) for i in range(0, n, T)]
    with ThreadPoolExecutor(16) as e:
        tot = sum(e.map(trozo, sorted(L, key=lambda x: x[2] - x[3])))
    for f, n in fin:
        assert os.path.getsize(f + ".baja") == n
        os.replace(f + ".baja", f)
    print(f"bajados {tot >> 20} MB en {time.time() - t0:.0f} s", flush=True)


main()
