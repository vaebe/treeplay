fn main() {
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target == "macos" {
        println!("cargo:rerun-if-changed=src/window.m");
        cc::Build::new()
            .file("src/window.m")
            .flag("-fobjc-arc")
            .compile("window");
        for framework in [
            "AppKit",
            "AVFoundation",
            "QuartzCore",
            "CoreMedia",
            "CoreVideo",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
    if target == "windows" {
        for file in ["TreePlay.rc", "TreePlay.manifest", "TreePlay.ico"] {
            println!("cargo:rerun-if-changed=packaging/{file}");
        }
        windows_resources();
    }
}

// GPUI 的 TaskDialogIndirect 依赖 Common Controls v6，所有 Windows 可执行文件都需要清单。
#[cfg(windows)]
fn windows_resources() {
    embed_resource::compile_for_everything("packaging/TreePlay.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}

// build.rs 在宿主机上执行，Mac 交叉编译时也必须链接同一份资源。
#[cfg(not(windows))]
fn windows_resources() {
    println!("cargo:rerun-if-env-changed=ZIG");
    let zig = std::env::var_os("ZIG").unwrap_or_else(|| "zig".into());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("TreePlay.res");
    let result = std::process::Command::new(zig)
        .args(["rc", "/fo"])
        .arg(&out)
        .arg("packaging/TreePlay.rc")
        .status()
        .expect("Windows 交叉编译需要 zig rc");
    assert!(result.success(), "Windows 资源编译失败");
    println!("cargo:rustc-link-arg={}", out.display());
}
