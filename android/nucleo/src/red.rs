//! Las peticiones a Google. La llave de acceso solo vive en memoria: nunca se escribe en disco ni en un mensaje de error.

use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ureq::http::{Request, Response};
use ureq::{Agent, Body, RequestExt};

/// Con qué nombre se presenta Fabelira ante Google: el suyo.
pub const AGENTE: &str = concat!("Fabelira-Android/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, PartialEq)]
pub struct Fallo {
    pub cod: &'static str,
    pub det: String,
}

pub type Res<T> = Result<T, Fallo>;

pub fn fallo<T>(cod: &'static str, det: impl Into<String>) -> Res<T> {
    Err(Fallo { cod, det: det.into() })
}

/// Las direcciones de Google. En las pruebas apuntan a un servidor de mentira.
#[derive(Clone)]
pub struct Sitios {
    pub colab: String,
    pub drive: String,
}

impl Default for Sitios {
    fn default() -> Self {
        Self { colab: "https://colaboratory.googleapis.com".into(), drive: "https://www.googleapis.com".into() }
    }
}

#[derive(Clone)]
pub struct Red {
    agente: Agent,
    llave: Arc<Mutex<String>>,
    parar: Arc<AtomicBool>,
    pub sitios: Sitios,
    /// Cuánto dura "un segundo" de espera. En las pruebas, casi nada.
    pub segundo: Duration,
}

impl Red {
    pub fn nueva(sitios: Sitios, llave: Arc<Mutex<String>>, parar: Arc<AtomicBool>) -> Self {
        // `ring` pesa mucho menos que la otra opción; si ya estaba puesto no pasa nada, es el mismo
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let agente = Agent::config_builder()
            .http_status_as_error(false)
            .user_agent(AGENTE)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(120)))
            .build()
            .new_agent();
        Self { agente, llave, parar, sitios, segundo: Duration::from_secs(1) }
    }

    pub fn cancelado(&self) -> Res<()> {
        if self.parar.load(Ordering::SeqCst) {
            return fallo("CANCELADO", "");
        }
        Ok(())
    }

    /// Espera sin gastar batería, pero deja de esperar en cuanto se cancela.
    pub fn esperar(&self, segundos: f64) -> Res<()> {
        let fin = Instant::now() + self.segundo.mul_f64(segundos);
        loop {
            self.cancelado()?;
            let queda = fin.saturating_duration_since(Instant::now());
            if queda.is_zero() {
                return Ok(());
            }
            std::thread::sleep(queda.min(Duration::from_millis(200)));
        }
    }

    /// Una petición cualquiera, sin la llave de Google.
    pub fn suelta(&self, metodo: &str, url: &str, cabeceras: &[(&str, &str)], cuerpo: Option<Vec<u8>>) -> Res<Response<Body>> {
        let mut p = Request::builder().method(metodo).uri(url);
        for (k, v) in cabeceras {
            p = p.header(*k, *v);
        }
        let mal = |e: ureq::http::Error| Fallo { cod: "INTERNO", det: e.to_string() };
        let r = match cuerpo {
            Some(b) => self.agente.run(p.body(b).map_err(mal)?),
            None if metodo == "DELETE" => p.body(()).map_err(mal)?.with_agent(&self.agente).run(),
            None => self.agente.run(p.body(()).map_err(mal)?),
        };
        r.map_err(|e| Fallo { cod: "RED", det: sin_direccion(&e) })
    }

    /// Una petición a Google con la llave de la cuenta. Devuelve la respuesta ya comprobada.
    pub fn google(&self, metodo: &str, url: &str, cabeceras: &[(&str, &str)], json: Option<&Value>) -> Res<Response<Body>> {
        let llave = self.llave.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if llave.is_empty() {
            return fallo("SIN_SESION", "");
        }
        let llave = format!("Bearer {llave}");
        let mut c = vec![("Authorization", llave.as_str()), ("Accept", "application/json")];
        c.extend_from_slice(cabeceras);
        if json.is_some() {
            c.push(("Content-Type", "application/json; charset=utf-8"));
        }
        let mut r = self.suelta(metodo, url, &c, json.map(|j| j.to_string().into_bytes()))?;
        let s = r.status().as_u16();
        if (200..300).contains(&s) {
            return Ok(r);
        }
        let t = r.body_mut().read_to_string().unwrap_or_default();
        fallo(motivo(s, &t), format!("{s} {}", resumen(&t)))
    }

    pub fn json(&self, metodo: &str, url: &str, json: Option<&Value>) -> Res<Value> {
        leer_json(&mut self.google(metodo, url, &[], json)?)
    }

    /// Repite un paso que falló por la conexión. Lo que no se arregla repitiendo, sale a la primera.
    pub fn reintenta<T>(&self, mut f: impl FnMut() -> Res<T>) -> Res<T> {
        for espera in [1.0, 3.0, 6.0] {
            match f() {
                Err(e) if matches!(e.cod, "RED" | "GOOGLE") => self.esperar(espera)?,
                r => return r,
            }
        }
        f()
    }
}

pub fn leer_json(r: &mut Response<Body>) -> Res<Value> {
    let t = r.body_mut().with_config().limit(64 << 20).read_to_string().map_err(|e| Fallo { cod: "RED", det: sin_direccion(&e) })?;
    if t.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&t).map_err(|_| Fallo { cod: "GOOGLE", det: "respuesta que no se entiende".into() })
}

/// Las direcciones de subida valen por sí solas: que no salgan en un mensaje de error.
fn sin_direccion(e: &ureq::Error) -> String {
    let t = e.to_string();
    t.split_whitespace().filter(|p| !p.contains("://")).collect::<Vec<_>>().join(" ")
}

fn motivo(estado: u16, t: &str) -> &'static str {
    let hay = |x: &str| t.contains(x);
    match estado {
        401 => "SIN_SESION",
        _ if hay("storageQuotaExceeded") => "LLENO",
        _ if hay("SCOPE_INSUFFICIENT") || hay("insufficientPermissions") => "FALTA_PERMISO",
        _ if hay("SERVICE_DISABLED") || hay("accessNotConfigured") => "SIN_API",
        429 | 500..=599 => "GOOGLE",
        _ => "RECHAZADO",
    }
}

fn resumen(t: &str) -> String {
    let v: Value = serde_json::from_str(t).unwrap_or(Value::Null);
    v["error"]["message"].as_str().unwrap_or("").chars().take(240).collect()
}

/// Para poner un texto dentro de una dirección.
pub fn url(t: &str) -> String {
    t.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}
