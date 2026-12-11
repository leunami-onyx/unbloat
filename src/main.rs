#![cfg_attr(windows, windows_subsystem = "windows")]

mod actions;
mod detect;
mod brave;
mod engine;
mod icons;
mod status;

use actions::{catalog, Action, Category, Tier, UpdateMode, WindowsVersion};
use detect::DetectedApp;
use eframe::egui;
use brave::BraveEvent;
use engine::EngineEvent;
use icons::{IconRequest, IconSource};
use status::{ItemStatus, ScanResult};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Logo Aether Studio dari web profile, RGBA 128x128.
const LOGO_RGBA: &[u8] = include_bytes!("../assets/logo.rgba");
const LOGO_UKURAN: usize = 128;

fn logo_color_image() -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([LOGO_UKURAN, LOGO_UKURAN], LOGO_RGBA)
}

// ---------- Palet ----------
#[derive(Clone, Copy)]
struct Palet {
    latar: egui::Color32,
    jendela: egui::Color32,
    kartu: egui::Color32,
    kartu_hover: egui::Color32,
    teks: egui::Color32,
    teks_redup: egui::Color32,
    kontrol: egui::Color32,
    segment: egui::Color32,
    garis: egui::Color32,
}

const PALET_GELAP: Palet = Palet {
    // Kertas gelap hangat, bahasa desain yang sama dibalik.
    latar: egui::Color32::from_rgb(24, 22, 19),
    jendela: egui::Color32::from_rgb(31, 28, 24),
    kartu: egui::Color32::from_rgb(36, 33, 28),
    kartu_hover: egui::Color32::from_rgb(46, 42, 36),
    teks: egui::Color32::from_rgb(245, 240, 232),
    teks_redup: egui::Color32::from_rgb(168, 159, 145),
    kontrol: egui::Color32::from_rgb(48, 44, 38),
    segment: egui::Color32::from_rgb(28, 25, 21),
    garis: egui::Color32::from_rgb(150, 140, 124),
};

const PALET_TERANG: Palet = Palet {
    // Krem kertas hangat seperti web profile, teks near-black.
    latar: egui::Color32::from_rgb(245, 240, 232),
    jendela: egui::Color32::from_rgb(250, 246, 239),
    kartu: egui::Color32::from_rgb(255, 252, 246),
    kartu_hover: egui::Color32::from_rgb(238, 231, 218),
    teks: egui::Color32::from_rgb(20, 18, 16),
    teks_redup: egui::Color32::from_rgb(105, 98, 88),
    kontrol: egui::Color32::from_rgb(235, 228, 214),
    segment: egui::Color32::from_rgb(232, 224, 208),
    garis: egui::Color32::from_rgb(38, 34, 29),
};
/// Royal blue, dipakai hemat untuk keadaan terpilih dan sorotan.
const AKSEN: egui::Color32 = egui::Color32::from_rgb(37, 64, 220);
const TEKS_DI_AKSEN: egui::Color32 = egui::Color32::WHITE;
/// Merah-oranye untuk satu aksi utama, tombol Terapkan.
const AKSI_UTAMA: egui::Color32 = egui::Color32::from_rgb(232, 72, 28);
const HIJAU: egui::Color32 = egui::Color32::from_rgb(34, 140, 80);
const KUNING: egui::Color32 = egui::Color32::from_rgb(196, 138, 28);
const MERAH: egui::Color32 = egui::Color32::from_rgb(200, 52, 36);

fn terapkan_tema(ctx: &egui::Context, terang: bool) {
    let palet = if terang { PALET_TERANG } else { PALET_GELAP };
    let mut v = if terang {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = palet.latar;
    v.window_fill = palet.jendela;
    v.faint_bg_color = palet.kartu;
    v.extreme_bg_color = palet.segment;
    v.override_text_color = Some(palet.teks);
    v.hyperlink_color = AKSEN;
    v.selection.bg_fill = AKSEN;
    v.selection.stroke = egui::Stroke::new(1.0_f32, TEKS_DI_AKSEN);
    v.window_stroke = egui::Stroke::new(1.0_f32, palet.garis);
    v.window_corner_radius = egui::CornerRadius::same(2);
    v.menu_corner_radius = egui::CornerRadius::same(2);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = egui::CornerRadius::same(2);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, palet.garis);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, palet.garis);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, palet.garis);
    v.widgets.inactive.bg_fill = palet.kontrol;
    v.widgets.inactive.weak_bg_fill = palet.kontrol;
    v.widgets.hovered.bg_fill = palet.kartu_hover;
    v.widgets.hovered.weak_bg_fill = palet.kartu_hover;
    v.widgets.active.bg_fill = AKSEN;
    v.widgets.active.weak_bg_fill = AKSEN;
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    // Satu skala jarak untuk seluruh aplikasi: 4, 8, 12, 16, 24.
    // Teks tidak boleh menyentuh atau hampir menyentuh batas.
    style.spacing.item_spacing = egui::vec2(12.0, 10.0);
    style.spacing.button_padding = egui::vec2(16.0, 9.0);
    style.spacing.window_margin = egui::Margin::same(20);
    style.spacing.indent = 20.0;
    use egui::{FontFamily, FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Heading, FontId::new(27.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
    ]
    .into();
    ctx.set_style(style);
}

/// Warna fallback ikon yang konsisten per nama aplikasi.
fn warna_huruf(nama: &str) -> egui::Color32 {
    const WARNA: [(u8, u8, u8); 8] = [
        (46, 124, 246),
        (22, 163, 74),
        (217, 119, 6),
        (220, 38, 38),
        (147, 51, 234),
        (8, 145, 178),
        (219, 39, 119),
        (101, 163, 13),
    ];
    let hash: usize = nama
        .bytes()
        .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
    let (r, g, b) = WARNA[hash % WARNA.len()];
    egui::Color32::from_rgb(r, g, b)
}

/// Lebar tetap kolom chip di baris daftar.
const LEBAR_CHIP_STATUS: f32 = 164.0;
const LEBAR_CHIP_TIER: f32 = 112.0;
const LEBAR_TOMBOL_UNINSTALL: f32 = 106.0;
const LEBAR_TOMBOL_DETAIL: f32 = 64.0;

/// Lebar kolom kanan baris daftar. Di jendela sempit atau skala
/// tampilan 125% kolom menyusut supaya nama aplikasi tidak
/// bertabrakan dengan chip dan tombol.
#[derive(Clone, Copy)]
struct LebarKolom {
    status: f32,
    tier: f32,
    uninstall: f32,
    detail: f32,
}

fn lebar_kolom(lebar_tersedia: f32) -> LebarKolom {
    if lebar_tersedia < 780.0 {
        LebarKolom {
            status: 156.0,
            tier: 104.0,
            uninstall: 100.0,
            detail: 58.0,
        }
    } else {
        LebarKolom {
            status: LEBAR_CHIP_STATUS,
            tier: LEBAR_CHIP_TIER,
            uninstall: LEBAR_TOMBOL_UNINSTALL,
            detail: LEBAR_TOMBOL_DETAIL,
        }
    }
}

fn chip(ui: &mut egui::Ui, teks: &str, bg: egui::Color32, fg: egui::Color32) {
    chip_lebar(ui, teks, bg, fg, None);
}

fn chip_lebar(
    ui: &mut egui::Ui,
    teks: &str,
    bg: egui::Color32,
    fg: egui::Color32,
    lebar: Option<f32>,
) {
    let tinggi = 26.0;
    let lebar = lebar.unwrap_or_else(|| {
        // Perkiraan lebar teks chip bebas, dibulatkan supaya stabil.
        (teks.chars().count() as f32 * 7.2 + 20.0).ceil()
    });
    let (rect, _) = ui.allocate_exact_size(egui::vec2(lebar, tinggi), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(2), bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        teks.to_uppercase(),
        egui::FontId::monospace(10.5),
        fg,
    );
}

fn status_chip(ui: &mut egui::Ui, status: ItemStatus, lebar: f32) {
    let bg = match status {
        ItemStatus::Sudah => HIJAU,
        ItemStatus::TidakTerpasang => egui::Color32::from_rgb(96, 104, 116),
        ItemStatus::Belum => egui::Color32::from_rgb(190, 120, 35),
        ItemStatus::TidakDiketahui => egui::Color32::from_rgb(80, 84, 94),
    };
    chip_lebar(ui, status.label(), bg, egui::Color32::WHITE, Some(lebar));
}

fn tier_chip(ui: &mut egui::Ui, tier: Tier, lebar: f32) {
    let (bg, fg) = match tier {
        Tier::Wajib => (egui::Color32::from_rgb(200, 60, 45), egui::Color32::WHITE),
        Tier::Disarankan => (egui::Color32::from_rgb(45, 120, 70), egui::Color32::WHITE),
        Tier::Opsional => (KUNING, egui::Color32::BLACK),
        Tier::HatiHati => (egui::Color32::from_rgb(120, 30, 30), egui::Color32::from_rgb(255, 190, 180)),
    };
    chip_lebar(ui, tier.label(), bg, fg, Some(lebar));
}

/// Tombol Uninstall di baris aplikasi. Saat aplikasi itu sedang
/// dihapus, tulisannya berubah dan tombolnya nonaktif.
fn tombol_uninstall(ui: &mut egui::Ui, aktif: bool, sedang_dihapus: bool, lebar: f32) -> egui::Response {
    let teks = if sedang_dihapus {
        "Menghapus..."
    } else {
        "Uninstall"
    };
    let isi = if sedang_dihapus {
        egui::Color32::from_rgb(140, 70, 60)
    } else if aktif {
        egui::Color32::from_rgb(190, 60, 50)
    } else {
        egui::Color32::from_rgb(96, 104, 116)
    };
    ui.add_enabled_ui(aktif && !sedang_dihapus, |ui| {
        ui.add_sized(
            [lebar, 34.0],
            egui::Button::new(
                egui::RichText::new(teks)
                    .color(egui::Color32::WHITE)
                    .size(13.5)
                    .strong(),
            )
            .fill(isi)
            .corner_radius(egui::CornerRadius::same(2)),
        )
    })
    .inner
}

