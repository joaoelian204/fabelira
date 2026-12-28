//! Un Google de mentira en esta misma computadora: se prueba el recorrido entero sin gastar una máquina ni usar ninguna cuenta.

use fabelira_nucleo::red::{Fallo, Red, Sitios};
use fabelira_nucleo::trabajo::{preparar_sh, Sesion};
use fabelira_nucleo::{colab, encargo};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LLAVE: &str = "llave-secreta-de-prueba";

#[derive(Default)]
struct Google {
    puerto: u16,
    encendida: bool,
    creadas: u32,
    apagadas: u32,
    sin_cupo: u32,
    olvidada: bool,
    sin_permiso: bool,
    falla_generar: bool,
    lento: bool,
    cortes: u32,
    caduca: bool,
    renovadas: u32,
    vistas: u32,
    perdida: bool,
    subidos: Vec<String>,
    lanzado: u32,
    trabajo: Value,
    problemas: Vec<String>,
}

type G = Arc<Mutex<Google>>;

fn responde(t: &mut TcpStream, s: u16, mas: &str, cuerpo: &str) {
    let _ = write!(t, "HTTP/1.1 {s} X\r\nContent-Length: {}\r\nConnection: close\r\n{mas}\r\n{cuerpo}", cuerpo.len());
}

fn canal(t: TcpStream, g: &G) {
    let mut ws = tungstenite::accept(t).unwrap();
    while let Ok(m) = ws.read() {
        let Ok(m) = m.to_text().map(str::to_string) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&m) else { continue };
        if v["content"]["code"].as_str().unwrap().contains("preparar.sh") {
            g.lock().unwrap().lanzado += 1;
        }
        let id = &v["header"]["msg_id"];
        for (tipo, c) in [("stream", json!({ "text": "@@bien@@\n" })), ("status", json!({ "execution_state": "idle" }))] {
            let m = json!({ "header": { "msg_type": tipo }, "parent_header": { "msg_id": id }, "content": c });
            ws.send(tungstenite::Message::text(m.to_string())).unwrap();
        }
    }
}

