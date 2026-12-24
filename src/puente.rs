//! Arranca los programas auxiliares (Python) y conversa con ellos por lineas de texto.
use crate::{
    estado::{en_ui, Ap, Puente},
    rutas, sistema, trabajo, Ventana,
};
use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, Result, Write},
    process::{Child, ChildStdin, Stdio},
    sync::Arc,
    time::Instant,
};

/// Arranca `motor/<args[0]>` y manda cada linea que diga a la ventana. Al terminar avisa con None.
pub fn lanzar(args: &[&str], al: impl Fn(&Ap, &Ventana, Option<Value>) + Send + Sync + 'static) -> Result<(Child, Option<ChildStdin>)> {
    let registro = match args {
        [_, "servir", ..] => "ultimo-error.log",
        ["actualizar.py", ..] => "ultimo-error-version.log",
        _ => "ultimo-error-cuenta.log",
    };
    let errores = fs::File::create(rutas::datos().join(registro)).map_or_else(|_| Stdio::null(), Stdio::from);
    let mut hijo = sistema::orden(rutas::python())
        .args(["-X", "utf8", "-B", "-s"])
        .arg(rutas::programa().join("motor").join(args[0]))
        .args(&args[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(errores)
        .spawn()?;
    let entrada = hijo.stdin.take();
    let salida = hijo.stdout.take();
    let al = Arc::new(al);
    std::thread::spawn(move || {
        if let Some(s) = salida {
            for l in BufReader::new(s).lines().map_while(Result::ok) {
                let v = serde_json::from_str(&l).unwrap_or(Value::String(l));
                let al = al.clone();
                en_ui(move |a, w| al(a, w, Some(v)));
            }
        }
        en_ui(move |a, w| al(a, w, None));
    });
    Ok((hijo, entrada))
}

/// Enciende una maquina, para un trabajo o solo para dejarla preparada.
pub fn abrir(a: &Ap, w: &Ventana, que: &str) -> bool {
    let num = {
        let mut ap = a.borrow_mut();
        ap.num += 1;
        ap.num
    };
    match lanzar(&["servicio.py", "servir", que], move |a, w, v| trabajo::suceso(a, w, num, v)) {
        Err(_) => {
            trabajo::fallo(a, w, "MOTOR", true);
            false
        }
        Ok((hijo, entrada)) => {
            a.borrow_mut().puente = Some(Puente { hijo, entrada, num, fase: 0, desde: Instant::now() });
            w.set_maquina(1);
            true
        }
    }
}
/// Manda una orden al puente. Falso si ya no esta.
pub fn decir(a: &Ap, orden: &str) -> bool {
    let mut ap = a.borrow_mut();
    let Some(e) = ap.puente.as_mut().and_then(|p| p.entrada.as_mut()) else { return false };
    writeln!(e, "{orden}").and_then(|_| e.flush()).is_ok()
}
/// El puente ya apago la maquina y se va solo: se le suelta para que el siguiente trabajo abra otro.
pub fn soltar(a: &Ap, w: &Ventana) {
    if let Some(mut p) = a.borrow_mut().puente.take() {
        drop(p.entrada.take());
        sistema::soltar_hijo(p.hijo);
    }
    w.set_maquina(0);
}
