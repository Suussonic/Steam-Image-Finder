fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "Steam Image Finder")
            .set("FileDescription", "Steam Image Finder");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icône de l'exécutable non intégrée : {e}");
        }
    }
}
