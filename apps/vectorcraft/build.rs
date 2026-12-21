// Modificado por A.CBRN! Creative Studio para A.CBRN! Vector. Obra original: VectorCraft del equipo ArtCraft (https://github.com/storytold/vectorcraft), Apache-2.0.
//! Windows only: embed the app icon and version info (VERSIONINFO) into `acbrn-vector.exe`.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `ACBRN_VECTOR_REQUIRE_WINRES=1` turns it into
//! an error (for release builds).

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/acbrn-vector.ico");
    println!("cargo:rerun-if-env-changed=ACBRN_VECTOR_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/app-icon/acbrn-vector.ico")
        .set("ProductName", "A.CBRN! Vector")
        .set("FileDescription", "A.CBRN! Vector vector illustration editor")
        .set("CompanyName", "A.CBRN! Creative Studio")
        .set("LegalCopyright", "Copyright (c) the VectorCraft authors; modificaciones Copyright (c) 2026 A.CBRN! Creative Studio. MIT OR Apache-2.0.")
        .set("OriginalFilename", "acbrn-vector.exe")
        .set("InternalName", "vectorcraft");
    if let Err(e) = res.compile() {
        if std::env::var_os("ACBRN_VECTOR_REQUIRE_WINRES").is_some() {
            return Err(format!("embedding Windows resources failed: {e}"));
        }
        println!("cargo:warning=acbrn-vector.exe built without icon/version resources: {e}");
    }
    Ok(())
}
