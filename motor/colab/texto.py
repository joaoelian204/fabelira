"""Prepara el texto para que se lea bien en voz alta: números, símbolos, emojis y frases largas."""

import re
import unicodedata


def numeros(t):
    from num2words import num2words as n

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


def limpio(t):
    """Lo que lee la voz: igual que `visible`, con las cifras en palabras."""
    return _orden(numeros(visible(t)))


def trozos(t, tope=200):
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


def palabras(t):
    t = unicodedata.normalize("NFD", numeros(t).lower())
    return re.sub(r"[^a-z0-9 ]", "", "".join(c if unicodedata.category(c) != "Mn" else "" for c in t).replace("-", " ")).split()
