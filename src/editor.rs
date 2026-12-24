//! Traer guiones de archivos de texto al editor.
use crate::{
    estado::{en_ui, Ap},
    guion,
    sistema::notificar,
    trabajo, Ventana,
};
use std::{fs, path::Path};

fn leer_txt(p: &Path) -> Option<(String, String)> {
    if fs::metadata(p).ok()?.len() > 2_000_000 {
        return None;
    }
    Some((p.file_stem()?.to_string_lossy().into(), guion::decodificar(&fs::read(p).ok()?)?))
}
fn nombrar(w: &Ventana, nombre: &str) {
    if w.get_nombre().trim().is_empty() {
        w.set_nombre(guion::nombre_limpio(nombre).into());
    }
}
/// Pregunta que archivos abrir y los añade al final del guion.
pub fn abrir_txt() {
    std::thread::spawn(|| {
        let dialogo = rfd::FileDialog::new().set_title("Elige tus guiones").add_filter("Texto", &["txt", "TXT", "md"]);
        let Some(archivos) = dialogo.pick_files() else { return };
        let leidos: Vec<_> = archivos.iter().filter_map(|p| leer_txt(p)).collect();
        let fallaron = leidos.len() < archivos.len();
        en_ui(move |a: &Ap, w| {
            if fallaron {
                notificar("No pude abrir algún archivo", "Tiene que ser un archivo de texto (.txt).");
            }
            let mut g = w.get_guion().trim_end().to_string();
            for (nombre, t) in leidos {
                if !g.is_empty() {
                    g.push_str("\n\n");
                }
                g.push_str(t.trim());
                nombrar(w, &nombre);
            }
            w.set_guion(g.into());
            trabajo::revisar(a, w);
            a.borrow_mut().sucio = true;
        });
    });
}
/// Pegar un TXT copiado en el explorador de archivos escribe su ruta: aqui se cambia por lo que tiene dentro.
pub fn rutas_pegadas(w: &Ventana) {
    let g = w.get_guion();
    if !g.to_lowercase().contains(".txt") {
        return;
    }
    let mut primero = None;
    let lineas: Vec<String> = g
        .lines()
        .map(|l| match guion::ruta_txt(l).and_then(|p| leer_txt(&p)) {
            Some((nombre, t)) => {
                primero.get_or_insert(nombre);
                t.trim().to_string()
            }
            None => l.to_string(),
        })
        .collect();
    if let Some(nombre) = primero {
        w.set_guion(lineas.join("\n").into());
        nombrar(w, &nombre);
    }
}
