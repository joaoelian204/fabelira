//! Las muestras de voz: se oyen al momento porque vienen con el programa.
use crate::{estado::Ap, rutas, sistema, Ventana};
use slint::{ComponentHandle, Timer, Weak};
use std::{
    path::{Path, PathBuf},
    process::{Child, Stdio},
    time::Duration,
};

pub fn parar(a: &Ap, w: &Ventana) {
    if let Some(mut h) = a.borrow_mut().sonido.take() {
        let _ = h.kill();
        let _ = h.wait();
    }
    w.set_sonando("".into());
}
/// Windows no trae un reproductor que se pueda usar sin ventana: lo hace el Python que viene con el programa.
fn reproducir(archivo: &Path) -> Option<Child> {
    const SUENA: &str = "import sys, winsound; winsound.PlaySound(sys.argv[1], winsound.SND_FILENAME)";
    let callado = |programa: PathBuf, antes: &[&str]| {
        let mut o = sistema::orden(programa);
        o.args(antes).arg(archivo).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()
    };
    if cfg!(windows) {
        return callado(rutas::python(), &["-I", "-B", "-c", SUENA]);
    }
    ["pw-play", "paplay", "aplay"].iter().find_map(|p| callado(p.into(), &[]))
}
pub fn oir(a: &Ap, w: &Ventana, id: &str) {
    tocar(a, w, id, &rutas::recurso("muestras").join(format!("{id}.wav")));
}
/// Toca un archivo, o lo para si ya estaba sonando. `id` es el boton que se enciende.
pub fn tocar(a: &Ap, w: &Ventana, id: &str, archivo: &Path) {
    let era = w.get_sonando() == id;
    parar(a, w);
    if era {
        return;
    }
    if let Some(h) = reproducir(archivo) {
        a.borrow_mut().sonido = Some(h);
        w.set_sonando(id.into());
        vigilar(a.clone(), w.as_weak());
    }
}
fn vigilar(a: Ap, w: Weak<Ventana>) {
    Timer::single_shot(Duration::from_millis(200), move || {
        let Some(v) = w.upgrade() else { return };
        let termino = match &mut a.borrow_mut().sonido {
            Some(h) => !matches!(h.try_wait(), Ok(None)),
            None => return,
        };
        if termino {
            a.borrow_mut().sonido = None;
            v.set_sonando("".into());
        } else {
            vigilar(a, w);
        }
    });
}
