//! La máquina de Google Colab, por su API oficial (colaboratory.googleapis.com, v1beta): encenderla, mandarle archivos, preguntarle
//! cómo va y apagarla. https://developers.google.com/colab/api/reference/rest

use crate::red::{fallo, leer_json, url, Fallo, Red, Res};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
use tungstenite::{client::IntoClientRequest, Message};

/// Siempre el mismo nombre: así nunca puede haber dos máquinas encendidas, y si una quedó olvidada se encuentra.
pub const NOMBRE: &str = "fabelira-movil";

pub struct Maquina {
    red: Red,
    url: String,
    llave: String,
    nucleo: String,
    /// La llave de la máquina caduca: se renueva preguntando otra vez por ella.
    desde: Instant,
}

/// Qué plan de Colab tiene la cuenta y qué tarjetas puede usar.
pub fn plan(red: &Red) -> Res<Value> {
    let s = red.json("GET", &format!("{}/v1beta/subscription", red.sitios.colab), None)?;
    let e = red.json("GET", &format!("{}/v1beta/runtimespecs", red.sitios.colab), None)?;
    let gpus: Vec<&str> = e["runtimeSpecs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| x["eligible"] == true && x["key"]["variant"] == "VARIANT_GPU")
        .filter_map(|x| x["key"]["accelerator"].as_str())
        .collect();
    let plan = match s["tier"].as_str() {
        Some("SUBSCRIPTION_TIER_FREE") => "gratis",
        Some("SUBSCRIPTION_TIER_PRO") => "pro",
        Some("SUBSCRIPTION_TIER_PRO_PLUS") => "pro+",
        _ => "",
    };
    Ok(json!({ "plan": plan, "gpus": gpus }))
}

fn direccion(red: &Red) -> String {
    format!("{}/v1beta/runtimes/{NOMBRE}", red.sitios.colab)
}

/// Apaga la máquina, si hay una. Se insiste, incluso al cancelar: dejarla encendida gasta el tiempo de la persona.
pub fn apagar(red: &Red) -> bool {
    for i in 0..4u32 {
        match red.google("DELETE", &direccion(red), &[], None) {
            Ok(_) => return true,
            Err(e) if e.det.starts_with("404") => return true,
            Err(_) => std::thread::sleep(red.segundo * (1 + 2 * i)),
        }
    }
    false
}

/// Pide una máquina. `None` si ahora no hay ninguna libre.
/// La máquina, o por qué Google no la da todavía.
fn pedir(red: &Red) -> Res<Result<Value, String>> {
    let pide = json!({ "runtimeSpec": { "variant": "VARIANT_GPU", "accelerator": "T4", "shape": "SHAPE_STANDARD" } });
    let mut o = match red.json("POST", &format!("{}/v1beta/runtimes?runtimeId={NOMBRE}", red.sitios.colab), Some(&pide)) {
        Err(e) if e.cod == "GOOGLE" => return Ok(Err(e.det)),
        r => r?,
    };
    let fin = Instant::now() + red.segundo * 240;
    while o["done"] != true {
        red.cancelado()?;
        if Instant::now() > fin {
            return Ok(Err("lento".into()));
        }
        let n = o["name"].as_str().unwrap_or_default().to_string();
        if !n.starts_with("operations/") {
            return fallo("COLAB", "operación sin nombre");
        }
        red.esperar(1.0)?;
        o = red.reintenta(|| red.json("GET", &format!("{}/v1beta/{n}:wait?timeout=10s", red.sitios.colab), None))?;
    }
    if o["error"].is_object() {
        let e = &o["error"];
        let razon = e["details"].as_array().into_iter().flatten().find_map(|d| d["reason"].as_str()).unwrap_or("");
        return match e["code"].as_i64() {
            // quedó una de antes: se apaga y se pide otra
            Some(6) => {
                apagar(red);
                Ok(Err("había otra".into()))
            }
            // sin cupo, no se puede ahora mismo, o el servicio no contesta
            Some(c @ (4 | 8 | 9 | 14)) => Ok(Err(format!("{c} {razon} {}", e["message"].as_str().unwrap_or("")))),
            Some(7) => fallo("RECHAZADO", razon),
            c => fallo("COLAB", format!("{c:?} {razon}")),
        };
    }
    Ok(Ok(o["response"].clone()))
}

impl Maquina {
    /// Enciende una máquina con T4. Si Colab no tiene ninguna libre, sigue probando unos minutos.
    pub fn encender(red: &Red, espera: &mut dyn FnMut(u32, &str)) -> Res<Self> {
        apagar(red);
        let fin = Instant::now() + red.segundo * 300;
        let mut n = 0;
        let r = loop {
            red.cancelado()?;
            let porque = match pedir(red)? {
                Ok(r) => break r,
                Err(p) => p,
            };
            if Instant::now() > fin {
                return fallo("SIN_GPU", porque);
            }
            n += 1;
            espera(n, &porque);
            red.esperar(20.0)?;
        };
        let mut m = Self { red: red.clone(), url: String::new(), llave: String::new(), nucleo: String::new(), desde: Instant::now() };
        if m.conexion(&r).is_err() {
            m.renovar()?;
        }
        Ok(m)
    }

    fn conexion(&mut self, r: &Value) -> Res<()> {
        let c = &r["connectionInfo"];
        let (Some(u), Some(k)) = (c["url"].as_str(), c["token"].as_str()) else { return fallo("COLAB", "máquina sin dirección") };
        self.url = u.trim_end_matches('/').into();
        self.llave = k.into();
        self.desde = Instant::now();
        Ok(())
    }

    pub fn renovar(&mut self) -> Res<()> {
        match self.red.reintenta(|| self.red.json("GET", &direccion(&self.red), None)) {
            Ok(r) => self.conexion(&r),
            Err(e) if e.det.starts_with("404") => fallo("MAQUINA_PERDIDA", ""),
            Err(e) => Err(e),
        }
    }

    /// Una petición a la máquina. `None` si lo que se pide no existe.
    fn pide(&mut self, metodo: &str, ruta: &str, json: Option<&Value>) -> Res<Option<Value>> {
        if self.desde.elapsed() > Duration::from_secs(600) {
            self.renovar()?;
        }
        for vez in 0..2 {
            let mut c = vec![("X-Colab-Runtime-Proxy-Token", self.llave.as_str())];
            if json.is_some() {
                c.push(("Content-Type", "application/json"));
            }
            let mut r = self.red.suelta(metodo, &format!("{}{ruta}", self.url), &c, json.map(|j| j.to_string().into_bytes()))?;
            match r.status().as_u16() {
                200..=299 => return leer_json(&mut r).map(Some),
                404 => return Ok(None),
                401 | 403 if vez == 0 => self.renovar()?,
                s => return fallo("GOOGLE", format!("máquina {s}")),
            }
        }
        fallo("GOOGLE", "máquina")
    }

    /// Deja un archivo en la carpeta de Fabelira de la máquina.
    pub fn subir(&mut self, nombre: &str, datos: &[u8]) -> Res<()> {
        let red = self.red.clone();
        let ruta = format!("content/fabelira/{nombre}");
        let j = json!({ "name": nombre, "path": ruta, "type": "file", "format": "base64", "content": B64.encode(datos), "chunk": 1 });
        match red.reintenta(|| {
            self.pide("PUT", &format!("/api/contents/{}", ruta.split('/').map(url).collect::<Vec<_>>().join("/")), Some(&j))
        })? {
            Some(_) => Ok(()),
            None => fallo("COLAB", "falta la carpeta"),
        }
    }

    /// Trae un archivo grande directo al disco, sin tenerlo entero en la memoria del teléfono.
    pub fn bajar(&mut self, nombre: &str, ruta: &std::path::Path) -> Res<()> {
        if self.desde.elapsed() > Duration::from_secs(600) {
            self.renovar()?;
        }
        let c = [("X-Colab-Runtime-Proxy-Token", self.llave.as_str())];
        let mut r = self.red.suelta("GET", &format!("{}/files/content/fabelira/{}", self.url, url(nombre)), &c, None)?;
        if r.status().as_u16() != 200 {
            return fallo("GOOGLE", format!("máquina {}", r.status().as_u16()));
        }
        let mal = |e: std::io::Error| Fallo { cod: "RED", det: e.kind().to_string() };
        let nuevo = ruta.with_extension("nuevo");
        let mut f = std::fs::File::create(&nuevo).map_err(mal)?;
        std::io::copy(&mut r.body_mut().as_reader(), &mut f).map_err(mal)?;
        std::fs::rename(&nuevo, ruta).map_err(mal)
    }

    /// Trae un archivo de texto. `None` si todavía no existe.
    pub fn leer(&mut self, nombre: &str) -> Res<Option<String>> {
        let Some(r) = self.pide("GET", &format!("/api/contents/content/fabelira/{}?content=1", url(nombre)), None)? else {
            return Ok(None);
        };
        let c = &r["content"];
        Ok(match (r["format"].as_str(), c.as_str()) {
            (Some("base64"), Some(t)) => {
                let t: String = t.split_whitespace().collect();
                B64.decode(t).ok().and_then(|b| String::from_utf8(b).ok())
            }
            (_, Some(t)) => Some(t.into()),
            _ if c.is_null() => None,
            _ => Some(c.to_string()),
        })
    }

    /// Ejecuta unas líneas de Python en la máquina, como una celda de un cuaderno, y devuelve lo que escriben.
    pub fn ejecutar(&mut self, codigo: &str, tope: Duration) -> Res<String> {
        if self.nucleo.is_empty() {
            let r = self.pide("POST", "/api/kernels", Some(&json!({ "name": "python3" })))?;
            self.nucleo = r.as_ref().and_then(|r| r["id"].as_str()).unwrap_or_default().into();
            if self.nucleo.is_empty() {
                return fallo("COLAB", "sin núcleo");
            }
        }
        let mal = |e: tungstenite::Error| Fallo { cod: "RED", det: format!("canal: {}", clase(&e)) };
        let dir = format!("ws{}/api/kernels/{}/channels?session_id=fabelira", self.url.trim_start_matches("http"), url(&self.nucleo));
        let mut p = dir.into_client_request().map_err(mal)?;
        let llave = self.llave.parse().map_err(|_| Fallo { cod: "INTERNO", det: "llave".into() })?;
        p.headers_mut().insert("X-Colab-Runtime-Proxy-Token", llave);
        p.headers_mut().insert("User-Agent", crate::red::AGENTE.parse().expect("texto fijo"));
        let casa = p.uri().host().unwrap_or_default().to_string();
        let puerto = p.uri().port_u16().unwrap_or(if self.url.starts_with("https") { 443 } else { 80 });
        let t = conectar(&casa, puerto)?;
        t.set_write_timeout(Some(Duration::from_secs(20))).and(t.set_read_timeout(Some(Duration::from_secs(20)))).ok();
        let espera = t.try_clone().map_err(|_| Fallo { cod: "INTERNO", det: "canal".into() })?;
        let (mut ws, _) = tungstenite::client_tls(p, t).map_err(|e| match e {
            tungstenite::HandshakeError::Failure(e) => mal(e),
            _ => Fallo { cod: "RED", det: "canal lento".into() },
        })?;
        let id = format!("fabelira-{}", std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos());
        let m = json!({
            "header": { "msg_id": id, "msg_type": "execute_request", "username": "fabelira", "session": "fabelira", "date": "", "version": "5.3" },
            "parent_header": {}, "metadata": {}, "channel": "shell", "buffers": [],
            "content": { "code": codigo, "silent": false, "store_history": false, "user_expressions": {}, "allow_stdin": false, "stop_on_error": true }
        });
        ws.send(Message::text(m.to_string())).map_err(mal)?;
        // lecturas cortas, para que cancelar se note enseguida
        espera.set_read_timeout(Some(Duration::from_millis(500))).ok();
        let fin = Instant::now() + tope;
        let mut sale = String::new();
        loop {
            self.red.cancelado()?;
            if Instant::now() > fin {
                return fallo("RED", "la máquina no contesta");
            }
            let t = match ws.read() {
                Ok(Message::Text(t)) => t,
                Ok(_) => continue,
                Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                    continue
                }
                Err(e) => return Err(mal(e)),
            };
            let Ok(v) = serde_json::from_str::<Value>(&t) else { continue };
            if v["parent_header"]["msg_id"] != id.as_str() {
                continue;
            }
            match v["header"]["msg_type"].as_str().or(v["msg_type"].as_str()) {
                Some("stream") => sale.push_str(v["content"]["text"].as_str().unwrap_or("")),
                Some("error") => {
                    return fallo("COLAB", v["content"]["evalue"].as_str().unwrap_or("").chars().take(200).collect::<String>())
                }
                Some("status") if v["content"]["execution_state"] == "idle" => {
                    let _ = ws.close(None);
                    return Ok(sale);
                }
                _ => {}
            }
        }
    }
}

fn conectar(casa: &str, puerto: u16) -> Res<TcpStream> {
    let mal = |_| Fallo { cod: "RED", det: "canal".into() };
    let mut ult = fallo("RED", "canal");
    for d in (casa, puerto).to_socket_addrs().map_err(mal)? {
        match TcpStream::connect_timeout(&d, Duration::from_secs(15)) {
            Ok(t) => return Ok(t),
            Err(e) => ult = Err(mal(e)),
        }
    }
    ult
}

/// Qué clase de error fue, sin la dirección ni la llave.
fn clase(e: &tungstenite::Error) -> String {
    match e {
        tungstenite::Error::Http(r) => format!("http {}", r.status().as_u16()),
        tungstenite::Error::Io(e) => e.kind().to_string(),
        tungstenite::Error::Tls(_) => "tls".into(),
        _ => "cortado".into(),
    }
}
