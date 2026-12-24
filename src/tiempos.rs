//! Cuanto falta: se empieza con una estimacion y se aprende de cada trabajo.
use crate::memoria::Memoria;

/// Fases en orden, con lo que suelen tardar la primera vez.
pub const FASES: [(&str, f64); 6] =
    [("maquina", 10.0), ("instalando", 20.0), ("modelos", 60.0), ("cargando", 75.0), ("generando", 0.0), ("guardando", 5.0)];
pub const GENERANDO: usize = 4;

pub fn posicion(fase: &str) -> Option<usize> {
    FASES.iter().position(|x| x.0 == fase)
}
/// La etapa que se dibuja en pantalla: descargar y cargar la voz se ven como una sola.
pub fn etapa(fase: usize) -> i32 {
    [0, 1, 2, 2, 3, 4][fase.min(5)]
}
pub fn normal(m: &Memoria, fase: &str) -> f64 {
    let de_fabrica = posicion(fase).map_or(10.0, |i| FASES[i].1);
    m.tiempos.get(fase).copied().unwrap_or(de_fabrica).clamp(1.0, 900.0)
}
/// Las voces se crean en tandas de 16 tomas (dos por trozo) y cada tanda tarda casi lo mismo tenga 1 trozo u 8.
pub fn tandas(letras: f64) -> f64 {
    (letras / 150.0 / 8.0).ceil().max(1.0)
}
pub fn crear(m: &Memoria, letras: f64) -> f64 {
    tandas(letras) * m.tiempos.get("tanda").copied().unwrap_or(45.0).clamp(5.0, 300.0)
}
pub fn encender(m: &Memoria, desde: usize) -> f64 {
    FASES[desde.min(GENERANDO)..GENERANDO].iter().map(|f| normal(m, f.0)).sum()
}
pub fn total(m: &Memoria, letras: f64) -> f64 {
    encender(m, 0) + crear(m, letras) + normal(m, "guardando")
}
pub fn aprender(m: &mut Memoria, clave: &str, v: f64) {
    let n = m.tiempos.get(clave).map_or(v, |x| x * 0.6 + v * 0.4);
    m.tiempos.insert(clave.into(), n);
}
pub fn texto(s: f64) -> String {
    let s = s.max(0.0).round() as i64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
    }
}
/// Para lo que falta: de 5 en 5 segundos, que un numero bailando no ayuda.
pub fn aproximado(s: f64) -> String {
    texto((s / 5.0).ceil() * 5.0)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn textos() {
        assert_eq!(texto(59.4), "59 s");
        assert_eq!(texto(61.0), "1 min 01 s");
        assert_eq!(texto(3720.0), "1 h 02 min");
        assert_eq!(aproximado(41.0), "45 s");
    }
    #[test]
    fn aprende_y_estima() {
        let mut m = Memoria::default();
        let antes = total(&m, 900.0);
        aprender(&mut m, "tanda", 20.0);
        assert!(total(&m, 900.0) < antes);
        assert_eq!(tandas(1201.0), 2.0);
        assert!(encender(&m, 2) < encender(&m, 0));
    }
}