fn atiende(mut t: TcpStream, g: G) {
    let mut b = [0u8; 4096];
    let n = t.peek(&mut b).unwrap_or(0);
    if String::from_utf8_lossy(&b[..n]).to_lowercase().contains("upgrade: websocket") {
        return canal(t, &g);
    }
    let mut r = BufReader::new(t.try_clone().unwrap());
    let mut l = String::new();
    r.read_line(&mut l).unwrap();
    let (metodo, ruta) = {
        let mut p = l.split(' ');
        (p.next().unwrap_or("").to_string(), p.next().unwrap_or("").to_string())
    };
    let (mut largo, mut cab) = (0, String::new());
    loop {
        let mut l = String::new();
        if r.read_line(&mut l).unwrap_or(0) < 3 {
            break;
        }
        let l = l.to_lowercase();
        if let Some(n) = l.strip_prefix("content-length:") {
            largo = n.trim().parse().unwrap();
        }
        cab += &l;
    }
    let mut c = vec![0; largo];
    r.read_exact(&mut c).unwrap();
    let c = String::from_utf8_lossy(&c).to_string();
    let mut g = g.lock().unwrap();
    if !cab.contains("user-agent: fabelira-android/") {
        g.problemas.push(format!("no se presenta: {ruta}"));
    }
    let con_llave = cab.contains(&format!("authorization: bearer {LLAVE}"));
    if con_llave == (ruta.starts_with("/maquina") || ruta.starts_with("/sube")) {
        g.problemas.push(format!("llave mal puesta: {ruta}"));
    }
    if c.contains(LLAVE) {
        g.problemas.push(format!("llave dentro de {ruta}"));
    }
    let casa = format!("http://127.0.0.1:{}", g.puerto);
    let maquina = json!({ "name": "runtimes/x", "connectionInfo": { "url": format!("{casa}/maquina"), "token": "de-la-maquina", "expireTime": "x" } });
    let camino = ruta.split('?').next().unwrap();
    let (s, v) = match (metodo.as_str(), camino) {
        ("GET", "/v1beta/subscription") => (200, json!({ "tier": "SUBSCRIPTION_TIER_PRO" })),
        ("GET", "/v1beta/runtimespecs") => (
            200,
            json!({ "runtimeSpecs": [
            { "key": { "variant": "VARIANT_GPU", "accelerator": "T4" }, "eligible": true },
            { "key": { "variant": "VARIANT_GPU", "accelerator": "A100" }, "eligible": false },
            { "key": { "variant": "VARIANT_CPU", "accelerator": "NONE" }, "eligible": true }] }),
        ),
        ("POST", "/v1beta/runtimes") => {
            assert!(ruta.contains("runtimeId=fabelira-movil"));
            if g.olvidada {
                (200, json!({ "name": "operations/1", "done": true, "error": { "code": 6 } }))
            } else if g.sin_cupo > 0 {
                g.sin_cupo -= 1;
                (200, json!({ "name": "operations/1", "done": true, "error": { "code": 9, "details": [{ "reason": "SIN_CUPO" }] } }))
            } else {
                if g.encendida {
                    g.problemas.push("dos máquinas a la vez".into());
                }
                (g.encendida, g.creadas, g.vistas, g.trabajo) = (true, g.creadas + 1, 0, Value::Null);
                (200, json!({ "name": "operations/1", "done": false }))
            }
        }
        ("GET", "/v1beta/operations/1:wait") => (200, json!({ "name": "operations/1", "done": true, "response": maquina })),
        ("GET", "/v1beta/runtimes/fabelira-movil") => {
            g.renovadas += 1;
            g.caduca = false;
            (200, maquina)
        }
        ("DELETE", "/v1beta/runtimes/fabelira-movil") => {
            let habia = g.encendida || g.olvidada;
            g.apagadas += u32::from(g.encendida);
            (g.encendida, g.olvidada) = (false, false);
            if habia {
                (200, json!({}))
            } else {
                (404, json!({ "error": { "message": "no hay" } }))
            }
        }
        (_, r) if r.starts_with("/maquina") && !cab.contains("x-colab-runtime-proxy-token: de-la-maquina") => (400, json!({})),
        (_, r) if r.starts_with("/maquina") && g.perdida && !g.encendida => (404, json!({})),
        (_, r) if r.starts_with("/maquina") && g.caduca => (401, json!({})),
        ("POST", "/maquina/api/kernels") => (201, json!({ "id": "n1" })),
        ("PUT", r) if r.starts_with("/maquina/api/contents/content/fabelira/") => {
            let n = r.rsplit('/').next().unwrap().to_string();
            if n == "trabajo.json" {
                use base64::Engine;
                let v: Value = serde_json::from_str(&c).unwrap();
                let b = base64::engine::general_purpose::STANDARD.decode(v["content"].as_str().unwrap()).unwrap();
                if String::from_utf8_lossy(&b).contains(LLAVE) {
                    g.problemas.push("la llave llegó a la máquina".into());
                }
                g.trabajo = serde_json::from_slice(&b).unwrap();
                g.vistas = g.vistas.min(1);
            }
            g.subidos.push(n);
            (201, json!({}))
        }
        ("GET", "/maquina/api/contents/content/fabelira/estado.json") => {
            g.vistas += 1;
            if g.cortes > 0 && g.vistas > 1 {
                g.cortes -= 1;
                (500, json!({}))
            } else {
                let n = g.trabajo["num"].clone();
                let e = match g.vistas {
                    1 => json!({ "fase": "cargando", "t": 1 }),
                    _ if g.trabajo.is_null() => json!({ "fase": "libre", "num": 0 }),
                    _ if g.falla_generar => json!({ "fase": "error", "num": n, "error": "RuntimeError: x" }),
                    2 | 3 => json!({ "fase": "generando", "num": n, "hecho": 5, "total": 10, "parte": 1, "partes": 1, "t": g.vistas }),
                    _ if g.lento => {
                        json!({ "fase": "generando", "num": n, "hecho": 5, "total": 10, "parte": 1, "partes": 1, "t": g.vistas })
                    }
                    _ => json!({ "fase": "hecho", "num": n, "hecho": 10, "total": 10, "parte": 1, "partes": 1,
                        "archivos": [{ "nombre": "01 - Hola.wav", "seg": 1.5, "id": "a1", "md5": "m1" }] }),
                };
                (200, json!({ "format": "text", "content": e.to_string() }))
            }
        }
        ("GET", "/maquina/files/content/fabelira/ultimo.zip") => (200, json!("frases")),
        ("GET", r) if r.starts_with("/maquina/") => (404, json!({})),
        ("GET", "/drive/v3/about") if g.sin_permiso => {
            (403, json!({ "error": { "message": "x", "details": [{ "reason": "ACCESS_TOKEN_SCOPE_INSUFFICIENT" }] } }))
        }
        ("GET", "/drive/v3/about") => (200, json!({ "user": { "emailAddress": "alguien@example.com" } })),
        ("GET", "/drive/v3/files") => (
            200,
            json!({ "files": if ruta.contains("root") { json!([{ "id": "raiz", "name": "Fabelira" }]) }
            else if g.trabajo["repetir"].is_object() { json!([{ "id": "a1", "name": "01 - Hola.wav", "md5Checksum": "m1" }]) }
            else if ruta.contains("raiz") { json!([{ "id": "c0", "name": "Mi video" }]) }
            else { json!([{ "id": "a1", "name": "01 - Hola.wav", "md5Checksum": "m1" }]) } }),
        ),
        ("POST", "/drive/v3/files") => {
            assert!(c.contains("Mi video (2)"));
            (200, json!({ "id": "c1" }))
        }
        ("PATCH", "/drive/v3/files/c1") => {
            assert_eq!(serde_json::from_str::<Value>(&c).unwrap(), json!({ "trashed": true }));
            g.subidos.push("papelera".into());
            (200, json!({ "id": "c1" }))
        }
        ("PATCH", "/drive/v3/files/ya-no-esta") => (404, json!({ "error": { "message": "File not found" } })),
        ("PATCH", "/drive/v3/files/ajena") => (403, json!({ "error": { "message": "no" } })),
        ("POST" | "PATCH", r) if r.starts_with("/upload/drive/v3/files") => {
            return responde(&mut t, 200, &format!("Location: {casa}/sube/uno\r\n"), "{}");
        }
        ("PUT", "/sube/uno") => (200, json!({})),
        x => {
            let x = format!("no esperaba {x:?}");
            g.problemas.push(x);
            (400, json!({}))
        }
    };
    drop(g);
    responde(&mut t, s, "", &v.to_string());
}

