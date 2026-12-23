# RasioSNBP (100% Rust — Dioxus Desktop & Tablet + MongoDB Atlas)

Implementasi penuh PRD v1.1 **Rasionalisasi Nilai Rapor & Data PTN SNBP 2027** menggunakan **100% Rust** dengan framework **Dioxus 0.6** (satu codebase untuk **Laptop Windows/macOS/Linux** dan **Tablet Android/iPadOS**) serta database **MongoDB Atlas** (`mongodb` Rust driver).

## Fitur Utama (100% Rust)
- **Wizard 4-Langkah Rasionalisasi Rapor:** Lookup sekolah via NPSN, kalkulator *eligible* (+5% e-Rapor), input rapor Sem 1–5 (Mode Cepat & Lengkap), grafik tren SVG native, validasi aturan provinsi 2 pilihan, *scoring engine* terkalibrasi histori alumni & keketatan, serta rekomendasi 6 prodi alternatif.
- **Direktori & Detail Data PTN Valid:** Pencarian & filter 12 PTN & 28 prodi (Akademik, Vokasi, PTKIN), tren daya tampung/peminat 3 tahun, mapel pendukung resmi **Kepmendikdasmen No. 102/M/2025**, akreditasi BAN-PT/LAM, dan statistik histori alumni.
- **Mode Perbandingan:** Perbandingan 1 siswa vs hingga 4 prodi (*side-by-side*) dan mode Guru BK/Konselor antar-siswa dengan deteksi bentrok pilihan prodi (*kanibalisme kuota*).
- **Histori Alumni & Panel Admin:** Kontribusi histori anonim (UU PDP), antrean moderasi admin, dan kalibrasi bobot rasionalisasi dinamis.
- **Koneksi MongoDB Atlas + Fallback Lokal:** Jika `MONGODB_URI` diatur, aplikasi langsung terhubung ke MongoDB Atlas (dan otomatis melakukan *seed* koleksi jika masih kosong). Jika belum diatur, aplikasi tetap berjalan lancar menggunakan dataset *seed* lokal.

## Prasyarat Instalasi di Windows
1. **Pasang Rust (`rustup`):** Unduh dan jalankan `rustup-init.exe` dari [https://rustup.rs](https://rustup.rs) (pastikan *Visual Studio C++ Build Tools* terpilih saat instalasi).
2. **Pasang Dioxus CLI (`dx`):**
   ```powershell
   cargo install dioxus-cli
   ```

## Menjalankan di Laptop (Desktop App)

### Tanpa MongoDB Atlas (Mode Lokal Siap Pakai)
```powershell
cd C:\Users\Emir\Documents\rasionalisasi-rapot\rasio-snbp-rust
dx serve --platform desktop
```

### Dengan MongoDB Atlas
```powershell
$env:MONGODB_URI="mongodb+srv://<user>:<password>@cluster0.xxxxx.mongodb.net/rasionalisasi-rapor?retryWrites=true&w=majority"
dx serve --platform desktop
```

### Build Installer Desktop (`.exe` / `.msi`)
```powershell
dx bundle --platform desktop --release
```

## Menjalankan & Build untuk Tablet (Android / iPadOS)
1. **Android Tablet** (pastikan Android SDK & NDK terpasang, lalu tambahkan target Rust Android):
   ```powershell
   rustup target add aarch64-linux-android
   dx serve --platform android --features mobile
   ```
   Untuk build APK/AAB rilis:
   ```powershell
   dx bundle --platform android --features mobile --release
   ```
2. **iPad / iOS** (memerlukan macOS + Xcode):
   ```bash
   rustup target add aarch64-apple-ios
   dx serve --platform ios --features mobile
   ```
