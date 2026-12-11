# Unbloat

Alat debloat Windows ringan berbasis Rust dan egui, satu file `unbloat.exe` tanpa instalasi, oleh Aether Studio by Imanuel. Saat dibuka ada layar sambutan singkat dengan logo Matahari Database, lalu masuk ke tampilan utama. Dibuat untuk laptop Intel Core i3-5005U dual core, grafis terintegrasi, RAM 8 GB, dan SSD: fokusnya mematikan telemetri dan proses latar yang memberatkan CPU dan RAM. Efek visual Windows tidak dimatikan.

## Cara pakai

1. Klik kanan `unbloat.exe`, pilih **Run as administrator**. Tanpa hak administrator, tombol Terapkan nonaktif.
2. Aplikasi memindai status laptopmu di latar. Tiap item berlabel **Sudah didebloat**, **Belum didebloat**, atau **Tidak terpasang**, dan di atas ada ringkasan "X dari Y sudah didebloat" dengan bilah kemajuan. Pakai filter Semua, Belum didebloat, atau Sudah didebloat, dan tombol **Pindai ulang** kapan pun.
3. Centang manual item yang mau dibuang, dipandu badge tier: **Wajib debloat** dan **Disarankan** adalah rekomendasinya, **Opsional** tergantung kebutuhan, **Hati-hati** baca peringatannya dulu. Tidak ada preset dan tidak ada yang tercentang otomatis saat aplikasi dibuka. Item yang sudah bersih checkbox-nya nonaktif. Untuk satu aplikasi saja, tekan tombol **Uninstall** di baris aplikasi itu, konfirmasi, dan aplikasi langsung dihapus tanpa menunggu tombol Terapkan.
4. Opsi **Buat restore point sebelum menerapkan** ada di panel kiri paling atas, di atas daftar kategori. Biarkan menyala, statusnya ditandai chip Aktif atau Nonaktif.
5. Tekan **Pratinjau perintah** dan baca semua perintah persis yang akan dijalankan.
6. Tekan tombol **Terapkan** untuk kategori yang sedang dibuka, misalnya **Terapkan Bloatware (29 item)**, periksa konfirmasinya, lalu setujui. Hanya kategori itu yang dijalankan, centang di kategori lain tetap tersimpan. Setelah selesai, status dipindai ulang otomatis.
7. Log lengkap tersimpan sebagai `unbloat-log.txt` di folder yang sama dengan aplikasi. Pilihan tema terang atau gelap tersimpan di `unbloat-config.txt`.

Saran aman: tes dulu dengan mode pratinjau di Windows yang sekarang sebelum install ulang, dan mulai dari tier Wajib debloat pada percobaan pertama.

Riwayat fitur dan perubahan tiap versi dicatat di [CHANGELOG.md](CHANGELOG.md).

## Perubahan 0.3.3

- **Pembersih paket hantu provisioned.** Dari log run nyata 0.3.2, Windows Camera sudah berhasil dihapus, tetapi Office Hub masih gagal: paket terpasangnya sudah hilang, namun entri provisioned-nya masih terdaftar sementara berkas paketnya sudah tidak ada, jadi penghapusan provisioned gagal dengan pesan path tidak ditemukan dan `dism.exe` selesai dengan kode keluar 3. Sekarang, untuk paket provisioned yang masih terdaftar setelah penghapusan biasa dan jalur cadangan `dism.exe` gagal, Unbloat membersihkan entri hantunya dari registry: menulis kunci `AppxAllUserStore\Deprovisioned\<nama keluarga paket>` supaya Windows tidak memasangnya lagi untuk pengguna baru, lalu menghapus entri sisa persis milik paket itu di `AppxAllUserStore\InboxApplications` dan `AppxAllUserStore\Staged` bila ada. Hanya kunci yang namanya persis paket target yang disentuh, dan setiap perubahan registry dicatat ke log. Berlaku generik untuk semua aplikasi AppX, bukan hanya Office Hub. Hasil akhir tetap jujur: entri provisioned hilang berarti berhasil, entri masih terdaftar tetapi paket terpasang sudah tidak ada dan kunci Deprovisioned terverifikasi ada berarti berhasil dengan catatan bahwa sisanya hanya catatan registry tanpa berkas paket, sedangkan paket terpasang yang masih ada tetap dihitung gagal. Deteksi status juga membaca kunci Deprovisioned, jadi paket hantu yang sudah dibersihkan tidak lagi tampil Belum didebloat selamanya.
- **Exe ditandatangani sertifikat buatan sendiri.** `unbloat.exe` sekarang ditandatangani code signing dengan sertifikat self-signed CN=leunami-onyx, jadi nama publisher leunami-onyx muncul di properti file dan prompt UAC. Catatan jujur: karena sertifikatnya buatan sendiri dan tidak diterbitkan otoritas tepercaya, Windows tetap memberi peringatan bahwa publisher-nya belum terverifikasi, dan SmartScreen masih bisa menampilkan peringatan. Tanda tangan ini membuktikan file tidak diubah setelah ditandatangani, bukan membuktikan identitas ke Windows.
- **CHANGELOG.md** ditambahkan, berisi daftar fitur dan perubahan tiap versi dari 0.1.0 sampai versi ini.

