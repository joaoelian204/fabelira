"""Se ejecuta en la máquina de Colab, solo para el móvil. Es el mismo trabajador del escritorio con dos cambios:
- lo que escucha los audios se carga a la vez que la voz y no después: la máquina queda lista unos 15 segundos antes;
- los audios dejan aire al empezar y al acabar, y sus pausas no son silencio absoluto. Los audífonos Bluetooth se duermen en el
  silencio y se comen la primera sílaba de lo que sigue."""

import os
import runpy
import threading
import time

import faster_whisper
import montaje
import numpy as np

B = "/content/fabelira"
De_verdad = faster_whisper.WhisperModel
sale = {}


def carga():
    while not os.path.exists(B + "/modelos.ok"):
        if os.path.exists(B + "/preparado.mal"):
            return
        time.sleep(0.2)
    try:
        sale["oido"] = De_verdad(B + "/modelos/oido", device="cuda", compute_type="float16")
    except Exception as e:
        print("se carga de la forma normal:", repr(e), flush=True)


hilo = threading.Thread(target=carga, daemon=True)
hilo.start()


def WhisperModel(*a, **k):
    hilo.join()
    return sale.get("oido") or De_verdad(*a, **k)


ANTES, DESPUES, FONDO = 0.35, 0.4, 0.0003  # segundos, segundos, y un soplo a unos -70 dB que no se oye
montar_seco = montaje.montar


def montar(F, sr):
    """Los tiempos de las palabras se corren lo mismo que el audio, para que los subtítulos sigan en su sitio."""
    w, P = montar_seco(F, sr)
    a = int(ANTES * sr)
    w = np.concatenate([np.zeros(a, "float32"), w, np.zeros(int(DESPUES * sr), "float32")])
    w += np.random.default_rng(0).normal(0, FONDO, len(w)).astype("float32")
    return w, [[p, x + a / sr, y + a / sr, q] for p, x, y, q in P]



def onda(w, P, sr, n=64):
    """El dibujo del audio: en cada barra, lo fuerte que suena (dos cifras en hexadecimal) y quién habla (su lugar en `quienes`)."""
    e = np.array([np.sqrt((x**2).mean()) if len(x) else 0 for x in np.array_split(w, n)])
    v = np.clip((e / max(e.max(), 1e-6)) ** 0.7, 0, 1)
    quienes, q, k = [], [], 0
    for i in range(n):
        while k + 1 < len(P) and P[k + 1][1] <= (i + 0.5) / n * len(w) / sr:
            k += 1
        x = P[k][3] if P else ""
        if x not in quienes:
            quienes.append(x)
        q.append(min(quienes.index(x), 35))
    letra = "0123456789abcdefghijklmnopqrstuvwxyz"
    return {"v": "".join(f"{int(x * 255):02x}" for x in v), "q": "".join(letra[x] for x in q), "quienes": quienes}


montaje.montar = montar
montaje.PARTES = 0.1  # el aire de cada parte ya hace casi toda la pausa entre ellas
faster_whisper.WhisperModel = WhisperModel
runpy.run_path(B + "/trabajador.py", {"onda": onda}, "__main__")
