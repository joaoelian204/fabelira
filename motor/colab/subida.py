"""Sube los audios a Drive por direcciones de un solo uso. Aquí nunca llega la sesión de Google."""

import hashlib
import time

import requests


def subir(ruta, u):
    """Sube un archivo a Drive por su direccion de un solo uso. Si se corta, sigue por donde iba. Comprueba que llego identico."""
    with open(ruta, "rb") as f:
        b = f.read()
    n = len(b)
    a = 0
    md5 = hashlib.md5(b).hexdigest()
    ult = ""
    for i in range(8):
        try:
            r = requests.put(u, data=b[a:], headers={"Content-Range": f"bytes {a}-{n - 1}/{n}"}, timeout=(15, 180))
            if r.status_code not in (200, 201, 308):
                ult = f"{r.status_code} {r.text[:150]}"
                if "storageQuotaExceeded" in r.text:
                    raise ValueError("LLENO")
                if r.status_code not in (408, 429, 500, 502, 503, 504):
                    raise ValueError("subida rechazada " + ult)
        except requests.RequestException as e:
            ult = type(e).__name__
            r = None
        if r is None or r.status_code not in (200, 201):
            time.sleep(1 + i)
            try:
                r = requests.put(u, headers={"Content-Range": f"bytes */{n}", "Content-Length": "0"}, timeout=20)
            except requests.RequestException:
                continue
        if r.status_code in (200, 201):
            d = r.json()
            if d.get("md5Checksum") != md5:
                raise ValueError("el archivo no llego igual")
            return d
        if r.status_code == 308:
            a = int(r.headers["Range"].split("-")[1]) + 1 if r.headers.get("Range") else 0
    raise OSError("no se pudo subir: " + ult)
