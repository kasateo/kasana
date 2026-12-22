fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/windows/kasana.ico"
    );
    println!("cargo:rerun-if-changed={icon}");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(icon);
    resource.set("ProductName", "Kasana");
    resource.set("FileDescription", "Kasana Setup");
    resource.set("OriginalFilename", "Kasana-Setup.exe");
    resource
        .compile()
        .expect("cannot embed the installer's icon");
}
