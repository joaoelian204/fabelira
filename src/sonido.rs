//! Las muestras de voz: se oyen al momento porque vienen con el programa.
use crate::{estado::Ap, rutas, sistema, Ventana};
use slint::{ComponentHandle, Timer, Weak};
use std::{
    fs,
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
    if w.get_sonando() == id {
        return parar(a, w);
    }
    parar(a, w);
    let idioma = crate::idioma::IDIOMAS.get(w.get_idioma_voces() as usize).map_or("es", |(c, _)| c);
    let destino = rutas::datos().join("muestra.wav");
    let hay = [idioma, "es"].iter().any(|k| desplegar(&rutas::recurso("muestras").join(format!("{id}-{k}.ogg")), &destino).is_some());
    if hay {
        tocar(a, w, id, &destino);
    }
}
/// Las muestras vienen comprimidas para que el programa pese poco. Los reproductores del sistema no leen todos ese formato: se les da un WAV.
fn desplegar(ogg: &Path, wav: &Path) -> Option<()> {
    let mut lee = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(fs::read(ogg).ok()?)).ok()?;
    let (canales, ritmo) = (u32::from(lee.ident_hdr.audio_channels), lee.ident_hdr.audio_sample_rate);
    let mut datos = Vec::new();
    while let Some(p) = lee.read_dec_packet_itl().ok()? {
        datos.extend(p.iter().flat_map(|x| x.to_le_bytes()));
    }
    let n = datos.len() as u32;
    let mut b = Vec::with_capacity(datos.len() + 44);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    for x in [16, 1 | (canales << 16), ritmo, ritmo * canales * 2, (canales * 2) | (16 << 16)] {
        b.extend(x.to_le_bytes());
    }
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    b.extend(datos);
    fs::write(wav, b).ok()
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

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn cada_voz_tiene_su_muestra_en_cada_idioma() {
        let wav = std::env::temp_dir().join(format!("fabelira-muestra-{}.wav", std::process::id()));
        for v in serde_json::from_str::<Vec<serde_json::Value>>(include_str!("../recursos/voces.json")).unwrap() {
            for (k, _) in crate::idioma::IDIOMAS {
                let ogg = format!("{}/recursos/muestras/{}-{k}.ogg", env!("CARGO_MANIFEST_DIR"), v["id"].as_str().unwrap());
                assert!(desplegar(Path::new(&ogg), &wav).is_some(), "{ogg}");
                let b = fs::read(&wav).unwrap();
                let ritmo = u32::from_le_bytes(b[24..28].try_into().unwrap());
                assert!(ritmo == 24000 && (b.len() as u32 - 44) / 2 > ritmo * 3, "{ogg}: muy corta");
            }
        }
        let _ = fs::remove_file(wav);
    }
}
