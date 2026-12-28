package app.fabelira

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.maxLength
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.foundation.text.BasicText
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

private fun cerrar() { Sonido.parar(); Modelo.hoja = null }

@Composable
fun Hojas(m: Manos) {
    val h = Modelo.hoja
    // al cerrarse sigue dibujando la última mientras se desvanece
    var ultima by remember { mutableStateOf<Hoja?>(null) }
    if (h != null) ultima = h
    AnimatedVisibility(h != null && h != Hoja.Foco, enter = fadeIn(tween(160)), exit = fadeOut(tween(120))) {
        Box(Modifier.fillMaxSize().background(Color(0xBB07080D)).clickable(remember { MutableInteractionSource() }, null, onClickLabel = "Cerrar") { cerrar() }.statusBarsPadding().imePadding(), Alignment.BottomCenter) {
            Column(
                Modifier.animateEnterExit(enter = slideInVertically(tween(220)) { it / 6 }).widthIn(max = 560.dp).fillMaxWidth().padding(top = 24.dp)
                    .clip(RoundedCornerShape(32.dp, 32.dp)).background(Panel).clickable(remember { MutableInteractionSource() }, null) {}.navigationBarsPadding().padding(16.dp, 14.dp, 16.dp, 16.dp),
                Arrangement.spacedBy(10.dp),
            ) {
                when (val x = ultima) {
                    is Hoja.Bienvenida -> Bienvenida()
                    is Hoja.Opciones -> Opciones(m)
                    is Hoja.Ajustes -> Ajustes(m)
                    is Hoja.Ayuda -> Ayuda(m)
                    is Hoja.Cancelar -> Cancelar(m)
                    is Hoja.Olvidar -> Olvidar(m)
                    is Hoja.Como -> Como(m)
                    is Hoja.Nueva -> Nueva(m)
                    is Hoja.AMedias -> AMedias()
                    is Hoja.LargoAMedias -> LargoAMedias(m)
                    is Hoja.Voces -> Voces(x.quien)
                    is Hoja.Corregir -> key(x.parte) { Corregir(x.parte, m) }
                    is Hoja.Nombre -> key(x.p.id) { Nombre(x.p) }
                    is Hoja.Eliminar -> key(x.p.id) { Eliminar(x.p, m) }
                    is Hoja.Aviso -> { Titulo(x.titulo); Letra(x.texto, 18, color = Suave); Boton("Entendido", fuerte = true) { cerrar() } }
                    else -> {}
                }
            }
        }
    }
    if (h == Hoja.Foco) Foco()
}

@Composable
private fun Titulo(t: String) = Row(Modifier.semantics { paneTitle = t }, verticalAlignment = Alignment.CenterVertically) {
    Letra(t, 21, Modifier.weight(1f).semantics { heading() }, fuerte = true)
    Redondo(R.drawable.ic_cerrar, "Cerrar") { cerrar() }
}

@Composable
private fun ColumnScope.Corre(dentro: @Composable ColumnScope.() -> Unit) =
    Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()), Arrangement.spacedBy(10.dp), content = dentro)

/** Lo primero que se ve al entrar, y en Ajustes cuando se quiera: qué es gratis, de quién es la máquina y por qué se espera. */
@Composable
private fun ColumnScope.Bienvenida() {
    Titulo("Así funciona Fabelira")
    Corre {
        Row(Modifier.fillMaxWidth().background(Hondo, RoundedCornerShape(24.dp)).padding(10.dp, 16.dp), verticalAlignment = Alignment.Top) {
            Paso(R.drawable.ic_archivo, "Tu guion")
            Union()
            Paso(R.drawable.ic_maquina, "Una máquina de Google le pone voz")
            Union()
            Paso(R.drawable.ic_carpeta, "Tus audios en tu Drive")
        }
        Tarjeta {
            Dato(R.drawable.ic_gratis, "Es gratis", "Fabelira es un proyecto abierto. No cobra, no tiene anuncios y no pide tarjeta.")
            Dato(R.drawable.ic_reloj, "La primera vez se espera un poco", "Google tarda unos dos minutos en encender tu máquina. Después queda lista ${Creador.MINUTOS} minutos: lo que hagas en ese rato empieza enseguida, y luego se apaga sola.")
            Dato(R.drawable.ic_maquina, "Los límites los pone Google", "Usamos Google Colab con tu cuenta. Al ser gratis, a veces no hay máquinas libres o se acaba el uso del día. Si pasa, te lo digo y tu guion queda guardado.")
            Dato(R.drawable.ic_privado, "Lo tuyo es tuyo", "Fabelira solo ve los archivos que ella crea. No ve tu contraseña ni el resto de tu Drive.")
        }
        Tarjeta { Preparar() }
    }
    Boton("Entendido", fuerte = true) { Modelo.vio("vioBienvenida"); cerrar() }
}

