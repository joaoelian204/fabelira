# Arquitectura

Fabelira tiene tres piezas, y cada una corre donde menos molesta.

| Pieza | Dónde corre | Qué hace |
|---|---|---|
| Ventana (`src/`, `ui/`) | Tu equipo | Guion, voces, avance y avisos. Rust y Slint. |
| Puente (`motor/`) | Tu equipo | Sesión de Google, Drive y encendido de Colab. |
| Generador (`motor/colab/`) | Máquina de Colab | Crea, comprueba, arregla y sube los audios. |

## Ventana y puente

La ventana arranca `motor/servicio.py` y conversan por líneas de texto:

- **Órdenes:** `generar <archivo.json>`, `cancelar`, `apagar`. Si la entrada se cierra, el puente entiende que la ventana murió y apaga la máquina.
- **Sucesos** (JSON): `fase`, `avance`, `espera`, `red`, `de-nuevo`, `listo`, `frases`, `error`, `maquina`.

Quién habla, si es hombre o mujer y de qué trata el guion se decide en la ventana, en `src/reparto.rs`, con listas de palabras: no hace falta internet.

Los códigos de error se convierten en explicaciones en `src/mensajes.rs`.

## Linux y Windows

Casi todo el código es el mismo. Lo que cambia está en `src/sistema.rs`, `src/rutas.rs` y `motor/equipo.py`.

- **La sesión** se guarda en KWallet o GNOME Keyring, o en el Administrador de credenciales de Windows. Este último no admite textos largos: si no cabe, `motor/llavero.py` deja fuera la llave de una hora, que se vuelve a pedir sola.
- **Las actualizaciones** cambian el AppImage al momento. En Windows un programa abierto no se puede cambiar, así que el instalador actúa al cerrar la ventana.

## Un trabajo, paso a paso

1. Se comprueban la sesión y Drive antes de encender nada.
2. Se pide una máquina con GPU. Si no hay, se reintenta durante 5 minutos.
3. La máquina instala el motor y baja los modelos a la vez, con versiones fijas.
4. El puente crea la carpeta en Drive y pide una dirección de subida por archivo. Es lo único que recibe Colab.
5. El generador parte el texto en trozos de hasta 200 letras. Un modelo de lenguaje pequeño (`director.py`) lee la historia y le pone una emoción a cada trozo.
6. Crea dos tomas de cada trozo, imitando la grabación de esa voz con esa emoción.
7. Cada toma se transcribe y se puntúa por fidelidad al texto, parecido con la voz, ritmo y pausas. Si ninguna dice bien el texto, se repite.
8. Se unen los trozos, se iguala el volumen y se sube cada audio con sus subtítulos. El texto es el del guion; los tiempos salen de lo que se escuchó, corregidos con cada recorte (`subtitulos.py`, `montaje.py`).
9. El puente pregunta a Drive qué archivos tiene y compara sus huellas. Solo entonces dice «listo».
10. Las frases sueltas bajan a tu equipo. Para repetir una se graba solo esa y se rehacen los archivos donde sale, aunque la máquina ya sea otra.

La máquina queda encendida 12 minutos por si hay otro guion, y luego se apaga.

## Ante los fallos

Un fallo que no depende del usuario se reintenta hasta tres veces con una máquina nueva. `pruebas/simulacion.py` reproduce 16 situaciones con Colab y Drive simulados, y en todas se comprueba que la máquina no quede encendida.

## Añadir una voz

En `herramientas/voces/`: se describe la voz en `disenar.py`, se crea en Colab con Qwen3-TTS VoiceDesign, `muestras.py` graba su muestra en cada idioma con el mismo motor de las aplicaciones y `armar.py` actualiza `recursos/voces.json`. `emociones.py` graba esa misma voz alegre, triste, enojada y con miedo. `rehacer.py` rehace una voz para que suene más a persona, también con sus emociones; la versión final se elige a oído. Usa solo voces inventadas o con permiso de su dueño.
