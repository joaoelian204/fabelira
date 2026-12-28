"""Escribe voces.json con las voces de disenar.py: nombre, estilo, descripcion y lo que dice cada grabacion de referencia."""

import json
import os

os.chdir(os.path.dirname(os.path.abspath(__file__)))
from disenar import REHECHAS, V  # noqa: E402

# lo que dice cada grabacion con emocion (emociones.py), solo de las que existen
TONOS = json.load(open("tonos.json"))
REHECHAS_TONOS = json.load(open("tonos-rehechas.json"))
# como es cada voz, con las palabras de RASGOS en src/reparto.rs: sirve para darsela al personaje que se le parece
R = {
    "bruno": "mayor fuerte misterioso",
    "ulises": "misterioso suave",
    "noa": "misterioso suave",
    "abril": "joven suave",
    "damian": "fuerte amable",
    "renata": "mayor misterioso",
    "emily": "amable extranjera",
    "leo": "joven alegre",
    "thiago": "joven alegre",
    "mia": "joven alegre",
    "zoe": "joven alegre misterioso",
    "marco": "amable alegre",
    "sara": "joven amable",
    "gael": "suave amable",
    "emma": "suave amable mayor",
    "victor": "mayor fuerte",
    "kira": "mayor fuerte",
}
T = {"Terror": "#c9a3f5", "Historias": "#ffd479", "Redes": "#ff9ecb", "Enseñar": "#8fd3ff", "Drama": "#ffb59e", "Tráiler": "#a5e39a"}


def tonos(i):
    return {k: x for k, x in (REHECHAS_TONOS if i in REHECHAS else TONOS).items() if os.path.exists(f"../../recursos/voces/{i}-{k}.ogg")}


L = [
    {
        "id": i,
        "nombre": n,
        "estilo": e,
        "detalle": d[0].upper() + d[1:],
        "mujer": g == "m",
        "rasgos": R[i],
        "tono": T[e],
        "texto": t,
        "tonos": tonos(i),
    }
    for i, n, g, e, d, _, t in V
]
O = list(T)
L.sort(key=lambda v: O.index(v["estilo"]))
json.dump(L, open("../../recursos/voces.json", "w"), ensure_ascii=False, indent=1)
print(len(L), "voces")
