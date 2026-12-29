# Colaborar en Fabelira

## Preparar el equipo

Necesitas [Rust](https://rustup.rs) y [uv](https://docs.astral.sh/uv/).

```bash
uv venv --python 3.13 && uv pip install --require-hashes -r motor/requisitos.txt && uv pip install numpy num2words
```

Para ver la ventana sin cuenta ni internet, con un motor simulado:

```bash
FABELIRA_PROGRAMA=herramientas/demo FABELIRA_DATOS=/tmp/fabelira-demo cargo run
```

Activa la plantilla de commits, una sola vez:

```bash
git config commit.template .gitmessage && git config core.hooksPath .githooks
```

## Dónde va cada cosa

Cada archivo hace una sola cosa y lo dice en su primera línea. El recorrido completo está en [docs/arquitectura.md](docs/arquitectura.md).

- `ui/` solo dibuja y `src/` decide. `src/botones.rs` une ambas.
- `motor/` es lo único que habla con Google. `motor/colab/` corre en Colab, nunca en el equipo.
- Los avisos de error se escriben en `src/mensajes.rs`, con palabras que entienda cualquiera.

## Antes de proponer un cambio

```bash
cargo fmt && cargo clippy --locked -- -D warnings && cargo test --locked
```

```bash
uvx ruff format . && uvx ruff check . && .venv/bin/python -m unittest discover -s pruebas
```

El paquete de Linux se crea con `bash empaquetado/appimage.sh`. El de Windows, en Windows y con Git Bash, con `bash empaquetado/windows.sh`; necesita [Inno Setup 6](https://jrsoftware.org/isinfo.php).

## Commits

Un commit, una idea. El mensaje va en español, en presente, y sigue [Conventional Commits](https://www.conventionalcommits.org/es/):

```text
tipo(área): qué hace

Por qué hace falta, si no es evidente.
```

| Tipo | Cuándo | Ejemplo |
|---|---|---|
| `feat` | Algo nuevo para quien usa la aplicación | `feat(voces): añade dos voces para tutoriales` |
| `fix` | Un arreglo | `fix(motor): reintenta si Drive tarda en responder` |
| `docs` | Solo documentos | `docs: explica cómo activar Drive` |
| `test` | Solo pruebas | `test(colab): simula un corte de internet` |
| `refactor` | Orden interno, sin cambiar lo que hace | `refactor(ventana): separa el avance del trabajo` |
| `perf`, `style` | Rapidez, formato | `perf(ui): dibuja la onda una sola vez` |
| `build`, `ci`, `deps` | Paquete, automatizaciones, bibliotecas | `ci: prueba el paquete en Ubuntu 20.04` |
| `chore` | Lo demás | `chore: ignora los archivos temporales` |

Si rompe algo que ya funcionaba, lleva `!`: `feat(motor)!: cambia el formato de los trabajos`.

## Pull requests

1. Crea una rama con el tipo y el tema: `git switch -c feat/subtitulos`.
2. Haz commits pequeños y sube la rama: `git push`.
3. Abre el pull request con `gh pr create` y completa la plantilla. El título se escribe igual que un commit.

 GitHub repite estas pruebas, busca fallos de seguridad y crea el paquete. Si algo falla, no se puede unir.

## Publicar una versión

1. Escribe las novedades en `CHANGELOG.md`, bajo «Sin publicar». Cada una empieza por «Nuevo:», «Cambia:» o «Mejora:» y son 8 como mucho: el aviso de versión nueva las muestra tal cual en Linux, Windows y Android.
2. Prepara el número: `bash herramientas/version.sh 1.1.0`.
3. Abre el pull request y únelo cuando todo esté en verde.

Al llegar a `main`, GitHub crea los paquetes de Linux, Windows y Android con el mismo número, los prueba, firma el APK y publica todo junto. A quienes ya usan Fabelira les aparece **Actualizar**. Si no cambias el número, el cambio se une pero no se publica nada.

## Mantenimiento

Lo que hace GitHub solo, sin que nadie toque el proyecto:

| Cuándo | Qué hace |
|---|---|
| El día 1 | Dependabot propone actualizar las bibliotecas que ya cumplieron su plazo: 14 días un arreglo, 30 lo demás |
| Cada día | Une, como mucho, una actualización pequeña que haya pasado todas las revisiones (`herramientas/aceptar.py`) |
| Cada lunes | Busca fallos de seguridad y servicios caídos. Si encuentra algo, abre un issue (`herramientas/vigilar.sh`) |
| El día 15 | Si hay algo que publicar, prepara la versión y avisa con un issue (`herramientas/mantenimiento.sh`) |

Esperan siempre a una persona: los cambios grandes, los arreglos de seguridad, las automatizaciones, `google-colab-cli` y publicar una versión. Ninguna prueba crea un audio de verdad, así que hazlo tú antes de publicar.