/// Baris mana yang di-uninstall lewat tombol per aplikasi.
#[derive(Clone, PartialEq, Eq)]
enum UninstallTarget {
    /// Id aksi katalog (bloatware, sponsor, Edge, WebView2).
    Aksi(String),
    /// Nama aplikasi terpasang hasil pindaian.
    Terdeteksi(String),
}

/// Permintaan uninstall satu aplikasi yang menunggu konfirmasi.
struct UninstallRequest {
    target: UninstallTarget,
    nama: String,
    peringatan: Option<String>,
    item: engine::PlanItem,
}

fn tombol_aksen(ui: &mut egui::Ui, teks: &str, aktif: bool) -> egui::Response {
    tombol_aksen_lebar(ui, teks, aktif, 190.0)
}

/// Tombol utama dengan lebar persis, supaya label yang berubah
/// (kategori dan jumlah item) tidak menggeser tombol lain.
fn tombol_aksen_lebar(ui: &mut egui::Ui, teks: &str, aktif: bool, lebar: f32) -> egui::Response {
    ui.add_enabled_ui(aktif, |ui| {
        ui.add_sized(
            [lebar, 42.0],
            egui::Button::new(
                egui::RichText::new(teks)
                    .color(egui::Color32::WHITE)
                    .size(15.5)
                    .strong(),
            )
            .fill(AKSI_UTAMA)
            .corner_radius(egui::CornerRadius::same(2)),
        )
    })
    .inner
}

/// Tombol Detail atau Tutup dengan lebar persis.
fn tombol_detail(ui: &mut egui::Ui, terbuka: bool, lebar: f32) -> egui::Response {
    ui.add_sized(
        [lebar, 34.0],
        egui::Button::new(if terbuka { "Tutup" } else { "Detail" }),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Debloat,
    Brave,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterStatus {
    Semua,
    Belum,
    Sudah,
}

impl FilterStatus {
    fn label(self) -> &'static str {
        match self {
            FilterStatus::Semua => "Semua",
            FilterStatus::Belum => "Belum",
            FilterStatus::Sudah => "Sudah",
        }
    }
    fn tampil(self, status: ItemStatus) -> bool {
        match self {
            FilterStatus::Semua => true,
            FilterStatus::Belum => status == ItemStatus::Belum,
            FilterStatus::Sudah => status.is_done(),
        }
    }
}

struct UnbloatApp {
    tab: Tab,
    category: Category,
    actions: Vec<Action>,
    selected: HashSet<String>,
    expanded: HashSet<String>,
    update_mode: UpdateMode,
    restore_point: bool,
    admin: bool,
    build: Option<u32>,
    log: Vec<String>,
    preview_open: bool,
    confirm_open: bool,
    running: bool,
    engine_rx: Option<Receiver<EngineEvent>>,
    lanjut_tx: Option<Sender<bool>>,
    restore_fail_msg: Option<String>,
    // Uninstall satu aplikasi lewat tombol di barisnya.
    uninstall_confirm: Option<UninstallRequest>,
    uninstall_running: Option<UninstallTarget>,
    uninstall_rx: Option<Receiver<EngineEvent>>,
    minta_pindai_ulang: bool,
    // Brave
    brave_running: bool,
    brave_status: String,
    brave_downloaded: u64,
    brave_total: Option<u64>,
    brave_failed: bool,
    brave_done: bool,
    brave_rx: Option<Receiver<BraveEvent>>,
    detected: Vec<DetectedApp>,
    detected_selected: HashSet<String>,
    scan_status: String,
    detected_scanned: bool,
    detected_search: String,
    // Status debloat per aksi.
    statuses: HashMap<String, ItemStatus>,
    scanning: bool,
    status_rx: Option<Receiver<ScanResult>>,
    filter: FilterStatus,
    update_detected: Option<UpdateMode>,
    windows_version: Option<WindowsVersion>,
    pin_aktif: bool,
    driver_diblokir: bool,
    tema_terang: bool,
    palet: Palet,
    // Layar sambutan dan logo.
    splash_mulai: std::time::Instant,
    splash_selesai: bool,
    logo_tex: Option<egui::TextureHandle>,
    // Ikon aplikasi.
    appx_locations: HashMap<String, String>,
    icon_tex: HashMap<String, egui::TextureHandle>,
    icon_diminta: HashSet<String>,
    icon_tx: Sender<(String, Vec<u8>)>,
    icon_rx: Receiver<(String, Vec<u8>)>,
}

fn config_path() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("unbloat.exe"));
    exe.parent()
        .map(|p| p.join("unbloat-config.txt"))
        .unwrap_or_else(|| std::path::PathBuf::from("unbloat-config.txt"))
}

/// Tema awal: pilihan tersimpan, lalu tema Windows, lalu gelap.
fn muat_tema() -> bool {
    if let Ok(isi) = std::fs::read_to_string(config_path()) {
        for baris in isi.lines() {
            match baris.trim() {
                "tema=terang" => return true,
                "tema=gelap" => return false,
                _ => {}
            }
        }
    }
    status::system_light_theme().unwrap_or(false)
}

fn simpan_tema(terang: bool) {
    // Gagal menulis config tidak boleh mengganggu aplikasi.
    let _ = std::fs::write(
        config_path(),
        if terang { "tema=terang\n" } else { "tema=gelap\n" },
    );
}

impl UnbloatApp {
    fn new() -> Self {
        let tema_terang = muat_tema();
        let (icon_tx, icon_rx) = channel::<(String, Vec<u8>)>();
        let actions = catalog();
        let build = engine::windows_build();
        // Manual penuh: aplikasi dibuka tanpa centangan apa pun,
        // badge tier yang menjadi panduan rekomendasi.
        let selected: HashSet<String> = HashSet::new();
        Self {
            tab: Tab::Debloat,
            category: Category::Bloatware,
            actions,
            selected,
            expanded: HashSet::new(),
            update_mode: UpdateMode::Aman,
            restore_point: true,
            admin: engine::is_admin(),
            build,
            log: vec!["Unbloat siap. Centang manual item yang mau dibuang, badge tier jadi panduan. Lihat pratinjau, lalu terapkan.".to_string()],
            preview_open: false,
            confirm_open: false,
            running: false,
            engine_rx: None,
            lanjut_tx: None,
            restore_fail_msg: None,
            uninstall_confirm: None,
            uninstall_running: None,
            uninstall_rx: None,
            minta_pindai_ulang: false,
            brave_running: false,
            brave_status: "Belum dimulai.".to_string(),
            brave_downloaded: 0,
            brave_total: None,
            brave_failed: false,
            brave_done: false,
            brave_rx: None,
            detected: Vec::new(),
            detected_selected: HashSet::new(),
            scan_status: "Belum dipindai.".to_string(),
            detected_scanned: false,
            detected_search: String::new(),
            statuses: HashMap::new(),
            scanning: false,
            status_rx: None,
            filter: FilterStatus::Semua,
            update_detected: None,
            windows_version: actions::detect_windows_version(),
            pin_aktif: false,
            driver_diblokir: false,
            tema_terang,
            palet: if tema_terang { PALET_TERANG } else { PALET_GELAP },
            splash_mulai: std::time::Instant::now(),
            splash_selesai: false,
            logo_tex: None,
            appx_locations: HashMap::new(),
            icon_tex: HashMap::new(),
            icon_diminta: HashSet::new(),
            icon_tx,
            icon_rx,
        }
    }

    fn is_windows(&self) -> bool {
        cfg!(windows)
    }

    /// Ada proses yang sedang mengubah sistem, batch Terapkan atau
    /// uninstall satu aplikasi. Keduanya tidak boleh jalan bareng.
    fn sibuk(&self) -> bool {
        self.running || self.uninstall_running.is_some()
    }

    fn can_apply(&self) -> bool {
        self.is_windows() && self.admin && !self.sibuk()
    }

    fn uninstall_aktif(&self, status: ItemStatus) -> bool {
        engine::tombol_uninstall_aktif(
            self.is_windows(),
            self.admin,
            status.is_done(),
            self.sibuk(),
        )
    }

    fn status_of(&self, id: &str) -> ItemStatus {
        self.statuses
            .get(id)
            .copied()
            .unwrap_or(ItemStatus::TidakDiketahui)
    }

    fn ringkasan(&self, kategori: Option<Category>) -> (usize, usize) {
        status::summary(
            self.actions
                .iter()
                .filter(|a| kategori.map(|k| a.category == k).unwrap_or(true))
                .filter(|a| engine::action_visible(a, self.build))
                .map(|a| self.statuses.get(a.id).unwrap_or(&ItemStatus::TidakDiketahui)),
        )
    }

