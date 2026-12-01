//! Build script: gives the Windows executable its icon and version information.

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/windows/app.rc");
    println!("cargo:rerun-if-changed=../../assets/icon/icon.ico");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        // Icon and version resource; skipped quietly if no resource compiler is available.
        let _ = embed_resource::compile("../../packaging/windows/app.rc", embed_resource::NONE).manifest_optional();
    }
}