## Perubahan 0.3.2

- **Penghapusan AppX lebih bandel dan log-nya bisa ditelusuri.** Dari log run nyata 0.3.1, Office Hub masih gagal di paket provisioned dan Windows Camera kena error 0x80070002, tetapi pesan error aslinya tertelan sehingga penyebabnya tidak kelihatan. Sekarang setiap error mencatat pesan aslinya ke log. Paket terpasang dicoba dihapus per nama paket lengkap untuk semua pengguna, lalu untuk pengguna ini. Paket provisioned dihapus satu per satu dengan nama paket eksplisit, dan bila cara itu gagal dicoba jalur cadangan `dism.exe`. Hasil akhir tetap ditentukan pengecekan ulang: error 0x80070002 yang biasanya berarti paket sudah setengah terhapus tidak dihitung gagal selama paketnya memang sudah tidak ada, dan bila masih ada log menyebutkan paket terpasang atau provisioned mana yang tersisa.
- **Error kosmetik di log Edge dibersihkan.** Perintah `Set-Service` dengan dua nama layanan sekaligus selalu error di Windows PowerShell 5.1 karena parameternya tidak menerima array. Sekarang layanan `edgeupdate` dan `edgeupdatem` dihentikan dan dinonaktifkan satu per satu lewat loop. Penghapusan Edge sendiri tidak berubah, di run 0.3.1 sudah terbukti berhasil.
- **Info publisher di file exe.** `unbloat.exe` sekarang membawa version resource: CompanyName `leunami-onyx`, ProductName Unbloat, FileDescription menyebut Aether Studio, LegalCopyright © 2026 leunami-onyx, dan versi file mengikuti versi aplikasi. Ini hanya info versi, bukan code signing, jadi SmartScreen masih bisa menampilkan unknown publisher.

## Perubahan 0.3.1

- **Microsoft Edge diperkeras dari log run nyata.** Akar gagalnya ketemu: path folder Edge ditulis dalam kutip tunggal sehingga variabel lingkungannya tidak pernah mengembang dan uninstaller tidak pernah jalan. Sekarang path dibangun dari folder Program Files (x86) secara langsung, folder versi tertinggi yang berisi `Installer\setup.exe` yang dipilih, proses Edge dan layanan Edge Update dimatikan sebelum uninstaller jalan, kode keluar setup dicatat di log, dan bila `msedge.exe` masih ada dicoba sekali lagi. Paket AppX Edge juga dihapus, WebView2 tetap item terpisah. Bug kutip tunggal yang sama di perintah WebView2 ikut diperbaiki.
- **Proses aplikasi dimatikan dulu sebelum dihapus**, untuk semua aplikasi, bukan hanya Edge. Bloatware yang prosesnya dikenal dimatikan sebelum paketnya dihapus. Aplikasi terpasang hasil pindaian dimatikan prosesnya dari folder instalasinya, atau dari nama file exe utamanya bila foldernya tidak diketahui. Proses sistem kritis, Unbloat sendiri, dan aplikasi lain yang tidak sedang dihapus tidak pernah dimatikan. Berlaku untuk tombol Uninstall per aplikasi dan Terapkan per kategori, tiap aplikasi dimatikan tepat sebelum giliran hapusnya.
- **Penghapusan AppX tahan error DISM.** Error seperti "The system cannot find the path specified" saat menghapus paket provisioned tidak lagi membuat item gagal. Tiap langkah dibungkus penanganan error, paket provisioned hanya dicoba bila memang ada, dan keberhasilan dinilai dari pengecekan ulang: paket sudah tidak ada berarti berhasil.
- **Widgets dan berita taskbar** sekarang dimatikan lewat kebijakan `AllowNewsAndInterests` sebagai cara utama, karena nilai `TaskbarDa` dilindungi di sebagian Windows 10. Penulisan `TaskbarDa` tetap dicoba sebagai tambahan dan kegagalannya tidak membuat item gagal. Layanan `WaaSMedicSvc` yang menolak `sc.exe` juga tidak lagi dihitung gagal selama nilai Start di registry berhasil ditulis.
- **Preset dihapus total.** Tidak ada lagi Minimal, Rekomendasi, atau Agresif, dan tidak ada tombol pilih semua. Aplikasi dibuka dengan nol centang, kamu mencentang manual dipandu badge tier. Mode Windows Update tetap bawaan Aman karena itu pilihan mode, bukan preset.
- **Restore point terlihat jelas** di panel kiri paling atas dengan checkbox berlabel dan chip Aktif atau Nonaktif, tanpa membuka dialog. Bilah bawah juga menyebutkan status restore point.
- **Tampilan lebih lega dan tidak bertabrakan.** Padding dalam konsisten di kartu, baris, chip, tombol, sidebar, header, dan bilah bawah dengan satu skala jarak. Lebar kolom baris dihitung persis dan menyusut teratur di jendela sempit atau skala tampilan 125%, nama panjang terpotong rapi dengan elipsis, teks chip rata tengah vertikal, dan tepi header, kartu status, sidebar, dan bilah bawah sejajar satu grid. Subjudul header dipendekkan dan tombol Pindai ulang tidak lagi meluber keluar kartu.