@Composable
private fun RowScope.Paso(icono: Int, t: String) = Column(Modifier.weight(1f), Arrangement.spacedBy(8.dp), Alignment.CenterHorizontally) {
    Sello(icono, CircleShape)
    Letra(t, 13, fuerte = true, centro = true)
}

@Composable
private fun Union() = Row(Modifier.height(44.dp).padding(horizontal = 2.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
    repeat(3) { Box(Modifier.size(4.dp).background(Ambar.copy(alpha = .4f + it * .3f), CircleShape)) }
}

@Composable
private fun Dato(icono: Int, t: String, d: String) = Row(Modifier.padding(vertical = 10.dp), Arrangement.spacedBy(14.dp)) {
    Icono(icono, Ambar)
    Column(Modifier.weight(1f)) { Letra(t, 16, fuerte = true); Letra(d, 14, color = Suave) }
}

@Composable
private fun Preparar() = Interruptor("Preparar la máquina antes", "Se enciende cuando traes un guion, mientras revisas las voces. Esperas menos, pero gasta un poco más del uso gratis de Google.", R.drawable.ic_rapido, Modelo.preparar) { Modelo.cambia("preparar") }

@Composable
private fun LasOpciones() {
    Interruptor("Con emoción", "Las voces suenan alegres, tristes o con miedo según la historia.", R.drawable.ic_emocion, Modelo.emocion) { Modelo.cambia("emocion") }
    Interruptor("Audio completo", "Además de las partes, uno con toda la historia seguida.", R.drawable.ic_junto, Modelo.junto) { Modelo.cambia("junto") }
    Preparar()
}

@Composable
private fun ColumnScope.Opciones(m: Manos) {
    Titulo("Elige cómo los quieres")
    Corre {
        Letra("Enciende o apaga lo que prefieras. Si no estás seguro, déjalo así.", 16, color = Suave)
        Tarjeta { LasOpciones() }
    }
    Boton("Generar ${audios(Modelo.cuantos())}", icono = R.drawable.ic_crear, fuerte = true) { m.generar() }
}

@Composable
private fun ColumnScope.Ajustes(m: Manos) {
    Titulo("Ajustes")
    Corre {
        Version()
        // mientras se crean, para eso está Cancelar, que pregunta antes
        if (Modelo.vista != Vista.Creando) EstadoMaquina(m)
        Tarjeta { LasOpciones() }
        Idiomas("Idioma del guion", listOf("" to "Automático") + IDIOMAS, Modelo.idioma, muestra = if (Modelo.idioma.isEmpty()) Modelo.guion.principal?.let { "${idiomaEscrito(it)} (detectado)" } else null) { Modelo.idioma(it) }
        Tarjeta {
            Row(Modifier.padding(vertical = 8.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) { Icono(R.drawable.ic_subtitulos, Suave); Letra("Subtítulos", 16, fuerte = true) }
            Elegir(listOf("" to "No", "normales" to "Normales", "cortos" to "Cortos"), Modelo.subtitulos) { Modelo.subtitulos(it) }
            Spacer(Modifier.height(8.dp))
        }
        Tarjeta {
            Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).clickable(role = Role.Button) { Modelo.hoja = Hoja.Bienvenida }, Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                Icono(R.drawable.ic_ayuda, Suave)
                Letra("Cómo funciona y qué límites tiene", 16, Modifier.weight(1f), fuerte = true)
                Icono(R.drawable.ic_cambiar, Suave, 18.dp)
            }
        }
        if (Modelo.correo.isNotEmpty()) Tarjeta {
            Row(Modifier.padding(top = 10.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                Icono(R.drawable.ic_correo, Suave)
                Column { Letra(Modelo.correo, 16, fuerte = true); if (Modelo.plan.isNotEmpty()) Letra("Colab ${Modelo.plan}", 13, color = Suave) }
            }
            Spacer(Modifier.height(10.dp))
        }
        if (Modelo.correo.isNotEmpty() && Modelo.vista != Vista.Creando) {
            Boton("Cerrar sesión", icono = R.drawable.ic_salir, debajo = "Tu guion y tus proyectos se quedan aquí") { m.salir(false) }
            Boton("Quitar el permiso y borrar mis datos", plano = true, color = Rojo) { Modelo.hoja = Hoja.Olvidar }
        }
        Letra("Proyecto independiente, sin relación con Google.", 13, Modifier.fillMaxWidth().padding(8.dp), color = Suave, centro = true)
    }
}

/** Qué versión es esta y si hay otra. */
@Composable
private fun Version() {
    val alcance = rememberCoroutineScope()
    val n = Actualizar.nueva
    Tarjeta {
        Row(Modifier.fillMaxWidth().heightIn(min = 64.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
            Icono(R.drawable.ic_marca, Ambar)
            Column(Modifier.weight(1f)) {
                Letra("Versión ${BuildConfig.VERSION_NAME}", 16, fuerte = true)
                Letra(
                    when {
                        BuildConfig.SITIO.isEmpty() -> "Es la app de pruebas"
                        n != null -> "Ya salió la ${n.version}"
                        Actualizar.estado == Actualizar.Estado.Mirando -> "Buscando si hay otra"
                        Actualizar.estado == Actualizar.Estado.AlDia -> "Tienes la última"
                        else -> "No se pudo comprobar si hay otra"
                    }, 13, color = Suave,
                )
            }
            if (n != null) { if (Modelo.vista != Vista.Creando) Enlace("Actualizar") { Modelo.hoja = Hoja.Nueva } }
            else if (BuildConfig.SITIO.isNotEmpty() && Actualizar.estado != Actualizar.Estado.Mirando) Enlace("Comprobar") { alcance.launch { Actualizar.buscar(ya = true) } }
        }
    }
}

@Composable
private fun Olvidar(m: Manos) {
    Titulo("¿Quitar el permiso y borrar tus datos?")
    Letra("Se borran de este teléfono tu guion, tu lista de proyectos y tu correo. Los audios siguen en tu Google Drive.", 16, color = Suave)
    Letra("Sirve también para entrar con otra cuenta.", 16, color = Suave)
    Boton("Quitar y borrar", icono = R.drawable.ic_borrar, color = Rojo) { m.salir(true) }
    Boton("No, dejar todo como está", fuerte = true) { Modelo.hoja = null }
}

@Composable
private fun ColumnScope.Ayuda(m: Manos) {
    Titulo("Ayuda")
    var abierta by remember { mutableIntStateOf(-1) }
    Corre {
        PREGUNTAS.forEachIndexed { i, p ->
            val si = i == abierta
            Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)).background(if (si) Elegido else Alto).animateContentSize(tween(160))) {
                Row(Modifier.fillMaxWidth().heightIn(min = 54.dp).clickable(onClickLabel = if (si) "Cerrar" else "Abrir", role = Role.Button) { abierta = if (si) -1 else i }.padding(18.dp, 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Letra(p.titulo, 16, Modifier.weight(1f), fuerte = true, color = if (si) Ambar else Texto)
                    Icono(R.drawable.ic_abajo, Suave, 20.dp)
                }
                if (si) Column(Modifier.padding(18.dp, 0.dp, 18.dp, 16.dp), Arrangement.spacedBy(10.dp)) {
                    Letra(p.texto, 15)
                    if (p.extra.isNotEmpty()) Letra(p.extra, 14, Modifier.fillMaxWidth().background(Fondo, RoundedCornerShape(14.dp)).padding(14.dp, 12.dp))
                    if (p.accion == "copiar") {
                        var copiado by remember { mutableStateOf(false) }
                        Boton(if (copiado) "Copiado" else "Copiar mensaje", icono = R.drawable.ic_copiar, fuerte = true) { m.copiar(p.extra); copiado = true }
                    }
                    if (p.accion == "ejemplo" && Modelo.vista !in listOf(Vista.Entrar, Vista.Creando)) Boton("Ver cómo se escribe", fuerte = true) { Modelo.hoja = Hoja.Como }
                }
            }
        }
    }
}

