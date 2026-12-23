use dioxus::prelude::*;

use crate::models::{AlumniHistoryRecord, ProdiRecord, PtnRecord, VerificationStatus};
use crate::views::ActiveTab;

#[component]
pub fn HomeView(
    ptns: Signal<Vec<PtnRecord>>,
    prodis: Signal<Vec<ProdiRecord>>,
    alumni: Signal<Vec<AlumniHistoryRecord>>,
    mut active_tab: Signal<ActiveTab>,
) -> Element {
    let ptn_count = ptns.read().len();
    let prodi_count = prodis.read().len();
    let verified_alumni = alumni
        .read()
        .iter()
        .filter(|a| a.verification_status == VerificationStatus::Verified)
        .count();

    let schedule = [
        ("29 Des 2026", "Pengumuman Kuota Sekolah"),
        ("4 Jan – 1 Feb 2027", "Pengisian PDSS oleh Sekolah"),
        ("13 Jan – 16 Feb 2027", "Registrasi Akun SNPMB Siswa"),
        ("2 – 16 Feb 2027", "Pendaftaran SNBP 2027"),
        ("30 Mar 2027", "Pengumuman Hasil SNBP 2027"),
    ];

    let sources = [
        (
            "Portal Resmi SNPMB 2027",
            "https://snpmb.id/",
            "Daya tampung, peminat, syarat portofolio, dan jadwal resmi SNBP.",
        ),
        (
            "Kepmendikdasmen No. 102/M/2025",
            "https://snpmb.id/",
            "Pemetaan resmi maksimal 2 mapel pendukung prodi (Merdeka, K13, SMK).",
        ),
        (
            "PDDikti Kemdiktisaintek",
            "https://pddikti.kemdiktisaintek.go.id/",
            "Identitas baku perguruan tinggi, kode program studi, dan status aktif.",
        ),
        (
            "BAN-PT & LAM",
            "https://banpt.or.id/direktori/prodi/pencarian_prodi.php",
            "Peringkat akreditasi institusi & program studi terkini.",
        ),
        (
            "Data Referensi Pusdatin",
            "https://referensi.data.kemendikdasmen.go.id/satpen/cari",
            "Lookup NPSN dan akreditasi SMA/SMK/MA untuk validasi kuota eligible.",
        ),
    ];

    rsx! {
        div { class: "stack-lg",
            // Hero
            section { class: "hero",
                span { class: "badge badge-blue", "100% Rust (Dioxus) · SNBP 2027 · Kepmendikdasmen 102/M/2025" }
                h1 { "Rasionalisasi Nilai Rapor & Kecocokan PTN" }
                p {
                    "Aplikasi desktop & tablet untuk menganalisis nilai rapor semester 1–5, menghitung kuota eligible sekolah secara otomatis, membandingkan histori alumni di PTN yang sama, dan menjelajahi data PTN resmi."
                }
                div { class: "row", style: "margin-top: 20px;",
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| active_tab.set(ActiveTab::Rasionalisasi),
                        "Mulai Rasionalisasi Rapor →"
                    }
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| active_tab.set(ActiveTab::Ptn),
                        "Jelajahi Data PTN Valid"
                    }
                }
                div { class: "grid-4", style: "margin-top: 24px;",
                    div { style: "background: rgba(255,255,255,0.08); border-radius: 12px; padding: 14px;",
                        div { style: "font-size: 24px; font-weight: 800;", "{ptn_count}" }
                        div { style: "font-size: 12px; color: #cbd5e1;", "PTN Terdaftar (Akademik, Vokasi, PTKIN)" }
                    }
                    div { style: "background: rgba(255,255,255,0.08); border-radius: 12px; padding: 14px;",
                        div { style: "font-size: 24px; font-weight: 800;", "{prodi_count}" }
                        div { style: "font-size: 12px; color: #cbd5e1;", "Program Studi & Mapel Pendukung" }
                    }
                    div { style: "background: rgba(255,255,255,0.08); border-radius: 12px; padding: 14px;",
                        div { style: "font-size: 24px; font-weight: 800;", "{verified_alumni}" }
                        div { style: "font-size: 12px; color: #cbd5e1;", "Histori Alumni Terverifikasi" }
                    }
                    div { style: "background: rgba(255,255,255,0.08); border-radius: 12px; padding: 14px;",
                        div { style: "font-size: 24px; font-weight: 800;", "50% + 50%" }
                        div { style: "font-size: 12px; color: #cbd5e1;", "Model Bobot Rapor & Mapel Pendukung" }
                    }
                }
            }

            // Quick Feature Cards
            div { class: "grid-4",
                div {
                    class: "card stack-sm",
                    style: "cursor: pointer;",
                    onclick: move |_| active_tab.set(ActiveTab::Rasionalisasi),
                    h3 { "Rasionalisasi Rapor" }
                    p { class: "muted", "Wizard 4 langkah: NPSN eligible (+5% e-Rapor), input rapor sem 1–5, kalibrasi histori alumni, dan rekomendasi prodi." }
                }
                div {
                    class: "card stack-sm",
                    style: "cursor: pointer;",
                    onclick: move |_| active_tab.set(ActiveTab::Ptn),
                    h3 { "Direktori Data PTN" }
                    p { class: "muted", "Cari daya tampung, peminat, keketatan 3 tahun, akreditasi BAN-PT, dan mapel pendukung resmi." }
                }
                div {
                    class: "card stack-sm",
                    style: "cursor: pointer;",
                    onclick: move |_| active_tab.set(ActiveTab::Bandingkan),
                    h3 { "Bandingkan Rapor" }
                    p { class: "muted", "Bandingkan 1 siswa ke 4 prodi atau bandingkan antar-siswa (Guru BK) untuk deteksi bentrok pilihan." }
                }
                div {
                    class: "card stack-sm",
                    style: "cursor: pointer;",
                    onclick: move |_| active_tab.set(ActiveTab::Alumni),
                    h3 { "Histori Alumni PTN" }
                    p { class: "muted", "Eksplorasi histori teranonimisasi (UU PDP) dan kirim kontribusi data alumni ke MongoDB Atlas." }
                }
            }

            // Schedule & Sources
            div { class: "grid-2",
                div { class: "card stack-md",
                    h3 { "Jadwal Resmi SNBP 2027" }
                    div { class: "stack-sm",
                        for (date, event) in schedule {
                            div {
                                class: "row-between",
                                style: "padding: 8px 0; border-bottom: 1px solid #f1f5f9;",
                                span { style: "font-size: 13.5px;", "{event}" }
                                span { style: "font-size: 13px; font-weight: 700; color: #1d4ed8;", "{date}" }
                            }
                        }
                    }
                }

                div { class: "card stack-md",
                    h3 { "5 Sumber Data PTN & Regulasi Resmi" }
                    div { class: "stack-sm",
                        for (title, url, desc) in sources {
                            div { style: "padding: 10px 12px; border: 1px solid #e2e8f0; border-radius: 10px;",
                                div { class: "row-between",
                                    strong { style: "font-size: 13.5px;", "{title}" }
                                    span { style: "font-size: 11px; color: #2563eb;", "{url}" }
                                }
                                p { class: "muted", style: "font-size: 12px; margin-top: 2px;", "{desc}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
