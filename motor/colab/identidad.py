"""Reconocer de quien es una voz. El modelo resume cada voz en una lista de numeros, pero todas se parecen en lo mismo: comparadas tal cual,
dos personas distintas dan 0,98. Al quitar lo que tienen en comun, la misma persona da 0,6 o mas y otra casi siempre menos de 0,45."""

import base64

import numpy as np

SUYA = 0.55  # por debajo, la toma no suena al personaje
# lo que tienen en comun las voces de recursos/voces (la media de sus resumenes); si cambian todas, se vuelve a calcular
COMUN = np.frombuffer(
    base64.b64decode(
        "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"
        "rw=="
    ),
    "<f2",
).astype("float32")


def propia(x):
    """Lo que hace distinta a una voz, listo para comparar con otra: el producto de las dos dice cuanto se parecen (1 = identicas)."""
    x = np.asarray(x, "float32") - COMUN
    return x / np.linalg.norm(x)
