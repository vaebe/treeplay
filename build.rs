fn main() {
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target == "macos" {
        println!("cargo:rerun-if-changed=src/window.m");
        cc::Build::new().file("src/window.m").compile("window");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/lib");
    }
    #[cfg(windows)]
    if target == "windows" {
        println!("cargo:rerun-if-changed=packaging/TreePlay.rc");
        println!("cargo:rerun-if-changed=packaging/TreePlay.ico");
        embed_resource::compile("packaging/TreePlay.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
