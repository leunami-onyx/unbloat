# Unbloat

> **This project has moved.** Unbloat is now the debloat module of [Aether Toolbox](https://github.com/leunami-onyx/aether-toolbox), together with Driver, OEM Apps, and Device Info in one Rust exe. This repository is archived and no longer developed. The Unbloat releases below remain available for download. Get the latest version here: [Aether Toolbox releases](https://github.com/leunami-onyx/aether-toolbox/releases).
>
> **Proyek ini sudah pindah.** Unbloat sekarang menjadi modul debloat di [Aether Toolbox](https://github.com/leunami-onyx/aether-toolbox), bersama Driver, Aplikasi OEM, dan Info Perangkat dalam satu exe Rust. Repo ini diarsipkan dan tidak dikembangkan lagi. Rilis Unbloat di bawah tetap bisa diunduh.

Alat debloat Windows ringan dari **Aether Studio by Imanuel**. Satu file `unbloat.exe`, tanpa instalasi: hapus bloatware sampai bersih, matikan telemetri dan proses latar, kunci versi Windows supaya tidak naik sendiri, lalu unduh Brave. Antarmukanya berbahasa Inggris secara bawaan, dengan pilihan bahasa Indonesia di header. Seluruh teks, termasuk log, ikut bahasa terpilih.

Dibuat dan diuji langsung di laptop pengembangnya: Intel Core i3-5005U dual core, grafis terintegrasi, RAM 8 GB, SSD, Windows 10 22H2. Bukan cuma diuji di mesin virtual, hasil pengujian aslinya dirinci di bagian [Diuji di Windows asli](#diuji-di-windows-asli). Fokusnya mengurangi beban CPU dan RAM dari telemetri dan proses latar. Efek visual Windows tidak dimatikan.

## Unduh

Ambil `unbloat.exe` dari halaman [Releases](https://github.com/leunami-onyx/unbloat/releases), lalu klik kanan dan pilih **Run as administrator**. Tanpa hak administrator, tombol Terapkan nonaktif.

Catatan jujur soal peringatan Windows: exe ini ditandatangani sertifikat code signing buatan sendiri (self-signed, CN=leunami-onyx), jadi nama publisher **leunami-onyx** muncul di properti file dan prompt UAC. Karena sertifikatnya tidak diterbitkan otoritas tepercaya, Windows dan SmartScreen masih bisa menampilkan peringatan publisher belum terverifikasi. Tanda tangan ini membuktikan file tidak diubah setelah ditandatangani, bukan membuktikan identitas ke Windows.

SHA256 `unbloat.exe` v0.3.4: `9be3a9a351b84e8a3ece1d5a13407ebcc2dcebf432a4c6a37a1a728140834561`

## Fitur

- **Hapus bloatware sampai bersih.** Aplikasi bawaan Windows, aplikasi sponsor, dan aplikasi pihak ketiga berat dihapus beserta paket provisioned-nya, jadi tidak muncul lagi untuk pengguna baru. Termasuk aplikasi menu Start seperti Cortana dan Solitaire, dan Microsoft Edge (tier Hati-hati, WebView2 item terpisah dan dipertahankan secara bawaan).
- **Paket hantu ikut dibersihkan.** Bila aplikasi sudah hilang tetapi entri provisioned-nya masih terdaftar tanpa berkas paket, Unbloat membersihkan entri registry-nya dan menulis kunci Deprovisioned supaya Windows tidak memasangnya lagi.
- **Proses dimatikan dulu.** Sebelum aplikasi dihapus, prosesnya dimatikan supaya penghapusan tidak gagal karena file terkunci. Proses sistem kritis dan Unbloat sendiri tidak pernah dimatikan.
- **Status tiap item jelas.** Setiap item berlabel **Sudah didebloat**, **Belum didebloat**, atau **Tidak terpasang**, lengkap dengan ringkasan "X dari Y sudah didebloat", bilah kemajuan, dan filter status.
- **Tier rekomendasi.** Setiap aplikasi diberi badge **Wajib debloat**, **Disarankan**, **Opsional**, atau **Hati-hati** dengan peringatan, dan daftar dikelompokkan per tier. Tidak ada preset dan tidak ada yang tercentang otomatis: kamu yang memilih, badge hanya memandu.
- **Aplikasi kamu ikut terdaftar.** Hasil pindaian aplikasi terpasang ditampilkan dengan rekomendasi uninstall, jadi kamu bisa memilih sendiri mana yang dibuang.
- **Uninstall per aplikasi.** Tombol **Uninstall** di tiap baris aplikasi menghapus satu aplikasi itu saja, dengan konfirmasi, tanpa menunggu tombol Terapkan.
- **Terapkan per kategori.** Tombol Terapkan hanya menjalankan item tercentang di kategori yang sedang dibuka. Centang di kategori lain tetap tersimpan.
- **Windows Update mode Aman (bawaan).** Upgrade besar diblokir, misalnya Windows 10 tidak naik ke Windows 11 dan versi dikunci, tetapi update keamanan kecil di versi yang sama tetap diizinkan. Update driver lewat Windows Update dimatikan.
- **Privasi dan telemetri.** Telemetri, iklan dan saran Windows, Widgets dan berita taskbar, serta layanan latar yang memberatkan dimatikan lewat kebijakan dan registry.
- **Unduh Brave.** Setelah debloat, unduh dan pasang Brave langsung dari dalam aplikasi. Hanya Brave, tanpa pilihan browser lain.
- **Restore point.** Opsi membuat restore point sebelum menerapkan tampil jelas di panel kiri, dengan chip status Aktif atau Nonaktif.
- **Pratinjau perintah.** Semua perintah persis yang akan dijalankan bisa dibaca dulu sebelum diterapkan. Log lengkap tersimpan sebagai `unbloat-log.txt` di folder yang sama dengan aplikasi.
- **Tampilan modern.** Mode terang dan gelap gaya getartcraft: kertas krem hangat, garis hairline, label monospace, satu tombol aksi merah-oranye. Ada layar sambutan "Aether Studio by Imanuel" dengan logo Matahari Database, dan ikon tiap aplikasi di daftar.

## Teknologi

- **Rust** (edition 2021), dikompilasi jadi satu exe Windows 64-bit sekitar 4,5 MB, tanpa runtime tambahan.
- **egui / eframe 0.31** dengan backend glow untuk antarmuka grafisnya.
- **ureq** untuk mengunduh Brave lewat HTTPS.
- **winresource** untuk info versi dan ikon di file exe.
- Di balik layar, Unbloat menjalankan perintah Windows yang memang tersedia di sistem: PowerShell untuk paket AppX (`Get-AppxPackage`, `Remove-AppxPackage`, `Remove-AppxProvisionedPackage`), `dism.exe` sebagai jalur cadangan, `reg.exe` dan kebijakan grup untuk telemetri dan Windows Update, serta `sc.exe` untuk layanan. Semua perintahnya bisa kamu lihat di pratinjau sebelum jalan.

## Cara pakai

1. Klik kanan `unbloat.exe`, pilih **Run as administrator**.
2. Tunggu pemindaian status selesai. Pakai filter Semua, Belum didebloat, atau Sudah didebloat, dan tombol **Pindai ulang** kapan pun.
3. Centang manual item yang mau dibuang, dipandu badge tier. Mulai dari **Wajib debloat** pada percobaan pertama. Untuk satu aplikasi saja, tekan tombol **Uninstall** di barisnya.
4. Biarkan opsi **Buat restore point sebelum menerapkan** menyala.
5. Tekan **Pratinjau perintah** dan baca perintah yang akan dijalankan.
6. Tekan **Terapkan** untuk kategori yang sedang dibuka, periksa konfirmasinya, lalu setujui. Setelah selesai, status dipindai ulang otomatis.

Saran aman: coba dulu mode pratinjau di Windows yang sekarang sebelum install ulang.

## Diuji di Windows asli

Unbloat bukan cuma diuji di mesin virtual. Aplikasi ini dikembangkan dan diuji langsung di laptop pengembangnya sendiri, beberapa kali jalan penuh, dan setiap log hasilnya dibaca dan ditindaklanjuti sebelum versi berikutnya dibuat.

Mesin uji:

- Intel Core i3-5005U generasi 5, dual core, grafis terintegrasi
- RAM 8 GB, SSD
- Windows 10 22H2, dijalankan sebagai administrator

Yang terbukti bekerja di mesin itu:

- **Microsoft Edge terhapus bersih.** Proses Edge yang sedang jalan dimatikan dulu, uninstaller resminya dijalankan, paket AppX-nya dibersihkan, scheduled task update-nya dibuang, dan layanan edgeupdate serta edgeupdatem dimatikan.
- **Bloatware dan aplikasi sponsor terhapus**, antara lain Cortana, Windows Camera, WhatsApp bawaan, Phone Link, OneNote, Candy Crush, Spotify, TikTok, Clipchamp, Teams, Solitaire, Bing News, Bing Weather, Get Help, Get Started, People, Skype, Maps, Zune Music dan Video, Copilot, Dev Home, Feedback Hub, Paint, 3D Viewer, Mixed Reality Portal, Netflix, Disney+, Prime Video, LinkedIn, Facebook, Instagram, dan Messenger.
- **Telemetri dan layanan latar dimatikan**, antara lain DiagTrack, dmwappushservice, SysMain, WerSvc, Fax, dan RemoteRegistry.
- **Windows Update mode Aman terpasang.** Versi Windows terkunci di 22H2 sehingga tidak naik ke Windows 11 sendiri, update keamanan kecil tetap diizinkan, dan update driver lewat Windows Update diblokir.
- **Restore point dibuat** sebelum perubahan diterapkan, dan status tiap item berubah jadi Sudah didebloat setelah pengecekan ulang.
- **v0.3.4 teruji setelah install ulang Windows.** Di Windows 10 hasil install ulang di laptop yang sama, uninstaller resmi Edge 159 menolak tiga kali dengan kode keluar 93 meskipun kunci `AllowUninstall` sudah dibuka dan entri registry komponen sistemnya dinetralkan. Jalur paksa terakhir lalu menghapus folder Edge dan EdgeUpdate langsung, membersihkan layanan, registry, dan pintasan terkait, dan log hasil tesnya berakhir "Hapus Microsoft Edge berhasil" dengan `msedge.exe` terverifikasi tidak ada. Di run yang sama, beralih tema terang dan gelap tidak lagi menggeser layout atau ikon, ikon vektor hitam tampil terpusat di tombol dan barisnya, dan bahasa Inggris tampil sebagai bawaan.

Pengujian di mesin asli itu juga yang menemukan dan memperbaiki bug nyata selama pengembangan, misalnya perintah yang awalnya hanya tercatat di log tanpa benar-benar dieksekusi, bug tanda kutip yang membuat uninstall Edge gagal, dan paket hantu Office Hub yang entrinya tersisa padahal berkasnya sudah hilang. Ketiganya sudah diperbaiki di versi yang sekarang.

Catatan jujur: pengujian baru dilakukan di satu laptop dengan Windows 10 22H2. Hasil di mesin dan versi Windows lain bisa berbeda, jadi tetap baca pratinjau perintah dan biarkan restore point menyala pada percobaan pertama.

## Keamanan

- Tidak ada preset, tidak ada centang otomatis, tidak ada penghapusan diam-diam. Semua tindakan butuh pilihan dan konfirmasi kamu.
- Microsoft Store, Windows Defender, dan Windows Terminal tidak disentuh.
- Setiap perubahan dicatat ke `unbloat-log.txt`, termasuk pesan error asli bila ada yang gagal. Keberhasilan dinilai dari pengecekan ulang, bukan dari asumsi perintah berhasil.
- Pilihan tema tersimpan di `unbloat-config.txt`. Selain dua file itu, Unbloat tidak meninggalkan apa-apa.

## Build dari source

Butuh Rust dengan target `x86_64-pc-windows-gnu` dan mingw-w64:

```text
cargo build --release --target x86_64-pc-windows-gnu
```

Catatan: `src/main.rs` menyematkan `assets/logo.rgba` dan `build.rs` menyematkan `assets/icon.ico`. Kedua aset biner itu dibuat dari `assets/logo.svg` dan tidak ikut di repo ini, jadi buat dulu dari logo.svg sebelum build, atau build akan gagal di `include_bytes!`.

## Riwayat versi

Perubahan tiap versi dari 0.1.0 sampai 0.3.4 dicatat di [CHANGELOG.md](CHANGELOG.md). Versi 0.3.4 teruji di Windows 10 asli laptop pengembang setelah install ulang, termasuk penghapusan Microsoft Edge yang uninstaller resminya menolak dengan kode 93.

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
