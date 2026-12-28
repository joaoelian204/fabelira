//! El puente con Kotlin (`Nucleo.kt`). Todo entra y sale como JSON. `preparar` y `hacer` tardan minutos: se llaman desde un hilo aparte.

use crate::red::{Fallo, Red, Res, Sitios};
use crate::trabajo::Sesion;
use crate::{colab, drive, encargo, idioma};
use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JByteArray, JClass, JString};
use jni::EnvUnowned;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::Duration;

static LLAVE: LazyLock<Arc<Mutex<String>>> = LazyLock::new(Default::default);
static PARAR: LazyLock<Arc<AtomicBool>> = LazyLock::new(Default::default);
static AVISOS: (Mutex<VecDeque<String>>, Condvar) = (Mutex::new(VecDeque::new()), Condvar::new());

fn red(parar: Arc<AtomicBool>) -> Red {
    Red::nueva(Sitios::default(), LLAVE.clone(), parar)
}

/// La máquina que está encendida, si hay una. Quien la usa la tiene para él solo.
static SESION: LazyLock<Mutex<Sesion>> = LazyLock::new(|| Mutex::new(Sesion::nueva(red(PARAR.clone()))));

fn trabaja(f: impl FnOnce(&mut Sesion) -> Res<Value>) -> String {
    let mut s = SESION.lock().unwrap_or_else(|e| e.into_inner());
    PARAR.store(false, Ordering::SeqCst);
    AVISOS.0.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let r = f(&mut s);
    avisar(json!({ "ev": "fin" }));
    contar(r)
}

fn entra(j: &JString) -> Value {
    serde_json::from_str(&j.to_string()).unwrap_or(Value::Null)
}

fn avisar(v: Value) {
    AVISOS.0.lock().unwrap_or_else(|e| e.into_inner()).push_back(v.to_string());
    AVISOS.1.notify_one();
}

fn contar(r: Res<Value>) -> String {
    match r {
        Ok(v) => v,
        Err(Fallo { cod, det }) => json!({ "fallo": cod, "detalle": det }),
    }
    .to_string()
}

macro_rules! texto {
    ($env:ident, $f:expr) => {
        $env.with_env(|env| -> jni::errors::Result<_> {
            let t: String = $f(env)?;
            env.new_string(t)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    };
}

/// La llave de Google dura una hora: Kotlin pone una nueva cuando toca.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_llave<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>, t: JString<'l>) {
    env.with_env(|_| -> jni::errors::Result<_> {
        *LLAVE.lock().unwrap_or_else(|e| e.into_inner()) = t.to_string();
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

/// El correo, el plan de Colab y las tarjetas que puede usar la cuenta.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_cuenta<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> {
        let red = red(Default::default());
        Ok(contar(drive::correo(&red).and_then(|c| {
            let mut p = colab::plan(&red)?;
            p["correo"] = c.into();
            Ok(p)
        })))
    })
}

/// Manda a la papelera de Drive la carpeta de un proyecto.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_borrar<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>, id: JString<'l>) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> {
        Ok(contar(drive::a_la_papelera(&red(Default::default()), &id.to_string()).map(|_| json!({}))))
    })
}

/// Abre un archivo que eligió la persona. `md`: quita lo que no se lee en voz alta.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_abrir<'l>(
    mut env: EnvUnowned<'l>,
    _c: JClass<'l>,
    datos: JByteArray<'l>,
    md: jni::sys::jboolean,
) -> JString<'l> {
    texto!(env, |env: &mut jni::Env| -> jni::errors::Result<String> {
        Ok(encargo::abrir(&env.convert_byte_array(&datos)?, md).to_string())
    })
}

/// Quién habla, qué dice y con qué voz.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_leer<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>, j: JString<'l>) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> { Ok(encargo::leer(&entra(&j)).to_string()) })
}

/// Lo que las voces no saben leer, mientras se escribe.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_raros<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>, j: JString<'l>) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> {
        Ok(serde_json::Value::from(encargo::raros(entra(&j)["texto"].as_str().unwrap_or(""))).to_string())
    })
}

/// Deja la máquina lista antes de tener el guion terminado.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_preparar<'l>(
    mut env: EnvUnowned<'l>,
    _c: JClass<'l>,
    emocion: jni::sys::jboolean,
) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> { Ok(trabaja(|s| s.preparar(emocion, &mut avisar))) })
}

/// Hace un encargo. `carpeta`: donde están las grabaciones que imitan las voces, y donde quedan las frases sueltas.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_hacer<'l>(
    mut env: EnvUnowned<'l>,
    _c: JClass<'l>,
    pide: JString<'l>,
    carpeta: JString<'l>,
) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> {
        let mut j = entra(&pide);
        if let Some(r) = j["repetir"].as_object_mut() {
            // al corregirla pudo cambiar de idioma
            let id = idioma::sola(r["texto"].as_str().unwrap_or(""), r.get("idioma").and_then(|x| x.as_str()).unwrap_or("es"));
            r.insert("idioma".into(), id.into());
        } else {
            let sigue = (j["carpeta"].take(), j["desde"].take());
            j = encargo::armar(&j);
            if j.is_object() && sigue.0.is_object() {
                (j["carpeta"], j["desde"]) = sigue;
            }
        }
        if j.is_null() {
            avisar(json!({ "ev": "fin" }));
            return Ok(json!({ "fallo": "SIN_TEXTO" }).to_string());
        }
        Ok(trabaja(|s| {
            let mut r = s.hacer(&j, Path::new(&carpeta.to_string()), &mut avisar)?;
            // lo que hace falta para repetir una frase más adelante
            r["encargo"] = ["voces", "refs", "partes", "completo", "subtitulos"].iter().map(|k| (k.to_string(), j[*k].clone())).collect();
            Ok(r)
        }))
    })
}

/// El siguiente aviso de cómo va. El último es `fin`. Vacío si en un rato no hay ninguno.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_aviso<'l>(mut env: EnvUnowned<'l>, _c: JClass<'l>) -> JString<'l> {
    texto!(env, |_: &mut jni::Env| -> jni::errors::Result<String> {
        let cola = AVISOS.0.lock().unwrap_or_else(|e| e.into_inner());
        let (mut cola, _) = AVISOS.1.wait_timeout_while(cola, Duration::from_secs(20), |c| c.is_empty()).unwrap_or_else(|e| e.into_inner());
        Ok(cola.pop_front().unwrap_or_default())
    })
}

#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_cancelar<'l>(_env: EnvUnowned<'l>, _c: JClass<'l>) {
    PARAR.store(true, Ordering::SeqCst);
}

/// Apaga la máquina, también la que quedó encendida si el teléfono cerró la app a medias.
#[no_mangle]
pub extern "system" fn Java_app_fabelira_Nucleo_apagar<'l>(_env: EnvUnowned<'l>, _c: JClass<'l>) -> jni::sys::jboolean {
    SESION.lock().unwrap_or_else(|e| e.into_inner()).apagar()
}
