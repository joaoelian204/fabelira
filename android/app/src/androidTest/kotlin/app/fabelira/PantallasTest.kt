package app.fabelira

import android.graphics.Bitmap
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/** Recorre todas las pantallas con datos inventados, sin cuenta ni internet, y guarda una foto de cada una. */
class PantallasTest {
    // borra los datos de la app: nunca en el teléfono de alguien
    init { check(android.os.Build.HARDWARE == "ranchu") { "Solo en el teléfono virtual" } }
    private val i = InstrumentationRegistry.getInstrumentation()
    private val c = i.targetContext
    private val fotos = File(c.getExternalFilesDir(null), "fotos").apply { deleteRecursively(); mkdirs() }
    private var n = 0

    private fun foto(nombre: String, espera: Long = 1300) {
        Thread.sleep(espera)
        val b = i.uiAutomation.takeScreenshot()
        File(fotos, "%02d-$nombre.png".format(++n)).outputStream().use { b.compress(Bitmap.CompressFormat.PNG, 100, it) }
    }

    /** Las corrutinas del modelo cambian de hilo: aquí se espera sin tener ocupado el de la pantalla. */
    private fun haz(que: suspend () -> Unit) { runBlocking(kotlinx.coroutines.Dispatchers.Main) { que() } }

    @Test fun idiomas() {
        c.getSharedPreferences("fabelira", 0).edit().clear().putString("correo", "ana@ejemplo.com").putBoolean("vioBienvenida", true).commit()
        listOf("guion.txt", "ultimo.json", "proyectos.json", "largo.json").forEach { File(c.filesDir, it).delete() }
        ActivityScenario.launch(Principal::class.java).use {
            Thread.sleep(2500)
            val polaco = "Wczoraj wieczorem wróciłem do starego domu i ktoś zostawił światło."
            val t = "Narrador: La luz se apagó y Carla abrió la puerta.\nCarla (miedo): I will never forgive you for this!\nAndrés: $polaco"
            haz { assertTrue(Modelo.poner(t, "prueba.txt")) }
            assertEquals(listOf("es", "en"), Modelo.guion.idiomas)
            val r = Modelo.guion.raros.single()
            assertTrue(t.substring(r.de, r.a).endsWith(polaco))
            foto("idiomas")
            haz { Modelo.ir(Vista.Escribir) }
            foto("en-rojo", 2500)
            haz { Modelo.ir(Vista.Revisar); Modelo.hoja = Hoja.Voces(1) }
            foto("voces-idioma", 4000)
            haz { Modelo.idioma("it") }
            assertTrue(JSONObject(Modelo.encargo()).getString("idioma") == "it")
            haz { assertTrue(Modelo.raros(t).isEmpty()); Modelo.hoja = Hoja.Ajustes }
            foto("ajustes-idioma")
            // otro guion en otro idioma suelta el que se eligió a mano
            haz { assertTrue(Modelo.poner("It was a dark night and nobody had come back to the old house.", "otro.txt")) }
            assertEquals("", Modelo.idioma)
            assertEquals("en", Modelo.guion.principal)
            haz { Modelo.hoja = Hoja.Ajustes }
            foto("ajustes-detectado")
        }
    }