struct Prueba {
    g: G,
    s: Sesion,
    parar: Arc<AtomicBool>,
    red: Red,
    voces: std::path::PathBuf,
}

fn montar(cambia: impl FnOnce(&mut Google)) -> Prueba {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let puerto = l.local_addr().unwrap().port();
    let mut g = Google { puerto, ..Default::default() };
    cambia(&mut g);
    let g = Arc::new(Mutex::new(g));
    let g2 = g.clone();
    std::thread::spawn(move || {
        for t in l.incoming().flatten() {
            let g = g2.clone();
            std::thread::spawn(move || atiende(t, g));
        }
    });
    let casa = format!("http://127.0.0.1:{puerto}");
    let parar = Arc::new(AtomicBool::new(false));
    let mut red = Red::nueva(Sitios { colab: casa.clone(), drive: casa }, Arc::new(Mutex::new(LLAVE.into())), parar.clone());
    red.segundo = Duration::from_millis(10);
    let voces = std::env::temp_dir().join(format!("fabelira-{puerto}"));
    std::fs::create_dir_all(&voces).unwrap();
    std::fs::write(voces.join("a.wav"), [1, 2]).unwrap();
    Prueba { g, s: Sesion::nueva(red.clone()), parar, red, voces }
}

impl Drop for Prueba {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.voces);
    }
}

