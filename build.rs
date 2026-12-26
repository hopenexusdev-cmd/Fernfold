fn main() {
    if std::env::var_os("CARGO_FEATURE_WEB_COMPAT").is_none() {
        return;
    }
    println!("cargo:rerun-if-changed=assets");
    let local = std::path::Path::new("assets/screens.json").is_file()
        && std::path::Path::new("assets/local.js").is_file();
    let (screens, script) = if local {
        ("screens.json", "local.js")
    } else {
        ("example.json", "example.js")
    };
    println!("cargo:rustc-env=CANVAS_SCREENS={screens}");
    println!("cargo:rustc-env=CANVAS_PACK={script}");
}
