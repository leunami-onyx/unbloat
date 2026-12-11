// Sematkan ikon dan info versi (publisher) ke exe Windows.
// Ini hanya version resource, bukan code signing, jadi
// SmartScreen masih bisa menampilkan unknown publisher.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let versi = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("CompanyName", "leunami-onyx");
        res.set("ProductName", "Unbloat");
        res.set(
            "FileDescription",
            "Unbloat, alat debloat Windows dari Aether Studio",
        );
        res.set("LegalCopyright", "\u{00a9} 2026 leunami-onyx");
        res.set("OriginalFilename", "unbloat.exe");
        res.set("InternalName", "unbloat");
        res.set("FileVersion", &versi);
        res.set("ProductVersion", &versi);
        // Versi numerik FILEVERSION dan PRODUCTVERSION mengikuti
        // versi paket: major << 48 | minor << 32 | patch << 16.
        let mut bagian = versi.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
        let major = bagian.next().unwrap_or(0);
        let minor = bagian.next().unwrap_or(0);
        let patch = bagian.next().unwrap_or(0);
        let numerik = (major << 48) | (minor << 32) | (patch << 16);
        res.set_version_info(winresource::VersionInfo::FILEVERSION, numerik);
        res.set_version_info(winresource::VersionInfo::PRODUCTVERSION, numerik);
        if let Err(e) = res.compile() {
            println!("cargo:warning=gagal menyematkan ikon dan info versi exe: {}", e);
        }
    }
}