impl Prueba {
    /// Hace el encargo de siempre, con lo que se le añada.
    fn hacer(&mut self, mas: Value, mut mira: impl FnMut(&Value)) -> (Result<Value, Fallo>, Vec<String>) {
        let mut j = json!({ "nombre": "Mi video", "texto": "Hola", "voces": {}, "refs": ["a.wav"], "partes": [{ "archivo": "01 - Hola", "frases": [] }, { "archivo": "02 - Fin", "frases": [] }] });
        for (k, v) in mas.as_object().unwrap() {
            j[k] = v.clone();
        }
        let mut av = vec![];
        let r = self.s.hacer(&j, &self.voces, &mut |v| {
            mira(&v);
            av.push(v["fase"].as_str().or(v["ev"].as_str()).unwrap().to_string());
        });
        let g = self.g.lock().unwrap();
        assert_eq!(g.problemas, Vec::<String>::new());
        assert_eq!(g.encendida, r.is_ok(), "solo se queda encendida si salió bien");
        (r, av)
    }
    fn subidos(&self, n: &str) -> usize {
        self.g.lock().unwrap().subidos.iter().filter(|x| *x == n).count()
    }
}

#[test]
fn hace_dos_audios_con_la_misma_maquina() {
    let mut p = montar(|_| {});
    let (r, av) = p.hacer(json!({}), |_| {});
    let r = r.unwrap();
    assert_eq!((r["carpeta"]["nombre"].as_str(), r["frases"].as_bool()), (Some("Mi video (2)"), Some(true)));
    assert!(r["enlace"].as_str().unwrap().ends_with("/c1"));
    assert_eq!(av, ["maquina", "instalando", "modelos", "cargando", "avance", "avance", "avance", "guardando"]);
    assert!(p.voces.join("ultimo.zip").is_file());
    {
        let g = p.g.lock().unwrap();
        assert_eq!((g.lanzado, g.subidos.last().unwrap().as_str(), &g.trabajo["num"]), (1, "trabajo.json", &json!(1)));
        assert!(g.trabajo["subir"]["01 - Hola.wav"].is_string());
        assert!(["texto", "nombre", "refs", "carpeta"].iter().all(|k| g.trabajo.get(k).is_none()));
    }
    assert_eq!((p.subidos("con-emocion"), p.subidos("movil.py")), (0, 1));

    // el segundo va directo a crear, y solo pide lo de las emociones si hace falta
    let (r, av) = p.hacer(json!({ "emocion": true }), |_| {});
    r.unwrap();
    assert_eq!(av, ["avance", "avance", "avance", "guardando"]);
    assert_eq!(p.g.lock().unwrap().trabajo["num"], 2);
    assert_eq!((p.subidos("con-emocion"), p.subidos("voz-a.wav")), (1, 1));
    assert_eq!(p.g.lock().unwrap().creadas, 1);
    assert!(p.s.apagar());
    assert!(!p.g.lock().unwrap().encendida);
}

#[test]
fn prepara_la_maquina_mientras_se_escribe() {
    let mut p = montar(|_| {});
    let mut av = vec![];
    p.s.preparar(true, &mut |v| av.push(v["fase"].as_str().unwrap().to_string())).unwrap();
    assert_eq!(av, ["maquina", "instalando", "modelos", "cargando"]);
    p.s.preparar(true, &mut |_| panic!("ya estaba lista")).unwrap();
    let (r, av) = p.hacer(json!({ "emocion": true }), |_| {});
    r.unwrap();
    assert_eq!(av[0], "avance");
    assert_eq!(p.subidos("con-emocion"), 1);
    assert_eq!(p.g.lock().unwrap().creadas, 1);
}

