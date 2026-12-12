# Changelog Unbloat

Daftar fitur dan perubahan tiap versi Unbloat, alat debloat Windows berbasis Rust dan egui oleh Aether Studio by Imanuel. Versi terbaru di atas.

Semua versi di bawah dikembangkan dan diuji langsung di laptop pengembangnya sendiri, Intel Core i3-5005U generasi 5, RAM 8 GB, SSD, Windows 10 22H2, bukan hanya di mesin virtual. Setiap versi dijalankan sebagai administrator di Windows asli itu, log hasilnya dibaca, dan bug yang ketemu diperbaiki di versi berikutnya. Detail hasil pengujiannya ada di bagian "Diuji di Windows asli" pada README.

## 0.3.4 (12 Desember 2026)

- Bahasa Inggris menjadi bawaan antarmuka. Pilihan English dan Indonesia ada di header, tersimpan di berkas konfigurasi yang sama dengan tema, dan seluruh teks ikut bahasa terpilih: antarmuka, nama dan deskripsi katalog, dialog, pesan status, dan log termasuk log berkas. Tidak ada teks tercampur di satu mode.
- Penghapusan Microsoft Edge di Windows hasil install ulang diperbaiki. Di Windows baru, uninstaller Edge langsung menolak dengan kode keluar 93. Sekarang kunci registry `AllowUninstall` dibuka dulu di `HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdateDev` dan cabang 64-bitnya, layanan `edgeupdate` dan `edgeupdatem` dihentikan dan dinonaktifkan termasuk lewat registry, proses Edge dimatikan, baru uninstaller resmi dijalankan. Bila masih gagal, percobaan terakhir memakai varian argumen `--msedge`, dan kode keluar 93 dijelaskan di log.
- Beralih tema terang dan gelap tidak lagi mengubah layout dan ikon. Penyebabnya, egui menyimpan style terang dan gelap terpisah mengikuti tema Windows, sedangkan aplikasi hanya menulis style custom ke satu sisi. Sekarang kedua sisi diisi metrik, font, spacing, radius, dan bayangan yang identik, tema aktif dikunci ke pilihan pengguna, dan beralih tema hanya mengganti warna.
- Layanan yang menolak `sc.exe config`, seperti Delivery Optimization (DoSvc), sekarang juga dinonaktifkan lewat registry `Start=4` sebagai cadangan.
- Menghapus nilai registry Windows Update yang memang belum ada, seperti `NoAutoUpdate` dan `AUOptions`, tidak lagi tercatat gagal. Keberadaannya dicek dulu.
- Antarmuka memakai ikon vektor hitam yang halus. Semua kategori, item daftar, dan tombol memakai ikon garis vektor dengan ketebalan konsisten dan terpusat di tengah tombol atau barisnya: sampah untuk bloatware dan uninstall, grid untuk aplikasi pihak ketiga, refresh untuk Windows Update dan pindai ulang, perisai untuk privasi, gear untuk layanan, folder untuk Explorer, terminal untuk pratinjau perintah, unduh untuk Brave, riwayat untuk restore point, dan seterusnya sesuai fungsi tombolnya. Di tema gelap ikon yang sama digambar krem supaya tetap terbaca, bentuk, ukuran, dan posisinya tidak berubah antar tema.
- Header dirapikan sejajar satu garis. Di bawah judul Unbloat sekarang hanya nama pemilik dan studio, Imanuel · Aether Studio. Toggle bahasa EN dan ID serta tema terang dan gelap cukup ikon saja, matahari dan bulan untuk tema, huruf EN dan ID dalam bingkai untuk bahasa, dengan tooltip penjelas. Semua kontrol header tinggi 40 dan sejajar di garis tengah yang sama.
- Daftar aplikasi tetap memakai ikon asli aplikasi bila tersedia. Bila ikon asli tidak ada, penggantinya ikon vektor sesuai kategori, bukan kotak kosong dan bukan huruf pertama.
- Tes Windows asli berikutnya menunjukkan `AllowUninstall` saja belum cukup: uninstaller Edge 159 tetap menolak dengan kode 93. Karena itu penghapusan Edge diperdalam. Sebelum uninstaller, entri Uninstall Microsoft Edge dinetralkan (`SystemComponent` dan `NoRemove` dimatikan di kedua cabang registry) dan status klien EdgeUpdate khusus Edge dihapus. Bila setup tetap menolak, jalur paksa terakhir menghapus berkas Edge dan EdgeUpdate langsung: proses dan layanan dimatikan, layanan update dihapus, kepemilikan folder `Microsoft\Edge`, `Microsoft\EdgeUpdate`, dan `Microsoft\EdgeCore` diambil alih lalu foldernya dihapus, entri registry dan pintasan terkait dibersihkan, dan hasil akhir diverifikasi dari keberadaan `msedge.exe`. Jalur paksa dicatat jelas di log. WebView2 dan Brave tidak disentuh. Bug variabel null di log yang sama juga diperbaiki: penerjemah log bahasa Inggris sempat mengganti kata di dalam nama variabel PowerShell sehingga penugasan dan pengecekannya beda nama.
- Versi ini lolos tes di Windows 10 asli laptop pengembang setelah install ulang, 12 Desember 2026. Log run terakhirnya menunjukkan uninstaller resmi Edge 159 menolak tiga kali dengan kode 93, jalur paksa terakhir menghapus folder Edge dan EdgeUpdate sampai bersih, dan hasilnya berakhir "Hapus Microsoft Edge berhasil" dengan `msedge.exe` terverifikasi tidak ada. Beralih tema terang dan gelap tidak lagi menggeser layout atau ikon, ikon vektor hitam terpusat, dan bahasa Inggris tampil sebagai bawaan.

