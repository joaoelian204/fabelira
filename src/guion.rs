//! Todo lo que se hace con el texto del guion.
use std::path::PathBuf;

/// Nombre valido para una carpeta de Drive (y del disco), sin simbolos raros y corto.
pub fn nombre_limpio(t: &str) -> String {
    let s: String = t.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s: String = s.trim_matches(|c| c == '.' || c == ' ').chars().take(80).collect();
    s.trim_end().to_string()
}
/// Las primeras palabras de una parte, para el nombre del archivo.
pub fn titulo(t: &str) -> String {
    let s: String = t.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { ' ' }).collect();
    let mut r = String::new();
    for p in s.split_whitespace() {
        if r.chars().count() + p.chars().count() > 38 {
            break;
        }
        if !r.is_empty() {
            r.push(' ');
        }
        r.push_str(p);
    }
    if r.is_empty() {
        "Audio".into()
    } else {
        r
    }
}
pub fn decodificar(b: &[u8]) -> Option<String> {
    let dos = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16(&b.as_chunks::<2>().0.iter().map(|c| f(*c)).collect::<Vec<_>>()).ok();
    if let Some(r) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8(r.to_vec()).ok();
    }
    if let Some(r) = b.strip_prefix(&[0xFF, 0xFE]) {
        return dos(r, u16::from_le_bytes);
    }
    if let Some(r) = b.strip_prefix(&[0xFE, 0xFF]) {
        return dos(r, u16::from_be_bytes);
    }
    if b.contains(&0) {
        return None;
    } // no es texto
    Some(String::from_utf8(b.to_vec()).unwrap_or_else(|_| {
        b.iter()
            .map(|&c| match c {
                0x80 => '€',
                0x85 => '…',
                0x91 => '‘',
                0x92 => '’',
                0x93 => '“',
                0x94 => '”',
                0x96 => '–',
                0x97 => '—',
                c => c as char,
            })
            .collect()
    })) // TXT viejo de Windows
}
pub fn ruta_txt(l: &str) -> Option<PathBuf> {
    let l = l.trim().trim_matches('"'); // Windows copia las rutas entre comillas
    if !l.to_lowercase().ends_with(".txt") {
        return None;
    }
    let p = if let Some(r) = l.strip_prefix("file://") {
        let (mut o, b, mut i) = (Vec::new(), r.as_bytes(), 0);
        while i < b.len() {
            if b[i] == b'%' {
                if let Some(n) = r.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    o.push(n);
                    i += 3;
                    continue;
                }
            }
            o.push(b[i]);
            i += 1;
        }
        let r = String::from_utf8(o).ok()?;
        PathBuf::from(if cfg!(windows) { r.trim_start_matches('/') } else { &r })
    // file:///C:/…
    } else {
        PathBuf::from(l)
    };
    (p.is_absolute() && p.is_file()).then_some(p)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn nombres() {
        assert_eq!(nombre_limpio(" ../El: general/1? "), "El general 1");
        assert_eq!(nombre_limpio(".."), "");
        assert_eq!(nombre_limpio(&"ñ".repeat(200)).chars().count(), 80);
        assert_eq!(titulo("¿Qué pasó? Nadie, nunca lo supo de verdad en aquel lugar"), "Qué pasó Nadie nunca lo supo de verdad");
        assert_eq!(titulo("¡¡!!"), "Audio");
    }
    #[test]
    fn lee_txt() {
        assert_eq!(decodificar("ñandú".as_bytes()).unwrap(), "ñandú");
        assert_eq!(decodificar(&[0xF1, b'a', 0x93]).unwrap(), "ña“");
        assert_eq!(decodificar(&[0xFF, 0xFE, 0xF1, 0]).unwrap(), "ñ");
        assert!(decodificar(&[1, 0, 2]).is_none());
        let p = std::env::temp_dir().join("fabelira ñ.txt");
        std::fs::write(&p, "x").unwrap();
        assert_eq!(ruta_txt(&format!("file://{}", p.display().to_string().replace(' ', "%20").replace('ñ', "%C3%B1"))), Some(p.clone()));
        assert_eq!(ruta_txt(&format!("\"{}\"", p.display())), Some(p.clone()));
        assert_eq!(ruta_txt(&p.display().to_string()), Some(p));
        assert!(ruta_txt("mira esto.txt").is_none());
    }
}