#[test]
fn si_google_cerro_la_maquina_usa_otra() {
    let mut p = montar(|_| {});
    p.hacer(json!({}), |_| {}).0.unwrap();
    {
        let mut g = p.g.lock().unwrap();
        (g.encendida, g.trabajo) = (false, Value::Null);
        g.perdida = true;
    }
    let (r, av) = p.hacer(json!({}), |_| {});
    r.unwrap();
    assert_eq!(av[0], "maquina");
    assert_eq!(p.g.lock().unwrap().creadas, 2);
}

#[test]
fn repite_una_sola_frase() {
    let repite = json!({ "repetir": { "n": 0, "parte": 0, "texto": "Hola", "tono": "alegre" }, "carpeta": { "id": "c1", "nombre": "Mi video" }, "texto": null });
    let mut p = montar(|_| {});
    p.hacer(json!({}), |_| {}).0.unwrap();
    let (r, _) = p.hacer(repite.clone(), |_| {});
    assert_eq!(r.unwrap()["carpeta"]["id"], "c1");
    {
        let g = p.g.lock().unwrap();
        assert!(g.trabajo["subir"]["01 - Hola.wav"].is_string() && g.trabajo["subir"].as_object().unwrap().len() == 1);
        assert!(g.trabajo.get("traido").is_none(), "la máquina todavía se acuerda");
    }
    // con la máquina ya apagada, las demás frases las pone el teléfono
    p.s.apagar();
    p.hacer(repite, |_| {}).0.unwrap();
    assert_eq!(p.subidos("ultimo.zip"), 1);
    assert_eq!(p.g.lock().unwrap().trabajo["traido"], true);
}

#[test]
fn espera_cupo_y_apaga_la_olvidada() {
    let mut p = montar(|g| (g.sin_cupo, g.olvidada) = (2, true));
    let (r, av) = p.hacer(json!({}), |_| {});
    r.unwrap();
    assert_eq!(av.iter().filter(|x| *x == "espera").count(), 2);
}

#[test]
fn al_cancelar_no_deja_nada_encendido() {
    let mut p = montar(|g| g.lento = true);
    let parar = p.parar.clone();
    let (r, _) = p.hacer(json!({}), |v| {
        if v["ev"] == "avance" {
            parar.store(true, Ordering::SeqCst)
        }
    });
    assert_eq!(r.unwrap_err().cod, "CANCELADO");
    assert_eq!(p.g.lock().unwrap().creadas, 1);
}

#[test]
fn cancelar_la_preparacion_tambien_apaga() {
    let mut p = montar(|_| {});
    let parar = p.parar.clone();
    let r = p.s.preparar(false, &mut |v| {
        if v["fase"] == "modelos" {
            parar.store(true, Ordering::SeqCst)
        }
    });
    assert_eq!(r.unwrap_err().cod, "CANCELADO");
    assert!(!p.g.lock().unwrap().encendida);
}

#[test]
fn si_falla_lo_intenta_cuatro_veces() {
    let mut p = montar(|g| g.falla_generar = true);
    let (r, av) = p.hacer(json!({}), |_| {});
    assert_eq!(r.unwrap_err().cod, "GENERAR");
    assert_eq!((p.g.lock().unwrap().creadas, av.iter().filter(|x| *x == "de-nuevo").count()), (4, 3));
}

#[test]
fn sin_permiso_no_enciende_nada() {
    let mut p = montar(|g| g.sin_permiso = true);
    assert_eq!(p.hacer(json!({}), |_| {}).0.unwrap_err().cod, "FALTA_PERMISO");
    assert_eq!(p.g.lock().unwrap().creadas, 0);
}

#[test]
fn aguanta_cortes_de_internet() {
    let mut p = montar(|g| g.cortes = 3);
    let mut red = vec![];
    p.hacer(json!({}), |v| {
        if v["ev"] == "red" {
            red.push(v["bien"] == true)
        }
    })
    .0
    .unwrap();
    assert_eq!(red, [false, true]);
    assert_eq!(p.g.lock().unwrap().creadas, 1);
}

#[test]
fn renueva_la_llave_de_la_maquina() {
    let mut p = montar(|g| g.caduca = true);
    p.hacer(json!({}), |_| {}).0.unwrap();
    assert_eq!(p.g.lock().unwrap().renovadas, 1);
}

