use dioxus::prelude::*;

use crate::db::MongoService;
use crate::models::{AlumniHistoryRecord, ScoringWeights, VerificationStatus};
use crate::views::{format_clean_float, parse_decimal_clamped, sanitize_decimal_input};

#[component]
pub fn AdminView(
    mut alumni: Signal<Vec<AlumniHistoryRecord>>,
    mut weights: Signal<ScoringWeights>,
    mongo: Signal<Option<MongoService>>,
) -> Element {
    let mut w_rapor_text = use_signal(|| format_clean_float(weights.read().rapor_weight));
    let mut w_sup_text = use_signal(|| format_clean_float(weights.read().supporting_weight));
    let mut w_school_text = use_signal(|| format_clean_float(weights.read().school_weight));
    let mut weight_msg = use_signal(String::new);

    let pending: Vec<AlumniHistoryRecord> = alumni
        .read()
        .iter()
        .filter(|a| a.verification_status == VerificationStatus::Pending)
        .cloned()
        .collect();

    let is_mongo_connected = mongo.read().is_some();

    let mut moderate = move |id: String, next_status: VerificationStatus| {
        if let Some(rec) = alumni.write().iter_mut().find(|a| a.id == id) {
            rec.verification_status = next_status;
        }
        let mongo_opt = mongo.read().clone();
        spawn(async move {
            if let Some(svc) = mongo_opt {
                let _ = svc.update_alumni_status(&id, next_status).await;
            }
        });
    };

    let mut save_weights = move || {
        let r = parse_decimal_clamped(&w_rapor_text.read(), 1.0).unwrap_or(0.0);
        let s = parse_decimal_clamped(&w_sup_text.read(), 1.0).unwrap_or(0.0);
        let sc = parse_decimal_clamped(&w_school_text.read(), 1.0).unwrap_or(0.0);
        if r < 0.5 {
            weight_msg.set("Bobot rapor minimal 0.50 (50%) sesuai aturan SNPMB.".into());
            return;
        }
        if ((r + s + sc) - 1.0).abs() > 0.01 {
            weight_msg.set("Total ketiga bobot harus sama dengan 1.00 (100%).".into());
            return;
        }
        weights.set(ScoringWeights {
            rapor_weight: r,
            supporting_weight: s,
            school_weight: sc,
        });
        weight_msg.set("Bobot kalibrasi berhasil diperbarui!".into());
    };

    rsx! {
        div { class: "stack-md",
            div { class: "row-between",
                div {
                    h2 { "Panel Admin — Moderasi & Kalibrasi Bobot" }
                    p { class: "muted", "Verifikasi data histori alumni dan sesuaikan bobot scoring engine." }
                }
                span { class: if is_mongo_connected { "db-pill mongo" } else { "db-pill local" },
                    if is_mongo_connected {
                        "MongoDB Atlas Terhubung"
                    } else {
                        "Mode Lokal (Set MONGODB_URI untuk Atlas)"
                    }
                }
            }

            // Weights Calibration
            div { class: "card stack-md",
                h3 { "Kalibrasi Bobot Rasionalisasi (Total = 1.00)" }
                div { class: "grid-3",
                    div {
                        label { class: "label", "Bobot Rapor Umum (min 0.50)" }
                        input {
                            class: "grade-input",
                            style: "min-height: 44px; font-size: 16px;",
                            r#type: "text",
                            inputmode: "decimal",
                            autocomplete: "off",
                            maxlength: "4",
                            placeholder: "0.50",
                            value: "{w_rapor_text}",
                            oninput: move |e| w_rapor_text.set(sanitize_decimal_input(&e.value(), 1.0)),
                        }
                    }
                    div {
                        label { class: "label", "Bobot Mapel Pendukung & Prestasi" }
                        input {
                            class: "grade-input",
                            style: "min-height: 44px; font-size: 16px;",
                            r#type: "text",
                            inputmode: "decimal",
                            autocomplete: "off",
                            maxlength: "4",
                            placeholder: "0.30",
                            value: "{w_sup_text}",
                            oninput: move |e| w_sup_text.set(sanitize_decimal_input(&e.value(), 1.0)),
                        }
                    }
                    div {
                        label { class: "label", "Bobot Eligible & Indeks Sekolah" }
                        input {
                            class: "grade-input",
                            style: "min-height: 44px; font-size: 16px;",
                            r#type: "text",
                            inputmode: "decimal",
                            autocomplete: "off",
                            maxlength: "4",
                            placeholder: "0.20",
                            value: "{w_school_text}",
                            oninput: move |e| w_school_text.set(sanitize_decimal_input(&e.value(), 1.0)),
                        }
                    }
                }
                div { class: "row",
                    button { class: "btn btn-primary", onclick: move |_| save_weights(), "Simpan Bobot" }
                    if !weight_msg.read().is_empty() {
                        span { style: "font-size: 13px; font-weight: 600; color: #1d4ed8;", "{weight_msg}" }
                    }
                }
            }

            // Moderation Queue
            div { class: "card stack-md",
                h3 { "Antrean Moderasi Histori Alumni ({pending.len()} menunggu)" }
                if pending.is_empty() {
                    p { class: "muted", "Semua kontribusi histori alumni sudah diverifikasi." }
                } else {
                    div { class: "table-wrap",
                        table {
                            thead {
                                tr {
                                    th { "Sekolah" }
                                    th { "PTN & Prodi" }
                                    th { "Rapor / Mapel" }
                                    th { "Klaim" }
                                    th { "Aksi" }
                                }
                            }
                            tbody {
                                for r in pending {
                                    {
                                        let id_ok = r.id.clone();
                                        let id_no = r.id.clone();
                                        rsx! {
                                            tr {
                                                td {
                                                    strong { "{r.school_name}" }
                                                    div { class: "muted", style: "font-size: 11.5px;", "NPSN {r.school_npsn} · Akred. {r.school_accreditation.as_str()}" }
                                                }
                                                td {
                                                    strong { "{r.prodi_name}" }
                                                    div { class: "muted", style: "font-size: 11.5px;", "{r.ptn_short_name} · {r.year}" }
                                                }
                                                td { strong { "{r.avg_rapor:.1}" } " / {r.avg_supporting_subjects:.1}" }
                                                td { if r.is_accepted { "Diterima" } else { "Tidak Diterima" } }
                                                td {
                                                    div { class: "row",
                                                        button {
                                                            class: "btn btn-success",
                                                            style: "min-height: 36px; padding: 6px 12px; font-size: 12px;",
                                                            onclick: move |_| moderate(id_ok.clone(), VerificationStatus::Verified),
                                                            "Verifikasi"
                                                        }
                                                        button {
                                                            class: "btn btn-danger-soft",
                                                            style: "min-height: 36px; padding: 6px 12px; font-size: 12px;",
                                                            onclick: move |_| moderate(id_no.clone(), VerificationStatus::Rejected),
                                                            "Tolak"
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
        }
    }
}