@Composable
private fun Cancelar(m: Manos) {
    Titulo("¿Cancelar los audios?")
    Letra("Se detiene la creación y se apaga la máquina. Tu guion se conserva.", 18, color = Suave)
    Boton("Seguir creando", fuerte = true) { cerrar() }
    Boton("Cancelar los audios") { m.apagar(); cerrar() }
}

@Composable
private fun ColumnScope.Nueva(m: Manos) {
    val n = Actualizar.nueva ?: return
    val va = Actualizar.va
    Titulo("Hay una versión nueva: ${n.version}")
    Corre {
        Letra("Tienes la ${BuildConfig.VERSION_NAME}.", 16, color = Suave)
        for (x in n.novedades) Letra(x, 16)
        Letra("Tu cuenta y tus proyectos se quedan como están. Al terminar, la app se cierra: ábrela otra vez.", 16, color = Suave)
        if (!LocalContext.current.packageManager.canRequestPackageInstalls()) Letra("Android te pedirá permiso solo esta vez: activa el interruptor y vuelve.", 16)
        if (Actualizar.fallo.isNotEmpty()) Letra(Actualizar.fallo, 15, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, color = Rojo)
    }
    if (va != null) Box(Modifier.fillMaxWidth().height(6.dp).clip(CircleShape).background(Alto)) { Box(Modifier.fillMaxWidth(va).fillMaxHeight().background(Ambar)) }
    Boton(if (va == null) "Actualizar, ${n.megas}" else if (va < 1f) "Descargando ${(va * 100).toInt()}%" else "Instalando", fuerte = true, activo = va == null) { m.actualizar() }
}