## 0.3.3 (11 Desember 2026)

- Pembersih paket hantu provisioned. Paket provisioned yang masih terdaftar padahal berkas paketnya sudah hilang, seperti Office Hub di laptop pemilik, sekarang dibersihkan entri sisanya dari registry: kunci `AppxAllUserStore\Deprovisioned\<nama keluarga paket>` ditulis supaya Windows tidak memasangnya lagi untuk pengguna baru, dan entri sisa persis milik paket itu di `AppxAllUserStore\InboxApplications` dan `AppxAllUserStore\Staged` dihapus bila ada. Setiap perubahan registry dicatat ke log, dan berlaku generik untuk semua aplikasi AppX. Keberhasilan dinilai jujur dari pengecekan ulang, paket terpasang yang masih ada tetap dihitung gagal.
- Deteksi status membaca kunci Deprovisioned, jadi paket hantu yang sudah dibersihkan tidak lagi tampil Belum didebloat selamanya.
- Exe ditandatangani code signing dengan sertifikat buatan sendiri (self-signed) CN=leunami-onyx. Nama publisher leunami-onyx muncul di properti file dan prompt UAC, tetapi Windows tetap memberi peringatan karena sertifikatnya tidak diterbitkan otoritas tepercaya.
- CHANGELOG.md ini ditambahkan.
- Versi final ini terverifikasi di Windows 10 22H2 laptop pengembang: Office Hub yang sebelumnya gagal akhirnya bersih termasuk entri paket hantunya, menyusul Microsoft Edge, Windows Camera, Cortana, WhatsApp bawaan, Phone Link, dan OneNote yang sudah terbukti terhapus di versi sebelumnya.

## 0.3.2 (11 Desember 2026)

- Penghapusan Office Hub dan Windows Camera diperkeras. Setiap error sekarang mencatat pesan exception aslinya ke log, tidak lagi tertelan catatan generik. Paket terpasang dicoba dihapus per nama paket lengkap untuk semua pengguna lalu pengguna ini, paket provisioned dihapus satu per satu dengan nama paket eksplisit dan jalur cadangan `dism.exe` bila cara pertama gagal. Error 0x80070002 yang biasanya berarti paket sudah setengah terhapus tidak dihitung gagal selama pengecekan ulang menunjukkan paketnya sudah tidak ada. Windows Camera terbukti berhasil dihapus di versi ini.
- Error kosmetik di log Edge dibersihkan: layanan `edgeupdate` dan `edgeupdatem` dihentikan dan dinonaktifkan satu per satu, karena `Set-Service` di Windows PowerShell 5.1 tidak menerima array nama.
- Info publisher di file exe: version resource dengan CompanyName leunami-onyx, ProductName Unbloat, dan LegalCopyright © 2026 leunami-onyx.

## 0.3.1 (11 Desember 2026)

- Microsoft Edge berhasil dihapus. Akar gagal sebelumnya adalah path folder Edge dalam kutip tunggal sehingga uninstaller tidak pernah jalan. Sekarang folder versi tertinggi yang berisi `Installer\setup.exe` dipilih, proses Edge dan layanan Edge Update dimatikan dulu, kode keluar setup dicatat, dan dicoba sekali lagi bila `msedge.exe` masih ada. Bug yang sama di perintah WebView2 ikut diperbaiki.
- Proses aplikasi dimatikan dulu sebelum dihapus, untuk semua aplikasi, bukan hanya Edge. Proses sistem kritis, Unbloat sendiri, dan aplikasi lain yang tidak sedang dihapus tidak pernah dimatikan.
- Preset dihapus total. Aplikasi dibuka dengan nol centang, pengguna mencentang manual dipandu badge tier. Mode Windows Update tetap bawaan Aman karena itu pilihan mode, bukan preset.
- Kartu restore point terlihat jelas di panel kiri paling atas dengan checkbox berlabel dan chip Aktif atau Nonaktif.
- Tulisan yang bertabrakan dibereskan: padding konsisten satu skala, kolom baris dihitung persis, nama panjang terpotong rapi dengan elipsis, dan tampilan tetap rapi di jendela sempit atau skala 125%.
- Penghapusan AppX tahan error DISM, Widgets dimatikan lewat kebijakan `AllowNewsAndInterests`, dan layanan `WaaSMedicSvc` yang menolak `sc.exe` tidak lagi dihitung gagal selama nilai Start di registry berhasil ditulis.

## 0.3.0 (11 Desember 2026)

