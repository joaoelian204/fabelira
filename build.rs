/// De donde salen las versiones nuevas: `dueño/proyecto`. En GitHub Actions se sabe solo; si no, se toma de Cargo.toml.
fn repositorio() -> String {
    let var = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
    let de_cargo = || {
        var("CARGO_PKG_REPOSITORY")
            .map(|r| r.trim_start_matches("https://github.com/").trim_end_matches(['/']).trim_end_matches(".git").into())
    };
    var("FABELIRA_REPO").or_else(|| var("GITHUB_REPOSITORY")).or_else(de_cargo).unwrap_or_default()
}

/// En Windows, el logo y los datos del programa van dentro del propio archivo.
#[cfg(windows)]
fn logo_windows() {
    println!("cargo:rerun-if-changed=recursos/fabelira.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("recursos/fabelira.ico").set("ProductName", "Fabelira").set("FileDescription", "Fabelira");
    r.compile().expect("no se pudo poner el logo");
}
#[cfg(not(windows))]
fn logo_windows() {}

fn main() {
    for v in ["FABELIRA_REPO", "GITHUB_REPOSITORY"] {
        println!("cargo:rerun-if-env-changed={v}");
    }
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rustc-env=FABELIRA_REPO={}", repositorio());
    logo_windows();
    let ajustes = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/app.slint", ajustes).expect("la interfaz no compila");
}