    fn start_status_scan(&mut self) {
        if self.scanning {
            // Pindaian yang berjalan bisa basi, misalnya dimulai
            // sebelum uninstall selesai. Antrekan satu lagi.
            self.minta_pindai_ulang = true;
            return;
        }
        self.scanning = true;
        let pindai_pihak_ketiga = self.detected_scanned;
        let (tx, rx) = channel::<ScanResult>();
        self.status_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(status::scan_system(pindai_pihak_ketiga));
        });
    }

    fn push_log(&mut self, baris: String) {
        self.log.push(baris);
        if self.log.len() > 600 {
            let buang = self.log.len() - 600;
            self.log.drain(0..buang);
        }
    }

    fn detected_pilihan(&self) -> Vec<DetectedApp> {
        self.detected
            .iter()
            .filter(|a| self.detected_selected.contains(&a.name))
            .cloned()
            .collect()
    }

    /// Rencana hanya untuk kategori yang sedang dibuka. Centang di
    /// kategori lain tetap tersimpan dan tidak ikut dijalankan.
    fn rencana_kategori(&self) -> Vec<engine::PlanItem> {
        engine::build_plan_kategori(
            self.category,
            &self.selected,
            self.update_mode,
            self.windows_version.as_ref(),
            self.restore_point,
            &self.detected_pilihan(),
        )
    }

    fn jumlah_item_kategori(&self) -> usize {
        match self.category {
            Category::Update => usize::from(self.update_mode != UpdateMode::Tetap),
            Category::PihakKetiga => {
                self.actions
                    .iter()
                    .filter(|a| a.category == self.category)
                    .filter(|a| self.selected.contains(a.id))
                    .count()
                    + self.detected_pilihan().len()
            }
            kategori => self
                .actions
                .iter()
                .filter(|a| a.category == kategori)
                .filter(|a| self.selected.contains(a.id))
                .filter(|a| engine::action_visible(a, self.build))
                .count(),
        }
    }

    /// Alasan tombol Terapkan nonaktif karena kategori kosong.
    fn alasan_kategori_kosong(&self) -> Option<&'static str> {
        if self.jumlah_item_kategori() > 0 {
            return None;
        }
        Some(if self.category == Category::Update {
            "Mode tetap, tidak ada yang dijalankan."
        } else {
            "Tidak ada item dicentang di kategori ini."
        })
    }

    fn start_apply(&mut self) {
        let plan = self.rencana_kategori();
        if plan.is_empty() {
            self.push_log(format!(
                "Tidak ada item yang dicentang di kategori {}.",
                self.category.label()
            ));
            return;
        }
        let (tx, rx) = channel::<EngineEvent>();
        let (lanjut_tx, lanjut_rx) = channel::<bool>();
        self.engine_rx = Some(rx);
        self.lanjut_tx = Some(lanjut_tx);
        self.running = true;
        self.confirm_open = false;
        self.push_log(format!(
            "Mulai menerapkan kategori {}...",
            self.category.label()
        ));
        std::thread::spawn(move || {
            engine::run_plan(plan, tx, lanjut_rx);
        });
    }

    /// Jalankan uninstall satu aplikasi setelah dikonfirmasi.
    /// Tanpa restore point, hanya perintah aplikasi itu saja.
    fn start_single_uninstall(&mut self, req: UninstallRequest) {
        if self.sibuk() {
            return;
        }
        let (tx, rx) = channel::<EngineEvent>();
        self.uninstall_rx = Some(rx);
        self.uninstall_running = Some(req.target.clone());
        self.push_log(format!("Uninstall {} dimulai...", req.nama));
        let item = req.item;
        std::thread::spawn(move || {
            engine::run_single_uninstall(item, tx);
        });
    }

    fn start_brave(&mut self) {
        let (tx, rx) = channel::<BraveEvent>();
        self.brave_rx = Some(rx);
        self.brave_running = true;
        self.brave_failed = false;
        self.brave_done = false;
        self.brave_downloaded = 0;
        self.brave_total = None;
        self.brave_status = "Memulai download Brave...".to_string();
        self.push_log("Download Brave dimulai dari URL resmi Brave.".to_string());
        std::thread::spawn(move || {
            brave::download_and_install(|event| {
                let _ = tx.send(event);
            });
        });
    }

    /// Minta ikon aplikasi yang belum pernah diminta. Berjalan di
    /// thread latar, baris menampilkan fallback huruf dulu.
    fn minta_ikon(&mut self) {
        if !self.is_windows() {
            return;
        }
        let mut permintaan: Vec<IconRequest> = Vec::new();
        // Ikon Edge dan WebView2 langsung dari berkas exe-nya.
        for (id, path) in [
            (
                "microsoft-edge",
                r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            ),
            (
                "webview2",
                r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\msedgewebview2.exe",
            ),
        ] {
            if !self.icon_diminta.contains(id) {
                permintaan.push(IconRequest {
                    key: id.to_string(),
                    source: IconSource::File(path.to_string()),
                });
                self.icon_diminta.insert(id.to_string());
            }
        }
        for action in &self.actions {
            if self.icon_diminta.contains(action.id) {
                continue;
            }
            for pola in status::appx_patterns(action) {
                let pola = pola.to_lowercase();
                if let Some((_, folder)) = self
                    .appx_locations
                    .iter()
                    .find(|(nama, _)| nama.contains(&pola))
                {
                    permintaan.push(IconRequest {
                        key: action.id.to_string(),
                        source: IconSource::AppxFolder(folder.clone()),
                    });
                    self.icon_diminta.insert(action.id.to_string());
                    break;
                }
            }
        }
        for app in &self.detected {
            let kunci = format!("terdeteksi:{}", app.name);
            if self.icon_diminta.contains(&kunci) {
                continue;
            }
            let sumber = app.icon_path.clone().or_else(|| {
                // Ambil path exe pertama dari perintah uninstall.
                let cmd = app.uninstall_command.trim();
                let path = if let Some(sisa) = cmd.strip_prefix('"') {
                    sisa.split('"').next().unwrap_or("")
                } else {
                    cmd.split_whitespace().next().unwrap_or("")
                };
                if path.to_lowercase().ends_with(".exe") {
                    Some(path.to_string())
                } else {
                    None
                }
            });
            if let Some(path) = sumber {
                permintaan.push(IconRequest {
                    key: kunci.clone(),
                    source: IconSource::File(path),
                });
                self.icon_diminta.insert(kunci);
            }
        }
        icons::request_icons(permintaan, self.icon_tx.clone());
    }

    /// Ikon 34x34 di kiri baris: tekstur asli bila sudah datang,
    /// kalau belum kotak membulat berisi huruf pertama.
    fn ikon_aplikasi(&self, ui: &mut egui::Ui, kunci: &str, nama: &str) {
        if let Some(tekstur) = self.icon_tex.get(kunci) {
            ui.add(
                egui::Image::new(tekstur)
                    .fit_to_exact_size(egui::vec2(34.0, 34.0))
                    .corner_radius(egui::CornerRadius::same(2)),
            );
            return;
        }
        let huruf = nama
            .trim_start_matches("Hapus ")
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        let warna = warna_huruf(nama);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, egui::CornerRadius::same(2), warna);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            huruf,
            egui::FontId::proportional(16.0),
            egui::Color32::WHITE,
        );
    }

    fn poll_channels(&mut self, ctx: &egui::Context) {
        while let Ok((kunci, rgba)) = self.icon_rx.try_recv() {
            let gambar = egui::ColorImage::from_rgba_unmultiplied(
                [icons::UKURAN, icons::UKURAN],
                &rgba,
            );
            let tekstur = ctx.load_texture(
                format!("ikon-{}", kunci),
                gambar,
                egui::TextureOptions::LINEAR,
            );
            self.icon_tex.insert(kunci, tekstur);
        }
        if let Some(rx) = self.status_rx.take() {
            match rx.try_recv() {
                Ok(hasil) => {
                    self.scanning = false;
                    self.statuses = hasil.statuses;
                    self.update_detected = hasil.update_detected;
                    self.appx_locations = hasil.appx_locations;
                    self.pin_aktif = hasil.pin_aktif;
                    self.driver_diblokir = hasil.driver_diblokir;
                    for catatan in hasil.notes {
                        self.push_log(catatan);
                    }
                    let sebelum = self.selected.len();
                    let statuses = self.statuses.clone();
                    self.selected.retain(|id| {
                        !statuses
                            .get(id)
                            .map(|s| s.is_done())
                            .unwrap_or(false)
                    });
                    if self.selected.len() != sebelum {
                        self.push_log(format!(
                            "{} tindakan yang sudah didebloat dikeluarkan dari pilihan.",
                            sebelum - self.selected.len()
                        ));
                    }
                    if let Some(terdeteksi) = hasil.detected {
                        match terdeteksi {
                            Ok(daftar) => {
                                self.detected = daftar;
                                let nama: HashSet<String> =
                                    self.detected.iter().map(|a| a.name.clone()).collect();
                                self.detected_selected.retain(|n| nama.contains(n));
                                self.scan_status = format!(
                                    "{} aplikasi terpasang ditemukan. Yang dikenal sebagai bloat tampil duluan.",
                                    self.detected.len()
                                );
                            }
                            Err(pesan) => self.scan_status = pesan,
                        }
                    }
                    self.minta_ikon();
                    if self.is_windows() {
                        let (bersih, total) = self.ringkasan(None);
                        self.push_log(format!(
                            "Status selesai dipindai: {} dari {} sudah didebloat.",
                            bersih, total
                        ));
                    }
                    if self.minta_pindai_ulang {
                        self.minta_pindai_ulang = false;
                        self.start_status_scan();
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.status_rx = Some(rx);
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.scanning = false;
                }
            }
        }
        if let Some(rx) = self.engine_rx.take() {
            let mut selesai = false;
            while let Ok(event) = rx.try_recv() {
                match event {
                    EngineEvent::Log(baris) => self.push_log(baris),
                    EngineEvent::ItemStarted(nama) => {
                        self.push_log(format!("Mengerjakan: {}", nama))
                    }
                    EngineEvent::ItemDone { id, name, ok } => {
                        if ok {
                            self.push_log(format!("Berhasil: {} ({})", name, id));
                        } else {
                            self.push_log(format!(
                                "Selesai dengan catatan gagal: {}. Lihat log untuk detail perintahnya.",
                                name
                            ));
                        }
                    }
                    EngineEvent::RestorePointFailed(pesan) => {
                        self.restore_fail_msg = Some(pesan);
                    }
                    EngineEvent::Finished {
                        ok,
                        gagal,
                        dibatalkan,
                    } => {
                        selesai = true;
                        if dibatalkan {
                            self.push_log("Penerapan dibatalkan, tidak ada perubahan lanjutan yang dijalankan.".to_string());
                        } else {
                            self.push_log(format!(
                                "Selesai. {} tindakan berhasil, {} dengan catatan gagal. Log lengkap tersimpan di unbloat-log.txt di samping file aplikasi ini.",
                                ok, gagal
                            ));
                        }
                    }
                }
            }
            if selesai {
                self.running = false;
                self.lanjut_tx = None;
                if self.is_windows() {
                    self.start_status_scan();
                }
            } else {
                self.engine_rx = Some(rx);
                ctx.request_repaint();
            }
        }
        if let Some(rx) = self.uninstall_rx.take() {
            let mut selesai = false;
            while let Ok(event) = rx.try_recv() {
                match event {
                    EngineEvent::Log(baris) => self.push_log(baris),
                    EngineEvent::ItemStarted(nama) => {
                        self.push_log(format!("Mengerjakan: {}", nama))
                    }
                    EngineEvent::ItemDone { name, ok, .. } => {
                        if ok {
                            self.push_log(format!("Berhasil: {}", name));
                        } else {
                            self.push_log(format!(
                                "Selesai dengan catatan gagal: {}. Lihat log untuk detail perintahnya.",
                                name
                            ));
                        }
                    }
                    EngineEvent::RestorePointFailed(_) => {}
                    EngineEvent::Finished { ok, gagal, .. } => {
                        selesai = true;
                        if gagal == 0 && ok > 0 {
                            self.push_log(
                                "Uninstall selesai. Status dipindai ulang, log lengkap tersimpan di unbloat-log.txt di samping file aplikasi ini."
                                    .to_string(),
                            );
                        } else {
                            self.push_log(
                                "Uninstall selesai dengan catatan gagal. Status dipindai ulang, log lengkap tersimpan di unbloat-log.txt di samping file aplikasi ini."
                                    .to_string(),
                            );
                        }
                    }
                }
            }
            if selesai {
                // Lepas centangnya, lalu pindai ulang supaya label
                // status, daftar aplikasi terpasang, dan ringkasan
                // "X dari Y sudah didebloat" ikut berubah.
                match self.uninstall_running.take() {
                    Some(UninstallTarget::Aksi(id)) => {
                        self.selected.remove(&id);
                    }
                    Some(UninstallTarget::Terdeteksi(nama)) => {
                        self.detected_selected.remove(&nama);
                    }
                    None => {}
                }
                if self.is_windows() {
                    self.start_status_scan();
                }
            } else {
                self.uninstall_rx = Some(rx);
                ctx.request_repaint();
            }
        }
        if let Some(rx) = self.brave_rx.take() {
            let mut selesai = false;
            while let Ok(event) = rx.try_recv() {
                match event {
                    BraveEvent::Progress { downloaded, total } => {
                        self.brave_downloaded = downloaded;
                        self.brave_total = total;
                    }
                    BraveEvent::Status(pesan) => {
                        self.brave_status = pesan.clone();
                        self.push_log(pesan);
                    }
                    BraveEvent::Done(pesan) => {
                        selesai = true;
                        self.brave_done = true;
                        self.brave_status = pesan.clone();
                        self.push_log(pesan);
                    }
                    BraveEvent::Failed(pesan) => {
                        selesai = true;
                        self.brave_failed = true;
                        self.brave_status = pesan.clone();
                        self.push_log(pesan);
                    }
                }
            }
            if selesai {
                self.brave_running = false;
            } else {
                self.brave_rx = Some(rx);
                ctx.request_repaint();
            }
        }
    }
}

