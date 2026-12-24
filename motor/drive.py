"""Google Drive por su API oficial. Solo puede ver lo que esta aplicación creó, no el resto del Drive."""

import json
import os
from concurrent.futures import ThreadPoolExecutor

from entorno import DATOS
from eventos import Fallo
from sesion import correo, web

API = "https://www.googleapis.com/drive/v3/"
SUBE = "https://www.googleapis.com/upload/drive/v3/files"
CARPETA = "application/vnd.google-apps.folder"
_p = None


def _sirve(p):
    try:
        web("GET", API + "about?fields=user(emailAddress)", p)
        return True
    except Fallo as e:
        if e.cod in ("RED", "SIN_SESION", "LLAVERO"):
            raise
        return False


def proyecto(quien=""):
    """Google cuenta el uso de Drive a un proyecto de la propia cuenta: busca uno que ya lo tenga activado. "" si no hay ninguno."""
    global _p
    if _p:
        return _p
    f = DATOS + "/cuentas.json"
    quien = quien or correo()
    try:
        with open(f) as h:
            G = json.load(h)
    except (OSError, ValueError):
        G = {}
    if G.get(quien) and _sirve(G[quien]):
        _p = G[quien]
        return _p
    L = (
        web("GET", "https://cloudresourcemanager.googleapis.com/v1/projects?filter=lifecycleState:ACTIVE&pageSize=200")
        .json()
        .get("projects", [])
    )
    ids = sorted(x["projectId"] for x in L)
    with ThreadPoolExecutor(8) as e:
        bien = [i for i, s in zip(ids, e.map(_sirve, ids)) if s]
    if not bien:
        return ""
    _p = G[quien] = bien[0]
    with open(f + ".t", "w") as h:
        json.dump(G, h)
    os.replace(f + ".t", f)
    return _p


def drive(m, ruta, **k):
    p = proyecto()
    if not p:
        raise Fallo("SIN_DRIVE")
    return web(m, ruta if ruta.startswith("https") else API + ruta, p, **k)


def lista(q, campos="id,name,size,md5Checksum"):
    sal = []
    t = None
    while True:
        r = drive(
            "GET", "files", params={"q": q, "fields": f"nextPageToken,files({campos})", "pageSize": 1000, **({"pageToken": t} if t else {})}
        ).json()
        sal += r["files"]
        t = r.get("nextPageToken")
        if not t:
            return sal


def crea_carpeta(nombre, padre):
    return drive("POST", "files", params={"fields": "id"}, json={"name": nombre, "mimeType": CARPETA, "parents": [padre]}).json()["id"]


def carpeta(raiz, nombre):
    """La carpeta del proyecto, siempre nueva: si el nombre ya se uso, le pone (2), (3)..."""
    r = lista(f"name = {_q(raiz)} and mimeType = '{CARPETA}' and 'root' in parents and trashed = false")
    r = r[0]["id"] if r else crea_carpeta(raiz, "root")
    hay = {x["name"] for x in lista(f"'{r}' in parents and mimeType = '{CARPETA}' and trashed = false")}
    n = nombre
    i = 2
    while n in hay:
        n = f"{nombre} ({i})"
        i += 1
    return {"raiz": r, "id": crea_carpeta(n, r), "nombre": n}


def _q(s):
    return "'" + s.replace("\\", "\\\\").replace("'", "\\'") + "'"


def direcciones(d, nombres, tipo="audio/x-wav"):
    """Una direccion de subida por archivo. Si el archivo ya estaba (un reintento), lo reemplaza en vez de duplicarlo."""
    ya = {x["name"]: x["id"] for x in lista(f"'{d}' in parents and trashed = false")}

    def una(n):
        k = {"params": {"uploadType": "resumable", "fields": "id,name,size,md5Checksum"}, "headers": {"X-Upload-Content-Type": tipo}}
        r = (
            drive("PATCH", f"{SUBE}/{ya[n]}", json={}, **k)
            if n in ya
            else drive("POST", SUBE, json={"name": n, "parents": [d], "mimeType": tipo}, **k)
        )
        return n, r.headers["Location"]

    with ThreadPoolExecutor(8) as e:
        return dict(e.map(una, nombres))


def subir_texto(d, nombre, texto):
    import requests

    u = direcciones(d, [nombre], "text/plain")[nombre]
    r = requests.put(u, data=texto.encode(), timeout=30)
    r.raise_for_status()
