//! Lo que se le pide al escritorio: abrir programas y enlaces, y mostrar avisos.
use std::{
    ffi::OsStr,
    process::{Child, Command, Stdio},
};

/// Un programa auxiliar. En Windows, sin que asome una consola negra.
pub fn orden(programa: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut o = Command::new(programa);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        o.creation_flags(CREATE_NO_WINDOW);
    }
    o
}
/// Espera al programa por detras, para no dejar procesos terminados sin recoger.
pub fn soltar_hijo(mut h: Child) {
    std::thread::spawn(move || h.wait());
}
fn lanzar(o: &mut Command) {
    if let Ok(h) = o.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        soltar_hijo(h);
    }
}
pub fn abrir(url: &str) {
    if cfg!(windows) {
        lanzar(orden("rundll32").args(["url.dll,FileProtocolHandler", url]));
    } else {
        lanzar(orden("xdg-open").arg(url));
    }
}
pub fn notificar(titulo: &str, texto: &str) {
    if cfg!(windows) {
        // los textos van aparte, como datos: nunca se ejecutan
        let ps = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", include_str!("aviso.ps1")];
        lanzar(orden("powershell").args(ps).env("FABELIRA_TITULO", titulo).env("FABELIRA_TEXTO", texto));
    } else {
        lanzar(orden("notify-send").args(["-a", "Fabelira", "-i", "fabelira", titulo, texto]));
    }
}
