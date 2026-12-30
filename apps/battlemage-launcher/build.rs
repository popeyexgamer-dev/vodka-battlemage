fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Vodka Battlemage");
        res.set("FileDescription", "Vodka Battlemage Launcher");
        res.set("LegalCopyright", "GPL-3.0-or-later (based on skuza-oss/vodka & larp)");
        res.compile().expect("failed to compile Windows icon resource");
    }
}
