// Icono y datos del ejecutable de Windows.
fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/logo.ico")
            .set("ProductName", "SkillDeck")
            .set("FileDescription", &std::env::var("CARGO_PKG_DESCRIPTION").unwrap_or_default())
            .set("CompanyName", "FranciscoFdez05")
            .set("LegalCopyright", "© 2026 FranciscoFdez05");
        resource.compile().expect("no se pudo incluir el icono en el ejecutable");
    }
}
