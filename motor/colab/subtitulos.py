"""Subtitulos SRT, el formato que aceptan todos los editores de video. Los tiempos salen del audio ya terminado."""

import difflib

from idiomas import ancha
from texto import palabras, pega, separa

NORMALES = {"linea": 42, "lineas": 2, "dura": 6.0, "minimo": 1.0}
CORTOS = {"linea": 18, "lineas": 1, "dura": 1.8, "minimo": 0.3}  # pocas palabras a la vez, para videos verticales


def tiempos(dice, oidas, dura, idioma="es"):
    """Cuando se dice cada palabra de `dice`. `oidas` es lo que se escucho en el audio: [(palabra, desde, hasta)] en segundos.
    El texto es siempre el del guion; de lo escuchado solo se usa el tiempo. Devuelve [[palabra, desde, hasta]]."""
    ver = separa(dice)
    E = [(i, p) for i, v in enumerate(ver) for p in palabras(v, idioma)]
    H = []
    for p, a, b in oidas:
        x = palabras(p, idioma)
        H += [(y, a + (b - a) * i / len(x), a + (b - a) * (i + 1) / len(x)) for i, y in enumerate(x)]
    T = [None] * len(E)
    for a, b, n in difflib.SequenceMatcher(None, [p for _, p in E], [h[0] for h in H], autojunk=False).get_matching_blocks():
        for k in range(n):
            T[a + k] = H[b + k][1:]
    i = 0
    while i < len(T):  # las que no se reconocieron se reparten el hueco segun lo largas que son
        if T[i]:
            i += 1
            continue
        j = i
        while j < len(T) and not T[j]:
            j += 1
        a = T[i - 1][1] if i else (H[0][1] if H else 0.0)
        b = T[j][0] if j < len(T) else max(H[-1][2] if H else dura, a)
        hueco = max(b - a, 0)
        largo = sum(len(p) for _, p in E[i:j])
        for k in range(i, j):
            c = min(a + hueco * len(E[k][1]) / largo, max(b, a))
            T[k] = (a, c)
            a = c
        i = j
    sal = []
    for i, v in enumerate(ver):
        suyas = [t for (k, _), t in zip(E, T) if k == i]
        if suyas:
            sal.append([v, suyas[0][0], suyas[-1][1]])
        elif sal:  # un signo suelto va con la palabra anterior
            sal[-1][0] += " " + v
    return sal


def _ocupa(t):
    return sum(2 if ancha(c) else 1 for c in t)


def cortar(P, m):
    """Junta las palabras en subtitulos: corta donde acaba la frase, donde respira o donde ya no cabe."""
    tope = m["linea"] * m["lineas"]
    grupos = []
    for p in P:
        g = grupos[-1] if grupos else None
        if g:
            largo = _ocupa(pega([x[0] for x in g]))
            ult = g[-1]
            fin = ult[0].rstrip("\"'»”)」』）")[-1:]
            if (
                largo + 1 + _ocupa(p[0]) > tope
                or p[2] - g[0][1] > m["dura"]
                or p[1] - ult[2] > 0.6
                or p[3:] != ult[3:]  # habla otra persona
                or fin in ".!?。！？"
                and (largo > tope * 0.35 or p[1] - ult[2] > 0.3)
                or fin in ",;:，、；："
                and largo > tope * 0.6
            ):
                g = None
        if g is None:
            grupos.append([p])
        else:
            g.append(p)
    return grupos


def _lineas(t, linea):
    """Dos lineas parecidas de largas se leen mejor que una llena y otra con una palabra."""
    if _ocupa(t) <= linea:
        return t
    if ancha(t[len(t) // 2]):  # sin espacios: por la mitad, sin dejar un signo al principio
        k = len(t) // 2
        while k < len(t) - 1 and not t[k].isalnum():
            k += 1
        return t[:k] + "\n" + t[k:]
    huecos = [i for i, c in enumerate(t) if c == " "]
    buenos = [i for i in huecos if i <= linea and len(t) - i - 1 <= linea] or huecos
    return t if not buenos else (lambda i: t[:i] + "\n" + t[i + 1 :])(min(buenos, key=lambda i: abs(2 * i - len(t))))


def _hora(s):
    n = max(0, round(s * 1000))
    return f"{n // 3600000:02}:{n // 60000 % 60:02}:{n // 1000 % 60:02},{n % 1000:03}"


def srt(P, dura, cortos=False):
    """`P`: [[palabra, desde, hasta, quien]] en segundos del audio final, que dura `dura`."""
    m = CORTOS if cortos else NORMALES
    G = cortar(P, m)
    sal = []
    for i, g in enumerate(G):
        a = g[0][1]
        sig = G[i + 1][0][1] if i + 1 < len(G) else dura
        b = min(max(g[-1][2] + 0.15, a + m["minimo"]), sig)  # un poco mas en pantalla, sin pisar al siguiente
        if sig - b < 0.25:
            b = sig  # sin parpadeos entre uno y otro
        t = pega([x[0] for x in g])
        sal.append(
            f"{i + 1}\r\n{_hora(a)} --> {_hora(max(b, a + 0.05))}\r\n{_lineas(t, m['linea'])}\r\n".replace("\n", "\r\n").replace(
                "\r\r", "\r"
            )
        )
    return "\r\n".join(sal)
