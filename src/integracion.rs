//! El paquete AppImage no se instala: al abrirlo se apunta solo en el menu, para tener logo y acceso directo.
use crate::rutas;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn lanzador(plantilla: &str, appimage: &str) -> String {
    // en Exec las comillas y barras del nombre del archivo van escapadas
    let ruta: String = appimage.chars().flat_map(|c| if "\"\\`$".contains(c) { vec!['\\', '\\', c] } else { vec![c] }).collect();
    let ruta = ruta.replace('%', "%%");
    plantilla.replace("Exec=fabelira", &format!("Exec=\"{ruta}\""))
}
/// Verdadero si el archivo es nuevo o cambio.
fn escribir(ruta: &Path, b: &[u8]) -> bool {
    if fs::read(ruta).is_ok_and(|ya| ya == b) {
        return false;
    }
    if let Some(d) = ruta.parent() {
        let _ = fs::create_dir_all(d);
    }
    fs::write(ruta, b).is_ok()
}

/// Solo hace algo si se abrio como AppImage. Si el archivo se movio de carpeta, corrige el acceso directo.
pub fn registrar() {
    let (Ok(appimage), Some(base)) = (std::env::var("APPIMAGE"), rutas::datos().parent().map(PathBuf::from)) else { return };
    let compartido = rutas::programa().join("..");
    let Ok(plantilla) = fs::read_to_string(compartido.join("applications/fabelira.desktop")) else { return };
    let mut logo_nuevo = false;
    for icono in ["icons/hicolor/scalable/apps/fabelira.svg", "icons/hicolor/256x256/apps/fabelira.png"] {
        if let Ok(b) = fs::read(compartido.join(icono)) {
            logo_nuevo |= escribir(&base.join(icono), &b);
        }
    }
    escribir(&base.join("applications/fabelira.desktop"), lanzador(&plantilla, &appimage).as_bytes());
    if logo_nuevo {
        avisar_escritorio();
    }
}

/// Plasma recuerda que un logo no existia y deja el hueco vacio en la barra: hay que decirle que vuelva a mirar.
fn avisar_escritorio() {
    let orden = ["emit", "--session", "--object-path", "/KIconLoader", "--signal", "org.kde.KIconLoader.iconChanged", "0"];
    let _ = Command::new("gdbus").args(orden).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn rutas_raras_en_el_lanzador() {
        let l = super::lanzador("Name=x\nExec=fabelira\n", "/a b/100%$x.AppImage");
        assert_eq!(l, "Name=x\nExec=\"/a b/100%%\\\\$x.AppImage\"\n");
    }
}
