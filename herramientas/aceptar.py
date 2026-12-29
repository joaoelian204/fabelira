"""Une solo las actualizaciones pequeñas de Dependabot que ya pasaron todas las revisiones. Ante la duda, no une nada.
aceptar.py dueño/repositorio            une como mucho una, para que la siguiente se revise sobre lo ya unido
aceptar.py dueño/repositorio --mirar    solo dice qué haría"""

import json
import re
import subprocess
import sys

BOT = "dependabot[bot]"
GRUPOS = {"arreglos": "patch", "mejoras": "minor"}
ARCHIVOS = re.compile(
    r"(android/nucleo/)?Cargo\.(toml|lock)|android/.*(\.gradle\.kts|\.versions\.toml|\.lockfile)|motor/requisitos\.(in|txt)"
)
# Deben existir y estar bien, aunque sea porque el cambio no los toca (GitHub los marca «skipped»)
REVISIONES = {
    "Ventana (Rust)",
    "Motor (Python)",
    "Android",
    "Ventana y motor en Windows",
    "Automatizaciones y guiones",
    "Bibliotecas",
    "Bibliotecas nuevas del cambio",
    "AppImage",
    "APK de Android",
    "Instalador de Windows",
}


def bibliotecas(mensaje):
    """Lo que Dependabot declara al final de su commit: una ficha por biblioteca."""
    fichas = []
    for linea in mensaje.partition("updated-dependencies:")[2].splitlines():
        if m := re.match(r"(- |  )([a-z-]+): (.+)", linea):
            if m[1] == "- ":
                fichas.append({})
            if fichas:
                fichas[-1][m[2]] = m[3].strip("\"' ")
    return fichas


def pega(pr, commits, archivos, revisiones, repo):
    """Por qué no puede entrar solo, o None si puede."""
    if pr["user"]["login"] != BOT or (pr["head"]["repo"] or {}).get("full_name") != repo:
        return "no es de Dependabot"
    if pr["draft"] or pr["base"]["ref"] != "main":
        return "es un borrador o no va a main"
    if len(commits) != 1 or (commits[0]["author"] or {}).get("login") != BOT or not commits[0]["commit"]["verification"]["verified"]:
        return "alguien más lo ha tocado"
    if commits[0]["sha"] != pr["head"]["sha"]:
        return "acaba de cambiar"
    if raros := [a["filename"] for a in archivos if not ARCHIVOS.fullmatch(a["filename"])]:
        return f"toca {raros[0]}"
    fichas = bibliotecas(commits[0]["commit"]["message"])
    if not fichas:
        return "no dice qué actualiza"
    for f in fichas:
        nombre, tipo = f.get("dependency-name", "?"), GRUPOS.get(f.get("dependency-group"))
        if not tipo:
            return f"{nombre} llega suelta: es un cambio grande o de seguridad"
        if f.get("update-type") != f"version-update:semver-{tipo}":
            return f"{nombre} no es una actualización pequeña"
        version = f.get("dependency-version", "")
        if not re.fullmatch(r"v?\d+(\.\d+)*", version):
            return f"{nombre} {version} es una versión de prueba"
        if tipo == "minor" and re.match(r"v?0\.", version):
            return f"{nombre} {version}: antes de la 1.0 una mejora puede romper cosas"
    if mal := [r["name"] for r in revisiones if r["status"] != "completed" or r["conclusion"] not in ("success", "skipped", "neutral")]:
        return f"no ha pasado «{mal[0]}»"
    if faltan := REVISIONES - {r["name"] for r in revisiones}:
        return f"falta «{min(faltan)}»"


def gh(*orden):
    r = subprocess.run(["gh", *orden], stdout=subprocess.PIPE, text=True)  # lo que diga de un fallo se ve en el registro
    if r.returncode:
        sys.exit(f"No se pudo: gh {' '.join(orden[:3])}")
    return r.stdout


def lista(ruta, clave=""):
    return [json.loads(x) for x in gh("api", "--paginate", "--jq", f".{clave}[] | tojson", ruta).splitlines()]


def main():
    repo, mirar = sys.argv[1], "--mirar" in sys.argv
    for pr in lista(f"repos/{repo}/pulls?state=open&per_page=100"):
        if pr["user"]["login"] != BOT:
            continue
        n, sha = pr["number"], pr["head"]["sha"]
        motivo = pega(
            pr,
            lista(f"repos/{repo}/pulls/{n}/commits"),
            lista(f"repos/{repo}/pulls/{n}/files?per_page=100"),
            lista(f"repos/{repo}/commits/{sha}/check-runs?per_page=100", "check_runs"),
            repo,
        )
        if not motivo and json.loads(gh("api", f"repos/{repo}/pulls/{n}"))["mergeable"] is not True:
            motivo = "choca con otro cambio"
        if motivo:
            print(f"#{n} espera: {motivo}")
            continue
        if not mirar:
            gh("pr", "merge", str(n), "--repo", repo, "--squash", "--match-head-commit", sha)
        print(f"#{n} {'entraría' if mirar else 'unido'}: {pr['title']}")
        return


if __name__ == "__main__":
    main()
