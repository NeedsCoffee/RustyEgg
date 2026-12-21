fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/rustyegg.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/rustyegg.ico")
            .compile()
            .expect("Failed to embed the RustyEgg icon");
    }
}