    @Test fun recorrido() {
        c.getSharedPreferences("fabelira", 0).edit().clear().commit()
        listOf("guion.txt", "ultimo.json", "proyectos.json", "largo.json").forEach { File(c.filesDir, it).delete() }
        ActivityScenario.launch(Principal::class.java).use {
            foto("entrar", 2500)
            haz { Modelo.entro("ana@ejemplo.com", "") }
            assertEquals(Hoja.Bienvenida, Modelo.hoja)
            foto("bienvenida")
            haz { Modelo.vio("vioBienvenida"); Modelo.hoja = null }
            foto("traer")
            haz { Modelo.ir(Vista.Escribir) }
            foto("escribir", 1500)
            haz { assertTrue(Modelo.poner(EJEMPLO_UNA, "Ejemplo, la casa", "La casa")) }
            assertEquals(1, Modelo.guion.personajes.size)
            assertEquals(2, Modelo.guion.partes.size)
            haz { assertFalse(Modelo.poner(" \n ")); assertTrue(Modelo.poner(EJEMPLO, "guion-la-foto-episodio-1-version-final.md", sinLeer = "La foto")) }
            assertEquals("Guion la foto episodio 1 version final", Modelo.nombre)
            foto("revisar")
            assertFalse(Modelo.aMedias) // el ejemplo no es un guion de la persona
            haz { Modelo.atras() }
            assertEquals(Vista.Traer, Modelo.vista)
            haz { Modelo.ir(Vista.Revisar); Modelo.ir(Vista.Escribir); Modelo.atras() }
            assertEquals(Vista.Revisar, Modelo.vista)
            // un guion largo, guardado a medias
            val largo = (1..250).joinToString("\n\n") { "Idea número $it. " + "Una frase más del proyecto, con su explicación. ".repeat(9) }
            var t0 = System.nanoTime()
            haz { assertTrue(Modelo.poner(largo, "Portafolio de ideas.md")) }
            android.util.Log.i("Medida", "poner ${(System.nanoTime() - t0) / 1_000_000} ms, letras ${largo.length}")
            assertTrue(Modelo.aMedias)
            assertEquals(250, Modelo.guion.tandas.sumOf { it.partes })
            assertTrue(Modelo.cuantos() < 250)
            foto("largo")
            android.util.Log.i("Medida", "abre editor largo")
            haz { Modelo.ir(Vista.Escribir) }
            Thread.sleep(2500)
            android.util.Log.i("Medida", "editor largo abierto")
            haz { Modelo.ir(Vista.Traer) }
            foto("a-medias")
            haz { Modelo.hoja = Hoja.AMedias }
            foto("a-medias-hoja")
            haz { Modelo.hoja = null; Modelo.empezo(3000, Modelo.encargo()) }
            val tanda = """{"ev":"tanda","hechas":1,"de":9,"enlace":"https://drive.google.com","carpeta":{"id":"L","nombre":"Portafolio"},"archivos":[{"nombre":"001 - Idea.wav","id":"i1","seg":30}]}"""
            haz { Modelo.tanda(JSONObject(tanda)) }
            foto("tandas")
            assertFalse(Modelo.aMedias)
            assertEquals(1, Modelo.proyectos.single().partes) // «001» es una parte, no el audio completo
            assertEquals(1, JSONObject(Modelo.largo!!.resto()).getInt("desde"))
            haz { Modelo.empezo(3000, Modelo.largo!!.resto()); Modelo.tanda(JSONObject(tanda.replace("\"hechas\":1", "\"hechas\":2").replace("001 -", "031 -").replace("i1", "i2"))) }
            haz { Modelo.termino(JSONObject("""{"quedan":3,"frases":false,"enlace":"https://drive.google.com","carpeta":{"id":"L","nombre":"Portafolio"},"archivos":[]}"""), false) }
            assertEquals(2, Modelo.audios.size)
            foto("faltan")
            haz { Modelo.hoja = Hoja.LargoAMedias }
            foto("largo-hoja")
            haz { Modelo.dejarLargo(); Modelo.quitar(Modelo.proyectos.single(), deDrive = true) }
            assertEquals(null, Modelo.largo)
            haz { Modelo.hoja = Hoja.Como }
            foto("como")
            haz { Modelo.hoja = null; assertTrue(Modelo.poner(EJEMPLO, "guion-la-foto-episodio-1-version-final.md", sinLeer = "La foto")) }
            haz { Modelo.maquina = Maquina.Preparando }
            foto("preparando")
            haz { Modelo.hoja = Hoja.Voces(1) }
            foto("voces")
            haz { Modelo.usar(1, "zoe"); assertTrue("zoe" in Modelo.encargo()); Modelo.hoja = Hoja.Opciones }
            foto("opciones")
            haz { Modelo.vio("vioOpciones"); Modelo.maquina = Maquina.Trabajando; Modelo.empezo(300) }
            foto("creando", 2500)
            haz { Modelo.hoja = Hoja.Foco }
            foto("foco")
            haz { Modelo.hoja = null; Avance.aviso(JSONObject("{\"ev\":\"de-nuevo\",\"intento\":2}")); Avance.aviso(JSONObject("{\"ev\":\"avance\",\"hecho\":2,\"total\":4}")) }
            foto("reintento", 1500)
            haz { Modelo.hoja = Hoja.Cancelar }
            foto("cancelar")
            haz { Modelo.fallo("COLAB") }
            foto("fallo")
            ZipOutputStream(File(Modelo.carpeta, "ultimo.zip").outputStream()).use { z ->
                z.putNextEntry(ZipEntry("frases.json"))
                z.write("""{"frases":[{"parte":0,"quien":"Narrador","dice":"Carla abrió la vieja casa después de ocho años.","tono":null},{"parte":0,"quien":"Carla","dice":"¡No lo puedo creer, todo sigue igual!","tono":"alegre"}]}""".toByteArray())
            }
            haz {
                Modelo.maquina = Maquina.Lista(System.currentTimeMillis() + 900_000)
                Modelo.termino(JSONObject("""{"frases":true,"enlace":"https://drive.google.com","carpeta":{"id":"x","nombre":"y"},"encargo":{"partes":[]},"archivos":[{"nombre":"00 - Audio completo.wav","id":"a","seg":372.4,"onda":{"v":"02328447584692091e9fac46c46a5c9a96b2e222e3c555f1375ccefc57f39aed1df8d3b3c453a2c35245f9fc7cf7e21a9ede1b35f3e6a664023293377a2b18e1","q":"0000000000000000000011111111111111111111111100000000000000000000","quienes":["Narrador","Carla"]}},{"nombre":"01 - Carla abrió la vieja casa.wav","id":"b","seg":184.2,"onda":{"v":"1e81b2a773392320466a6e3f53b1ede9a12e7fc7cf9f54253c2a354c3b3d8fd1dea93f75cfecc5731f555c3e222e2b69a9c5a64c64caf9e19029648574482320","q":"0000000000000000000011111111111111111111111100000000000000000000","quienes":["Narrador","Carla"]}},{"nombre":"02 - De pronto la luz se apagó.wav","id":"c","seg":62,"fid":0.5}]}"""), false)
            }
            assertEquals(2, Modelo.frases.size)
            assertTrue(Modelo.audios.last().duda)
            foto("listos")
            haz { Modelo.hoja = Hoja.Corregir(0) }
            foto("corregir")
            haz { Modelo.hoja = Hoja.Ajustes }
            foto("ajustes")
            haz { Modelo.hoja = Hoja.Ayuda }
            foto("ayuda")
            haz {
                Modelo.maquina = Maquina.Apagada
                Modelo.hoja = null
                Modelo.otro()
                assertEquals("y", Modelo.proyectos.single().nombre)
                assertEquals(246.2f, Modelo.proyectos.single().seg, .1f) // el audio completo no se cuenta dos veces
                Modelo.termino(JSONObject("""{"enlace":"","carpeta":{"id":"z","nombre":"El faro de los que esperan"},"archivos":[{"nombre":"01 - Uno.wav","id":"d","seg":31}]}"""), false)
                Modelo.otro()
            }
            foto("proyectos")
            haz { Modelo.hoja = Hoja.Nombre(Modelo.proyectos.last()) }
            foto("nombre")
            haz { Modelo.renombrar(Modelo.proyectos.last(), "  La casa vieja "); Modelo.hoja = Hoja.Eliminar(Modelo.proyectos.last()) }
            assertEquals("La casa vieja", Modelo.proyectos.last().nombre)
            assertEquals("El faro de los que esperan", Modelo.proyectos.first().nombre)
            foto("eliminar")
            haz { Modelo.hoja = null }
            // deslizar el último de la lista con el dedo
            val pantalla = c.resources.displayMetrics
            i.uiAutomation.executeShellCommand("input swipe ${pantalla.widthPixels * 7 / 10} ${pantalla.heightPixels * 78 / 100} ${pantalla.widthPixels / 5} ${pantalla.heightPixels * 78 / 100} 250").close()
            foto("deslizado", 2500)
            haz { Modelo.abrir(Modelo.proyectos.last()) }
            foto("abierto")
            // cerrar la sesión no borra nada
            haz { Modelo.ir(Vista.Traer); Modelo.hoja = Hoja.Ajustes }
            foto("ajustes-cuenta")
            haz { Modelo.hoja = Hoja.Olvidar }
            foto("olvidar")
            val tenia = Modelo.proyectos.map { it.id } to Modelo.texto
            haz { Modelo.salio() }
            assertEquals(Vista.Entrar, Modelo.vista)
            foto("volver")
            assertTrue(File(c.filesDir, "proyectos.json").exists())
            haz { Modelo.entro("ana@ejemplo.com", "") }
            assertEquals(Vista.Traer, Modelo.vista)
            assertEquals(tenia, Modelo.proyectos.map { it.id } to Modelo.texto)
            haz { Modelo.abrir(Modelo.proyectos.last()) }
            haz {
                assertEquals("x", Modelo.abierto?.id)
                assertEquals("La casa vieja", Modelo.nombreAudios)
                val (faro, casa) = Modelo.proyectos
                Modelo.quitar(faro, deDrive = false)
                assertTrue(File(c.filesDir, "ultimo.json").exists()) // solo salió de la lista
                Modelo.quitar(casa, deDrive = true)
                assertTrue(Modelo.audios.isEmpty() && Modelo.proyectos.isEmpty())
                Modelo.olvido()
                assertTrue(Modelo.proyectos.isEmpty() && Modelo.correo.isEmpty())
                assertFalse(File(c.filesDir, "proyectos.json").exists())
            }
            assertEquals(Vista.Entrar, Modelo.vista)
        }
    }
}
