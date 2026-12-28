plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

/** El mismo número que el escritorio: el de `Cargo.toml`. Con `-PfabeliraVersion=9.9.9` se prueba cómo se actualiza. */
val numero = providers.gradleProperty("fabeliraVersion").orElse(
    providers.fileContents(rootProject.layout.projectDirectory.file("../Cargo.toml")).asText.map { Regex("(?m)^version = \"(.+?)\"").find(it)!!.groupValues[1] },
).get()

android {
    namespace = "app.fabelira"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "app.fabelira"
        minSdk = 26
        targetSdk = 36
        versionName = numero
        versionCode = numero.split(".").fold(0) { n, x -> n * 100 + x.toInt() } // 1.4.0 es 10400
        manifestPlaceholders["nombre"] = "Fabelira Pruebas"
        // De dónde se actualiza. Vacío: la de pruebas no se cambia sola por la que usa la gente
        buildConfigField("String", "SITIO", "\"\"")
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".prueba"
            buildConfigField("String", "SITIO", "\"http://127.0.0.1:8099\"") // un GitHub de mentira, ver README
        }
        // La que usa la gente. Sale sin firmar: la firma `publicar.sh`, que es lo único que toca la llave
        release {
            manifestPlaceholders["nombre"] = "Fabelira"
            buildConfigField("String", "SITIO", "\"https://github.com/joaoelian204/fabelira/releases\"")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
        // La nuestra, para ver los cambios antes de publicarlos. Igual de ligera, y se instala junto a la otra sin tocarla
        create("prueba") {
            initWith(getByName("release"))
            manifestPlaceholders["nombre"] = "Fabelira Pruebas"
            buildConfigField("String", "SITIO", "\"\"")
            applicationIdSuffix = ".prueba"
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    // Sin la lista cifrada de librerías que Android mete para la tienda: nadie más que Google puede leerla
    buildFeatures { buildConfig = true }
    dependenciesInfo { includeInApk = false }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.core:core-ktx:1.19.0")
    implementation("com.google.android.gms:play-services-auth:22.0.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
}

/** Compila el cerebro en Rust y lo deja donde Android lo espera. */
abstract class CompilaNucleo @Inject constructor(private val ejecuta: ExecOperations) : DefaultTask() {
    @get:InputFiles @get:PathSensitive(PathSensitivity.RELATIVE) abstract val fuentes: ConfigurableFileCollection
    @get:Internal abstract val carpeta: DirectoryProperty
    @get:Input abstract val procesadores: ListProperty<String>
    @get:OutputDirectory abstract val salida: DirectoryProperty

    @TaskAction
    fun compila() {
        ejecuta.exec {
            workingDir(carpeta)
            commandLine(listOf("cargo", "ndk", "-P", "26", "-o", salida.get().asFile.path) + procesadores.get().flatMap { listOf("-t", it) } + listOf("build", "--release", "--locked"))
        }
    }
}

/** Las voces son las del escritorio: se copian al compilar para no tenerlas dos veces en el repositorio. */
abstract class CopiaVoces : DefaultTask() {
    @get:InputFiles @get:PathSensitive(PathSensitivity.NAME_ONLY) abstract val archivos: ConfigurableFileCollection
    @get:OutputDirectory abstract val salida: DirectoryProperty

    @TaskAction
    fun copia() = archivos.forEach { it.copyTo(salida.file(it.name).get().asFile, overwrite = true) }
}

androidComponents {
    onVariants { v ->
        val nombre = v.name.replaceFirstChar { it.uppercase() }
        val nucleo = tasks.register<CompilaNucleo>("compilaNucleo$nombre") {
            carpeta = rootProject.layout.projectDirectory.dir("nucleo")
            fuentes.from(rootProject.fileTree("nucleo") { include("src/**", "Cargo.toml", "Cargo.lock") }, rootProject.fileTree("../motor/colab") { include("*.py", "*.sh") }, rootProject.files("../src/guion.rs", "../src/idioma.rs", "../src/reparto.rs", "../recursos/voces.json"))
            // x86_64 solo hace falta en el teléfono virtual
            procesadores = if (v.buildType == "release") listOf("arm64-v8a", "armeabi-v7a") else listOf("arm64-v8a", "x86_64")
        }
        v.sources.jniLibs?.addGeneratedSourceDirectory(nucleo, CompilaNucleo::salida)
        val voces = tasks.register<CopiaVoces>("copiaVoces$nombre") {
            archivos.from(rootProject.file("../recursos/voces.json"), rootProject.fileTree("../recursos/voces"), rootProject.fileTree("../recursos/muestras"))
        }
        v.sources.assets?.addGeneratedSourceDirectory(voces, CopiaVoces::salida)
    }
}

// Las pruebas reemplazan la app y borran sus datos. Con un teléfono real conectado, Gradle las correría también ahí
val destino = providers.environmentVariable("ANDROID_SERIAL").orElse("")
tasks.matching { it.name.startsWith("connected") }.configureEach {
    val d = destino
    doFirst { check(d.get().startsWith("emulator-")) { "Solo en el teléfono virtual: ANDROID_SERIAL=emulator-5554 ./gradlew connectedDebugAndroidTest" } }
}