- Tombol Uninstall di tiap baris aplikasi: bloatware bawaan, aplikasi sponsor, aplikasi terpasang hasil pindaian termasuk aplikasi sendiri, Microsoft Edge, dan WebView2. Satu klik dengan konfirmasi langsung menghapus aplikasi itu saja.
- Tombol Terapkan hanya menjalankan kategori yang sedang dibuka, labelnya menunjukkan kategori dan jumlah item. Pratinjau dan konfirmasi juga hanya berisi kategori itu, centang di kategori lain tetap tersimpan.
- UI stabil, tidak besar kecil sendiri: tinggi baris tetap, kolom sejajar, slot ikon dan spinner dipesan sebelum hasil pindaian datang, panel log dan bilah bawah tingginya tetap.
- Tema dan font ala Getcraft Launcher: latar krem kertas hangat, garis hairline 1px, sudut tajam, judul tebal, label monospace huruf besar, royal blue hemat, merah-oranye untuk aksi utama. Mode gelap memakai bahasa desain yang sama.

## 0.2.1 (11 Desember 2026)

- Perbaikan eksekusi perintah. Versi sebelumnya menjalankan perintah lewat `cmd.exe /C` yang merusak tanda kutip, sehingga perintah PowerShell sebenarnya hanya tercetak di log dan tidak tereksekusi, dan kunci registry ber-spasi seperti "Windows Search" gagal. Sekarang tiap perintah dijalankan langsung tanpa cmd.exe.
- Kunci registry AllowCortana yang mengandung spasi sekarang berhasil ditulis.
- Cap waktu log memakai waktu lokal laptop, bukan UTC, dan baris log yang hanya menggemakan perintah tidak lagi ditulis dobel.

## 0.2.0 (11 Desember 2026)

- Label status tiap item: Sudah didebloat, Belum didebloat, atau Tidak terpasang, lengkap dengan ringkasan "X dari Y sudah didebloat", bilah kemajuan, dan filter status. Item yang sudah bersih tampil redup dan tidak tercentang lagi.
- Aplikasi sisa Start menu seperti Cortana, Solitaire, dan Clipchamp masuk daftar debloat, termasuk paket provisioned-nya.
- Daftar semua aplikasi terpasang, bukan hanya bloatware: aplikasi yang dipasang sendiri berlabel "Aplikasi kamu", ada kotak pencarian, dan tidak ada yang dihapus otomatis.
- UI modern dengan kartu dan sidebar kategori, deskripsi panjang di balik tombol Detail.
- Mode terang dan gelap, bawaan mengikuti tema Windows, pilihan diingat.
- Layar sambutan Aether Studio by Imanuel dengan logo Matahari Database, logo yang sama menjadi ikon file exe dan ikon jendela.
- Ikon tiap aplikasi tampil di daftar, ikon asli diekstrak di Windows dengan fallback huruf pertama.
- Microsoft Edge masuk daftar debloat tier Hati-hati, dicentang manual, tidak ikut preset. WebView2 item terpisah.
- Windows Update mode Aman: update kecil dan patch keamanan tetap jalan, upgrade besar seperti Windows 10 ke 11 diblokir dengan mengunci versi, update driver lewat Windows Update dimatikan.

## 0.1.0 (11 Desember 2026)

- Build pertama: GUI egui dalam satu file exe tanpa instalasi, antarmuka bahasa Indonesia, dioptimalkan untuk laptop Intel Core i3-5005U dual core, RAM 8 GB, SSD. Efek visual Windows tidak dimatikan.
- Kategori debloat: Bloatware, Aplikasi Pihak Ketiga, Windows Update, Privasi dan Telemetri, Layanan, dan Tweak Explorer.
- Tier per aplikasi dengan badge berwarna: Wajib debloat, Disarankan, Opsional, Hati-hati, daftar dikelompokkan per tier.
- Pindai aplikasi pihak ketiga dari daftar uninstall registry untuk menemukan trialware OEM, antivirus trial, dan aplikasi sponsor, ditampilkan sebagai checkbox yang dipilih pengguna sendiri.
- Windows Update dengan pilihan mode: nonaktif total, manual, notifikasi saja, atau kembalikan default, lengkap dengan peringatan soal patch keamanan.
- Privasi dan telemetri: DiagTrack, dmwappushservice, tingkat telemetri, ID iklan, riwayat aktivitas, Copilot, Recall, Cortana, pencarian web Bing di Start, fitur konsumen, perekaman latar Game DVR.
- Layanan yang memberatkan dimatikan, seperti SysMain, Fax, Remote Registry, dan Windows Error Reporting.
- Tweak Explorer: ekstensi file terlihat, menu klik kanan klasik, End Task di taskbar, Widgets, dan sejenisnya.
- Preset Minimal, Rekomendasi, dan Agresif.
- Restore point sebelum perubahan, pratinjau semua perintah persis sebelum dijalankan, konfirmasi sebelum Terapkan, log di aplikasi dan file `unbloat-log.txt`.
- Download Brave: tab khusus mengunduh Brave dari URL resmi dengan progress, lalu memasangnya secara senyap. Hanya Brave, tanpa pilihan browser lain.
- Deteksi hak administrator dan versi Windows 10 atau 11.
