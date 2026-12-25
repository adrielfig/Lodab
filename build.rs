//! Puts the icons, the details shown in the file's properties and the manifest into the program.

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=app.manifest");
    winresource::WindowsResource::new()
        .set_language(0x0409) // English
        .set_icon("assets/lydab.ico")
        .set_icon_with_id("assets/lydab-paused.ico", "2")
        .set_manifest_file("app.manifest")
        .set("ProductName", "Lydab")
        .set("FileDescription", "Lydab - gentle alert for a loud voice")
        .set("Comments", env!("CARGO_PKG_DESCRIPTION"))
        .set("CompanyName", "adrielfig")
        .set("LegalCopyright", "© 2026 adrielfig, MIT License")
        .set("InternalName", "lydab")
        .set("OriginalFilename", "Lydab.exe")
        .compile()
        .expect("could not add the icons and file details");
}
