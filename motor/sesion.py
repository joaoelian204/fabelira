"""La cuenta de Google. La sesión vive solo en la cartera de contraseñas del sistema: se inicia una vez y no se copia a ningún otro sitio."""

import json
import time

from eventos import Fallo

_c = None


def sesion():
    """La sesion guardada, renovada si hace falta. None = hay que iniciar sesion (nunca por falta de internet)."""
    global _c
    import llavero
    from google.auth.exceptions import RefreshError
    from google.auth.transport.requests import Request
    from google.oauth2.credentials import Credentials

    if _c is None:
        try:
            t = llavero.leer()
        except Exception as e:
            raise Fallo("LLAVERO", type(e).__name__)
        if not t:
            return None
        _c = Credentials.from_authorized_user_info(json.loads(t))
    if not _c.valid:
        try:
            _c.refresh(Request())
            llavero.guardar(_c.to_json())
        except RefreshError as e:
            if "invalid_grant" in str(e) or "invalid_client" in str(e):
                _c = None
                return None  # Google la dio de baja de verdad
            raise Fallo("RED", str(e)[:150])
    return _c


def web(m, u, proyecto=None, ok=(200,), **k):
    import requests

    for i in range(5):
        c = sesion()
        if c is None:
            raise Fallo("SIN_SESION")
        h = {"Authorization": "Bearer " + c.token, **k.get("headers", {})}
        if proyecto:
            h["x-goog-user-project"] = proyecto
        try:
            r = requests.request(m, u, timeout=25, **{**k, "headers": h})
        except (requests.ConnectionError, requests.Timeout) as e:
            if i == 4:
                raise Fallo("RED", type(e).__name__)
            time.sleep(1 + 2 * i)
            continue
        if r.status_code in ok:
            return r
        if (r.status_code in (429, 500, 502, 503, 504) or "ateLimitExceeded" in r.text) and i < 4:
            time.sleep(1 + 2 * i)
            continue
        raise Fallo("LLENO" if "storageQuotaExceeded" in r.text else "DRIVE", f"{r.status_code} {r.text[:250]}")


def correo():
    try:
        return web("GET", "https://openidconnect.googleapis.com/v1/userinfo").json().get("email", "")
    except Fallo as e:
        if e.cod == "SIN_SESION":
            raise
        return ""


def olvidar():
    """Cierra la sesión en este equipo: avisa a Google, y borra la sesión y los datos de la cuenta guardados."""
    import os
    import shutil

    import llavero
    import requests
    from entorno import CASA_COLAB, DATOS

    global _c
    try:
        t = json.loads(llavero.leer() or "{}")
        requests.post("https://oauth2.googleapis.com/revoke", data={"token": t.get("refresh_token") or t.get("token") or ""}, timeout=10)
    except Exception:
        pass
    llavero.borrar()
    _c = None
    shutil.rmtree(CASA_COLAB, ignore_errors=True)
    try:
        os.remove(DATOS + "/cuentas.json")
    except OSError:
        pass