impl eframe::App for UnbloatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_channels(ctx);
        if !self.splash_selesai {
            if self.ui_splash(ctx) {
                return;
            }
        }
        self.ui_header(ctx);

        // Panel log selalu tampil dengan tinggi tetap, supaya area
        // utama tidak menyusut mendadak saat proses dimulai.
        egui::TopBottomPanel::bottom("log")
            .resizable(false)
            .exact_height(98.0)
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("LOG")
                        .color(self.palet.teks_redup)
                        .size(11.5)
                        .monospace()
                        .strong(),
                );
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for baris in &self.log {
                            ui.monospace(baris);
                        }
                    });
            });

        match self.tab {
            Tab::Debloat => self.ui_debloat(ctx),
            Tab::Brave => self.ui_brave(ctx),
        }

        self.ui_preview_window(ctx);
        self.ui_confirm_window(ctx);
        self.ui_uninstall_confirm_window(ctx);
        self.ui_restore_fail_window(ctx);
    }
}

impl UnbloatApp {
    /// Layar sambutan singkat. True berarti splash masih tampil.
    /// Pemindaian status sudah berjalan di belakangnya.
    fn ui_splash(&mut self, ctx: &egui::Context) -> bool {
        const DURASI: f32 = 1.5;
        let lewat = self.splash_mulai.elapsed().as_secs_f32();
        let diklik = ctx.input(|i| i.pointer.any_click());
        if lewat >= DURASI || diklik {
            self.splash_selesai = true;
            return false;
        }
        if self.logo_tex.is_none() {
            self.logo_tex = Some(ctx.load_texture(
                "logo-unbloat",
                logo_color_image(),
                egui::TextureOptions::LINEAR,
            ));
        }
        // Memudar masuk di awal, memudar keluar di akhir.
        let alfa = (lewat / 0.35).min(1.0) * ((DURASI - lewat) / 0.35).min(1.0);
        let alfa_u8 = (alfa.clamp(0.0, 1.0) * 255.0) as u8;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.28).max(40.0));
                if let Some(logo) = &self.logo_tex {
                    ui.add(
                        egui::Image::new(logo)
                            .fit_to_exact_size(egui::vec2(128.0, 128.0))
                            .corner_radius(egui::CornerRadius::same(2))
                            .tint(egui::Color32::from_white_alpha(alfa_u8)),
                    );
                }
                ui.add_space(18.0);
                ui.label(
                    egui::RichText::new("Unbloat")
                        .size(40.0)
                        .strong()
                        .color(self.palet.teks.gamma_multiply(alfa)),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("Aether Studio by Imanuel")
                        .size(16.0)
                        .color(self.palet.teks_redup.gamma_multiply(alfa)),
                );
                ui.add_space(26.0);
                if self.scanning {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new("Memindai status...")
                            .color(self.palet.teks_redup.gamma_multiply(alfa))
                            .size(13.0),
                    );
                }
            });
        });
        ctx.request_repaint();
        true
    }

    fn ui_header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("atas")
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.logo_tex.is_none() {
                    self.logo_tex = Some(ctx.load_texture(
                        "logo-unbloat",
                        logo_color_image(),
                        egui::TextureOptions::LINEAR,
                    ));
                }
                if let Some(logo) = &self.logo_tex {
                    ui.add(
                        egui::Image::new(logo)
                            .fit_to_exact_size(egui::vec2(46.0, 46.0))
                            .corner_radius(egui::CornerRadius::same(2)),
                    );
                    ui.add_space(4.0);
                }
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Unbloat").size(27.0).strong());
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Windows bersih dan ringan, tanpa bloatware.")
                                .color(self.palet.teks_redup)
                                .size(13.5),
                        );
                        let versi = match self.build {
                            Some(b) if b >= 22000 => format!("Windows 11 · build {}", b),
                            Some(b) => format!("Windows 10 · build {}", b),
                            None => "Versi Windows tidak terdeteksi".to_string(),
                        };
                        ui.label(
                            egui::RichText::new(versi)
                                .color(self.palet.teks_redup)
                                .size(12.5),
                        );
                    });
                });
                // Kluster kanan dihitung eksplisit supaya rata
                // kanan dengan kartu status di bawahnya dan tidak
                // meluber keluar jendela.
                ui.add_space((ui.available_width() - 453.0).max(0.0));
                ui.horizontal(|ui| {
                            let warna_tab_debloat = if self.tab == Tab::Debloat { egui::Color32::WHITE } else { self.palet.teks };
                            ui.selectable_value(&mut self.tab, Tab::Debloat, egui::RichText::new("Debloat").color(warna_tab_debloat));
                            let warna_tab_brave = if self.tab == Tab::Brave { egui::Color32::WHITE } else { self.palet.teks };
                            ui.selectable_value(&mut self.tab, Tab::Brave, egui::RichText::new("Download Brave").color(warna_tab_brave));
                            ui.separator();
                            egui::Frame::new()
                                .fill(self.palet.segment)
                                .corner_radius(egui::CornerRadius::same(2))
                                .inner_margin(egui::Margin::same(6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(self.tema_terang, egui::RichText::new("Terang").color(if self.tema_terang { egui::Color32::WHITE } else { self.palet.teks }))
                                            .clicked()
                                            && !self.tema_terang
                                        {
                                            self.tema_terang = true;
                                            self.palet = PALET_TERANG;
                                            terapkan_tema(ctx, true);
                                            simpan_tema(true);
                                        }
                                        if ui
                                            .selectable_label(!self.tema_terang, egui::RichText::new("Gelap").color(if !self.tema_terang { egui::Color32::WHITE } else { self.palet.teks }))
                                            .clicked()
                                            && self.tema_terang
                                        {
                                            self.tema_terang = false;
                                            self.palet = PALET_GELAP;
                                            terapkan_tema(ctx, false);
                                            simpan_tema(false);
                                        }
                                    });
                                });
                });
            });
            ui.add_space(10.0);

            if !self.is_windows() {
                banner(
                    ui,
                    KUNING,
                    "Mode uji di luar Windows. Hanya pratinjau yang bisa dipakai, tidak ada perintah yang dijalankan.",
                );
            } else if !self.admin {
                banner(
                    ui,
                    MERAH,
                    "Belum berjalan sebagai administrator. Tutup aplikasi ini, klik kanan file Unbloat, pilih Run as administrator. Tombol Terapkan dan Uninstall nonaktif sampai kamu melakukannya.",
                );
            }

            if self.tab == Tab::Debloat {
                egui::Frame::new()
                    .fill(self.palet.kartu)
                    .stroke(egui::Stroke::new(1.0_f32, self.palet.garis))
                    .corner_radius(egui::CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        // Struktur tetap di semua keadaan (memindai,
                        // selesai, di luar Windows) supaya tinggi
                        // header tidak berubah saat hasil pindaian
                        // datang.
                        let (judul, subjudul, fraksi, teks_bar) = if self.scanning {
                            (
                                "Memindai status...".to_string(),
                                "Memeriksa aplikasi, layanan, dan pengaturan saat ini."
                                    .to_string(),
                                0.0,
                                "Memindai".to_string(),
                            )
                        } else if self.is_windows() {
                            let (bersih, total) = self.ringkasan(None);
                            let fraksi = if total > 0 {
                                bersih as f32 / total as f32
                            } else {
                                0.0
                            };
                            (
                                format!("{} dari {} sudah didebloat", bersih, total),
                                format!("{} item masih bisa dibersihkan", total - bersih),
                                fraksi,
                                format!("{:.0}%", fraksi * 100.0),
                            )
                        } else {
                            (
                                "Status debloat".to_string(),
                                "Status hanya bisa dipindai di Windows.".to_string(),
                                0.0,
                                "".to_string(),
                            )
                        };
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(248.0, 56.0),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(judul).size(19.0).strong(),
                                        )
                                        .truncate(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(subjudul)
                                                .color(self.palet.teks_redup)
                                                .size(13.0),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                            ui.add(
                                egui::ProgressBar::new(fraksi)
                                    .desired_width(156.0)
                                    .desired_height(20.0)
                                    .corner_radius(egui::CornerRadius::same(2))
                                    .fill(if fraksi > 0.0 {
                                        AKSEN
                                    } else {
                                        self.palet.kontrol
                                    })
                                    .text(teks_bar)
                                    .animate(self.scanning),
                            );
                            ui.label(
                                egui::RichText::new("Filter").color(self.palet.teks_redup),
                            );
                            egui::Frame::new()
                                .fill(self.palet.segment)
                                .corner_radius(egui::CornerRadius::same(2))
                                .inner_margin(egui::Margin::same(6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for f in [
                                            FilterStatus::Semua,
                                            FilterStatus::Belum,
                                            FilterStatus::Sudah,
                                        ] {
                                            let warna_filter = if self.filter == f { egui::Color32::WHITE } else { self.palet.teks };
                                            ui.selectable_value(&mut self.filter, f, egui::RichText::new(f.label()).color(warna_filter));
                                        }
                                    });
                                });
                            // Ruang tombol kanan dihitung eksplisit
                            // supaya tidak meluber keluar kartu.
                            let lebar_kanan = 24.0 + 12.0 + 118.0;
                            ui.add_space((ui.available_width() - lebar_kanan).max(0.0));
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(24.0, 24.0),
                                egui::Sense::hover(),
                            );
                            if self.scanning {
                                ui.put(rect, egui::Spinner::new());
                            }
                            if ui
                                .add_enabled_ui(!self.scanning && !self.sibuk(), |ui| {
                                    ui.add_sized([118.0, 36.0], egui::Button::new("Pindai ulang"))
                                })
                                .inner
                                .clicked()
                            {
                                self.start_status_scan();
                            }
                        });
                    });
            }
        });
    }

    fn ui_debloat(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("kategori")
            .resizable(false)
            .exact_width(272.0)
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
              egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                ui.set_width(224.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(
                    egui::RichText::new("RESTORE POINT")
                        .color(self.palet.teks_redup)
                        .size(11.5)
                        .monospace()
                        .strong(),
                );
                egui::Frame::new()
                    .fill(self.palet.kartu)
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        if self.restore_point { HIJAU } else { self.palet.garis },
                    ))
                    .corner_radius(egui::CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.checkbox(
                            &mut self.restore_point,
                            egui::RichText::new("Buat restore point sebelum menerapkan")
                                .size(14.0)
                                .strong(),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            chip_lebar(
                                ui,
                                if self.restore_point { "Aktif" } else { "Nonaktif" },
                                if self.restore_point {
                                    HIJAU
                                } else {
                                    egui::Color32::from_rgb(96, 104, 116)
                                },
                                egui::Color32::WHITE,
                                Some(96.0),
                            );
                            ui.label(
                                egui::RichText::new(if self.restore_point {
                                    "Sangat disarankan."
                                } else {
                                    "Tidak ada titik pulih."
                                })
                                .color(self.palet.teks_redup)
                                .size(12.5),
                            );
                        });
                    });
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("KATEGORI")
                        .color(self.palet.teks_redup)
                        .size(11.5)
                        .monospace()
                        .strong(),
                );
                for cat in Category::all() {
                    let kanan = if cat == Category::Update {
                        match self.update_detected {
                            Some(mode) => mode.label().to_string(),
                            None => "-".to_string(),
                        }
                    } else {
                        let (bersih, total) = self.ringkasan(Some(cat));
                        format!("{}/{}", bersih, total)
                    };
                    let dipilih = self.category == cat;
                    let monogram = match cat {
                        Category::Bloatware => "BL",
                        Category::PihakKetiga => "PK",
                        Category::Update => "WU",
                        Category::Privasi => "PR",
                        Category::Layanan => "LY",
                        Category::Explorer => "EX",
                    };
                    let isi = egui::Frame::new()
                        .fill(if dipilih { AKSEN } else { self.palet.kartu })
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if dipilih { AKSEN } else { self.palet.garis },
                        ))
                        .corner_radius(egui::CornerRadius::same(2))
                        .inner_margin(egui::Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_min_height(30.0);
                            ui.horizontal(|ui| {
                                // Ikon monogram kotak tajam, slot tetap.
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(28.0, 28.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect(
                                    rect,
                                    egui::CornerRadius::same(2),
                                    if dipilih {
                                        egui::Color32::WHITE
                                    } else {
                                        self.palet.segment
                                    },
                                    egui::Stroke::new(
                                        1.0_f32,
                                        if dipilih {
                                            egui::Color32::WHITE
                                        } else {
                                            self.palet.garis
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    monogram,
                                    egui::FontId::monospace(11.0),
                                    if dipilih { AKSEN } else { self.palet.teks_redup },
                                );
                                ui.allocate_ui_with_layout(
                                    egui::vec2(110.0, 30.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(cat.label_singkat())
                                                    .color(if dipilih {
                                                        egui::Color32::WHITE
                                                    } else {
                                                        self.palet.teks
                                                    })
                                                    .size(14.5)
                                                    .strong(),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(kanan)
                                                .color(if dipilih {
                                                    egui::Color32::WHITE
                                                } else {
                                                    self.palet.teks_redup
                                                })
                                                .size(11.5)
                                                .monospace(),
                                        );
                                    },
                                );
                            });
                        });
                    if isi.response.interact(egui::Sense::click()).clicked() {
                        self.category = cat;
                    }
                }

                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("PANDUAN")
                        .color(self.palet.teks_redup)
                        .size(11.5)
                        .monospace()
                        .strong(),
                );
                ui.label(
                    egui::RichText::new(
                        "Centang manual item yang mau dibuang. Badge Wajib debloat dan Disarankan adalah panduan rekomendasinya, Opsional tergantung kebutuhan, Hati-hati baca peringatannya dulu.",
                    )
                    .color(self.palet.teks_redup)
                    .size(12.5)
                    .line_height(Some(18.0)),
                );

                });
            });

        // Bilah bawah tinggi tetap: ruang lingkup kategori selalu
        // terlihat, tombol lebar persis, slot spinner dipesan.
        egui::TopBottomPanel::bottom("aksi_bawah")
            .resizable(false)
            .exact_height(76.0)
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                let jumlah = self.jumlah_item_kategori();
                let alasan = self.alasan_kategori_kosong();
                // Di jendela sempit atau skala 125% bilah bawah
                // menyusut teratur, teks dan tombol tidak bertabrakan.
                let sempit = ui.available_width() < 860.0;
                let lebar_kiri = if sempit { 232.0 } else { 340.0 };
                let lebar_terapkan = if sempit { 232.0 } else { 284.0 };
                let lebar_pratinjau = if sempit { 132.0 } else { 160.0 };
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(lebar_kiri, 52.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "{}: {} item siap",
                                        self.category.label_singkat(),
                                        jumlah
                                    ))
                                    .size(15.0)
                                    .strong(),
                                )
                                .truncate(),
                            );
                            let catatan = if self.running {
                                format!(
                                    "Sedang menerapkan kategori {}...",
                                    self.category.label()
                                )
                            } else if self.uninstall_running.is_some() {
                                "Sedang uninstall satu aplikasi...".to_string()
                            } else if let Some(alasan) = alasan {
                                alasan.to_string()
                            } else if self.restore_point {
                                "Restore point aktif. Kategori lain tidak ikut."
                                    .to_string()
                            } else {
                                "Restore point nonaktif. Kategori lain tidak ikut."
                                    .to_string()
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(catatan)
                                        .color(self.palet.teks_redup)
                                        .size(12.5),
                                )
                                .truncate(),
                            );
                        },
                    );
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            let label = format!(
                                "Terapkan {} ({} item)",
                                self.category.label_singkat(),
                                jumlah
                            );
                            if tombol_aksen_lebar(
                                ui,
                                &label,
                                self.can_apply() && jumlah > 0,
                                lebar_terapkan,
                            )
                            .clicked()
                            {
                                self.confirm_open = true;
                            }
                            if ui
                                .add_sized(
                                    [lebar_pratinjau, 42.0],
                                    egui::Button::new("Pratinjau perintah"),
                                )
                                .clicked()
                            {
                                self.preview_open = true;
                            }
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(24.0, 24.0),
                                egui::Sense::hover(),
                            );
                            if self.sibuk() {
                                ui.put(rect, egui::Spinner::new());
                            }
                        },
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
            if self.category == Category::Update {
                self.ui_update(ui);
                return;
            }
            let build = self.build;
            let kategori = self.category;
            let daftar: Vec<Action> = self
                .actions
                .iter()
                .filter(|a| a.category == kategori)
                .filter(|a| engine::action_visible(a, build))
                .cloned()
                .collect();
            // Kepala kategori tingginya tetap di semua kategori:
            // judul, ringkasan, deskripsi dua baris, lalu baris
            // kontrol. Daftar selalu mulai di posisi yang sama.
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(320.0, 32.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(kategori.label()).size(21.0).strong(),
                            )
                            .truncate(),
                        );
                    },
                );
                let ringkasan = if self.scanning {
                    "Memindai status...".to_string()
                } else if self.is_windows() {
                    let (bersih, total) = self.ringkasan(Some(kategori));
                    format!("{} dari {} sudah didebloat", bersih, total)
                } else {
                    "Status dipindai di Windows".to_string()
                };
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(ringkasan).color(self.palet.teks_redup),
                    )
                    .truncate(),
                );
            });
            let deskripsi = match kategori {
                Category::Bloatware => "Paket bawaannya ikut dibuang supaya tidak muncul lagi. Microsoft Store, Defender, dan Windows Terminal tidak pernah disentuh.",
                Category::PihakKetiga => "Semua aplikasi desktop terpasang ditampilkan. Bloat tampil duluan, aplikasi kamu berlabel netral, komponen sistem di bawah.",
                Category::Privasi => "Matikan telemetri, pelacakan aktivitas, Copilot, dan aplikasi saran yang berjalan di latar dan memberatkan laptop.",
                Category::Layanan => "Layanan Windows yang jarang dibutuhkan dimatikan supaya CPU dan RAM lebih lega. Print Spooler hati-hati.",
                Category::Explorer => "Penyesuaian File Explorer dan taskbar. Explorer dimulai ulang sekali setelah kategori ini diterapkan.",
                Category::Update => "",
            };
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 40.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.label(
                        egui::RichText::new(deskripsi)
                            .color(self.palet.teks_redup)
                            .size(13.0),
                    );
                },
            );
            // Baris kontrol khusus kategori Aplikasi Pihak Ketiga,
            // tingginya tetap di kategori itu.
            if kategori == Category::PihakKetiga {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 44.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    {
                        if ui
                            .add_enabled_ui(!self.scanning && !self.sibuk(), |ui| {
                                ui.add_sized(
                                    [224.0, 36.0],
                                    egui::Button::new("Pindai aplikasi terpasang"),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.detected_scanned = true;
                            self.scan_status =
                                "Memindai aplikasi terpasang...".to_string();
                            self.start_status_scan();
                        }
                        ui.label("Cari:");
                        ui.add_enabled(
                            self.detected_scanned,
                            egui::TextEdit::singleline(&mut self.detected_search)
                                .hint_text("Nama aplikasi atau penerbit")
                                .desired_width(230.0),
                        );
                        if ui
                            .add_enabled_ui(!self.detected_search.is_empty(), |ui| {
                                ui.add_sized([84.0, 32.0], egui::Button::new("Bersihkan"))
                            })
                            .inner
                            .clicked()
                        {
                            self.detected_search.clear();
                        }
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&self.scan_status)
                                    .color(self.palet.teks_redup)
                                    .size(12.5),
                            )
                            .truncate(),
                        );
                    }
                },
            );
            }
            ui.add_space(8.0);

            let mut daftar_urut = daftar.clone();
            daftar_urut.sort_by(|a, b| {
                a.tier
                    .urutan()
                    .cmp(&b.tier.urutan())
                    .then_with(|| a.name.cmp(&b.name))
            });
            let filter = self.filter;
            let statuses = self.statuses.clone();
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                let mut ada_yang_tampil = false;
                if kategori == Category::PihakKetiga && self.detected_scanned {
                    if filter.tampil(ItemStatus::Belum) {
                        let cari = self.detected_search.to_lowercase();
                        let terdeteksi: Vec<DetectedApp> = self
                            .detected
                            .iter()
                            .filter(|a| {
                                cari.is_empty()
                                    || a.name.to_lowercase().contains(&cari)
                                    || a.publisher.to_lowercase().contains(&cari)
                            })
                            .cloned()
                            .collect();
                        if !terdeteksi.is_empty() {
                            ada_yang_tampil = true;
                            ui.label(
                                egui::RichText::new(format!(
                                    "Aplikasi terpasang di laptop ini ({})",
                                    terdeteksi.len()
                                ))
                                .size(16.0)
                                .strong(),
                            );
                            let mut grup_terakhir: Option<detect::AppGroup> = None;
                            for app in &terdeteksi {
                                if grup_terakhir != Some(app.group) {
                                    grup_terakhir = Some(app.group);
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(app.group.label().to_uppercase())
                                            .color(self.palet.teks_redup)
                                            .size(12.0)
                                            .strong(),
                                    );
                                }
                                self.kartu_terdeteksi(ui, app);
                            }
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("Aplikasi sponsor dari Microsoft Store")
                                    .size(16.0)
                                    .strong(),
                            );
                        }
                    }
                }
                let mut tier_terakhir: Option<Tier> = None;
                for action in &daftar_urut {
                    let status = statuses
                        .get(action.id)
                        .copied()
                        .unwrap_or(ItemStatus::TidakDiketahui);
                    if !filter.tampil(status) {
                        continue;
                    }
                    ada_yang_tampil = true;
                    if (kategori == Category::Bloatware
                        || kategori == Category::PihakKetiga)
                        && tier_terakhir != Some(action.tier)
                    {
                        tier_terakhir = Some(action.tier);
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            tier_chip(ui, action.tier, LEBAR_CHIP_TIER);
                            ui.label(
                                egui::RichText::new(match action.tier {
                                    Tier::Wajib => "berat dan aman dibuang",
                                    Tier::Disarankan => "memberatkan, aman di-debloat",
                                    Tier::Opsional => "tergantung kebutuhan",
                                    Tier::HatiHati => "ada risiko, baca peringatannya",
                                })
                                .color(self.palet.teks_redup)
                                .size(12.5),
                            );
                        });
                    }
                    self.kartu_aksi(ui, action, status);
                }
                if !ada_yang_tampil {
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(match filter {
                            FilterStatus::Belum => {
                                "Tidak ada yang belum didebloat di kategori ini. Semua sudah bersih."
                            }
                            FilterStatus::Sudah => {
                                "Belum ada yang sudah didebloat di kategori ini."
                            }
                            FilterStatus::Semua => "Tidak ada item di kategori ini.",
                        })
                        .color(self.palet.teks_redup),
                    );
                }
                ui.add_space(10.0);
            });
        });
    }

    /// Kolom nama dua baris dengan lebar sisa yang tetap: nama
    /// terpotong rapi, baris kedua selalu ada, kolom kanan tidak
    /// pernah bergeser.
    fn kolom_nama(
        &self,
        ui: &mut egui::Ui,
        nama: &str,
        sub: &str,
        redup: bool,
        kolom: LebarKolom,
    ) {
        // Lebar kanan dihitung persis: chip, tombol, slot spinner,
        // dan jarak antar elemen, supaya nama tidak pernah masuk
        // ke wilayah chip. Nama panjang terpotong dengan elipsis.
        let kanan = kolom.status
            + kolom.tier
            + kolom.uninstall
            + kolom.detail
            + 20.0
            + 12.0 * 4.0;
        let lebar = (ui.available_width() - kanan).max(48.0);
        ui.allocate_ui_with_layout(
            egui::vec2(lebar, 48.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(nama)
                            .size(15.5)
                            .strong()
                            .line_height(Some(20.0))
                            .color(if redup {
                                self.palet.teks_redup
                            } else {
                                self.palet.teks
                            }),
                    )
                    .truncate(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(sub)
                            .color(self.palet.teks_redup)
                            .size(11.5)
                            .monospace()
                            .line_height(Some(16.0)),
                    )
                    .truncate(),
                );
            },
        );
    }

    /// Slot spinner 20px yang selalu dipesan di samping tombol
    /// Uninstall, supaya chip tidak bergeser saat proses berjalan.
    fn slot_spinner(ui: &mut egui::Ui, tampil: bool) {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
        if tampil {
            ui.put(rect, egui::Spinner::new());
        }
    }

    fn kartu_aksi(&mut self, ui: &mut egui::Ui, action: &Action, status: ItemStatus) {
        let selesai = status.is_done();
        let terbuka = self.expanded.contains(action.id);
        let tampil_uninstall = action.is_app_removal();
        let sedang_dihapus = self.uninstall_running
            == Some(UninstallTarget::Aksi(action.id.to_string()));
        let uninstall_aktif = self.uninstall_aktif(status);
        let kolom = lebar_kolom(ui.available_width());
        egui::Frame::new()
            .fill(self.palet.kartu)
            .stroke(egui::Stroke::new(1.0_f32, self.palet.garis))
            .corner_radius(egui::CornerRadius::same(2))
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(48.0);
                    self.ikon_aplikasi(ui, action.id, &action.name);
                    let mut dipilih = !selesai && self.selected.contains(action.id);
                    if ui
                        .add_enabled(!selesai, egui::Checkbox::new(&mut dipilih, ""))
                        .changed()
                    {
                        if dipilih {
                            self.selected.insert(action.id.to_string());
                        } else {
                            self.selected.remove(action.id);
                        }
                    }
                    let sub = format!(
                        "{} · {}{}",
                        action.risk.label(),
                        if action.reversible {
                            "Bisa dibalikkan"
                        } else {
                            "Permanen"
                        },
                        if action.win11_only {
                            " · Win 11"
                        } else {
                            ""
                        }
                    );
                    self.kolom_nama(ui, &action.name, &sub, selesai, kolom);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if tombol_detail(ui, terbuka, kolom.detail).clicked() {
                            if terbuka {
                                self.expanded.remove(action.id);
                            } else {
                                self.expanded.insert(action.id.to_string());
                            }
                        }
                        if tampil_uninstall {
                            if tombol_uninstall(ui, uninstall_aktif, sedang_dihapus, kolom.uninstall).clicked() {
                                self.uninstall_confirm = Some(UninstallRequest {
                                    target: UninstallTarget::Aksi(action.id.to_string()),
                                    nama: action.nama_aplikasi().to_string(),
                                    peringatan: if action.tier == Tier::HatiHati {
                                        Some(action.desc.clone())
                                    } else {
                                        None
                                    },
                                    item: engine::plan_item_aksi(action),
                                });
                            }
                            Self::slot_spinner(ui, sedang_dihapus);
                        } else {
                            // Slot Uninstall dan spinner tetap dipesan
                            // supaya kolom chip sejajar dengan baris
                            // aplikasi.
                            ui.allocate_exact_size(
                                egui::vec2(kolom.uninstall, 34.0),
                                egui::Sense::hover(),
                            );
                            Self::slot_spinner(ui, false);
                        }
                        tier_chip(ui, action.tier, kolom.tier);
                        status_chip(ui, status, kolom.status);
                    });
                });
                if terbuka {
                    ui.add_space(8.0);
                    if action.tier == Tier::HatiHati && !selesai {
                        ui.label(
                            egui::RichText::new(format!("Peringatan: {}", action.desc))
                                .color(MERAH),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new(&action.desc).color(self.palet.teks_redup),
                        );
                    }
                }
            });
        ui.add_space(8.0);
    }

    fn kartu_terdeteksi(&mut self, ui: &mut egui::Ui, app: &DetectedApp) {
        let kunci = format!("terdeteksi:{}", app.name);
        let terbuka = self.expanded.contains(&kunci);
        let sedang_dihapus = self.uninstall_running
            == Some(UninstallTarget::Terdeteksi(app.name.clone()));
        // Aplikasi ini ada di daftar karena terpasang, jadi belum bersih.
        let uninstall_aktif = self.uninstall_aktif(ItemStatus::Belum);
        let kolom = lebar_kolom(ui.available_width());
        egui::Frame::new()
            .fill(self.palet.kartu)
            .stroke(egui::Stroke::new(1.0_f32, self.palet.garis))
            .corner_radius(egui::CornerRadius::same(2))
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(48.0);
                    self.ikon_aplikasi(ui, &kunci, &app.name);
                    let mut dipilih = self.detected_selected.contains(&app.name);
                    if ui.checkbox(&mut dipilih, "").changed() {
                        if dipilih {
                            self.detected_selected.insert(app.name.clone());
                        } else {
                            self.detected_selected.remove(&app.name);
                        }
                    }
                    let mut sub = String::new();
                    if !app.publisher.is_empty() {
                        sub.push_str(&app.publisher);
                    }
                    if let Some(ukuran) = app.size_kb {
                        if !sub.is_empty() {
                            sub.push_str(" · ");
                        }
                        sub.push_str(&detect::format_size(ukuran));
                    }
                    if sub.is_empty() {
                        sub = "Aplikasi terpasang".to_string();
                    }
                    self.kolom_nama(ui, &app.name, &sub, false, kolom);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if tombol_detail(ui, terbuka, kolom.detail).clicked() {
                            if terbuka {
                                self.expanded.remove(&kunci);
                            } else {
                                self.expanded.insert(kunci.clone());
                            }
                        }
                        if tombol_uninstall(ui, uninstall_aktif, sedang_dihapus, kolom.uninstall).clicked() {
                            let hati_hati = app.tier == Tier::HatiHati
                                || app.group == detect::AppGroup::Sistem;
                            self.uninstall_confirm = Some(UninstallRequest {
                                target: UninstallTarget::Terdeteksi(app.name.clone()),
                                nama: app.name.clone(),
                                peringatan: if hati_hati && !app.warning.is_empty() {
                                    Some(app.warning.clone())
                                } else {
                                    None
                                },
                                item: engine::plan_item_terdeteksi(app),
                            });
                        }
                        Self::slot_spinner(ui, sedang_dihapus);
                        match app.group {
                            detect::AppGroup::Bloat => tier_chip(ui, app.tier, kolom.tier),
                            detect::AppGroup::Pengguna => chip_lebar(
                                ui,
                                "Aplikasi kamu",
                                egui::Color32::from_rgb(80, 90, 110),
                                egui::Color32::WHITE,
                                Some(kolom.tier),
                            ),
                            detect::AppGroup::Sistem => tier_chip(ui, Tier::HatiHati, kolom.tier),
                        }
                        status_chip(ui, ItemStatus::Belum, kolom.status);
                    });
                });
                if terbuka {
                    ui.add_space(8.0);
                    if app.tier == Tier::HatiHati || app.group == detect::AppGroup::Sistem {
                        ui.label(
                            egui::RichText::new(format!("Peringatan: {}", app.warning))
                                .color(MERAH),
                        );
                    } else if !app.warning.is_empty() {
                        ui.label(egui::RichText::new(&app.warning).color(self.palet.teks_redup));
                    }
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&app.uninstall_command)
                                .monospace()
                                .size(12.0)
                                .color(self.palet.teks_redup),
                        )
                        .wrap(),
                    );
                }
            });
        ui.add_space(8.0);
    }

    fn ui_update(&mut self, ui: &mut egui::Ui) {
        // Kepala kategori sama tingginya dengan kategori lain dan
        // semua baris status selalu tampil, isinya saja yang
        // berubah setelah pindaian selesai.
        ui.add_space(6.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 30.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(egui::RichText::new("Windows Update").size(21.0).strong());
                ui.label(
                    egui::RichText::new(if self.scanning {
                        "Memindai status..."
                    } else if self.is_windows() {
                        "Mode diterapkan hanya dari kategori ini"
                    } else {
                        "Status dipindai di Windows"
                    })
                    .color(self.palet.teks_redup),
                );
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 38.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.label(
                    egui::RichText::new("Pilih satu mode, lalu tekan Terapkan Windows Update di bawah. Mode Biarkan seperti sekarang berarti tidak ada yang dijalankan.")
                        .color(self.palet.teks_redup)
                        .size(13.0),
                );
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 42.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label("Mode aktif sekarang:");
                let (teks_mode, warna_mode) = match self.update_detected {
                    Some(mode) => (mode.label(), HIJAU),
                    None if self.scanning => ("Memindai...", KUNING),
                    None => ("Tidak diketahui", egui::Color32::from_rgb(96, 104, 116)),
                };
                chip_lebar(ui, teks_mode, warna_mode, egui::Color32::WHITE, Some(230.0));
                let versi_teks = match &self.windows_version {
                    Some(versi) => format!(
                        "Versi terpasang: {} (build {})",
                        versi.label(),
                        versi.build
                    ),
                    None => "Versi terpasang tidak terdeteksi".to_string(),
                };
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(versi_teks)
                            .color(self.palet.teks_redup)
                            .size(13.0),
                    )
                    .truncate(),
                );
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 34.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                let (teks_pin, warna_pin) = if self.scanning {
                    ("Kunci upgrade besar: memindai", KUNING)
                } else if self.pin_aktif {
                    ("Kunci upgrade besar: aktif", HIJAU)
                } else {
                    ("Kunci upgrade besar: belum aktif", KUNING)
                };
                chip_lebar(ui, teks_pin, warna_pin, egui::Color32::WHITE, Some(272.0));
                let (teks_driver, warna_driver) = if self.scanning {
                    ("Driver dari Windows Update: memindai", KUNING)
                } else if self.driver_diblokir {
                    ("Driver dari Windows Update: diblokir", HIJAU)
                } else {
                    ("Driver dari Windows Update: belum diblokir", KUNING)
                };
                chip_lebar(ui, teks_driver, warna_driver, egui::Color32::WHITE, Some(330.0));
            },
        );
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
            for mode in UpdateMode::all() {
                let dipilih = self.update_mode == mode;
                let isi = egui::Frame::new()
                    .fill(self.palet.kartu)
                    .stroke(if dipilih {
                        egui::Stroke::new(1.5_f32, AKSEN)
                    } else {
                        egui::Stroke::NONE
                    })
                    .corner_radius(egui::CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_min_height(72.0);
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.update_mode, mode, "");
                            ui.allocate_ui_with_layout(
                                egui::vec2(300.0, 26.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(mode.label())
                                                .size(16.0)
                                                .strong(),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                            if self.update_detected == Some(mode) {
                                chip_lebar(
                                    ui,
                                    "aktif sekarang",
                                    HIJAU,
                                    egui::Color32::WHITE,
                                    Some(132.0),
                                );
                            } else {
                                ui.allocate_exact_size(
                                    egui::vec2(132.0, 24.0),
                                    egui::Sense::hover(),
                                );
                            }
                        });
                        ui.label(egui::RichText::new(mode.desc()).color(self.palet.teks_redup));
                    });
                if isi.response.interact(egui::Sense::click()).clicked() {
                    self.update_mode = mode;
                }
                ui.add_space(10.0);
            }
            if self.update_mode == UpdateMode::NonaktifTotal {
                banner(
                    ui,
                    MERAH,
                    "Perhatian: nonaktif total berarti Windows tidak menerima patch keamanan. Pakai hanya bila kamu sadar risikonya, dan pertimbangkan mode Manual atau Notifikasi saja.",
                );
            }
        });
    }

    fn ui_brave(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palet.latar)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                egui::Frame::new()
                    .fill(self.palet.kartu)
                    .stroke(egui::Stroke::new(1.0_f32, self.palet.garis))
                    .corner_radius(egui::CornerRadius::same(2))
                    .inner_margin(egui::Margin::same(32))
                    .show(ui, |ui| {
                        // Lebar dan tinggi kartu tetap di semua
                        // keadaan download.
                        ui.set_width(520.0);
                        ui.set_min_height(300.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("Download Brave").size(24.0).strong(),
                            );
                            ui.allocate_ui_with_layout(
                                egui::vec2(460.0, 40.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new("Unduh dan pasang Brave langsung dari server resmi Brave, tanpa membuka Microsoft Edge.")
                                            .color(self.palet.teks_redup),
                                    );
                                },
                            );
                            ui.allocate_ui_with_layout(
                                egui::vec2(460.0, 22.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "Status: {}",
                                                self.brave_status
                                            ))
                                            .size(14.0),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                            let persen =
                                brave::progress_percent(self.brave_downloaded, self.brave_total);
                            let (fraksi, teks) = match (persen, self.brave_total) {
                                (Some(p), Some(total)) => (
                                    p / 100.0,
                                    format!(
                                        "{:.0}%  ({} dari {})",
                                        p,
                                        brave::format_mb(self.brave_downloaded),
                                        brave::format_mb(total)
                                    ),
                                ),
                                _ if self.brave_downloaded > 0 => (
                                    0.0,
                                    format!(
                                        "{} terdownload",
                                        brave::format_mb(self.brave_downloaded)
                                    ),
                                ),
                                _ => (0.0, "Belum dimulai".to_string()),
                            };
                            ui.add(
                                egui::ProgressBar::new(fraksi)
                                    .desired_width(440.0)
                                    .desired_height(20.0)
                                    .corner_radius(egui::CornerRadius::same(2))
                                    .fill(AKSEN)
                                    .text(teks)
                                    .animate(self.brave_running),
                            );
                            ui.add_space(12.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2(460.0, 84.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    if self.brave_running {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.label("Download berjalan, aplikasi tetap bisa dipakai.");
                                        });
                                    } else if self.brave_failed {
                                        if tombol_aksen_lebar(ui, "Coba lagi", true, 300.0)
                                            .clicked()
                                        {
                                            self.start_brave();
                                        }
                                    } else if self.brave_done {
                                        ui.label(
                                            egui::RichText::new("Brave selesai dipasang.")
                                                .color(HIJAU)
                                                .strong(),
                                        );
                                        if ui
                                            .add_sized(
                                                [300.0, 38.0],
                                                egui::Button::new("Download dan pasang lagi"),
                                            )
                                            .clicked()
                                        {
                                            self.start_brave();
                                        }
                                    } else if tombol_aksen_lebar(
                                        ui,
                                        "Download dan pasang Brave",
                                        true,
                                        300.0,
                                    )
                                    .clicked()
                                    {
                                        self.start_brave();
                                    }
                                },
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "Sumber resmi: {}",
                                        brave::BRAVE_URL
                                    ))
                                    .color(self.palet.teks_redup)
                                    .size(12.0),
                                )
                                .truncate(),
                            );
                        });
                    });
            });
        });
    }

    fn plan_text(&self) -> String {
        let plan = self.rencana_kategori();
        if plan.is_empty() {
            return format!(
                "Tidak ada item yang dicentang di kategori {}. Centang di kategori lain tetap tersimpan dan tidak ikut dijalankan dari sini.",
                self.category.label()
            );
        }
        engine::plan_as_text(&plan)
    }

    fn ui_preview_window(&mut self, ctx: &egui::Context) {
        if !self.preview_open {
            return;
        }
        let teks = self.plan_text();
        let mut terbuka = true;
        egui::Window::new("Pratinjau perintah")
            .open(&mut terbuka)
            .default_size([760.0, 520.0])
            .show(ctx, |ui| {
                ui.label(format!(
                    "Perintah persis untuk kategori {}, berurutan. Kategori lain tidak ikut. Belum ada yang dijalankan.",
                    self.category.label()
                ));
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                    ui.monospace(teks);
                });
            });
        self.preview_open = terbuka;
    }

    fn ui_confirm_window(&mut self, ctx: &egui::Context) {
        if !self.confirm_open {
            return;
        }
        let teks = self.plan_text();
        let plan = self.rencana_kategori();
        let jumlah_perintah: usize = plan.iter().map(|p| p.commands.len()).sum();
        egui::Window::new("Konfirmasi penerapan")
            .collapsible(false)
            .resizable(true)
            .default_size([760.0, 560.0])
            .show(ctx, |ui| {
                ui.label(format!(
                    "Kategori {} saja: {} item, {} perintah akan dijalankan sekarang. Centang di kategori lain tetap tersimpan.",
                    self.category.label(),
                    engine::hitung_item_rencana(&plan),
                    jumlah_perintah
                ));
                if self.restore_point {
                    ui.label("Restore point dibuat lebih dulu. Bila gagal, kamu akan ditanya mau lanjut atau batal.");
                } else {
                    ui.colored_label(
                        KUNING,
                        "Restore point tidak dibuat. Pertimbangkan mengaktifkannya di panel kiri.",
                    );
                }
                if self.category == Category::Update
                    && self.update_mode == UpdateMode::NonaktifTotal
                {
                    ui.colored_label(
                        MERAH,
                        "Windows Update akan dinonaktifkan total, termasuk patch keamanan.",
                    );
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(360.0)
                    .show(ui, |ui| {
                        ui.monospace(teks);
                    });
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([120.0, 42.0], egui::Button::new("Batal"))
                        .clicked()
                    {
                        self.confirm_open = false;
                    }
                    if tombol_aksen_lebar(
                        ui,
                        &format!("Ya, terapkan {}", self.category.label_singkat()),
                        self.can_apply() && self.jumlah_item_kategori() > 0,
                        300.0,
                    )
                    .clicked()
                    {
                        self.start_apply();
                    }
                });
            });
    }

    /// Konfirmasi uninstall satu aplikasi. Batal tidak melakukan
    /// apa-apa, setuju langsung menjalankan perintah aplikasi itu.
    fn ui_uninstall_confirm_window(&mut self, ctx: &egui::Context) {
        let Some(req) = &self.uninstall_confirm else {
            return;
        };
        let nama = req.nama.clone();
        let peringatan = req.peringatan.clone();
        let mut keputusan: Option<bool> = None;
        egui::Window::new("Konfirmasi uninstall")
            .collapsible(false)
            .resizable(false)
            .default_width(500.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(format!("Uninstall {} sekarang?", nama))
                        .size(16.0)
                        .strong(),
                );
                if let Some(teks) = &peringatan {
                    ui.add_space(4.0);
                    ui.colored_label(MERAH, format!("Peringatan: {}", teks));
                }
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Hanya aplikasi ini yang dihapus, langsung sekarang tanpa menunggu tombol Terapkan. Restore point tidak dibuat untuk uninstall satu aplikasi.")
                        .color(self.palet.teks_redup),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([140.0, 42.0], egui::Button::new("Batal"))
                        .clicked()
                    {
                        keputusan = Some(false);
                    }
                    if tombol_aksen(ui, "Ya, uninstall", self.can_apply()).clicked() {
                        keputusan = Some(true);
                    }
                });
            });
        match keputusan {
            Some(true) => {
                if let Some(req) = self.uninstall_confirm.take() {
                    self.start_single_uninstall(req);
                }
            }
            Some(false) => {
                self.uninstall_confirm = None;
            }
            None => {}
        }
    }

    fn ui_restore_fail_window(&mut self, ctx: &egui::Context) {
        let Some(pesan) = self.restore_fail_msg.clone() else {
            return;
        };
        egui::Window::new("Restore point gagal")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(pesan);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([190.0, 42.0], egui::Button::new("Batalkan penerapan"))
                        .clicked()
                    {
                        if let Some(tx) = &self.lanjut_tx {
                            let _ = tx.send(false);
                        }
                        self.restore_fail_msg = None;
                    }
                    if ui
                        .add_sized(
                            [240.0, 42.0],
                            egui::Button::new("Lanjut tanpa restore point"),
                        )
                        .clicked()
                    {
                        if let Some(tx) = &self.lanjut_tx {
                            let _ = tx.send(true);
                        }
                        self.restore_fail_msg = None;
                    }
                });
            });
    }
}

