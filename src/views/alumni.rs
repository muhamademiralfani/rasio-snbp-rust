use dioxus::prelude::*;

use crate::db::MongoService;
use crate::models::{Accreditation, AlumniHistoryRecord, ProdiRecord, VerificationStatus};
use crate::views::{parse_decimal_clamped, sanitize_decimal_input, sanitize_int_input};

#[component]
pub fn AlumniView(
    prodis: Signal<Vec<ProdiRecord>>,
    mut alumni: Signal<Vec<AlumniHistoryRecord>>,
    mongo: Signal<Option<MongoService>>,
) -> Element {
    let mut school_npsn = use_signal(|| "20220331".to_string());
    let mut school_name = use_signal(|| "SMAN 1 Bogor".to_string());
    let mut school_prov = use_signal(|| "Jawa Barat".to_string());
    let mut school_acc = use_signal(|| Accreditation::A);
    let mut prodi_slug = use_signal(|| "ipb-ilmu-komputer".to_string());
    let mut year_text = use_signal(|| "2026".to_string());
    let mut avg_rapor_text = use_signal(|| "91.5".to_string());
    let mut avg_sup_text = use_signal(|| "93".to_string());
    let mut eligible_rank_text = use_signal(|| "15".to_string());
    let mut total_eligible_text = use_signal(|| "144".to_string());
    let mut is_accepted = use_signal(|| true);
    let mut notice = use_signal(String::new);

    let all_prodis = prodis.read();
    let verified_records: Vec<AlumniHistoryRecord> = alumni
        .read()
        .iter()
        .filter(|a| a.verification_status == VerificationStatus::Verified)
        .cloned()
        .collect();

    let mut handle_submit = move || {
        let slug = prodi_slug.read().clone();
        let prodi_opt = prodis.read().iter().find(|p| p.slug == slug).cloned();
        let Some(prodi) = prodi_opt else { return };

        let new_rec = AlumniHistoryRecord {
            id: format!("alm-{}", chrono::Utc::now().timestamp_millis()),
            school_npsn: school_npsn.read().clone(),
            school_name: school_name.read().clone(),
            school_province: school_prov.read().clone(),
            school_accreditation: *school_acc.read(),
            prodi_slug: prodi.slug,
            prodi_name: prodi.name,
            ptn_short_name: prodi.ptn_short_name,
            year: year_text.read().parse::<u16>().unwrap_or(2026),
            choice_order: 1,
            avg_rapor: parse_decimal_clamped(&avg_rapor_text.read(), 100.0).unwrap_or(0.0),
            avg_supporting_subjects: parse_decimal_clamped(&avg_sup_text.read(), 100.0).unwrap_or(0.0),
            eligible_rank: eligible_rank_text.read().parse::<u32>().unwrap_or(1).max(1),
            total_eligible: total_eligible_text.read().parse::<u32>().unwrap_or(1).max(1),
            achievement_score: 30.0,
            is_accepted: *is_accepted.read(),
            verification_status: VerificationStatus::Pending,
            created_at: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        };

        alumni.write().insert(0, new_rec.clone());
        let mongo_opt = mongo.read().clone();
        spawn(async move {
            if let Some(svc) = mongo_opt {
                let _ = svc.insert_alumni(&new_rec).await;
            }
        });
        notice.set("Terima kasih! Data histori alumni (anonim) berhasil dikirim dan masuk antrean verifikasi Admin.".into());
    };

    rsx! {
        div { class: "stack-md",
            div {
                h2 { "Histori Alumni PTN Terverifikasi (Anonim)" }
                p { class: "muted", "Identitas pribadi dan NISN tidak disimpan sesuai UU PDP No. 27 Tahun 2022." }
            }

            div { class: "grid-2",
                // Contribution Form
                div { class: "card stack-sm",
                    h3 { "Kontribusi Data Histori Alumni" }
                    div { class: "grid-2",
                        div {
                            label { class: "label", "NPSN Sekolah" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "8",
                                value: "{school_npsn}",
                                oninput: move |e| school_npsn.set(sanitize_int_input(&e.value(), 8)),
                            }
                        }
                        div {
                            label { class: "label", "Akreditasi" }
                            select {
                                class: "select",
                                value: "{school_acc.read().as_str()}",
                                onchange: move |e| school_acc.set(Accreditation::from_str(&e.value())),
                                option { value: "A", "A" }
                                option { value: "B", "B" }
                                option { value: "C", "C" }
                            }
                        }
                    }
                    div { class: "grid-2",
                        div {
                            label { class: "label", "Nama Sekolah" }
                            input { class: "input", value: "{school_name}", oninput: move |e| school_name.set(e.value()) }
                        }
                        div {
                            label { class: "label", "Provinsi" }
                            input { class: "input", value: "{school_prov}", oninput: move |e| school_prov.set(e.value()) }
                        }
                    }
                    div {
                        label { class: "label", "PTN & Program Studi" }
                        select {
                            class: "select",
                            value: "{prodi_slug}",
                            onchange: move |e| prodi_slug.set(e.value()),
                            for p in all_prodis.iter() {
                                option { value: "{p.slug}", "{p.ptn_short_name} — {p.name} ({p.degree.as_str()})" }
                            }
                        }
                    }
                    div { class: "grid-3",
                        div {
                            label { class: "label", "Tahun" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "4",
                                placeholder: "2026",
                                value: "{year_text}",
                                oninput: move |e| year_text.set(sanitize_int_input(&e.value(), 4)),
                            }
                        }
                        div {
                            label { class: "label", "Rata-rata Rapor" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "decimal",
                                autocomplete: "off",
                                maxlength: "6",
                                placeholder: "0–100",
                                value: "{avg_rapor_text}",
                                oninput: move |e| avg_rapor_text.set(sanitize_decimal_input(&e.value(), 100.0)),
                            }
                        }
                        div {
                            label { class: "label", "Mapel Pendukung" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "decimal",
                                autocomplete: "off",
                                maxlength: "6",
                                placeholder: "0–100",
                                value: "{avg_sup_text}",
                                oninput: move |e| avg_sup_text.set(sanitize_decimal_input(&e.value(), 100.0)),
                            }
                        }
                    }
                    div { class: "grid-2",
                        div {
                            label { class: "label", "Peringkat Eligible" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "4",
                                value: "{eligible_rank_text}",
                                oninput: move |e| eligible_rank_text.set(sanitize_int_input(&e.value(), 4)),
                            }
                        }
                        div {
                            label { class: "label", "Total Kuota Eligible" }
                            input {
                                class: "input",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "4",
                                value: "{total_eligible_text}",
                                oninput: move |e| total_eligible_text.set(sanitize_int_input(&e.value(), 4)),
                            }
                        }
                    }
                    label { class: "row", style: "cursor: pointer; font-size: 13.5px;",
                        input {
                            r#type: "checkbox",
                            checked: *is_accepted.read(),
                            onchange: move |e| is_accepted.set(e.checked()),
                        }
                        "Status Akhir: Diterima di prodi ini"
                    }
                    if !notice.read().is_empty() {
                        div { class: "alert-green", "{notice}" }
                    }
                    button { class: "btn btn-primary", onclick: move |_| handle_submit(), "Kirim Data Histori (Anonim)" }
                }

                // Verified Table
                div { class: "card stack-sm",
                    h3 { "Rekam Jejak Terverifikasi ({verified_records.len()} data)" }
                    div { class: "table-wrap",
                        table {
                            thead {
                                tr {
                                    th { "Sekolah" }
                                    th { "PTN & Prodi" }
                                    th { "Rapor / Mapel" }
                                    th { "Status" }
                                }
                            }
                            tbody {
                                for r in verified_records {
                                    tr {
                                        td {
                                            strong { "{r.school_name}" }
                                            div { class: "muted", style: "font-size: 11.5px;", "Akred. {r.school_accreditation.as_str()} · Rank #{r.eligible_rank}/{r.total_eligible}" }
                                        }
                                        td {
                                            strong { "{r.prodi_name}" }
                                            div { class: "muted", style: "font-size: 11.5px;", "{r.ptn_short_name} · {r.year}" }
                                        }
                                        td { strong { "{r.avg_rapor:.1}" } " / {r.avg_supporting_subjects:.1}" }
                                        td {
                                            if r.is_accepted {
                                                span { class: "badge badge-green", "Diterima" }
                                            } else {
                                                span { class: "badge badge-slate", "Tidak" }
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
