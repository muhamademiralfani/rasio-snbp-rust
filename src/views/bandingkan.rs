use dioxus::prelude::*;

use crate::engine::{compare_students, evaluate_prodi_fit};
use crate::models::{
    Accreditation, AlumniHistoryRecord, ConflictAlert, CurriculumType, ProdiRationalizationResult,
    ProdiRecord, RationalizationInput, ScoringWeights, StudentCompareRow, StudentEvalResult,
    SubjectScoreInput,
};
use crate::views::{
    format_clean_float, parse_decimal_clamped, sanitize_decimal_input, sanitize_int_input,
};

#[derive(Clone, PartialEq)]
struct StudentInputRow {
    student_label: String,
    school_npsn: String,
    rank_text: String,
    rapor_text: String,
    supporting_score: f64,
    target_prodi_slug: String,
}

#[component]
pub fn BandingkanView(
    prodis: Signal<Vec<ProdiRecord>>,
    alumni: Signal<Vec<AlumniHistoryRecord>>,
    weights: Signal<ScoringWeights>,
) -> Element {
    let mut mode = use_signal(|| "prodi".to_string());

    // Mode 1: 1 Student vs Up to 4 Prodis (sanitized numeric text buffers)
    let mut avg_rapor_text = use_signal(|| "91.5".to_string());
    let mut supporting_text = use_signal(|| "93".to_string());
    let mut student_rank_text = use_signal(|| "15".to_string());
    let mut total_students_text = use_signal(|| "320".to_string());
    let mut selected_slugs = use_signal(|| {
        vec![
            "ipb-ilmu-komputer".to_string(),
            "unpad-teknik-informatika".to_string(),
            "ipb-statistika-sains-data".to_string(),
        ]
    });
    let mut prodi_results = use_signal(Vec::<ProdiRationalizationResult>::new);

    // Mode 2: Multi-Student (Guru BK / Konselor)
    let mut students = use_signal(|| {
        vec![
            StudentInputRow {
                student_label: "Siswa A (XII-1)".into(),
                school_npsn: "20220331".into(),
                rank_text: "6".into(),
                rapor_text: "93.4".into(),
                supporting_score: 95.0,
                target_prodi_slug: "ipb-ilmu-komputer".into(),
            },
            StudentInputRow {
                student_label: "Siswa B (XII-2)".into(),
                school_npsn: "20220331".into(),
                rank_text: "19".into(),
                rapor_text: "91.2".into(),
                supporting_score: 92.5,
                target_prodi_slug: "ipb-ilmu-komputer".into(),
            },
            StudentInputRow {
                student_label: "Siswa C (XII-3)".into(),
                school_npsn: "20220331".into(),
                rank_text: "28".into(),
                rapor_text: "90.4".into(),
                supporting_score: 91.0,
                target_prodi_slug: "ipb-statistika-sains-data".into(),
            },
        ]
    });
    let mut student_results = use_signal(Vec::<StudentEvalResult>::new);
    let mut conflicts = use_signal(Vec::<ConflictAlert>::new);

    let all_prodis = prodis.read();
    let current_mode = mode.read().clone();

    let mut run_prodi_compare = move || {
        let avg = parse_decimal_clamped(&avg_rapor_text.read(), 100.0).unwrap_or(0.0);
        let sup = parse_decimal_clamped(&supporting_text.read(), 100.0).unwrap_or(0.0);
        let rank = student_rank_text.read().parse::<u32>().unwrap_or(1).max(1);
        let total = total_students_text.read().parse::<u32>().unwrap_or(1).max(1);
        let all_p = prodis.read();
        let all_a = alumni.read();
        let w = *weights.read();

        let input = RationalizationInput {
            student_label: "Siswa Simulasi".into(),
            school_npsn: "20220331".into(),
            school_name: "SMAN 1 Bogor".into(),
            school_accreditation: Accreditation::A,
            school_province: "Jawa Barat".into(),
            total_students: total,
            student_rank: rank,
            uses_erapor: true,
            curriculum: CurriculumType::Merdeka,
            tka_complete: true,
            has_portfolio: false,
            semester_averages: [avg - 1.0, avg - 0.5, avg, avg + 0.5, avg + 1.0],
            subjects: vec![
                SubjectScoreInput { name: "Matematika Tingkat Lanjut".into(), semesters: [sup; 5] },
                SubjectScoreInput { name: "Biologi".into(), semesters: [sup; 5] },
                SubjectScoreInput { name: "Kimia".into(), semesters: [sup; 5] },
                SubjectScoreInput { name: "Ekonomi".into(), semesters: [sup; 5] },
                SubjectScoreInput { name: "Sosiologi".into(), semesters: [sup; 5] },
                SubjectScoreInput { name: "Fisika".into(), semesters: [sup; 5] },
            ],
            achievements: vec![],
            target_prodi_slugs: vec![],
        };

        let results: Vec<ProdiRationalizationResult> = selected_slugs
            .read()
            .iter()
            .enumerate()
            .filter_map(|(idx, slug)| {
                let p = all_p.iter().find(|p| p.slug == *slug)?;
                Some(evaluate_prodi_fit(&input, p, (idx + 1) as u8, &all_a, w))
            })
            .collect();
        prodi_results.set(results);
    };

    let mut run_student_compare = move || {
        let rows: Vec<StudentCompareRow> = students
            .read()
            .iter()
            .map(|r| StudentCompareRow {
                student_label: r.student_label.clone(),
                school_npsn: r.school_npsn.clone(),
                student_rank: r.rank_text.parse::<u32>().unwrap_or(1).max(1),
                avg_rapor: parse_decimal_clamped(&r.rapor_text, 100.0).unwrap_or(0.0),
                supporting_score: r.supporting_score,
                target_prodi_slug: r.target_prodi_slug.clone(),
            })
            .collect();
        let (evals, confs) = compare_students(&rows, &prodis.read(), &alumni.read(), *weights.read());
        student_results.set(evals);
        conflicts.set(confs);
    };

    rsx! {
        div { class: "stack-md",
            div {
                h2 { "Perbandingan Nilai Rapor & Peta Persaingan" }
                p { class: "muted", "Bandingkan 1 profil siswa ke 2–4 prodi sekaligus, atau bandingkan antar-siswa dalam satu sekolah (Mode Guru BK)." }
            }

            div { class: "row",
                button {
                    class: if current_mode == "prodi" { "btn btn-primary" } else { "btn btn-secondary" },
                    onclick: move |_| mode.set("prodi".into()),
                    "1 Siswa vs Banyak Prodi (Hingga 4)"
                }
                button {
                    class: if current_mode == "students" { "btn btn-primary" } else { "btn btn-secondary" },
                    onclick: move |_| mode.set("students".into()),
                    "Antar-Siswa (Mode Guru BK / Konselor)"
                }
            }

            if current_mode == "prodi" {
                div { class: "card stack-md",
                    div { class: "grid-4",
                        div {
                            label { class: "label", "Rata-rata Rapor Sem 1–5" }
                            input {
                                class: "grade-input",
                                style: "min-height: 44px; font-size: 16px;",
                                r#type: "text",
                                inputmode: "decimal",
                                autocomplete: "off",
                                maxlength: "6",
                                placeholder: "0–100",
                                value: "{avg_rapor_text}",
                                oninput: move |e| avg_rapor_text.set(sanitize_decimal_input(&e.value(), 100.0)),
                                onblur: move |_| {
                                    if let Some(v) = parse_decimal_clamped(&avg_rapor_text.read(), 100.0) {
                                        avg_rapor_text.set(format_clean_float(v));
                                    }
                                },
                            }
                        }
                        div {
                            label { class: "label", "Rata-rata Mapel Pendukung" }
                            input {
                                class: "grade-input",
                                style: "min-height: 44px; font-size: 16px;",
                                r#type: "text",
                                inputmode: "decimal",
                                autocomplete: "off",
                                maxlength: "6",
                                placeholder: "0–100",
                                value: "{supporting_text}",
                                oninput: move |e| supporting_text.set(sanitize_decimal_input(&e.value(), 100.0)),
                                onblur: move |_| {
                                    if let Some(v) = parse_decimal_clamped(&supporting_text.read(), 100.0) {
                                        supporting_text.set(format_clean_float(v));
                                    }
                                },
                            }
                        }
                        div {
                            label { class: "label", "Peringkat Paralel" }
                            input {
                                class: "grade-input",
                                style: "min-height: 44px; font-size: 16px;",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "4",
                                placeholder: "15",
                                value: "{student_rank_text}",
                                oninput: move |e| student_rank_text.set(sanitize_int_input(&e.value(), 4)),
                            }
                        }
                        div {
                            label { class: "label", "Total Siswa Kelas 12" }
                            input {
                                class: "grade-input",
                                style: "min-height: 44px; font-size: 16px;",
                                r#type: "text",
                                inputmode: "numeric",
                                autocomplete: "off",
                                maxlength: "4",
                                placeholder: "320",
                                value: "{total_students_text}",
                                oninput: move |e| total_students_text.set(sanitize_int_input(&e.value(), 4)),
                            }
                        }
                    }

                    div { class: "row-between",
                        label { class: "label", style: "margin: 0;", "Pilih 2–4 Program Studi untuk Dibandingkan" }
                        if selected_slugs.read().len() < 4 {
                            button {
                                class: "btn btn-secondary",
                                style: "min-height: 36px; font-size: 12px;",
                                onclick: move |_| {
                                    selected_slugs.write().push("ui-ilmu-komputer".to_string());
                                },
                                "+ Tambah Opsi Prodi"
                            }
                        }
                    }

                    div { class: "grid-2",
                        for idx in 0..selected_slugs.read().len() {
                            {
                                let current_slug = selected_slugs.read()[idx].clone();
                                rsx! {
                                    div { class: "row",
                                        select {
                                            class: "select",
                                            style: "flex: 1;",
                                            value: "{current_slug}",
                                            onchange: move |e| {
                                                selected_slugs.write()[idx] = e.value();
                                            },
                                            for p in all_prodis.iter() {
                                                option { value: "{p.slug}", "{p.ptn_short_name} — {p.name} ({p.degree.as_str()})" }
                                            }
                                        }
                                        if selected_slugs.read().len() > 2 {
                                            button {
                                                class: "btn btn-danger-soft",
                                                style: "min-height: 40px; padding: 6px 12px;",
                                                onclick: move |_| {
                                                    selected_slugs.write().remove(idx);
                                                },
                                                "Hapus"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    button { class: "btn btn-primary", onclick: move |_| run_prodi_compare(), "Bandingkan Kecocokan Prodi" }
                }

                if !prodi_results.read().is_empty() {
                    div { class: "grid-4",
                        for r in prodi_results.read().iter() {
                            {
                                let median_text = r
                                    .alumni_benchmark
                                    .median_accepted_rapor
                                    .map(|v| format!("{v:.1}"))
                                    .unwrap_or_else(|| "Belum ada".to_string());
                                rsx! {
                                    div { class: "card stack-sm",
                                        div { class: "row-between",
                                            span { class: "muted", style: "font-weight: 700;", "{r.prodi.ptn_short_name} · {r.prodi.degree.as_str()}" }
                                            span { class: "{r.chance_category.badge_class()}", "{r.chance_category.label()}" }
                                        }
                                        strong { "{r.prodi.name}" }
                                        div { style: "font-size: 26px; font-weight: 800; color: #1d4ed8;", "{r.computed_score:.1} / 100" }
                                        p { class: "muted", style: "font-size: 12px;",
                                            "Median Alumni: {median_text}"
                                        }
                                        if let Some(first_factor) = r.factors.first() {
                                            p { class: "muted", style: "font-size: 12px;", "{first_factor}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "card stack-md",
                    div { class: "row-between",
                        div {
                            h3 { "Komparasi Siswa Satu Sekolah (Deteksi Penumpukan Pilihan)" }
                            p { class: "muted", "Cegah persaingan internal jika lebih dari 1 siswa memilih prodi yang sama." }
                        }
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| {
                                let count = students.read().len() + 1;
                                students.write().push(StudentInputRow {
                                    student_label: format!("Siswa {count}"),
                                    school_npsn: "20220331".into(),
                                    rank_text: "25".into(),
                                    rapor_text: "90".into(),
                                    supporting_score: 91.0,
                                    target_prodi_slug: "ipb-ilmu-komputer".into(),
                                });
                            },
                            "+ Tambah Siswa"
                        }
                    }

                    div { class: "stack-sm",
                        for idx in 0..students.read().len() {
                            {
                                let st = students.read()[idx].clone();
                                rsx! {
                                    div { class: "grid-4", style: "background: #f8fafc; padding: 12px; border-radius: 12px; border: 1px solid #e2e8f0;",
                                        input {
                                            class: "input",
                                            placeholder: "Nama / Kode Siswa",
                                            value: "{st.student_label}",
                                            oninput: move |e| students.write()[idx].student_label = e.value(),
                                        }
                                        input {
                                            class: "input",
                                            r#type: "text",
                                            inputmode: "numeric",
                                            autocomplete: "off",
                                            maxlength: "4",
                                            placeholder: "Peringkat",
                                            value: "{st.rank_text}",
                                            oninput: move |e| {
                                                students.write()[idx].rank_text = sanitize_int_input(&e.value(), 4);
                                            },
                                        }
                                        input {
                                            class: "input",
                                            r#type: "text",
                                            inputmode: "decimal",
                                            autocomplete: "off",
                                            maxlength: "6",
                                            placeholder: "Rapor (0–100)",
                                            value: "{st.rapor_text}",
                                            oninput: move |e| {
                                                students.write()[idx].rapor_text = sanitize_decimal_input(&e.value(), 100.0);
                                            },
                                        }
                                        select {
                                            class: "select",
                                            value: "{st.target_prodi_slug}",
                                            onchange: move |e| students.write()[idx].target_prodi_slug = e.value(),
                                            for p in all_prodis.iter() {
                                                option { value: "{p.slug}", "{p.ptn_short_name} — {p.name}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    button { class: "btn btn-primary", onclick: move |_| run_student_compare(), "Analisis & Deteksi Bentrok Pilihan" }
                }

                if !conflicts.read().is_empty() {
                    div { class: "alert-amber stack-sm",
                        strong { "⚠ Peringatan Penumpukan Pilihan Prodi (Persaingan Internal Sekolah)" }
                        for c in conflicts.read().iter() {
                            p { "{c.message}" }
                        }
                    }
                }

                if !student_results.read().is_empty() {
                    div { class: "table-wrap",
                        table {
                            thead {
                                tr {
                                    th { "Siswa" }
                                    th { "Peringkat" }
                                    th { "Rata-rata Rapor" }
                                    th { "Target Prodi" }
                                    th { "Skor" }
                                    th { "Kategori Peluang" }
                                }
                            }
                            tbody {
                                for s in student_results.read().iter() {
                                    tr {
                                        td { strong { "{s.student_label}" } }
                                        td { "#{s.student_rank} (Top {s.percentile_in_eligible}%)" }
                                        td { strong { "{s.overall_average:.1}" } }
                                        td { "{s.target_prodi_name}" }
                                        td { strong { style: "color: #1d4ed8;", "{s.computed_score:.1}" } }
                                        td { span { class: "{s.chance_category.badge_class()}", "{s.chance_category.label()}" } }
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
