"""Los idiomas que sabe hablar la voz. El programa ya dice en cual esta cada frase (src/idioma.rs); aqui, como se lee y se escucha cada uno."""

IDIOMAS = {
    "es": "Spanish",
    "en": "English",
    "pt": "Portuguese",
    "fr": "French",
    "it": "Italian",
    "de": "German",
    "ru": "Russian",
    "zh": "Chinese",
    "ja": "Japanese",
    "ko": "Korean",
}
# lo que ocupa una letra al decirla, comparada con una del español: con esto valen para todos las mismas cuentas de ritmo y largo
PESO = {"zh": 3.2, "ja": 2.1, "ko": 2.3}
# en estos, quien escucha puede escribir lo mismo con otras letras
PARECIDO = {"zh": 0.8, "ja": 0.7, "ko": 0.85}


def largo(t, idioma="es"):
    return len(t) * PESO.get(idioma, 1)


def ancha(c):
    """Letras chinas y japonesas: se escriben sin espacios y ocupan el doble en pantalla."""
    return "\u3000" <= c <= "\u30ff" or "\u3400" <= c <= "\u9fff" or "\uf900" <= c <= "\ufaff" or "\uff00" <= c <= "\uffef"
