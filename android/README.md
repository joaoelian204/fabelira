# Fabelira para Android

- `nucleo/`: el cerebro, en Rust. Habla con Colab (API oficial `v1beta`) y con Drive. No sabe nada de pantallas.
- `app/`: la app, en Kotlin con Compose. `Modelo` guarda lo que se ve, `Creador` es el servicio que sigue con la pantalla apagada, y
  `Pantallas`, `Hojas` y `Piezas` dibujan.
- Se comparte con el escritorio, sin copias: leer el guion (`../src/guion.rs`), repartir las voces (`../src/reparto.rs`), las voces
  (`../recursos`) y lo que se ejecuta dentro de Colab (`../motor/colab`).
- Los iconos son de [Lucide](https://lucide.dev), con licencia ISC (`LICENCIA-ICONOS.txt`).

## La máquina de Google

Se enciende al generar o, si la persona lo deja activado, cuando trae un guion. Al terminar queda lista 15 minutos para el siguiente audio y
se apaga sola. Si algo falla se apaga enseguida. Una alarma de Android la apaga aunque el sistema cierre la app.

`nucleo/src/movil.py` y `trabajo::preparar_sh` hacen que quede lista antes que en el escritorio: cargan la voz y el que escucha a la vez, y lo
que lee las emociones solo se baja cuando hace falta.

`trabajo::trabajador_py` añade al trabajador del escritorio la timidez («se sonroja», ver `con_gestos` en `encargo.rs`) y el dibujo de cada audio:
lo fuerte que suena cada tramo y quién habla.

## Los audios

Están solo en el Drive de la persona. `Sonido.kt` los reproduce mientras llegan y no deja copia; la onda se calcula del propio sonido. «Proyectos
recientes» guarda nada más la lista (`proyectos.json`).

## Compilar

Hay dos aplicaciones, que se instalan una junto a la otra:

| | Fabelira Pruebas | Fabelira |
|---|---|---|
| Para | Ver los cambios antes de publicarlos | La gente |
| Paquete | `app.fabelira.prueba` | `app.fabelira` |
| Se crea | `./gradlew assemblePrueba`, en `app/build/outputs/apk/prueba/` | Sola, en GitHub |
| Se actualiza | Instalando otra | Desde dentro de la app |

El número de versión es el de `../Cargo.toml`, el mismo del escritorio. Hace falta JDK 21, el SDK y el NDK de Android, Rust y `cargo-ndk`.

## Probar

`cargo test` en `nucleo/` recorre trabajos enteros contra un Google de mentira. `ANDROID_SERIAL=emulator-5554 ./gradlew connectedDebugAndroidTest` prueba el puente y
pasa por todas las pantallas en un teléfono virtual, sin cuenta (reemplaza la app y borra sus datos, así que se niega en uno real); deja una foto de cada una en `Android/data/app.fabelira.prueba/files/fotos`.

Para probar una actualización completa, la versión de desarrollo mira en `http://127.0.0.1:8099`: compila otra con `-PfabeliraVersion=9.9.9`, sírvela
con las mismas carpetas que GitHub (`latest/download/Fabelira-android.json` y `download/v9.9.9/Fabelira-android.apk`) y usa `adb reverse tcp:8099 tcp:8099`.

## Publicar

Al publicar una versión (ver `../CONTRIBUTING.md`), GitHub compila el APK sin firmar y, en un paso aparte donde no corre código de otros,
`publicar.sh` lo firma y escribe `Fabelira-android.json`: la ficha que los teléfonos leen para saber si hay una versión nueva. `Actualizar.kt` la
descarga, comprueba su huella y la instala; Android rechaza cualquier archivo con otra firma.

La llave se crea una sola vez con `bash llave.sh` y no está en el repositorio. Si se pierde, quienes ya tienen la app no pueden actualizarla: tendrían
que desinstalarla. Guarda una copia fuera de la computadora.

## Permiso de Google

La app se reconoce por su nombre y su firma, así que no lleva ninguna clave dentro. En Google Cloud hace falta un proyecto con la Colab API y la
Google Drive API activadas, la pantalla de consentimiento, y un cliente OAuth de tipo Android por cada firma:

| Versión | Nombre del paquete |
|---|---|
| Pruebas | `app.fabelira.prueba` |
| Final | `app.fabelira` |

Permisos que se piden: `colaboratory` y `drive.file`.

Un guion largo se divide solo en tandas (`encargo::tandas`) que se hacen seguidas y se guardan en la misma carpeta de Drive. Si algo falla o se llega
al máximo de tandas seguidas, se continúa desde la primera que falta.