/// Un guion de nueve partes de cinco mil letras: caben dos por tanda.
fn largo() -> Value {
    let p = |i| json!({ "archivo": format!("{i:02} - Hola"), "frases": [{ "texto": "a".repeat(5000) }] });
    json!({ "partes": (1..=9).map(p).collect::<Vec<_>>(), "completo": "00 - Audio completo" })
}

#[test]
fn un_guion_largo_va_en_tandas() {
    let mut p = montar(|_| {});
    let mut vistas = vec![];
    let mut avance = vec![];
    let (r, av) = p.hacer(largo(), |v| {
        if v["ev"] == "tanda" {
            vistas.push((v["hechas"].as_u64().unwrap(), v["de"].as_u64().unwrap()));
        }
        if v["ev"] == "avance" {
            avance.push(v["hecho"].as_f64().unwrap() / v["total"].as_f64().unwrap());
        }
    });
    let r = r.unwrap();
    assert_eq!(vistas, [(1, 5), (2, 5), (3, 5), (4, 5), (5, 5)]);
    assert!(avance.is_sorted() && avance.last() == Some(&1.0), "{avance:?}");
    assert_eq!(av.iter().filter(|x| *x == "guardando").count(), 1);
    assert_eq!((r["archivos"].as_array().unwrap().len(), &r["quedan"], &r["frases"]), (5, &json!(0), &json!(false)));
    let g = p.g.lock().unwrap();
    assert_eq!((g.creadas, g.trabajo["num"].as_u64()), (1, Some(5)), "todas en la misma máquina");
    assert!(g.trabajo["completo"].is_null(), "una sola parte no necesita audio completo");
}

#[test]
fn un_guion_largo_sigue_donde_se_quedo() {
    let mut p = montar(|_| {});
    let mut j = largo();
    (j["carpeta"], j["desde"]) = (json!({ "id": "c1", "nombre": "Mi video" }), json!(3));
    let mut vistas = vec![];
    let (r, _) = p.hacer(j, |v| {
        if v["ev"] == "tanda" {
            vistas.push(v["hechas"].clone())
        }
    });
    assert_eq!((vistas, r.unwrap()["carpeta"]["id"].as_str()), (vec![json!(4), json!(5)], Some("c1")));

    // si falla a medias, lo ya guardado se avisó antes
    p.s.apagar();
    let (g, mut n) = (p.g.clone(), 0);
    let (r, _) = p.hacer(largo(), |v| {
        if v["ev"] == "tanda" {
            n += 1;
            g.lock().unwrap().falla_generar = true;
        }
    });
    assert_eq!((r.unwrap_err().cod, n), ("GENERAR", 1));
}

#[test]
fn nunca_hace_mas_de_ocho_tandas_seguidas() {
    let t = "Una frase cualquiera que se repite. ".repeat(9000); // un capítulo de 320 000 letras sin líneas en blanco
    let l = encargo::leer(&json!({ "texto": t }));
    let v = l["tandas"].as_array().unwrap();
    assert!(v.len() > encargo::TANDAS && v.iter().all(|x| x[1].as_u64().unwrap() <= 12_000), "{v:?}");
    assert_eq!(v.iter().map(|x| x[0].as_u64().unwrap()).sum::<u64>() as usize, l["partes"].as_array().unwrap().len());
    let junto: String =
        l["partes"].as_array().unwrap().iter().flat_map(|p| p.as_array().unwrap()).map(|f| f["texto"].as_str().unwrap()).collect();
    assert_eq!(junto.replace(' ', ""), t.replace(' ', ""), "no se pierde ni una letra");

    let mut p = montar(|_| {});
    let partes: Vec<_> = (1..=300).map(|i| json!({ "archivo": format!("{i:03} - Hola"), "frases": [{ "texto": "Hola" }] })).collect();
    let r = p.hacer(json!({ "partes": partes }), |_| {}).0.unwrap();
    assert_eq!(r["quedan"], 2); // diez de treinta archivos
}

