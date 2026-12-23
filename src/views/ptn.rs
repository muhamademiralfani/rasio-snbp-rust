use dioxus::prelude::*;

use crate::models::{AlumniHistoryRecord, ProdiRecord, PtnRecord, VerificationStatus};
use crate::views::ActiveTab;

fn tightness_badge(ratio: f64) -> (&'static str, &'static str) {
    if ratio <= 5.0 {
        ("badge badge-red", "Sangat Ketat")
    } else if ratio <= 30.0 {
        ("badge badge-amber", "Sedang")
    } else {
        ("badge badge-green", "Longgar")
    }
}

#[component]
pub fn PtnDirectoryView(
    ptns: Signal<Vec<PtnRecord>>,
    prodis: Signal<Vec<ProdiRecord>>,
    alumni: Signal<Vec<AlumniHistoryRecord>>,
    mut selected_prodi_for_rasio: Signal<String>,
    mut active_tab: Signal<ActiveTab>,
) -> Element {
    let mut search = use_signal(String::new);
    let mut ptn_filter = use_signal(String::new);
    let mut degree_filter = use_signal(String::new);
    let mut category_filter = use_signal(String::new);
    let mut detail_slug = use_signal(|| Option::<String>::None);

    let all_ptns = ptns.read();
    let all_prodis = prodis.read();
    let all_alumni = alumni.read();

    let q = search.read().trim().to_lowercase();
    let ptn_f = ptn_filter.read().clone();
    let deg_f = degree_filter.read().clone();
    let cat_f = category_filter.read().clone();

    let filtered: Vec<ProdiRecord> = all_prodis
        .iter()
        .filter(|p| {
            if !ptn_f.is_empty() && p.ptn_code != ptn_f {
                return false;
            }
            if !deg_f.is_empty() && p.degree.as_str() != deg_f {
                return false;
            }
            if !cat_f.is_empty() && p.ptn_category.as_str() != cat_f {
                return false;
            }
            if !q.is_empty() {
                return p.name.to_lowercase().contains(&q)
                    || p.ptn_name.to_lowercase().contains(&q)
                    || p.ptn_short_name.to_lowercase().contains(&q)
                    || p.field_group.to_lowercase().contains(&q);
            }
            true
        })
        .cloned()
        .collect();

    // Detail View if a prodi is clicked
    if let Some(slug) = detail_slug.read().clone() {
        if let Some(prodi) = all_prodis.iter().find(|p| p.slug == slug) {
            let latest = prodi.stats_yearly.last();
            let prodi_alumni: Vec<&AlumniHistoryRecord> = all_alumni
                .iter()
                .filter(|a| {
                    a.verification_status == VerificationStatus::Verified
                        && a.prodi_slug == prodi.slug
                })
                .collect();
            let accepted: Vec<&&AlumniHistoryRecord> =
                prodi_alumni.iter().filter(|a| a.is_accepted).collect();
            let avg_acc = if accepted.is_empty() {
                "Belum ada sampel".to_string()
            } else {
                let sum: f64 = accepted.iter().map(|a| a.avg_rapor).sum();
                format!("{:.2}", sum / accepted.len() as f64)
            };
            let max_app = prodi
                .stats_yearly
                .iter()
                .map(|s| s.applicants_prev_year)
                .max()
                .unwrap_or(1)
                .max(1);
            let slug_for_cta = prodi.slug.clone();

            return rsx! {
                div { class: "stack-md",
                    div { class: "row-between",
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| detail_slug.set(None),
                            "← Kembali ke Daftar Prodi"
                        }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                selected_prodi_for_rasio.set(slug_for_cta.clone());
                                active_tab.set(ActiveTab::Rasionalisasi);
                            },
                            "Cek Peluang Rapormu di Prodi Ini →"
                        }
                    }

                    div { class: "card stack-md",
                        div { class: "row",
                            span { class: "badge badge-blue", "{prodi.degree.as_str()} · {prodi.ptn_category.as_str()}" }
                            span { class: "badge badge-green", "Akreditasi {prodi.accreditation} ({prodi.accreditation_body})" }
                            if prodi.requires_portfolio {
                                span { class: "badge badge-amber", "Wajib Portofolio" }
                            }
                        }
                        div {
                            h2 { "{prodi.name}" }
                            p { class: "muted", "{prodi.ptn_name} ({prodi.ptn_province}) · Kode SNPMB: {prodi.snpmb_code}" }
                        }
                        div { class: "grid-4",
                            div { class: "card", style: "padding: 14px; background: #f8fafc;",
                                div { class: "muted", "Daya Tampung 2026" }
                                strong { style: "font-size: 20px;", "{latest.map(|s| s.capacity).unwrap_or(0)} Kursi" }
                            }
                            div { class: "card", style: "padding: 14px; background: #f8fafc;",
                                div { class: "muted", "Peminat Tahun Sebelumnya" }
                                strong { style: "font-size: 20px;", "{latest.map(|s| s.applicants_prev_year).unwrap_or(0)}" }
                            }
                            div { class: "card", style: "padding: 14px; background: #f8fafc;",
                                div { class: "muted", "Keketatan SNBP" }
                                if let Some(st) = latest {
                                    div { style: "margin-top: 6px;",
                                        span { class: "{tightness_badge(st.tightness_ratio).0}", "{st.tightness_ratio}% · {tightness_badge(st.tightness_ratio).1}" }
                                    }
                                }
                            }
                            div { class: "card", style: "padding: 14px; background: #f8fafc;",
                                div { class: "muted", "Rata-rata Rapor Alumni Diterima" }
                                strong { style: "font-size: 20px; color: #1d4ed8;", "{avg_acc}" }
                            }
                        }
                    }

                    div { class: "grid-2",
                        // 3-Year Trend Visual Bars
                        div { class: "card stack-md",
                            h3 { "Tren Daya Tampung & Peminat (3 Tahun)" }
                            p { class: "muted", "Sumber: Portal Resmi SNPMB (snpmb.id)" }
                            div { class: "stack-sm",
                                for st in &prodi.stats_yearly {
                                    div { style: "padding: 10px 0; border-bottom: 1px solid #f1f5f9;",
                                        div { class: "row-between",
                                            strong { "Tahun {st.year}" }
                                            span { class: "muted", "Kuota {st.capacity} · Peminat {st.applicants_prev_year} ({st.tightness_ratio}%)" }
                                        }
                                        div { class: "bar-track", style: "margin-top: 6px;",
                                            div {
                                                class: "bar-fill",
                                                style: "width: {((st.applicants_prev_year as f64 / max_app as f64) * 100.0).min(100.0):.1}%;",
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Supporting Subjects (Kepmendikdasmen 102/M/2025)
                        div { class: "card stack-md",
                            h3 { "Mapel Pendukung Resmi" }
                            p { class: "muted", "Acuan: Kepmendikdasmen No. 102/M/2025" }
                            div { class: "stack-sm",
                                for sup in &prodi.supporting_subjects {
                                    {
                                        let joined = sup.subjects.join(" / ");
                                        rsx! {
                                            div { class: "row-between", style: "padding: 10px 12px; background: #f8fafc; border-radius: 10px; border: 1px solid #e2e8f0;",
                                                span { style: "font-size: 13px; font-weight: 600;", "{sup.curriculum.label()}" }
                                                span { style: "font-size: 13px; font-weight: 700; color: #1d4ed8;", "{joined}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Alumni History for this Prodi
                    div { class: "card stack-md",
                        h3 { "Histori Alumni Terverifikasi (Anonim · {prodi_alumni.len()} Data)" }
                        if prodi_alumni.is_empty() {
                            p { class: "muted", "Belum ada sampel histori alumni untuk prodi ini. Kalibrasi rasionalisasi otomatis memakai keketatan nasional SNPMB." }
                        } else {
                            div { class: "table-wrap",
                                table {
                                    thead {
                                        tr {
                                            th { "Sekolah" }
                                            th { "Tahun" }
                                            th { "Rata-rata Rapor" }
                                            th { "Mapel Pendukung" }
                                            th { "Rank Eligible" }
                                            th { "Status" }
                                        }
                                    }
                                    tbody {
                                        for a in prodi_alumni {
                                            tr {
                                                td { strong { "{a.school_name}" } " (Akred. {a.school_accreditation.as_str()})" }
                                                td { "{a.year}" }
                                                td { strong { "{a.avg_rapor:.1}" } }
                                                td { "{a.avg_supporting_subjects:.1}" }
                                                td { "#{a.eligible_rank} / {a.total_eligible}" }
                                                td {
                                                    if a.is_accepted {
                                                        span { class: "badge badge-green", "Diterima" }
                                                    } else {
                                                        span { class: "badge badge-slate", "Tidak Diterima" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            };
        }
    }

    rsx! {
        div { class: "stack-md",
            div { class: "row-between",
                div {
                    h2 { "Direktori Data PTN & Program Studi Valid" }
                    p { class: "muted", "Sumber: Portal Resmi SNPMB 2027, Kepmendikdasmen No. 102/M/2025, PDDikti, dan BAN-PT/LAM." }
                }
                button {
                    class: "btn btn-primary",
                    onclick: move |_| active_tab.set(ActiveTab::Rasionalisasi),
                    "Hitung Rasionalisasi →"
                }
            }

            // Filter Bar
            div { class: "card grid-4",
                input {
                    class: "input",
                    placeholder: "Cari prodi, PTN, atau rumpun...",
                    value: "{search}",
                    oninput: move |e| search.set(e.value()),
                }
                select {
                    class: "select",
                    value: "{ptn_filter}",
                    onchange: move |e| ptn_filter.set(e.value()),
                    option { value: "", "Semua PTN ({all_ptns.len()})" }
                    for ptn in all_ptns.iter() {
                        option { value: "{ptn.code}", "{ptn.short_name} — {ptn.name}" }
                    }
                }
                select {
                    class: "select",
                    value: "{degree_filter}",
                    onchange: move |e| degree_filter.set(e.value()),
                    option { value: "", "Semua Jenjang" }
                    option { value: "S1", "S1" }
                    option { value: "D4", "D4" }
                    option { value: "D3", "D3" }
                }
                select {
                    class: "select",
                    value: "{category_filter}",
                    onchange: move |e| category_filter.set(e.value()),
                    option { value: "", "Semua Kategori" }
                    option { value: "Akademik", "PTN Akademik" }
                    option { value: "Vokasi", "PTN Vokasi" }
                    option { value: "PTKIN", "PTKIN" }
                }
            }

            p { class: "muted", "Menampilkan {filtered.len()} program studi. Klik baris prodi untuk melihat tren 3 tahun & histori alumni." }

            div { class: "table-wrap",
                table {
                    thead {
                        tr {
                            th { "PTN & Program Studi" }
                            th { "Jenjang" }
                            th { "Kuota 2026" }
                            th { "Peminat 2025" }
                            th { "Keketatan" }
                            th { "Mapel Pendukung (Merdeka)" }
                            th { "Aksi" }
                        }
                    }
                    tbody {
                        for p in filtered {
                            {
                                let latest = p.stats_yearly.last().cloned();
                                let merdeka_str = p
                                    .supporting_subjects
                                    .first()
                                    .map(|s| s.subjects.join(" / "))
                                    .unwrap_or_default();
                                let slug_click = p.slug.clone();
                                rsx! {
                                    tr {
                                        td {
                                            strong { "{p.name}" }
                                            div { class: "muted", style: "font-size: 12px;",
                                                "{p.ptn_short_name} · {p.ptn_province} · Akred. {p.accreditation}"
                                            }
                                        }
                                        td { "{p.degree.as_str()}" }
                                        td { strong { "{latest.as_ref().map(|s| s.capacity).unwrap_or(0)}" } }
                                        td { "{latest.as_ref().map(|s| s.applicants_prev_year).unwrap_or(0)}" }
                                        td {
                                            if let Some(st) = &latest {
                                                span { class: "{tightness_badge(st.tightness_ratio).0}", "{st.tightness_ratio}%" }
                                            }
                                        }
                                        td { style: "font-size: 12.5px;", "{merdeka_str}" }
                                        td {
                                            button {
                                                class: "btn btn-secondary",
                                                style: "min-height: 36px; padding: 6px 12px; font-size: 12px;",
                                                onclick: move |_| detail_slug.set(Some(slug_click.clone())),
                                                "Detail"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
