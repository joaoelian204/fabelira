"""Prepara el texto para que se lea bien en voz alta: números, símbolos, emojis y frases largas."""

import re
import unicodedata

from idiomas import ancha, largo


def numeros(t, idioma="es"):
    from num2words import num2words as n

    if idioma != "es":  # la voz ya lee las cifras de cada idioma; esto es solo para comparar lo dicho con lo escuchado
        t = re.sub(r"(?<=\d)[.,\s](?=\d{3}(?!\d))", "", t)
        return re.sub(r"\d+", lambda m: f" {_cifra(n, m[0], idioma)} ", t)

    def dec(m):
        try:
            return n(float(m.replace(",", ".")), lang="es") if re.search(r"[.,]", m) else n(int(m), lang="es")
        except Exception:
            return m

    t = re.sub(r"(?<=\d)[. ](?=\d{3}(?!\d))", "", t)  # 1.700.000 -> 1700000
    t = re.sub(r"(\d{1,2}):(\d{2})\b", lambda m: dec(m[1]) + (" y " + dec(str(int(m[2]))) if int(m[2]) else ""), t)
    t = re.sub(r"\$\s?(\d+(?:[.,]\d+)?)", lambda m: dec(m[1]) + " dólares", t)
    t = re.sub(r"(\d+(?:[.,]\d+)?)\s?%", lambda m: dec(m[1]) + " por ciento", t)
    t = re.sub(r"\d+(?:[.,]\d+)?", lambda m: dec(m[0]), t)
    return t


def _cifra(n, x, idioma):
    try:
        return n(int(x), lang=idioma)
    except (NotImplementedError, OverflowError, ValueError):
        return x


def visible(t):
    """El texto sin nada que estorbe, pero con las cifras como se escribieron: es lo que sale en los subtitulos."""
    t = re.sub(r"https?://\S+", "", t)
    t = re.sub(r"[*_#`~<>|\[\]{}]", " ", t)
    t = "".join(c for c in t if unicodedata.category(c) not in ("So", "Cs", "Co", "Cn", "Cf"))  # emojis
    return _orden(t.replace("…", "...").replace("—", ", ").replace("–", ", "))


def _orden(t):
    t = re.sub(r"\s+", " ", t).strip()
    t = re.sub(r"\s+([,.;:!?])", r"\1", t)
    t = re.sub(r"([,;:])\s*[,;:]+", r"\1", t)
    return re.sub(r"^[\s,;:.\-]+", "", t)


def limpio(t, idioma="es"):
    """Lo que lee la voz: igual que `visible`. En español, con las cifras en palabras."""
    return _orden(numeros(visible(t))) if idioma == "es" else visible(t)


def trozos(t, idioma="es", tope=200):
    if idioma in ("zh", "ja"):
        return _trozos_juntos(t, idioma, tope)
    frases = re.findall(r".+?(?:[.!?]+[\"'»”)]*(?=\s|$)|$)", t)
    sal = []
    for f in (x.strip() for x in frases):
        while len(f) > tope:  # frase larguisima: se corta en una coma o un espacio
            c = max(f.rfind(s, 60, tope) for s in (", ", "; ", ": "))
            c = c + 1 if c > 0 else f.rfind(" ", 1, tope)
            if c <= 0:
                c = tope
            sal.append(f[:c].strip())
            f = f[c:].strip()
        if not f:
            continue
        if sal and len(sal[-1]) + len(f) < tope and (len(f) < 50 or len(sal[-1]) < 90):
            sal[-1] += " " + f
        else:
            sal.append(f)
    return [x for x in sal if re.search(r"\w", x)]


def _trozos_juntos(t, idioma, tope):
    """Sin espacios entre palabras: se corta despues de un punto y, si no cabe, de una coma."""
    sal = []
    for f in re.findall(r".+?(?:[。！？!?]+[」』”’）)]*|\.{3,}|$)", t):
        while largo(f, idioma) > tope:
            n = int(tope / largo("a", idioma))
            k = max(f.rfind(s, n // 3, n) for s in "，、；：,") + 1 or n
            sal.append(f[:k].strip())
            f = f[k:]
        if sal and largo(sal[-1] + f, idioma) < 90:
            sal[-1] += f
        else:
            sal.append(f.strip())
    return [x for x in sal if re.search(r"\w", x)]


def palabras(t, idioma="es"):
    """Las palabras sin tildes, mayusculas ni signos. En chino y japones, letra por letra."""
    # el que escucha a veces parte «n'est» en dos: se separa siempre
    t = unicodedata.normalize("NFKD", re.sub("[-'’]", " ", numeros(t, idioma).lower().replace("ß", "ss")))
    t = unicodedata.normalize("NFC", "".join(c for c in t if unicodedata.category(c) != "Mn"))
    t = "".join(f" {c} " if ancha(c) else c for c in t if c.isalnum() or c.isspace())
    return t.split()


def separa(t):
    """Los trozos que se ven en los subtitulos: palabras o, donde no hay espacios, letras con sus signos."""
    sal = []
    for p in t.split():
        va = ""
        for i, c in enumerate(p):
            if va and ((ancha(c) and c.isalnum()) or (ancha(p[i - 1]) and c.isalnum())) and any(x.isalnum() for x in va):
                sal.append(va)
                va = ""
            va += c
        sal.append(va)
    return sal


def pega(L):
    """Lo contrario de `separa`: junta con espacios, salvo entre letras chinas o japonesas."""
    t = ""
    for x in L:
        t += (" " if t and not (ancha(t[-1]) or ancha(x[0])) else "") + x
    return t