## Perubahan 0.3.0

- Tombol **Uninstall** di tiap baris aplikasi: bloatware bawaan, aplikasi sponsor, aplikasi terpasang hasil pindaian (termasuk yang berlabel "Aplikasi kamu"), Microsoft Edge, dan WebView2. Klik tombolnya, muncul konfirmasi berisi nama aplikasi dan peringatan untuk tier Hati-hati, lalu hanya aplikasi itu yang langsung dihapus. Tweak privasi, layanan, Explorer, dan Windows Update tetap checkbox saja.
- Tombol nonaktif bila belum administrator, aplikasi sudah didebloat atau tidak terpasang, atau ada proses lain yang berjalan. Selama uninstall berjalan tombolnya bertuliskan "Menghapus..." dan tombol Terapkan ikut nonaktif, jadi tidak ada dua aksi jalan bersamaan.
- Setelah selesai, status dipindai ulang otomatis, label dan ringkasan "X dari Y sudah didebloat" berubah, centang aplikasi itu dilepas, dan hasilnya tercatat di `unbloat-log.txt`. Restore point tidak dibuat untuk uninstall satu aplikasi.
- **Terapkan per kategori**: tombol Terapkan hanya menjalankan item tercentang di kategori yang sedang dibuka, labelnya menunjukkan kategori dan jumlah item, misalnya "Terapkan Bloatware (29 item)" atau "Terapkan Windows Update (1 item)". Pratinjau dan konfirmasi juga hanya berisi kategori itu. Centang di kategori lain tetap tersimpan dan tidak ikut dijalankan. Kategori kosong atau mode Windows Update "Biarkan seperti sekarang" membuat tombol nonaktif dengan alasan yang jelas. Restore point tetap dibuat untuk penerapan per kategori.
- **Tampilan gaya getartcraft** seperti web profile: latar krem kertas hangat, teks near-black, garis hairline 1px, sudut tajam, judul tebal, label monospace huruf besar, royal blue hemat untuk keadaan terpilih, dan merah-oranye untuk tombol Terapkan. Mode gelap adalah bahasa desain yang sama dibalik, kertas gelap hangat dengan aksen yang sama. Tata letak stabil: tinggi baris tetap, kolom ikon, nama, badge, status, dan tombol sejajar di semua baris, slot ikon dan spinner dipesan sebelum hasil pindaian datang, panel log dan bilah bawah tingginya tetap, jadi tampilan tidak besar kecil sendiri.

## Perubahan 0.2.1

- Perbaikan bug quoting perintah. Versi sebelumnya menjalankan semua perintah lewat `cmd.exe /C`, yang merusak tanda kutip: perintah registry dengan kunci ber-spasi seperti "Windows Search" gagal dengan pesan "Invalid syntax", dan yang lebih penting, semua perintah PowerShell sebenarnya tidak tereksekusi, hanya tercetak sebagai teks di log. Artinya pada run pertama itu bloatware AppX belum terhapus dan restore point belum terbentuk, walau log terlihat berhasil. Sekarang tiap perintah dijalankan langsung tanpa cmd.exe, argumen ber-spasi tetap utuh, dan pemindaian aplikasi terpasang memakai cara yang sama.
- Cap waktu log sekarang memakai waktu lokal laptop, bukan UTC.
- Baris log yang hanya menggemakan perintah tidak lagi ditulis dobel.

