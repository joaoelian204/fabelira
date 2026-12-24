"""Une las frases ya elegidas en un audio por parte, sabiendo en que segundo queda cada palabra. Y guarda las frases para poder repetir una."""

import io
import json
import os
import wave
import zipfile

import numpy as np

MISMA, OTRA, PARTES = 0.18, 0.32, 0.6  # silencios entre frases de una voz, entre dos voces y entre partes


def montar(F, sr):
    """`F`: frases en orden, cada una con `w` (audio), `pal` ([[palabra, desde, hasta]] en segundos) y `quien`."""
    junto = []
    P = []
    n = 0
    for i, f in enumerate(F):
        if i:
            h = int((MISMA if F[i - 1]["quien"] == f["quien"] else OTRA) * sr)
            junto.append(np.zeros(h, "float32"))
            n += h
        P += [[p, a + n / sr, b + n / sr, f["quien"]] for p, a, b in f["pal"]]
        junto.append(f["w"])
        n += len(f["w"])
    return np.concatenate(junto), P


def unir(L, sr):
    """Todas las partes en un solo audio. `L`: [(audio, palabras)]"""
    junto = []
    P = []
    n = 0
    for i, (w, p) in enumerate(L):
        if i:
            h = int(PARTES * sr)
            junto.append(np.zeros(h, "float32"))
            n += h
        P += [[x, a + n / sr, b + n / sr, q] for x, a, b, q in p]
        junto.append(w)
        n += len(w)
    return np.concatenate(junto), P


def guardar_frases(ruta, U):
    """El ultimo trabajo en un solo archivo: un WAV por frase y sus datos."""
    with zipfile.ZipFile(ruta + ".t", "w", zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        z.writestr(
            "frases.json", json.dumps({**U, "frases": [{k: v for k, v in f.items() if k != "w"} for f in U["frases"]]}, ensure_ascii=False)
        )
        for i, f in enumerate(U["frases"]):
            b = io.BytesIO()
            with wave.open(b, "wb") as h:
                h.setnchannels(1)
                h.setsampwidth(2)
                h.setframerate(U["sr"])
                h.writeframes((np.clip(f["w"], -1, 1) * 32767).astype("<i2").tobytes())
            z.writestr(f"{i:04}.wav", b.getvalue())
    os.replace(ruta + ".t", ruta)


def leer_frases(ruta):
    with zipfile.ZipFile(ruta) as z:
        U = json.loads(z.read("frases.json"))
        for i, f in enumerate(U["frases"]):
            with wave.open(io.BytesIO(z.read(f"{i:04}.wav"))) as h:
                f["w"] = np.frombuffer(h.readframes(h.getnframes()), "<i2").astype("float32") / 32767
    return U