#[test]
fn manda_un_proyecto_a_la_papelera() {
    let p = montar(|_| {});
    fabelira_nucleo::drive::a_la_papelera(&p.red, "c1").unwrap();
    assert_eq!(p.subidos("papelera"), 1);
    fabelira_nucleo::drive::a_la_papelera(&p.red, "ya-no-esta").unwrap();
    assert_eq!(fabelira_nucleo::drive::a_la_papelera(&p.red, "ajena").unwrap_err().cod, "RECHAZADO");
}

#[test]
fn sabe_que_plan_tiene_la_cuenta() {
    let p = montar(|_| {});
    assert_eq!(colab::plan(&p.red).unwrap(), json!({ "plan": "pro", "gpus": ["T4"] }));
}

#[test]
fn la_preparacion_sigue_siendo_la_del_escritorio() {
    let s = preparar_sh();
    assert!(s.contains("-u movil.py > trabajador.log") && s.contains("[ ! -e con-emocion ]"));
    assert_eq!(s.lines().count(), include_str!("../../../motor/colab/preparar.sh").lines().count() + 1);
}

#[test]
fn abre_txt_y_md() {
    let md = "# La foto\n\n---\n**Narrador:** Hola\n- Carla (miedo): ¿Quién?\n## Parte 2\n\n#sin espacio";
    let r = encargo::abrir(md.as_bytes(), true);
    assert_eq!(
        (r["quitado"].as_str(), r["texto"].as_str()),
        (Some("La foto"), Some("Narrador: Hola\nCarla (miedo): ¿Quién?\n\n#sin espacio"))
    );
    assert_eq!(encargo::abrir("# Igual".as_bytes(), false)["texto"], "# Igual");
    assert_eq!(encargo::abrir(&[1, 0, 2], false)["fallo"], "NO_ES_TEXTO");
}

#[test]
fn del_guion_al_encargo() {
    let t = "Narrador: Era de noche.\nCarla (alegre): ¡Hola!\n\nAndrés: Adiós.";
    let l = encargo::leer(&json!({ "texto": t, "voces": { "carla": "zoe" } }));
    let p = l["personajes"].as_array().unwrap();
    assert_eq!(p.iter().map(|p| p["nombre"].as_str().unwrap()).collect::<Vec<_>>(), ["Narrador", "Carla", "Andrés"]);
    assert_eq!((p[1]["voz"].as_str(), l["partes"][0][1]["quien"].as_u64()), (Some("zoe"), Some(1)));

    let a = encargo::armar(
        &json!({ "texto": t, "nombre": "a/b", "voces": { "carla": "zoe" }, "emocion": false, "junto": true, "subtitulos": "cortos" }),
    );
    assert_eq!(
        (a["nombre"].as_str(), a["completo"].as_str(), a["subtitulos"].as_str()),
        (Some("a b"), Some("00 - Audio completo"), Some("cortos"))
    );
    assert_eq!(a["partes"][0]["archivo"], "01 - Era de noche");
    assert_eq!(a["partes"][0]["frases"][1], json!({ "texto": "¡Hola!", "quien": "Carla", "voz": "zoe", "tono": "alegre", "idioma": "es" }));
    let refs = a["refs"].as_array().unwrap();
    assert!(refs.contains(&json!("zoe.wav")) && refs.contains(&json!("zoe-alegre.ogg")));
    for r in refs {
        assert!(std::path::Path::new("../../recursos/voces").join(r.as_str().unwrap()).is_file(), "{r}");
    }
    assert!(encargo::armar(&json!({ "texto": " \n" })).is_null());
}