Jalankan lagi Unbloat 0.2.1 supaya tindakan PowerShell yang kemarin terlewat benar-benar diterapkan.

## Tier aplikasi

Setiap aplikasi di daftar diberi tier berwarna dan daftar dikelompokkan per tier, yang wajib kelihatan duluan:

- **Wajib debloat**: berat banget dan aman dibuang, ditandai paling menonjol.
- **Disarankan**: memberatkan, aman di-debloat.
- **Opsional**: tergantung kebutuhan, tidak terlalu berat.
- **Hati-hati**: ada risiko kalau di-debloat, peringatan singkatnya ditampilkan di item tersebut.

## Fitur

- **Status debloat**: pemindaian di latar saat aplikasi dibuka, tombol Pindai ulang, dan pindai ulang otomatis setelah Terapkan. Status ditentukan dari daftar paket AppX terpasang dan provisioned, mode start layanan, nilai registry, dan keberadaan berkas untuk Edge. Ringkasan keseluruhan dan per kategori, filter status, item yang sudah bersih tampil redup dan tidak bisa dicentang lagi.
- **Tampilan**: gaya getartcraft, krem kertas, hairline, sudut tajam, label monospace huruf besar, royal blue hemat, merah-oranye untuk aksi utama. Tema terang dan gelap mengikuti tema Windows, bisa diganti lewat tombol Terang dan Gelap di header, pilihan diingat. Sidebar kategori berikon monogram, kartu ringkas dengan ikon tiap aplikasi di kiri (ikon asli diekstrak di Windows dan di-cache di folder temp, fallback huruf pertama), label status dan tier, deskripsi di balik tombol Detail, panel log selalu tampil dengan tinggi tetap.
- **Uninstall per aplikasi**: tiap baris aplikasi punya tombol **Uninstall** sendiri dengan dialog konfirmasi, jadi satu aplikasi bisa langsung dibuang tanpa mencentang dan menekan Terapkan. Perintahnya sama persis dengan yang dijalankan rencana batch.
- **Bloatware**: menghapus aplikasi bawaan dan sisa Start menu seperti Candy Crush, Solitaire Collection, Cortana, Clipchamp, Teams versi konsumen, Widgets, Copilot, Outlook baru, dan sejenisnya, termasuk paket bawaannya supaya tidak muncul lagi untuk pengguna baru. Paket provisioned hantu yang berkasnya sudah hilang tetapi entrinya masih terdaftar dibersihkan dari registry dengan kunci Deprovisioned, supaya tidak terpasang lagi untuk pengguna baru. Microsoft Store, Defender, dan Windows Terminal tidak pernah disentuh.
- **Microsoft Edge**: item Hati-hati manual, hanya jalan bila kamu mencentang atau menekan Uninstall-nya sendiri. Menghapus Edge lewat installer resminya dengan `--force-uninstall` setelah proses dan layanan Edge Update dimatikan, lalu menghapus paket AppX-nya dan tugas terjadwal Edge Update. Peringatan ditampilkan: Widgets, Search highlights, dan pembuka PDF bawaan bisa terganggu, Windows Update bisa memasang Edge lagi, pasang Brave dulu. WebView2 Runtime item terpisah yang juga Hati-hati, karena banyak aplikasi bergantung padanya.
- **Aplikasi Pihak Ketiga**: tombol **Pindai aplikasi terpasang** menampilkan semua aplikasi desktop dari daftar uninstall (HKLM 64-bit, WOW6432Node, dan HKCU), lengkap dengan penerbit, ukuran, ikon, dan kotak pencarian. Bloat dan trialware yang dikenal tampil duluan dengan tier-nya, aplikasi yang kamu pasang sendiri berlabel netral "Aplikasi kamu", komponen sistem seperti Visual C++ dan driver dikelompokkan di bawah dengan label Hati-hati. Aplikasi sponsor Microsoft Store juga ada di kategori ini. Tidak ada yang dihapus otomatis, kamu yang mencentang sendiri.
- **Windows Update**: mode **Aman (disarankan)** adalah mode bawaan saat aplikasi dibuka. Update kecil dan patch keamanan di versi yang sama tetap jalan otomatis, upgrade besar diblokir dengan mengunci versi target ke versi terpasang (misalnya tetap di Windows 10 22H2, tidak naik ke Windows 11), dan update driver lewat Windows Update dimatikan. Status kunci upgrade dan blokir driver ditampilkan. Mode lain tetap ada: Biarkan seperti sekarang, Nonaktif total, Manual, Notifikasi saja, Kembalikan default (juga melepas kunci versi dan blokir driver).
- **Privasi dan Telemetri**: DiagTrack, dmwappushservice, tingkat telemetri minimum, ID iklan, riwayat aktivitas, Copilot, Recall (Windows 11), Cortana, pencarian web Bing di Start, fitur konsumen dan aplikasi saran, perekaman latar Game DVR.
- **Layanan**: SysMain, Fax, Remote Registry, Windows Error Reporting, dan opsi lain seperti layanan Xbox, Print Spooler (hati-hati, hanya bila tidak ada printer), pengindeksan Windows Search, Delivery Optimization.
- **Tweak Explorer**: ekstensi file terlihat, menu klik kanan klasik (Windows 11), End Task di taskbar (Windows 11), Widgets di taskbar, ikon taskbar rata kiri, NumLock menyala saat masuk Windows.
- **Download Brave**: tab khusus untuk mengunduh dan memasang Brave langsung dari URL resmi `https://laptop-updates.brave.com/latest/winx64`, dengan progress download, verifikasi file installer, dan pemasangan senyap. Hanya Brave, sesuai pilihan pemilik laptop.
- **Restore point** sebelum perubahan, dengan dialog tanya lanjut atau batal bila gagal dibuat.
- **Pratinjau perintah**: semua perintah persis ditampilkan berurutan sebelum apa pun dijalankan. Tidak ada perubahan tersembunyi.
- **Log** di dalam aplikasi dan file `unbloat-log.txt` dengan cap waktu dan keluaran tiap perintah.
- Deteksi hak administrator dan versi Windows (10 atau 11). Tweak khusus Windows 11 disembunyikan di Windows 10.

