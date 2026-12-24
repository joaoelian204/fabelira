//! Donde esta cada cosa: lo que trae el programa (solo lectura) y lo que se guarda del usuario.
use std::path::{Path, PathBuf};

fn casa() -> PathBuf {
    PathBuf::from(std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default())
}

/// Borrador, voz elegida y tiempos aprendidos. Nunca sale de esta computadora.
pub fn datos() -> PathBuf {
    if let Some(d) = std::env::var_os("FABELIRA_DATOS") {
        return d.into();
    }
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA").map_or_else(|| casa().join("AppData/Local"), PathBuf::from).join("Fabelira");
    }
    std::env::var_os("XDG_DATA_HOME").map_or_else(|| casa().join(".local/share"), PathBuf::from).join("fabelira")
}

/// La carpeta que contiene `motor/` y `recursos/`: junto al programa instalado, o el proyecto si se ejecuta desde el codigo.
pub fn programa() -> PathBuf {
    if let Some(d) = std::env::var_os("FABELIRA_PROGRAMA") {
        return d.into();
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let vale = |d: &Path| d.join("motor/servicio.py").is_file();
    let instalado = exe.parent().and_then(Path::parent).map(|d| d.join("share/fabelira"));
    instalado.filter(|d| vale(d)).or_else(|| exe.ancestors().find(|d| vale(d)).map(Path::to_path_buf)).unwrap_or_default()
}

pub fn recurso(r: &str) -> PathBuf {
    programa().join("recursos").join(r)
}

/// El Python que viene en el paquete; desde el codigo, el del entorno `.venv` del proyecto.
pub fn python() -> PathBuf {
    let p = programa();
    let (incluido, propio) = if cfg!(windows) {
        (p.join("python/python.exe"), ".venv/Scripts/python.exe")
    } else {
        (p.join("../../python/bin/python3"), ".venv/bin/python")
    };
    if incluido.exists() {
        return incluido;
    }
    let entorno = p.ancestors().map(|d| d.join(propio)).find(|c| c.exists());
    entorno.unwrap_or_else(|| casa().join(".local/share/uv/tools/google-colab-cli/bin/python"))
}
