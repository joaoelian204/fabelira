<div align="center">

<img src="recursos/fabelira.svg" width="112" alt="Logo de Fabelira">

# Fabelira

**Escribe un guion, dale una voz a cada personaje y recibe los audios en tu Google Drive.**

Narraciones con emoción en 10 idiomas, para historias, terror, redes y clases.<br>
Las voces se crean en Google Colab: tu computadora o tu teléfono solo muestra la aplicación.

<a href="../../releases/latest/download/Fabelira-x86_64.exe"><img src="docs/botones/windows.svg" width="260" alt="Descargar para Windows"></a>
&nbsp;
<a href="../../releases/latest/download/Fabelira-x86_64.AppImage"><img src="docs/botones/linux.svg" width="260" alt="Descargar para Linux"></a>
&nbsp;
<a href="../../releases/latest/download/Fabelira-android.apk"><img src="docs/botones/android.svg" width="260" alt="Descargar para Android"></a>

[![Revisado y publicado](../../actions/workflows/publicar.yml/badge.svg)](../../actions/workflows/publicar.yml)
![Windows, Linux y Android](https://img.shields.io/badge/Windows%20·%20Linux%20·%20Android-ffc56b?style=flat-square)
![10 idiomas](https://img.shields.io/badge/voces-10%20idiomas-8ec5ff?style=flat-square)
![Licencia](https://img.shields.io/badge/licencia-MIT-63d9a6?style=flat-square)
[![Made with Slint](https://img.shields.io/badge/Made%20with-Slint-2379f4?style=flat-square)](https://slint.dev)

[Página web](https://fabelira.pages.dev) · [Empezar](#empezar) · [Cómo funciona](#cómo-funciona) · [Privacidad](#privacidad) · [Desarrollo](#desarrollo)

<img src="docs/capturas/demo.gif" width="820" alt="Fabelira crea un audio a partir de un guion con tres personajes">

<sub>Demostración con el motor simulado y acelerada. <a href="docs/capturas/demo.mp4">Escucha las voces en este video de un minuto</a>.</sub>

</div>

## Qué hace

- **17 voces inventadas**, 9 de mujer y 8 de hombre, en seis estilos: terror, historias, redes, enseñar, drama y tráiler. Cada una con su muestra en cada idioma.
- **10 idiomas:** español, inglés, portugués, francés, italiano, alemán, ruso, chino, japonés y coreano. Reconoce el de cada frase, así que un guion puede mezclar varios. Lo que está en otro idioma lo marca en rojo antes de crear el audio.
- **Un audio por parte del guion**, más uno con todo junto si lo quieres. Las partes se separan con una línea en blanco.
- **Dos tomas por frase, se queda la mejor.** Vuelve a escuchar cada toma y elige la que dice bien el texto, suena como la voz elegida y lleva buen ritmo.
- **Una voz para cada personaje.** Escribe `María: ¿Quién está ahí?` y Fabelira reconoce a María, sabe que es mujer y le propone una voz distinta a las demás. Tú puedes cambiarla.
- **Emoción que cambia con la historia.** Lee el guion entero y decide qué frases van alegres, tristes, enojadas o con miedo. También puedes marcarlo tú: `Pedro (enojado): ¡Vete!`
- **Subtítulos sincronizados** en SRT, el formato que aceptan todos los editores de video. Normales, o cortos para videos verticales.
- **Repite una sola frase** si no te gustó, con otro texto u otra emoción, sin volver a crear todo.
- **Pausas naturales:** acorta los silencios largos y lee bien números, porcentajes y horas.
- **Se guarda solo en tu Drive**, en `Fabelira/<nombre del proyecto>`, y te da el enlace.
- **Se recupera sola** si se corta internet o Colab pierde la máquina, y siempre la apaga al terminar.

| Elige la voz y genera | Sigue el avance |
|:---:|:---:|
| ![Pantalla principal](docs/capturas/principal.png) | ![Avance](docs/capturas/avance.png) |
| **Recoge tus audios** | **Entra una sola vez** |
| ![Resultado](docs/capturas/listo.png) | ![Inicio de sesión](docs/capturas/inicio.png) |

### En el teléfono

La aplicación de Android hace lo mismo: escribes o abres el guion, eliges las voces y escuchas los audios desde tu Drive. Puedes bloquear el teléfono mientras se crean, porque te avisa al terminar.

<p align="center"><img src="docs/capturas/android.png" width="760" alt="Fabelira en Android: el guion por personajes, la lista de voces y el audio terminado"></p>

## Empezar

| Tu sistema | Descarga | Cómo se abre |
|---|---|---|
| **Windows** 10 u 11 | [`Fabelira-x86_64.exe`](../../releases/latest/download/Fabelira-x86_64.exe) | Doble clic y sigue el instalador. No pide permisos de administrador. |
| **Android** 8 o posterior | [`Fabelira-android.apk`](../../releases/latest/download/Fabelira-android.apk) | Abre el archivo y permite que tu navegador instale aplicaciones. Solo la primera vez. |
| **Linux** | [`Fabelira-x86_64.AppImage`](../../releases/latest/download/Fabelira-x86_64.AppImage) | Clic derecho → Propiedades → Permisos → *Es ejecutable*, y luego doble clic. Se añade solo al menú. |

Las versiones anteriores y las huellas de cada archivo están en [Releases](../../releases).

Después, inicia sesión con Google. No hay que instalar nada más.

**Necesitas** un teléfono con Android o un equipo de 64 bits y una cuenta de Google. En Linux, además, Ubuntu 20.04 o posterior (o equivalente) y un escritorio con cartera de contraseñas (KWallet o GNOME Keyring).

> [!IMPORTANT]
> **Windows mostrará «editor desconocido»** porque el instalador todavía no está firmado. Si lo descargaste desde esta página, pulsa **Más información → Ejecutar de todas formas**. En algunos Windows 11, el Control inteligente de aplicaciones puede bloquearlo.
> El código es abierto, y cada archivo lleva una prueba de que GitHub lo creó a partir de él: [cómo comprobarlo](SECURITY.md).
>
> La versión para Windows es nueva: la instalación está probada, pero falta probar más la creación de audios. La herramienta de Google para Colab todavía no admite Windows de forma oficial. Si un cambio suyo rompiera algo, [cuéntalo aquí](../../issues/new/choose).

> [!NOTE]
> Funciona con el plan gratuito de Colab, pero Google no garantiza que siempre haya máquinas libres. Si no hay, Fabelira sigue intentándolo unos 5 minutos.
> Drive necesita que la cuenta tenga un proyecto de Google Cloud con «Google Drive API» activada. Si no lo tiene, la aplicación abre la página para activarla, una sola vez y gratis.

### Actualizar

Cuando haya una versión nueva aparecerá el botón **Actualizar**. Descarga el archivo, comprueba que esté completo y solo entonces cambia el anterior. Tu guion y tu sesión se conservan.

En Android, la primera vez el teléfono pregunta si Fabelira puede instalar aplicaciones: es para que se actualice a sí misma. Después ya no hace falta bajar otro APK.

### Cuánto tarda

Un guion de seis partes (minuto y medio de audio) tarda unos 4 minutos desde cero, casi todo en preparar la máquina. Con **Dejar todo listo** puedes prepararla mientras escribes; después, un texto corto sale en menos de un minuto.

## Cómo funciona

```mermaid
flowchart LR
    V["Ventana<br/>(Rust + Slint)"] -->|guion| P["Puente<br/>(Python)"]
    P -->|enciende y dirige| C["Google Colab<br/>GPU T4"]
    P -->|pide direcciones de subida| D[("Tu Google Drive")]
    C -->|audios terminados| D
    P -->|avance| V
```

En Colab, [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) crea las tomas y [faster-whisper](https://github.com/SYSTRAN/faster-whisper) las escucha para comprobar el texto y sacar los tiempos de los subtítulos, y [Qwen3](https://github.com/QwenLM/Qwen3) lee el guion para decidir la emoción. Hay más detalle en [docs/arquitectura.md](docs/arquitectura.md).

## Privacidad

- **Sin servidores propios, sin registro de uso y sin publicidad.** Tu guion solo va a tu propia cuenta de Google. Además, la aplicación pregunta a GitHub si hay una versión nueva, y la máquina de Colab baja los modelos de Hugging Face y PyPI.
- **En Windows y Linux, la sesión queda en la cartera de contraseñas de tu equipo.** Nunca se escribe en un archivo ni se manda a la máquina de Colab: esa solo recibe direcciones de subida de un solo uso.
- **Solo ve en Drive lo que ella misma creó**, no el resto de tus archivos.
- **En `~/.local/share/fabelira` (en Windows, `%LOCALAPPDATA%\Fabelira`) quedan** el borrador, las voces elegidas, las frases del último guion, el correo de la cuenta y los tiempos aprendidos.
- **Todo está explicado sin letra pequeña** en los [términos y condiciones](TERMINOS.md), que también se leen en la pantalla de inicio.
- **Cambiar → Cerrar sesión en este equipo** borra la sesión y los datos de la cuenta en Windows y Linux. En Android, la sesión la administra Google en tu teléfono, y todo se borra al quitar el permiso en Ajustes.

Para quitar la aplicación, cierra antes la sesión. En Windows, desinstálala desde Configuración → Aplicaciones y borra la carpeta `%LOCALAPPDATA%\Fabelira`. En Android, desinstálala como cualquier otra: se borra también lo que guardó en el teléfono. En Linux, borra el AppImage y ejecuta:

```bash
rm -rf ~/.local/share/fabelira ~/.local/share/applications/fabelira.desktop ~/.local/share/icons/hicolor/*/apps/fabelira.*
```

## Desarrollo

```bash
uv venv --python 3.13 && uv pip install --require-hashes -r motor/requisitos.txt && uv pip install numpy num2words
cargo run
```

Para trabajar en la interfaz **sin cuenta ni internet**, usa el motor simulado:

```bash
FABELIRA_PROGRAMA=herramientas/demo FABELIRA_DATOS=/tmp/fabelira-demo cargo run
```

La aplicación de Android se explica aparte, en [android/README.md](android/README.md).

Pruebas, y creación del paquete en `dist/`:

```bash
cargo test && .venv/bin/python -m unittest discover -s pruebas
bash empaquetado/appimage.sh && bash empaquetado/probar.sh
```

### Publicar una versión

`bash herramientas/version.sh 1.1.0` y subir el cambio. Cuando llega a `main`, GitHub lo revisa, crea el paquete, lo prueba y lo publica solo:

```mermaid
flowchart LR
    C["Cambio en main"] --> R["Pruebas"] & S["Seguridad"] & V{"¿Número<br/>nuevo?"}
    V -->|sí| P["Crear y probar<br/>el paquete"]
    R & S & P --> L["Publicar"] --> A["Botón Actualizar"]
```

Los pasos completos están en [CONTRIBUTING.md](CONTRIBUTING.md). Si creas el paquete en tu equipo, indica de qué proyecto saldrán las actualizaciones: `FABELIRA_REPO=dueño/proyecto bash empaquetado/appimage.sh`.

```text
src/            ventana y lógica en Rust
android/        aplicación de Android (Kotlin) y su núcleo en Rust
ui/             interfaz en Slint
motor/          puente con Google (corre en tu equipo)
motor/colab/    generador de voz (corre en Colab)
recursos/       logo, voces de referencia y muestras
herramientas/   motor simulado y creación de voces nuevas
empaquetado/    AppImage e instalador de Windows
pruebas/        fallos simulados de Colab, Drive y actualizaciones
```

## Uso responsable

Las voces son sintéticas y no imitan a ninguna persona. Quien usa Fabelira responde por los textos y audios que crea. Lee los [términos y condiciones](TERMINOS.md) y las [condiciones de Colab](https://research.google.com/colaboratory/intl/es/faq.html).

## Licencia

[MIT](LICENSE). Los modelos y bibliotecas de terceros están en [CREDITOS.md](CREDITOS.md). Proyecto independiente, sin relación con Google.