## Catatan risiko

- **Windows Update nonaktif total** berarti tidak ada patch keamanan. Mode Aman lebih disarankan: patch tetap jalan, upgrade besar dan driver yang diblokir.
- **Menghapus Edge** bisa mengganggu Widgets, Search highlights, dan pembuka PDF bawaan, dan Windows Update bisa memasangnya lagi. Pasang Brave dulu sebelum menghapus Edge.
- Menghapus antivirus trial membuat Windows Defender aktif lagi secara otomatis, itu normal.
- Print Spooler hanya matikan bila benar-benar tidak ada printer.
- Aplikasi yang dihapus umumnya bisa dipasang lagi dari Microsoft Store. Layanan dan registry yang diubah bisa dikembalikan manual, dan restore point adalah jaring pengaman utama.
- Efek visual, animasi, dan transparansi Windows sengaja tidak diubah sama sekali.

## Batasan

- Aplikasi ini di-cross-compile dari Linux dan sudah beberapa kali jalan di laptop pemilik (Windows 10 22H2). Dari log run nyata ditemukan dan diperbaiki bug quoting perintah (0.2.1), path Edge dalam kutip tunggal, error DISM pada paket provisioned, nilai TaskbarDa yang dilindungi, dan layanan WaaSMedicSvc yang menolak sc.exe (0.3.1). Penghapusan Microsoft Edge terbukti berhasil di run 0.3.1 dan Windows Camera di run 0.3.2. Logika perintah, tier, deteksi status, dan download teruji lewat 64 unit test, mode pratinjau, dan screenshot tampilan terang dan gelap di Linux. Pembersih paket hantu provisioned 0.3.3 untuk Office Hub tetap perlu dibuktikan lewat run berikutnya di laptop pemilik.
- Pemasangan senyap Brave memakai argumen `/silent /install` pada installer resmi Brave. Bila installer menampilkan jendela atau gagal, log akan mencatat kode keluarnya dan file installer tetap ada di folder temp untuk dipasang manual.
- Restore point bisa gagal bila Windows membatasi frekuensinya (biasanya satu kali per 24 jam). Aplikasi akan bertanya mau lanjut atau batal.

## Build dari sumber

Butuh Rust dan linker mingw-w64 untuk target Windows:

```sh
rustup target add x86_64-pc-windows-gnu
sudo apt-get install -y gcc-mingw-w64-x86-64
cargo test
cargo build --release --target x86_64-pc-windows-gnu
```

Hasilnya ada di `target/x86_64-pc-windows-gnu/release/unbloat.exe`. Exe hasil build sendiri tidak tertanda tangan. Exe rilis yang dibagikan ditandatangani sertifikat buatan sendiri CN=leunami-onyx oleh pemilik, kunci privatnya tidak ada di repo ini.

Lisensi MIT.