/** Las dos maneras de escribir un guion, con una muestra de cada una. */
@Composable
private fun Como(m: Manos) {
    var una by remember { mutableStateOf(false) }
    Titulo("Cómo escribir tu guion")
    Elegir(listOf("varias" to "Varias voces", "una" to "Una voz"), if (una) "una" else "varias") { una = it == "una" }
    Letra(if (una) "Escribe normal, como un cuento o un capítulo de un libro." else "En cada línea pon quién habla, dos puntos y lo que dice. Entre paréntesis, cómo lo dice.", 16, color = Suave)
    // las dos muestras ocupan lo mismo, para que nada salte al cambiar
    Column(Modifier.fillMaxWidth().background(Fondo, RoundedCornerShape(18.dp)).heightIn(min = 150.dp).padding(16.dp), Arrangement.spacedBy(12.dp)) {
        if (una) {
            Letra("La luz se apagó. Carla se quedó quieta, escuchando la lluvia.", 16)
            Letra("Alguien subía por la escalera.", 16)
        } else {
            Renglon("Narrador:", "La luz se apagó.", 0)
            Renglon("Carla (miedo):", "¿Quién está ahí?", 1)
            Renglon("Andrés:", "Soy yo. Tranquila.", 2)
        }
    }
    Letra("Deja una línea en blanco para empezar otra parte. Cada parte es un audio.", 16, color = Suave)
    Boton("Abrir un guion así") { m.ejemplo(una) }
}

@Composable
private fun Renglon(quien: String, dice: String, color: Int) =
    BasicText(buildAnnotatedString { withStyle(SpanStyle(colorDe(color), fontWeight = FontWeight.Bold)) { append(quien) }; append(" $dice") }, style = letra(16))

@Composable
private fun AMedias() {
    val alcance = rememberCoroutineScope()
    Titulo("Dejaste este guion sin terminar")
    Letra("«${Modelo.nombre}», ${partes(Modelo.guion.partes.size)}", 18, color = Suave, lineas = 3)
    Boton("Seguir con este guion", fuerte = true) { Modelo.ir(Vista.Revisar) }
    Boton("Descartarlo", debajo = "Se borra de la app. Tu archivo original no se toca", color = Rojo) { alcance.launch { Modelo.otro() } }
}

@Composable
private fun LargoAMedias(m: Manos) {
    val l = Modelo.largo ?: return
    val alcance = rememberCoroutineScope()
    Titulo("Te faltan ${partes(l.partes - l.listas)}")
    Letra("De «${l.nombre}» ya hay ${l.listas} de ${l.partes} partes en tu Drive.", 18, color = Suave, lineas = 4)
    Boton("Crear las que faltan", fuerte = true) { cerrar(); m.seguirLargo() }
    Boton("Dejarlo así", debajo = "Las partes ya creadas se quedan en tu Drive") { alcance.launch { Modelo.dejarLargo(); cerrar() } }
}