#[test]
fn cada_frase_va_en_su_idioma() {
    let t = "Narrador: Era de noche y no había nadie. I will never forgive you for this!\nCarla: 😀 Wczoraj wieczorem wróciłem do starego domu i ktoś zostawił światło.";
    let l = encargo::leer(&json!({ "texto": t }));
    assert_eq!(l["idiomas"], json!(["es", "en"]));
    let r = &l["raros"][0];
    let u: Vec<u16> = t.encode_utf16().collect();
    let trozo = String::from_utf16(&u[r[0].as_u64().unwrap() as usize..r[1].as_u64().unwrap() as usize]).unwrap();
    assert!(trozo.ends_with("światło.") && !trozo.contains("Narrador") && r[2] == "polaco", "{trozo}");
    let cuales =
        |j: Value| encargo::armar(&j)["partes"][0]["frases"].as_array().unwrap().iter().map(|f| f["idioma"].clone()).collect::<Vec<_>>();
    assert_eq!(cuales(json!({ "texto": t })), ["es", "en", "es"]);
    assert_eq!(cuales(json!({ "texto": t, "idioma": "it" })), ["it", "it"]);
}

#[test]
fn cada_personaje_conserva_su_voz_y_otra_historia_reparte_de_nuevo() {
    let a = "La puerta se cerró de golpe cuando Marta llegó a la vieja casa.\nMarta: ¿Quién anda ahí?\nPedro: No abras.";
    let uno = encargo::leer(&json!({ "texto": a }));
    let voces: serde_json::Map<String, Value> =
        uno["personajes"].as_array().unwrap().iter().map(|p| (p["clave"].as_str().unwrap().into(), p["voz"].clone())).collect();
    let de = |j: &Value, quien: &str| j["personajes"].as_array().unwrap().iter().find(|p| p["clave"] == quien).unwrap()["voz"].clone();
    // la misma historia, corregida y con alguien nuevo al principio
    let dos = encargo::leer(&json!({ "texto": format!("Luis: Esperen.\n{a}"), "antes": a, "voces": voces }));
    for q in ["narrador", "marta", "pedro"] {
        assert_eq!(de(&dos, q), voces[q], "{q}");
    }
    // otra historia no hereda las voces de esta
    let b = "Hoy vamos a preparar arroz con pollo, una receta sencilla para toda la familia.";
    let sola = encargo::leer(&json!({ "texto": b }));
    assert_eq!(encargo::leer(&json!({ "texto": b, "antes": a, "voces": voces })), sola);
}
#[test]
fn un_texto_sin_nombres_lo_lee_una_sola_voz() {
    let l = encargo::leer(
        &json!({ "texto": "Carla abrió la casa. Todo seguía igual: el reloj parado.\n\nEncontró una foto. Detrás había una frase escrita a mano: «Sabía que volverías»." }),
    );
    assert_eq!(l["personajes"].as_array().unwrap().len(), 1, "{l}");
    assert_eq!(l["partes"].as_array().unwrap().len(), 2);
}

#[test]
fn entiende_los_gestos() {
    let t = "Carla (se sonroja): Hola.\nLuis: (suspirando) Adiós. (se ríe) Mentira.\nCarla: Bueno (tímida) te quiero.\nLuis (mujer, triste): Ya. (Nadie volvió a reír en toda aquella larga noche)";
    let j = encargo::leer(&json!({ "texto": t }));
    let l: Vec<_> =
        j["partes"][0].as_array().unwrap().iter().map(|f| (f["tono"].as_str().unwrap_or(""), f["texto"].as_str().unwrap())).collect();
    assert_eq!(l[0], ("timido", "Hola."));
    assert_eq!(l[1..3], [("triste", "Adiós."), ("alegre", "Mentira.")]);
    assert_eq!(l[3..5], [("", "Bueno"), ("timido", "te quiero.")]);
    assert!(l[5].0 == "triste" && l[5].1.contains("Nadie volvió"));
    let a = encargo::armar(&json!({ "texto": t, "nombre": "x" }));
    let v = a["voces"].as_object().unwrap().values().next().unwrap();
    assert_eq!(v["tonos"]["timido"], v["tonos"]["miedo"]);
    assert!(!a["partes"].to_string().contains('\u{2063}'));
    assert!(fabelira_nucleo::trabajo::trabajador_py().contains("onda(w, P, sr)"));
}
