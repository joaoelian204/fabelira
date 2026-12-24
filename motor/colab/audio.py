"""Arreglos del audio: encontrar silencios y acortar las pausas demasiado largas."""

import numpy as np


def silencios(w, sr, minimo):
    """Donde calla dentro del audio: [(desde, hasta)] en muestras, solo los que duran al menos `minimo` segundos."""
    n = sr // 100
    k = len(w) // n
    if k < 3:
        return []
    e = np.sqrt((w[: k * n].reshape(k, n) ** 2).mean(1))
    v = e < max(np.percentile(e, 95) * 0.035, 1e-4)
    sal = []
    a = None
    for i, x in enumerate([*v, False]):
        if x and a is None:
            a = i
        elif not x and a is not None:
            if (i - a) * n >= minimo * sr and a > 0 and i < k:
                sal.append((a * n, i * n))
            a = None
    return sal


def afinar(w, sr, ps):
    """El que escucha suele dar por empezada una palabra durante la pausa de antes, y acabada antes de tiempo.
    Lleva cada una a donde de verdad suena. `ps`: [(palabra, desde, hasta)] en segundos."""
    n = sr // 100
    k = len(w) // n
    if not ps or k < 3:
        return ps
    e = np.sqrt((w[: k * n].reshape(k, n) ** 2).mean(1))
    voz = e > max(np.percentile(e, 95) * 0.05, 1e-4)
    sal = []
    for i, (p, a, b) in enumerate(ps):
        x, y = max(0, int(a * 100)), min(k, round(b * 100))
        pausa = not i or ps[i - 1][0].rstrip()[-1:] in ".,;:!?…"
        # tras una pausa vale cualquier hueco; dentro de una frase puede ser una letra muda, como la p de «apagó»
        minimo = 5 if pausa else 13
        j = x
        while j < min(x + 20, y):  # un hueco que empieza cerca del principio: la palabra empieza cuando acaba
            f = j
            while f < k and not voz[f]:
                f += 1
            if f - j >= minimo or (f > j and j == x):
                x = f if f < max(y, x + 60) else x
                j = x
                break
            j = max(f, j + 1)
        if i + 1 == len(ps):  # la ultima, hasta que se apaga la voz
            y = max(y, x + 1)
            while y < min(k, round(b * 100) + 60) and voz[y : y + 8].any():
                y += 1
        sal.append((p, max(a, x / 100 - 0.02) if x > a * 100 else a, max(y / 100, x / 100 + 0.03)))
    for i in range(len(sal) - 1):  # sin pisarse
        p, a, b = sal[i]
        sal[i] = (p, min(a, sal[i + 1][1]), min(max(b, a), sal[i + 1][1]))
    return sal


def acorta(w, sr, tope):
    """Las pausas de mas de `tope` segundos se quedan en `tope`: respira, pero no se siente lenta.
    Devuelve tambien lo que quito, para que los subtitulos sigan en su sitio (ver `mover`)."""
    sal = []
    cortes = []
    ult = 0
    t = int(tope * sr)
    m = int(0.01 * sr)
    for a, b in silencios(w, sr, tope + 0.05):
        x = w[ult : a + t // 2].copy()
        y = w[b - t // 2 : b].copy()
        q = np.linspace(0, 1, m)
        y[:m] = y[:m] * q + x[-m:] * (1 - q)
        sal += [x[:-m], y]
        cortes.append((a + t // 2 - m, b - t // 2))
        ult = b
    return (np.concatenate([*sal, w[ult:]]) if sal else w), cortes


def mover(p, cortes):
    """Donde queda la muestra `p` despues de `acorta`."""
    return p - sum(min(p, b) - a for a, b in cortes if p > a)


def volumen(w):
    """Lo fuerte que suena, en decibelios, sin contar los silencios."""
    n = 1200
    k = len(w) // n
    if not k:
        return -60.0
    e = np.sqrt((w[: k * n].reshape(k, n) ** 2).mean(1))
    e = e[e > e.max() * 0.1]
    return float(20 * np.log10(max(np.sqrt((e**2).mean()) if len(e) else 0, 1e-3)))