@Composable
private fun Nombre(p: Proyecto) {
    val t = remember { TextFieldState(p.nombre) }
    val foco = remember { FocusRequester() }
    val alcance = rememberCoroutineScope()
    val vale = t.text.isNotBlank()
    fun guarda() { if (t.text.isNotBlank()) alcance.launch { Modelo.renombrar(p, t.text.toString()); cerrar() } }
    LaunchedEffect(Unit) { foco.requestFocus() }
    Titulo("Editar nombre")
    BasicTextField(
        t, Modifier.fillMaxWidth().background(Fondo, RoundedCornerShape(18.dp)).border(2.dp, Ambar, RoundedCornerShape(18.dp)).padding(16.dp).focusRequester(foco).semantics { contentDescription = "Nombre del proyecto" },
        inputTransformation = InputTransformation.maxLength(80), textStyle = letra(18), cursorBrush = SolidColor(Ambar), lineLimits = TextFieldLineLimits.SingleLine,
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Done), onKeyboardAction = { guarda() },
    )
    Letra("Cambia el título aquí. La carpeta de tu Drive conserva el suyo.", 15, color = Suave)
    Boton("Guardar", fuerte = true, activo = vale) { guarda() }
}

/** Dos caminos bien separados. El que toca Drive pide confirmar, porque desde la app no hay vuelta atrás. */
@Composable
private fun Eliminar(p: Proyecto, m: Manos) {
    var deDrive by remember { mutableStateOf(false) }
    val alcance = rememberCoroutineScope()
    if (!deDrive) {
        Titulo("Eliminar proyecto")
        Letra("«${p.nombre}»", 18, color = Suave, lineas = 2)
        Boton("Solo de Proyectos recientes", debajo = "Tus audios siguen en Google Drive") { alcance.launch { Modelo.quitar(p, deDrive = false); cerrar() } }
        Boton("También de Google Drive", debajo = "Se elimina la carpeta con sus audios", color = Rojo) { deDrive = true }
    } else {
        Titulo("¿Eliminarlo también de Drive?")
        Letra("Se eliminará la carpeta de «${p.nombre}» con todo lo que tenga dentro. Ya no podrás abrirla desde Fabelira.", 18, color = Suave)
        Letra("Si te arrepientes, estará 30 días en la papelera de Google Drive.", 18, color = Suave)
        Boton("No, conservarlo", activo = !Modelo.borrando) { cerrar() }
        Boton(if (Modelo.borrando) "Eliminando…" else "Sí, eliminar de Drive", icono = R.drawable.ic_borrar, color = Rojo, activo = !Modelo.borrando) { m.borrarDeDrive(p) }
    }
}

/** Se ve el puesto; al tocarlo aparecen los demás ahí mismo. */
@Composable
private fun Idiomas(t: String, opciones: List<Pair<String, String>>, puesto: String, fondo: Color = Alto, muestra: String? = null, elige: (String) -> Unit) {
    var abierta by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)).background(fondo).animateContentSize(tween(160))) {
        Row(Modifier.fillMaxWidth().heightIn(min = 52.dp).clickable(onClickLabel = if (abierta) "Cerrar" else "Cambiar", role = Role.Button) { abierta = !abierta }.padding(horizontal = 16.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
            Icono(R.drawable.ic_idioma, Suave, 20.dp)
            Letra(t, 15, Modifier.weight(1f), color = Suave)
            Letra(muestra ?: opciones.first { it.first == puesto }.second, 16, fuerte = true, color = Ambar)
            Icono(R.drawable.ic_abajo, Suave, 20.dp)
        }
        if (abierta) FlowRow(Modifier.padding(12.dp, 2.dp, 12.dp, 14.dp), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(8.dp)) {
            for ((id, n) in opciones) Ficha(n, id == puesto) { elige(id); abierta = false }
        }
    }
}

