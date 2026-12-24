//! La cuenta de Google: entrar una sola vez, cambiar y cerrar sesion en este equipo.
use crate::{estado::Ap, frases, puente, sistema, trabajo, Ventana};

const SIN_MOTOR: &str = "Falta una pieza del programa. Vuelve a descargarlo.";

/// Invalida las respuestas que vengan de una consulta anterior.
fn turno(a: &Ap) -> u64 {
    let mut ap = a.borrow_mut();
    ap.num_cuenta += 1;
    ap.num_cuenta
}
fn error(w: &Ventana, t: &str) {
    w.set_error_conectar(t.into());
}
pub fn inicio(w: &Ventana) {
    w.set_paso(0);
    error(w, "");
    crate::estado::cerrar_pregunta(w);
    w.set_sincro(1);
}

/// Mira que cuenta esta guardada. Si ya se habia entrado antes, la ventana abre dentro y esto se comprueba por detras.
pub fn mirar(a: &Ap, w: &Ventana) {
    let num = turno(a);
    let r = puente::lanzar(&["servicio.py", "estado"], move |a, w, v| {
        if a.borrow().num_cuenta != num {
            return;
        }
        match v {
            Some(v) if v["ev"] == "estado" => {
                w.set_paso(0); // ya respondio: el cierre del programa, que llega despues, no es un fallo
                let correo = v["correo"].as_str().unwrap_or("");
                if v["conectado"] != true {
                    w.set_correo("".into());
                    a.borrow_mut().mem.correo.clear();
                    if a.borrow().trabajo.is_none() {
                        inicio(w);
                    }
                } else {
                    if !correo.is_empty() {
                        w.set_correo(correo.into());
                        a.borrow_mut().mem.correo = correo.into();
                    }
                    if v["drive"] == true {
                        w.set_sincro(2);
                    } else {
                        falta_drive(a, w);
                    }
                }
                a.borrow().mem.guardar();
                frases::cargar(a, w);
                trabajo::revisar(a, w);
            }
            // no se pudo saber (sin internet): no se echa a nadie por eso
            None if w.get_sincro() == 0 || (w.get_sincro() == 1 && w.get_paso() == 2) => {
                inicio(w);
                error(w, "No pude comunicarme con Google. Revisa tu internet e inténtalo de nuevo.");
            }
            _ => {}
        }
    });
    match r {
        Ok((h, _)) => sistema::soltar_hijo(h),
        Err(_) => {
            inicio(w);
            error(w, SIN_MOTOR);
        }
    }
}
/// La cuenta no tiene ningun proyecto con Drive activado: se muestra como hacerlo y se espera.
pub fn falta_drive(a: &Ap, w: &Ventana) {
    w.set_sincro(3);
    error(w, "");
    let num = turno(a);
    let r = puente::lanzar(&["servicio.py", "esperar-drive"], move |a, w, v| {
        if a.borrow().num_cuenta == num && v.is_some_and(|v| v["ev"] == "drive") {
            w.set_sincro(2);
            trabajo::revisar(a, w);
        }
    });
    if let Ok((h, e)) = r {
        a.borrow_mut().conectar = e;
        sistema::soltar_hijo(h);
    }
}
/// Abre Google en el navegador; la respuesta vuelve sola a la aplicacion.
pub fn entrar(a: &Ap, w: &Ventana) {
    a.borrow_mut().conectar = None;
    let num = turno(a);
    error(w, "");
    w.set_paso(1);
    let r = puente::lanzar(&["conectar.py"], move |a, w, v| {
        if a.borrow().num_cuenta != num {
            return;
        }
        match v.as_ref().and_then(|v| v.as_str()) {
            Some("CONECTADO") => {
                a.borrow_mut().conectar = None;
                w.set_paso(2);
                mirar(a, w);
            }
            Some("FALTA_PERMISO") => {
                turno(a);
                w.set_paso(0);
                error(w, "Faltó marcar una casilla. Entra otra vez y marca todas: sin eso no puedo crear ni guardar tus audios.");
            }
            Some(l) if l.starts_with("ESPERANDO ") => a.borrow_mut().pagina = l[10..].into(),
            _ if v.is_none() => {
                w.set_paso(0);
                error(w, "No se completó el inicio de sesión. Inténtalo otra vez.");
            }
            _ => {}
        }
    });
    match r {
        Ok((h, e)) => {
            a.borrow_mut().conectar = e;
            sistema::soltar_hijo(h);
        }
        Err(_) => {
            w.set_paso(0);
            error(w, SIN_MOTOR);
        }
    }
}
pub fn cancelar_entrada(a: &Ap, w: &Ventana) {
    turno(a);
    a.borrow_mut().conectar = None;
    w.set_paso(0);
}
/// Vuelve a la pantalla de inicio, sin cerrar la sesion todavia.
pub fn cambiar(a: &Ap, w: &Ventana) {
    if a.borrow().trabajo.is_some() {
        return;
    }
    cancelar_entrada(a, w);
    if w.get_maquina() != 0 {
        puente::decir(a, "apagar");
        puente::soltar(a, w);
    }
    inicio(w);
}
/// Cierra la sesion de verdad: no queda ningun dato de la cuenta en este equipo.
pub fn olvidar(a: &Ap, w: &Ventana) {
    turno(a);
    {
        let mut ap = a.borrow_mut();
        ap.mem.correo.clear();
        ap.mem.raiz.clear();
        ap.mem.guardar();
    }
    w.set_correo("".into());
    w.set_hay_raiz(false);
    frases::borrar(a, w);
    if let Ok((h, _)) = puente::lanzar(&["servicio.py", "olvidar"], |_, _, _| {}) {
        sistema::soltar_hijo(h);
    }
}
