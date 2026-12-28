//! Google Drive por su API oficial, con el permiso `drive.file`: solo ve lo que creó Fabelira, nunca el resto del Drive.

use crate::red::{fallo, url, Fallo, Red, Res};
use serde_json::{json, Map, Value};

const CARPETA: &str = "application/vnd.google-apps.folder";

pub struct Carpeta {
    pub id: String,
    pub nombre: String,
}

fn archivos(red: &Red) -> String {
    format!("{}/drive/v3/files", red.sitios.drive)
}

fn comillas(t: &str) -> String {
    format!("'{}'", t.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// El correo de la cuenta, para enseñarlo en Ajustes. De paso comprueba que Drive contesta.
pub fn correo(red: &Red) -> Res<String> {
    let r = red.reintenta(|| red.json("GET", &format!("{}/drive/v3/about?fields=user(emailAddress)", red.sitios.drive), None))?;
    Ok(r["user"]["emailAddress"].as_str().unwrap_or("").into())
}

pub fn lista(red: &Red, q: &str) -> Res<Vec<Value>> {
    let (mut sal, mut sigue) = (vec![], String::new());
    loop {
        let campos = url("nextPageToken,files(id,name,md5Checksum)");
        let mut u = format!("{}?q={}&fields={campos}&pageSize=1000", archivos(red), url(q));
        if !sigue.is_empty() {
            u += &format!("&pageToken={}", url(&sigue));
        }
        let r = red.reintenta(|| red.json("GET", &u, None))?;
        sal.extend(r["files"].as_array().cloned().unwrap_or_default());
        match r["nextPageToken"].as_str() {
            Some(t) if !t.is_empty() => sigue = t.into(),
            _ => return Ok(sal),
        }
    }
}

fn crea(red: &Red, nombre: &str, padre: &str) -> Res<String> {
    let j = json!({ "name": nombre, "mimeType": CARPETA, "parents": [padre] });
    let r = red.json("POST", &format!("{}?fields=id", archivos(red)), Some(&j))?;
    r["id"].as_str().map(Into::into).ok_or(Fallo { cod: "GOOGLE", det: "carpeta sin id".into() })
}

/// La carpeta del proyecto dentro de `Fabelira`, siempre nueva: si el nombre ya se usó, le pone (2), (3)...
pub fn carpeta(red: &Red, nombre: &str) -> Res<Carpeta> {
    let r = lista(red, &format!("name = 'Fabelira' and mimeType = '{CARPETA}' and 'root' in parents and trashed = false"))?;
    let raiz = match r.first().and_then(|x| x["id"].as_str()) {
        Some(i) => i.to_string(),
        None => crea(red, "Fabelira", "root")?,
    };
    let hay = lista(red, &format!("{} in parents and mimeType = '{CARPETA}' and trashed = false", comillas(&raiz)))?;
    let usado = |n: &str| hay.iter().any(|x| x["name"] == n);
    let nombre = std::iter::once(nombre.to_string())
        .chain((2..).map(|i| format!("{nombre} ({i})")))
        .find(|n| !usado(n))
        .expect("la lista no se acaba");
    Ok(Carpeta { id: crea(red, &nombre, &raiz)?, nombre })
}

/// Una dirección de subida de un solo uso por archivo. A la máquina solo le llegan estas, nunca la sesión.
/// Si el archivo ya estaba (un reintento), lo reemplaza en vez de duplicarlo.
pub fn direcciones(red: &Red, carpeta: &str, nombres: &[String], tipo: &str) -> Res<Map<String, Value>> {
    let ya = lista(red, &format!("{} in parents and trashed = false", comillas(carpeta)))?;
    let mut sal = Map::new();
    for n in nombres {
        let base = format!("{}/upload/drive/v3/files", red.sitios.drive);
        let fin = format!("?uploadType=resumable&fields={}", url("id,name,size,md5Checksum"));
        let (m, u, j) = match ya.iter().find(|x| x["name"] == n.as_str()).and_then(|x| x["id"].as_str()) {
            Some(id) => ("PATCH", format!("{base}/{}{fin}", url(id)), json!({})),
            None => ("POST", format!("{base}{fin}"), json!({ "name": n, "parents": [carpeta], "mimeType": tipo })),
        };
        let r = red.reintenta(|| red.google(m, &u, &[("X-Upload-Content-Type", tipo)], Some(&j)))?;
        match r.headers().get("location").and_then(|v| v.to_str().ok()) {
            Some(l) => sal.insert(n.clone(), l.into()),
            None => return fallo("GOOGLE", "sin dirección de subida"),
        };
    }
    Ok(sal)
}

/// Manda a la papelera de Drive la carpeta de un proyecto. No borra para siempre: Google la guarda allí 30 días.
/// Si ya no estaba, también vale.
pub fn a_la_papelera(red: &Red, carpeta: &str) -> Res<()> {
    let u = format!("{}/{}?fields=id", archivos(red), url(carpeta));
    red.reintenta(|| match red.json("PATCH", &u, Some(&json!({ "trashed": true }))) {
        Err(e) if e.det.starts_with("404") => Ok(()),
        r => r.map(|_| ()),
    })
}

pub fn subir_texto(red: &Red, carpeta: &str, nombre: &str, texto: &str) -> Res<()> {
    let d = direcciones(red, carpeta, &[nombre.to_string()], "text/plain")?;
    let u = d[nombre].as_str().unwrap_or_default();
    red.reintenta(|| match red.suelta("PUT", u, &[], Some(texto.as_bytes().to_vec()))?.status().as_u16() {
        200..=299 => Ok(()),
        s => fallo("GOOGLE", format!("guion {s}")),
    })
}
