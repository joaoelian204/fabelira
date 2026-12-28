package app.fabelira

import android.graphics.Rect
import android.os.Bundle
import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.runtime.MutableState
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assume.assumeTrue
import org.junit.Test
import java.io.File
import kotlin.math.abs
import kotlin.math.sin

/**
 * No prueba nada: usa la app como una persona mientras se graba el video de la página web. La cuenta y los audios son inventados.
 * Se graba con `grabar.sh`; en las pruebas normales no corre.
 */
class VideoTest {
    init { check(android.os.Build.HARDWARE == "ranchu") { "Solo en el teléfono virtual" } }

    private val i = InstrumentationRegistry.getInstrumentation()
    private val c = i.targetContext
    private var t0 = 0L

    private fun haz(que: suspend () -> Unit) { runBlocking(Dispatchers.Main) { que() } }
    private fun paso(n: String) { android.util.Log.i("Video", "$n ${(SystemClock.uptimeMillis() - t0) / 1000f}") }

    private fun busca(t: String, escribe: Boolean = false): AccessibilityNodeInfo {
        fun en(n: AccessibilityNodeInfo?): AccessibilityNodeInfo? {
            if (n == null) return null
            if (if (escribe) n.isEditable else n.text?.toString() == t || n.contentDescription?.toString() == t) return n
            for (k in 0 until n.childCount) en(n.getChild(k))?.let { return it }
            return null
        }
        repeat(20) { en(i.uiAutomation.rootInActiveWindow)?.let { return it }; Thread.sleep(100) }
        error("no está «$t»")
    }

    private fun dedo(a: Int, t: Long, x: Float, y: Float) {
        val e = MotionEvent.obtain(t, SystemClock.uptimeMillis(), a, x, y, 0).apply { source = InputDevice.SOURCE_TOUCHSCREEN }
        i.uiAutomation.injectInputEvent(e, true)
        e.recycle()
    }

    /** `amago`: se ve el dedo, pero el botón no hace nada. Para lo que necesitaría una cuenta de verdad. */
    private fun toca(t: String, amago: Boolean = false) {
        val r = Rect().also { busca(t).getBoundsInScreen(it) }
        val t1 = SystemClock.uptimeMillis()
        dedo(MotionEvent.ACTION_DOWN, t1, r.exactCenterX(), r.exactCenterY())
        Thread.sleep(130)
        dedo(if (amago) MotionEvent.ACTION_CANCEL else MotionEvent.ACTION_UP, t1, r.exactCenterX(), r.exactCenterY())
    }

    private fun <T> pon(campo: String, v: T) {
        val f = Sonido::class.java.getDeclaredField("$campo\$delegate").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST") (f.get(Sonido) as MutableState<T>).value = v
    }

    @Test fun recorrido() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("video") == "si")
        c.getSharedPreferences("fabelira", 0).edit().clear().putBoolean("vioBienvenida", true).putBoolean("vioOpciones", true).putBoolean("vioVoces", true).putBoolean("preparar", false).commit()
        listOf("guion.txt", "ultimo.json", "largo.json").forEach { File(c.filesDir, it).delete() }
        val hora = System.currentTimeMillis()
        fun viejo(id: String, n: String, seg: Int, horas: Int) = JSONObject("""{"carpeta":{"id":"$id","nombre":"$n"},"enlace":"","cuando":${hora - horas * 3_600_000L},"archivos":[{"nombre":"01 - Uno.wav","id":"$id-1","seg":$seg}]}""")
        File(c.filesDir, "proyectos.json").writeText(JSONArray(listOf(viejo("p1", "El faro de los que esperan", 214, 20), viejo("p2", "3 de la mañana", 71, 50))).toString())

        ActivityScenario.launch(Principal::class.java).use {
            haz { Modelo.entro("ana@ejemplo.com", "") }
            Thread.sleep(2500)
            t0 = SystemClock.uptimeMillis()
            paso("inicio")
            Thread.sleep(1500)
            toca("Escribir")
            Thread.sleep(900)
            paso("escribe")
            val texto = "Narrador: Carla volvió a la casa donde creció.\nCarla (alegre): ¡Todo sigue igual!\nNarrador: De pronto, la luz se apagó.\nCarla (miedo): ¿Quién está ahí?"
            val campo = busca("Guion", escribe = true)
            var n = 0
            while (n < texto.length) {
                n = minOf(n + 3, texto.length)
                campo.refresh()
                val puso = campo.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, Bundle().apply { putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, texto.take(n)) })
                check(puso) { "no se dejó escribir" }
                Thread.sleep(45)
            }
            Thread.sleep(700)
            toca("Listo")
            Thread.sleep(1800)
            paso("voces")
            toca("Carla")
            Thread.sleep(1500)
            toca("Oír a " + Modelo.voz(Modelo.guion.personajes[1].voz).nombre)
            Thread.sleep(2300)
            val otra = Modelo.voces.first { it.mujer && it.id != Modelo.guion.personajes[1].voz }
            toca(otra.nombre)
            Thread.sleep(1600)
            toca("Generar 1 audio", amago = true)
            haz { Sonido.parar(); Modelo.maquina = Maquina.Trabajando; Modelo.empezo(300) }
            paso("crea")
            Thread.sleep(900)
            for (f in listOf("maquina", "instalando", "modelos", "cargando")) { haz { Avance.aviso(JSONObject("""{"ev":"fase","fase":"$f"}""")) }; Thread.sleep(650) }
            for (k in 1..12) { haz { Avance.aviso(JSONObject("""{"ev":"avance","hecho":$k,"total":12}""")) }; Thread.sleep(300) }
            haz { Avance.aviso(JSONObject("""{"ev":"fase","fase":"guardando"}""")) }
            Thread.sleep(500)
            val onda = """{"v":"1e81b2a773392320466a6e3f53b1ede9a12e7fc7cf9f54253c2a354c3b3d8fd1dea93f75cfecc5731f555c3e222e2b69a9c5a64c64caf9e19029648574482320","q":"0000000000000000111111111111111100000000000000001111111111111111","quienes":["Narrador","Carla"]}"""
            haz {
                Modelo.maquina = Maquina.Lista(System.currentTimeMillis() + 900_000)
                Modelo.termino(JSONObject("""{"frases":false,"enlace":"https://drive.google.com","carpeta":{"id":"f","nombre":"La foto"},"archivos":[{"nombre":"01 - Carla volvió a la casa.wav","id":"f1","seg":12.4,"onda":$onda}]}"""), false)
            }
            paso("escucha")
            Thread.sleep(1500)
            toca("Oír la parte 1", amago = true)
            haz { pon("cual", "f1"); pon("dura", 12.4f) }
            val t1 = SystemClock.uptimeMillis()
            while (true) {
                val s = (SystemClock.uptimeMillis() - t1) / 1000f
                if (s > 5.5f) break
                haz {
                    pon("va", s)
                    pon("bandas", FloatArray(Sonido.bandas.size) { b -> (abs(sin(s * (5.3f + b * .9f)) * sin(s * 2.1f + b)) * .9f + .08f) })
                }
                Thread.sleep(33)
            }
            haz { Sonido.parar() }
            Thread.sleep(400)
            haz { Modelo.maquina = Maquina.Apagada; Modelo.otro() }
            paso("fin")
            Thread.sleep(2000)
        }
    }
}