fn banner(ui: &mut egui::Ui, warna: egui::Color32, teks: &str) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(
            warna.r(),
            warna.g(),
            warna.b(),
            36,
        ))
        .stroke(egui::Stroke::new(1.0_f32, warna))
        .corner_radius(egui::CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(teks).color(warna));
        });
    ui.add_space(8.0);
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--bantuan" || a == "--help" || a == "-h") {
        println!("Unbloat, alat debloat Windows berbasis Rust dan egui.");
        println!("Cara pakai: klik kanan file aplikasi, pilih Run as administrator,");
        println!("pilih tindakan, lihat Pratinjau perintah, lalu Terapkan.");
        println!("Opsi terminal: --pratinjau menampilkan contoh rencana tier Wajib debloat kategori Bloatware lalu keluar.");
        return Ok(());
    }
    if args.iter().any(|a| a == "--tes-download-brave") {
        brave::download_and_install(|event| match event {
            BraveEvent::Progress { downloaded, total } => {
                println!("Progress: {} dari {:?}", brave::format_mb(downloaded), total.map(brave::format_mb));
            }
            BraveEvent::Status(pesan) => println!("{}", pesan),
            BraveEvent::Done(pesan) => println!("{}", pesan),
            BraveEvent::Failed(pesan) => println!("Gagal: {}", pesan),
        });
        return Ok(());
    }
    if args.iter().any(|a| a == "--pratinjau") {
        // Contoh untuk smoke test terminal saja. Di aplikasi
        // sendiri tidak ada yang tercentang otomatis.
        let mut app = UnbloatApp::new();
        app.selected = app
            .actions
            .iter()
            .filter(|a| a.category == Category::Bloatware && a.tier == Tier::Wajib)
            .map(|a| a.id.to_string())
            .collect();
        println!("{}", app.plan_text());
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(egui::IconData {
                rgba: LOGO_RGBA.to_vec(),
                width: LOGO_UKURAN as u32,
                height: LOGO_UKURAN as u32,
            })
            .with_inner_size([1140.0, 740.0])
            .with_min_inner_size([940.0, 600.0])
            .with_title("Unbloat"),
        ..Default::default()
    };
    eframe::run_native(
        "Unbloat",
        options,
        Box::new(|cc| {
            let mut app = UnbloatApp::new();
            terapkan_tema(&cc.egui_ctx, app.tema_terang);
            app.start_status_scan();
            Ok(Box::new(app))
        }),
    )
}
