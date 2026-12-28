package app.fabelira

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.concurrent.thread

/** Que Kotlin y Rust se entiendan dentro de un Android de verdad, y que la conexión segura con Google funcione. Sin ninguna cuenta. */
class PuenteTest {
    @Test fun sinLlaveLoDice() {
        Nucleo.llave("")
        assertEquals("SIN_SESION", JSONObject(Nucleo.cuenta()).getString("fallo"))
    }

    @Test fun googleRechazaUnaLlaveInventada() {
        Nucleo.llave("inventada")
        val j = JSONObject(Nucleo.cuenta())
        assertEquals("SIN_SESION", j.getString("fallo"))
        assertTrue(j.toString(), j.getString("detalle").startsWith("401"))
        Nucleo.llave("")
    }

    @Test fun losAvisosLlegan() {
        Nucleo.llave("")
        var r = ""
        val t = thread { r = Nucleo.hacer(JSONObject().put("texto", "Ñandú: ¡Hola! 🎙").put("nombre", "ñ").toString(), "/no-hay") }
        val vistos = generateSequence { Nucleo.aviso() }.take(20).filter { it.isNotEmpty() }.takeWhile { "fin" !in it }.toList()
        t.join(30_000)
        assertTrue(vistos.toString(), vistos.first().contains("maquina"))
        assertEquals("SIN_SESION", JSONObject(r).getString("fallo"))
    }

    @Test fun leeElGuionIgualQueElEscritorio() {
        val md = JSONObject(Nucleo.abrir("# La foto\n**Narrador:** Hola\n\nCarla (miedo): ¿Quién?".toByteArray(), true))
        assertEquals("La foto", md.getString("quitado"))
        val g = JSONObject(Nucleo.leer(JSONObject().put("texto", md.getString("texto")).toString()))
        assertEquals(2, g.getJSONArray("partes").length())
        assertEquals("miedo", g.getJSONArray("partes").getJSONArray(1).getJSONObject(0).getString("tono"))
        assertEquals("NO_ES_TEXTO", JSONObject(Nucleo.abrir(byteArrayOf(1, 0, 2), false)).getString("fallo"))
    }
}
