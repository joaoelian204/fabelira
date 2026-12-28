//! Avisa si hay una version nueva en GitHub y la instala cuando la persona lo pide.
use crate::{
    estado::{Ap, App},
    puente, rutas, sistema, Ventana,
};
use serde_json::Value;
use slint::{ModelRc, SharedString, VecModel};
use std::process::Stdio;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Lo que muestra la ventana (`version-estado`).
const HAY: i32 = 1;
const BAJANDO: i32 = 2;
const INSTALADA: i32 = 3;
const FALLO: i32 = 4;

/// El proyecto de GitHub del que salio este paquete. Vacio si se compilo sin indicarlo: entonces no se busca nada.
fn repo() -> String {
    std::env::var("FABELIRA_REPO").unwrap_or_else(|_| env!("FABELIRA_REPO").into())
}
/// Lo que se puede cambiar por una version nueva: el AppImage o, en Windows, el programa que puso el instalador.
fn paquete() -> Option<String> {
    let yo = if cfg!(windows) {
        let exe = std::env::current_exe().ok()?;
        exe.with_file_name("unins000.exe").exists().then(|| exe.display().to_string())
    } else {
        std::env::var("APPIMAGE").ok()
    };
    yo.filter(|_| !repo().is_empty())
}
fn megas(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0) / 1_000_000
}

pub fn buscar() {
    if paquete().is_none() {
        return;
    }
    let al = |_: &Ap, w: &Ventana, v: Option<Value>| {
        if let Some(v) = v.filter(|v| v["ev"] == "version") {
            w.set_version_nueva(v["version"].as_str().unwrap_or("").into());
            w.set_version_megas(megas(&v["bytes"]) as i32);
            let trae = v["novedades"].as_array().into_iter().flatten().filter_map(Value::as_str).map(SharedString::from);
            w.set_version_novedades(ModelRc::new(VecModel::from_iter(trae)));
            w.set_version_estado(HAY);
        }
    };
    if let Ok((h, _)) = puente::lanzar(&["actualizar.py", "buscar", &repo(), VERSION], al) {
        sistema::soltar_hijo(h);
    }
}

/// Empieza una descarga o deja sin efecto la que hubiera.
fn turno(ap: &mut App) -> u64 {
    ap.descarga = None;
    ap.num_descarga += 1;
    ap.num_descarga
}

pub fn instalar(a: &Ap, w: &Ventana) {
    let Some(ruta) = paquete() else { return };
    let num = turno(&mut a.borrow_mut());
    w.set_version_avance(0.0);
    w.set_version_detalle("Conectando…".into());
    w.set_version_estado(BAJANDO);
    let al = move |a: &Ap, w: &Ventana, v: Option<Value>| {
        if a.borrow().num_descarga == num && w.get_version_estado() == BAJANDO {
            suceso(w, v);
        }
    };
    match puente::lanzar(&["actualizar.py", "instalar", &repo(), VERSION, &ruta], al) {
        Ok((h, entrada)) => {
            a.borrow_mut().descarga = entrada;
            sistema::soltar_hijo(h);
        }
        Err(_) => fallar(w, "OTRO"),
    }
}

fn suceso(w: &Ventana, v: Option<Value>) {
    let Some(v) = v else { return fallar(w, "OTRO") };
    match v["ev"].as_str().unwrap_or("") {
        "bajando" => {
            let (hecho, total) = (megas(&v["hecho"]), megas(&v["total"]));
            w.set_version_avance(hecho as f32 / total.max(1) as f32);
            w.set_version_detalle(format!("Descargando · {hecho} de {total} MB").into());
        }
        "comprobando" => {
            w.set_version_avance(1.0);
            w.set_version_detalle("Comprobando que el archivo esté bien…".into());
        }
        "instalada" => w.set_version_estado(INSTALADA),
        "error" => fallar(w, v["cod"].as_str().unwrap_or("")),
        _ => {}
    }
}

fn fallar(w: &Ventana, cod: &str) {
    w.set_version_detalle(explicar(cod).into());
    w.set_version_estado(FALLO);
}
fn explicar(cod: &str) -> &'static str {
    match cod {
        "RED" => "Se cortó la conexión. Revisa tu internet y vuelve a intentarlo.",
        "PERMISO" => {
            "No se puede escribir en la carpeta donde está Fabelira. Muévela a una carpeta tuya, ábrela desde ahí y vuelve a intentarlo."
        }
        "ESPACIO" => "No hay espacio suficiente en el disco. Libera un poco y vuelve a intentarlo.",
        "DANADA" => "El archivo descargado no coincide con el original, así que se descartó por seguridad. Vuelve a intentarlo.",
        "NO_ARRANCA" => "La versión nueva no arranca en este equipo, así que no se instaló.",
        "NADA" => "Esa versión ya no está publicada.",
        _ => "No se pudo actualizar. Vuelve a intentarlo más tarde.",
    }
}

pub fn cancelar(a: &Ap, w: &Ventana) {
    turno(&mut a.borrow_mut());
    w.set_version_estado(HAY);
}
/// Lo ultimo de todo, cuando esta ventana ya solto sus archivos: abre la version nueva si se pidio reiniciar.
/// En Windows es ahora cuando se instala, porque un programa abierto no se puede cambiar.
pub fn terminar(w: &Ventana, reiniciar: bool) {
    let pendiente = cfg!(windows) && w.get_version_estado() == INSTALADA;
    let Some(ruta) = paquete().filter(|_| reiniciar || pendiente) else { return };
    let modo = if reiniciar { "abrir" } else { "poner" };
    let guion = rutas::programa().join("motor/actualizar.py");
    let _ = sistema::orden(rutas::python()).args(["-X", "utf8", "-B", "-s"]).arg(guion).args([modo, &ruta]).stdout(Stdio::null()).status();
}