@Composable
private fun ColumnScope.Voces(quien: Int) {
    val p = Modelo.guion.personajes.getOrNull(quien) ?: return
    val c = LocalContext.current
    val puesta = Modelo.voz(p.voz)
    var mujer by remember(quien) { mutableStateOf(puesta.mujer) }
    var estilo by remember(quien) { mutableStateOf("Todas") }
    val estilos = remember { listOf("Todas") + Modelo.voces.map { it.estilo }.distinct() }
    Titulo("Voz de ${p.nombre}")
    Elegir(listOf("h" to "Hombre", "m" to "Mujer"), if (mujer) "m" else "h") { mujer = it == "m" }
    Row(Modifier.horizontalScroll(rememberScrollState()), Arrangement.spacedBy(8.dp)) { for (e in estilos) Ficha(e, e == estilo) { estilo = e } }
    Idiomas("Oírlas en", IDIOMAS, Modelo.idiomaVoces) { Sonido.parar(); Modelo.idiomaVoces(it) }
    Corre {
        for (v in Modelo.voces.filter { it.mujer == mujer && (estilo == "Todas" || it.estilo == estilo) }.sortedBy { it.id != p.voz }) {
            val si = v.id == p.voz
            Row(Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(if (si) Elegido else Alto).padding(12.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                Oir("voz-${v.id}", "Oír a ${v.nombre}", colorDe(quien)) { Sonido.voz(c, v.id) }
                Row(Modifier.weight(1f).heightIn(min = 48.dp).clickable(onClickLabel = "Usar", role = Role.Button) { Modelo.usar(quien, v.id); cerrar() }, verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) { Letra(v.nombre, 16, fuerte = true); Letra(v.detalle, 13, color = Suave) }
                    if (si) Icono(R.drawable.ic_listo, Ambar) else Letra("Usar", 15, Modifier.padding(horizontal = 8.dp), fuerte = true, color = Ambar)
                }
            }
        }
    }
}

@Composable
private fun ColumnScope.Corregir(parte: Int, m: Manos) {
    val frases = remember(parte) { Modelo.frases.filter { it.parte == parte } }
    val nombres = remember { Modelo.frases.map { it.quien }.distinct() }
    var cual by remember { mutableIntStateOf(0) }
    Titulo("Corregir el audio ${parte + 1}")
    Corre {
        frases.forEachIndexed { i, f ->
            val color = nombres.indexOf(f.quien)
            Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(if (i == cual) Elegido else Alto).padding(12.dp), Arrangement.spacedBy(12.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Oir("frase-${f.n}", "Oír la frase", colorDe(color)) { m.oirFrase(f) }
                    Column(Modifier.weight(1f).heightIn(min = 48.dp).clickable(onClickLabel = "Elegir", role = Role.Button) { cual = i }, Arrangement.Center) {
                        Letra(f.quien + if (f.tono == null || f.tono == "normal") "" else ", ${tonoEscrito(f.tono)}", 13, fuerte = true, color = colorDe(color))
                        Letra(f.texto, 16)
                    }
                }
                if (i == cual) {
                    val t = remember { TextFieldState(f.texto) }
                    var tono by remember { mutableStateOf(f.tono ?: "normal") }
                    BasicTextField(
                        t, Modifier.fillMaxWidth().background(Fondo, RoundedCornerShape(18.dp)).border(2.dp, Ambar, RoundedCornerShape(18.dp)).padding(14.dp).semantics { contentDescription = "Texto de la frase" },
                        textStyle = letra(16), cursorBrush = SolidColor(Ambar),
                    )
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) { for (e in TONOS) Ficha(tonoEscrito(e), e == tono) { tono = e } }
                    Boton("Repetir esta frase", icono = R.drawable.ic_corregir, fuerte = true) { m.repetir(f, t.text.toString().trim(), tono) }
                }
            }
        }
    }
}

/** Oscurece todo menos el botón de Ajustes, una sola vez, para que se sepa dónde quedan las opciones. */
@Composable
private fun Foco() {
    val r = botonAjustes.value
    val d = LocalDensity.current
    BoxWithConstraints(Modifier.fillMaxSize().clickable(remember { MutableInteractionSource() }, null) { cerrar() }) {
        Canvas(Modifier.fillMaxSize()) {
            val radio = r.width / 2 + 5.dp.toPx()
            val hueco = Path().apply { fillType = PathFillType.EvenOdd; addRect(Rect(Offset.Zero, size)); addOval(Rect(r.center, radio)) }
            drawPath(hueco, Color(0xCC07080D))
            drawCircle(Ambar, radio, r.center, style = Stroke(5.dp.toPx()))
        }
        Column(
            with(d) { Modifier.padding(top = r.bottom.toDp() + 18.dp, end = (maxWidth - r.right.toDp()).coerceAtLeast(16.dp)) }.align(Alignment.TopEnd).padding(start = 16.dp).widthIn(max = 320.dp)
                .background(Panel, RoundedCornerShape(24.dp)).padding(18.dp),
            Arrangement.spacedBy(10.dp),
        ) {
            Letra("Tus opciones quedan aquí", 18, fuerte = true)
            Letra("Toca este botón, Ajustes, cuando quieras encender o apagar alguna. Tus audios ya se están creando.", 15, color = Suave)
            Boton("Entendido", fuerte = true) { cerrar() }
        }
    }
}
