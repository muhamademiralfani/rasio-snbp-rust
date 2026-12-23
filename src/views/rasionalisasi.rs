use dioxus::prelude::*;

use crate::engine::{calculate_eligible_quota, compute_trend, run_full_rationalization};
use crate::models::{
    Accreditation, AchievementInput, AlumniHistoryRecord, CurriculumType, ProdiRecord,
    RationalizationInput, RationalizationResponse, SchoolRecord, ScoringWeights,
    SubjectScoreInput,
};
use crate::seed_data::default_subjects_for_curriculum;
use crate::views::{
    format_clean_float, parse_decimal_clamped, sanitize_decimal_input, sanitize_int_input,
};

fn grade_tier_badge(v: f64) -> (&'static str, &'static str) {
    if v >= 90.0 {
        ("badge badge-green", "Sangat Baik")
    } else if v >= 80.0 {
        ("badge badge-blue", "Baik")
    } else if v > 0.0 {
        ("badge badge-amber", "Perlu Fokus")
    } else {
        ("badge badge-slate", "Kosong")
    }
}

#[component]
pub fn RasionalisasiView(
    schools: Signal<Vec<SchoolRecord>>,
    prodis: Signal<Vec<ProdiRecord>>,
    alumni: Signal<Vec<AlumniHistoryRecord>>,
    weights: Signal<ScoringWeights>,
    selected_prodi_for_rasio: Signal<String>,
) -> Element {
    let mut step = use_signal(|| 1u8);

    // Step 1: School & Eligible (text buffers for smooth numeric-only typing)
    let mut school_query = use_signal(|| "SMAN 1 Bogor".to_string());
    let mut school_npsn = use_signal(|| "20220331".to_string());
    let mut school_name = use_signal(|| "SMAN 1 Bogor".to_string());
    let mut school_acc = use_signal(|| Accreditation::A);
    let mut school_prov = use_signal(|| "Jawa Barat".to_string());
    let mut total_students_text = use_signal(|| "320".to_string());
    let mut student_rank_text = use_signal(|| "18".to_string());
    let mut uses_erapor = use_signal(|| true);

    // Step 2: Rapor (dedicated sanitized text buffers so keyboard typing never snaps back)
    let mut curriculum = use_signal(|| CurriculumType::Merdeka);
    let mut sem_texts = use_signal(|| {
        [
            "89.5".to_string(),
            "90.2".to_string(),
            "91".to_string(),
            "91.8".to_string(),
            "92.6".to_string(),
        ]
    });
    let mut subject_names = use_signal(|| {
        default_subjects_for_curriculum(CurriculumType::Merdeka)
            .into_iter()
            .take(8)
            .collect::<Vec<String>>()
    });
    let mut subject_texts = use_signal(|| vec!["91".to_string(); 8]);

    let mut ach_title = use_signal(|| "OSN Tingkat Provinsi".to_string());
    let mut ach_level = use_signal(|| "Provinsi".to_string());
    let mut tka_complete = use_signal(|| true);
    let mut has_portfolio = use_signal(|| false);

    // Step 3: Target Prodi
    let mut choice1 = use_signal(|| {
        let initial = selected_prodi_for_rasio.read().clone();
        if initial.is_empty() {
            "ipb-ilmu-komputer".to_string()
        } else {
            initial
        }
    });
    let mut choice2 = use_signal(|| "ipb-statistika-sains-data".to_string());

    // Step 4: Result
    let mut result = use_signal(|| Option::<RationalizationResponse>::None);

    // Parse current numeric values cleanly from text buffers
    let total_students_val = total_students_text
        .read()
        .parse::<u32>()
        .unwrap_or(1)
        .max(1);
    let student_rank_val = student_rank_text
        .read()
        .parse::<u32>()
        .unwrap_or(1)
        .max(1);

    let eligible_preview = calculate_eligible_quota(
        *school_acc.read(),
        total_students_val,
        *uses_erapor.read(),
        student_rank_val,
    );

    let sem_buf = sem_texts.read().clone();
    let sems: [f64; 5] = [
        parse_decimal_clamped(&sem_buf[0], 100.0).unwrap_or(0.0),
        parse_decimal_clamped(&sem_buf[1], 100.0).unwrap_or(0.0),
        parse_decimal_clamped(&sem_buf[2], 100.0).unwrap_or(0.0),
        parse_decimal_clamped(&sem_buf[3], 100.0).unwrap_or(0.0),
        parse_decimal_clamped(&sem_buf[4], 100.0).unwrap_or(0.0),
    ];
    let (trend_slope, trend_label, live_overall_avg) = compute_trend(sems);

    let sub_names_snapshot = subject_names.read().clone();
    let sub_texts_snapshot = subject_texts.read().clone();
    let sub_vals: Vec<f64> = sub_texts_snapshot
        .iter()
        .map(|t| parse_decimal_clamped(t, 100.0).unwrap_or(0.0))
        .collect();
    let live_subject_avg = if sub_vals.is_empty() {
        0.0
    } else {
        sub_vals.iter().sum::<f64>() / sub_vals.len() as f64
    };

    let all_schools = schools.read();
    let sq = school_query.read().trim().to_lowercase();
    let matched_schools: Vec<SchoolRecord> = all_schools
        .iter()
        .filter(|s| {
            sq.is_empty()
                || s.npsn.to_lowercase().contains(&sq)
                || s.name.to_lowercase().contains(&sq)
                || s.city.to_lowercase().contains(&sq)
        })
        .take(6)
        .cloned()
        .collect();

    let all_prodis = prodis.read();

    let mut run_calc = move || {
        let mut target_slugs = vec![choice1.read().clone()];
        let c2 = choice2.read().clone();
        if !c2.is_empty() && c2 != target_slugs[0] {
            target_slugs.push(c2);
        }

        let achievements = if ach_title.read().trim().is_empty() {
            vec![]
        } else {
            vec![AchievementInput {
                title: ach_title.read().clone(),
                level: ach_level.read().clone(),
                category: "Akademik".to_string(),
            }]
        };

        let cur_sems_buf = sem_texts.read().clone();
        let semester_averages = [
            parse_decimal_clamped(&cur_sems_buf[0], 100.0).unwrap_or(0.0),
            parse_decimal_clamped(&cur_sems_buf[1], 100.0).unwrap_or(0.0),
            parse_decimal_clamped(&cur_sems_buf[2], 100.0).unwrap_or(0.0),
            parse_decimal_clamped(&cur_sems_buf[3], 100.0).unwrap_or(0.0),
            parse_decimal_clamped(&cur_sems_buf[4], 100.0).unwrap_or(0.0),
        ];

        let cur_names = subject_names.read().clone();
        let cur_texts = subject_texts.read().clone();
        let subjects: Vec<SubjectScoreInput> = cur_names
            .into_iter()
            .zip(cur_texts.into_iter())
            .map(|(name, txt)| {
                let v = parse_decimal_clamped(&txt, 100.0).unwrap_or(0.0);
                SubjectScoreInput {
                    name,
                    semesters: [v; 5],
                }
            })
            .collect();

        let tot_stu = total_students_text
            .read()
            .parse::<u32>()
            .unwrap_or(1)
            .max(1);
        let rank_stu = student_rank_text
            .read()
            .parse::<u32>()
            .unwrap_or(1)
            .max(1);

        let input = RationalizationInput {
            student_label: "Siswa".to_string(),
            school_npsn: school_npsn.read().clone(),
            school_name: school_name.read().clone(),
            school_accreditation: *school_acc.read(),
            school_province: school_prov.read().clone(),
            total_students: tot_stu,
            student_rank: rank_stu,
            uses_erapor: *uses_erapor.read(),
            curriculum: *curriculum.read(),
            tka_complete: *tka_complete.read(),
            has_portfolio: *has_portfolio.read(),
            semester_averages,
            subjects,
            achievements,
            target_prodi_slugs: target_slugs,
        };

        let computed = run_full_rationalization(
            &input,
            &prodis.read(),
            &alumni.read(),
            *weights.read(),
        );
        result.set(Some(computed));
        step.set(4);
    };

    let current_step = *step.read();

    // Native SVG polyline & area points for Semester 1-5 trend chart
    let min_v = (sems.iter().cloned().fold(f64::INFINITY, f64::min) - 2.0).max(0.0);
    let max_v = (sems.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + 2.0).min(100.0);
    let range = (max_v - min_v).max(1.0);
    let coords: Vec<(f64, f64)> = sems
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = 40.0 + (i as f64) * 105.0;
            let y = 116.0 - ((v - min_v) / range) * 86.0;
            (x, y)
        })
        .collect();
    let line_points: String = coords
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let area_points = format!("40.0,122.0 {line_points} 460.0,122.0");

    let trend_badge_cls = if trend_label == "Meningkat" {
        "badge badge-green"
    } else if trend_label == "Menurun" {
        "badge badge-red"
    } else {
        "badge badge-blue"
    };

    let eligible_bar_pct = if eligible_preview.is_eligible {
        (100.0 - eligible_preview.percentile_in_eligible).clamp(8.0, 100.0)
    } else {
        100.0
    };

    rsx! {
        div { class: "stack-md",
            div {
                h2 { "Simulasi Rasionalisasi Nilai Rapor SNBP 2027" }
                p { class: "muted", "4 langkah analisis berbasis kuota eligible, mapel pendukung Kepmendikdasmen 102/M/2025, dan histori alumni PTN." }
            }

            // Stepper
            div { class: "stepper",
                for (num, label) in [(1u8, "1. Sekolah & Eligible"), (2, "2. Nilai Rapor"), (3, "3. Target PTN"), (4, "4. Hasil Analisis")] {
                    {
                        let step_class = if current_step == num {
                            "step-item active"
                        } else if current_step > num {
                            "step-item done"
                        } else {
                            "step-item"
                        };
                        rsx! {
                            button {
                                class: "{step_class}",
                                onclick: move |_| {
                                    if num < 4 || result.read().is_some() {
                                        step.set(num);
                                    }
                                },
                                strong { style: "font-size: 13px;", "{label}" }
                            }
                        }
                    }
                }
            }

            // STEP 1
            if current_step == 1 {
                div { class: "card stack-md",
                    h3 { "Profil Sekolah & Kalkulator Kuota Eligible" }
                    div { class: "grid-2",
                        div { class: "stack-sm",
                            label { class: "label", "Cari Sekolah (NPSN / Nama / Kota)" }
                            input {
                                class: "input",
                                placeholder: "Ketik nama sekolah atau NPSN...",
                                value: "{school_query}",
                                oninput: move |e| school_query.set(e.value()),
                            }
                            div { class: "stack-sm", style: "max-height: 215px; overflow-y: auto;",
                                for s in matched_schools {
                                    {
                                        let sc = s.clone();
                                        rsx! {
                                            button {
                                                class: "btn btn-secondary",
                                                style: "justify-content: space-between; font-size: 12.5px; min-height: 40px;",
                                                onclick: move |_| {
                                                    school_npsn.set(sc.npsn.clone());
                                                    school_name.set(sc.name.clone());
                                                    school_acc.set(sc.accreditation);
                                                    school_prov.set(sc.province.clone());
                                                    uses_erapor.set(sc.uses_erapor_default);
                                                    school_query.set(sc.name.clone());
                                                },
                                                span { "{s.name} ({s.city})" }
                                                span { class: "badge badge-slate", "Akred. {s.accreditation.as_str()}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "stack-sm",
                            div { class: "grid-2",
                                div {
                                    label { class: "label", "NPSN (8 Digit Angka)" }
                                    input {
                                        class: "input",
                                        r#type: "text",
                                        inputmode: "numeric",
                                        autocomplete: "off",
                                        maxlength: "8",
                                        placeholder: "20220331",
                                        value: "{school_npsn}",
                                        oninput: move |e| {
                                            school_npsn.set(sanitize_int_input(&e.value(), 8));
                                        },
                                    }
                                }
                                div {
                                    label { class: "label", "Akreditasi Sekolah" }
                                    select {
                                        class: "select",
                                        value: "{school_acc.read().as_str()}",
                                        onchange: move |e| school_acc.set(Accreditation::from_str(&e.value())),
                                        option { value: "A", "Akreditasi A (40%)" }
                                        option { value: "B", "Akreditasi B (30%)" }
                                        option { value: "C", "Akreditasi C (20%)" }
                                        option { value: "Lainnya", "Lainnya (20%)" }
                                    }
                                }
                            }
                            div {
                                label { class: "label", "Provinsi Sekolah" }
                                input {
                                    class: "input",
                                    value: "{school_prov}",
                                    oninput: move |e| school_prov.set(e.value()),
                                }
                            }
                            div { class: "grid-2",
                                div {
                                    label { class: "label", "Total Siswa Kelas 12" }
                                    input {
                                        class: "input",
                                        r#type: "text",
                                        inputmode: "numeric",
                                        autocomplete: "off",
                                        maxlength: "4",
                                        placeholder: "Contoh: 320",
                                        value: "{total_students_text}",
                                        oninput: move |e| {
                                            total_students_text.set(sanitize_int_input(&e.value(), 4));
                                        },
                                        onblur: move |_| {
                                            if total_students_text.read().is_empty() {
                                                total_students_text.set("1".to_string());
                                            }
                                        },
                                    }
                                }
                                div {
                                    label { class: "label", "Peringkat Paralelmu" }
                                    input {
                                        class: "input",
                                        r#type: "text",
                                        inputmode: "numeric",
                                        autocomplete: "off",
                                        maxlength: "4",
                                        placeholder: "Contoh: 18",
                                        value: "{student_rank_text}",
                                        oninput: move |e| {
                                            student_rank_text.set(sanitize_int_input(&e.value(), 4));
                                        },
                                        onblur: move |_| {
                                            if student_rank_text.read().is_empty() {
                                                student_rank_text.set("1".to_string());
                                            }
                                        },
                                    }
                                }
                            }
                            label { class: "row", style: "cursor: pointer; font-size: 13.5px; padding-top: 6px;",
                                input {
                                    r#type: "checkbox",
                                    checked: *uses_erapor.read(),
                                    onchange: move |e| uses_erapor.set(e.checked()),
                                }
                                "Sekolah mengisi PDSS menggunakan e-Rapor lengkap (+5% kuota)"
                            }
                        }
                    }

                    div { class: if eligible_preview.is_eligible { "alert-green stack-sm" } else { "alert-red stack-sm" },
                        div { class: "row-between",
                            strong {
                                if eligible_preview.is_eligible {
                                    "Status: ELIGIBLE SNBP 2027"
                                } else {
                                    "Status: DI LUAR KUOTA ELIGIBLE"
                                }
                            }
                            span { class: if eligible_preview.is_eligible { "badge badge-green" } else { "badge badge-red" },
                                "Kuota {eligible_preview.quota_percent}% ({eligible_preview.quota_count} siswa)"
                            }
                        }
                        p {
                            "Posisimu: Peringkat #{eligible_preview.student_rank} dari kuota {eligible_preview.quota_count} siswa eligible (Top {eligible_preview.percentile_in_eligible}%)."
                        }
                        div { class: "bar-track",
                            div { class: "bar-fill", style: "width: {eligible_bar_pct:.1}%;" }
                        }
                    }

                    div { class: "row", style: "justify-content: flex-end;",
                        button { class: "btn btn-primary", onclick: move |_| step.set(2), "Lanjut: Input Nilai Rapor →" }
                    }
                }
            }

            // STEP 2: Enhanced Numeric-Only Rapor Input UX
            if current_step == 2 {
                div { class: "card stack-md",
                    div { class: "row-between",
                        div {
                            h3 { "Input Nilai Rapor Semester 1–5 & Mapel Pendukung" }
                            p { class: "muted", "Ketik langsung nilai angka (0–100, boleh desimal titik atau koma seperti 91.5 / 91,5). Huruf dan simbol otomatis ditolak." }
                        }
                        div { class: "row",
                            button {
                                class: "btn-ghost",
                                onclick: move |_| {
                                    let avg_str = format_clean_float(live_overall_avg);
                                    let count = subject_texts.read().len();
                                    subject_texts.set(vec![avg_str; count]);
                                },
                                "Samakan Mapel = Rata-rata"
                            }
                            button {
                                class: "btn-ghost",
                                onclick: move |_| {
                                    sem_texts.set([
                                        String::new(),
                                        String::new(),
                                        String::new(),
                                        String::new(),
                                        String::new(),
                                    ]);
                                    let count = subject_texts.read().len();
                                    subject_texts.set(vec![String::new(); count]);
                                },
                                "Kosongkan Nilai"
                            }
                        }
                    }

                    // Live KPI Summary Strip
                    div { class: "stat-strip",
                        div { class: "stat-tile",
                            span { class: "stat-label", "Rata-rata Rapor (Sem 1–5)" }
                            div { class: "row-between",
                                span { class: "stat-value", style: "color: #1d4ed8;", "{live_overall_avg:.2}" }
                                span { class: "{grade_tier_badge(live_overall_avg).0}", "{grade_tier_badge(live_overall_avg).1}" }
                            }
                        }
                        div { class: "stat-tile",
                            span { class: "stat-label", "Tren Nilai Semester" }
                            div { class: "row-between",
                                span { class: "stat-value", "{trend_label}" }
                                span { class: "{trend_badge_cls}", "Slope {trend_slope:+.2}" }
                            }
                        }
                        div { class: "stat-tile",
                            span { class: "stat-label", "Rata-rata Mapel Utama" }
                            div { class: "row-between",
                                span { class: "stat-value", "{live_subject_avg:.2}" }
                                span { class: "{grade_tier_badge(live_subject_avg).0}", "{grade_tier_badge(live_subject_avg).1}" }
                            }
                        }
                    }

                    // Curriculum & Requirements
                    div { class: "subcard grid-2",
                        div {
                            label { class: "label", "Kurikulum Sekolah" }
                            select {
                                class: "select",
                                value: "{curriculum.read().code()}",
                                onchange: move |e| {
                                    let c = CurriculumType::from_code(&e.value());
                                    curriculum.set(c);
                                    let new_names: Vec<String> = default_subjects_for_curriculum(c)
                                        .into_iter()
                                        .take(8)
                                        .collect();
                                    let count = new_names.len();
                                    subject_names.set(new_names);
                                    subject_texts.set(vec![format_clean_float(live_overall_avg.max(85.0)); count]);
                                },
                                option { value: "Merdeka", "Kurikulum Merdeka" }
                                option { value: "K13_IPA", "Kurikulum 2013 — IPA" }
                                option { value: "K13_IPS", "Kurikulum 2013 — IPS" }
                                option { value: "K13_BHS", "Kurikulum 2013 — Bahasa" }
                                option { value: "SMK", "SMK / MAK" }
                            }
                        }
                        div { class: "stack-sm", style: "justify-content: center;",
                            label { class: "row", style: "cursor: pointer; font-size: 13px;",
                                input {
                                    r#type: "checkbox",
                                    checked: *tka_complete.read(),
                                    onchange: move |e| tka_complete.set(e.checked()),
                                }
                                "Memiliki nilai lengkap TKA Kemendikdasmen (Syarat SNBP 2027)"
                            }
                            label { class: "row", style: "cursor: pointer; font-size: 13px;",
                                input {
                                    r#type: "checkbox",
                                    checked: *has_portfolio.read(),
                                    onchange: move |e| has_portfolio.set(e.checked()),
                                }
                                "Menyiapkan Portofolio (khusus prodi Seni/Olahraga)"
                            }
                        }
                    }

                    // Semester 1–5 Numeric-Only Cards
                    div { class: "stack-sm",
                        div { class: "row-between",
                            label { class: "label", style: "margin: 0;", "Rata-rata Nilai Rapor per Semester (Skala 0–100)" }
                            span { class: "input-hint", "Hanya angka (0–100) · Gunakan Tab untuk pindah kotak cepat" }
                        }
                        div { class: "grid-5",
                            for i in 0..5 {
                                {
                                    let val_str = sem_buf[i].clone();
                                    let delta_str = if i > 0 {
                                        let d = sems[i] - sems[i - 1];
                                        if d > 0.05 {
                                            format!("+{d:.1}")
                                        } else if d < -0.05 {
                                            format!("{d:.1}")
                                        } else {
                                            "Stabil".to_string()
                                        }
                                    } else {
                                        "Basis".to_string()
                                    };
                                    rsx! {
                                        div { class: "semester-card",
                                            div { class: "row-between",
                                                span { style: "font-size: 12px; font-weight: 700; color: #334155;", "Semester {i + 1}" }
                                                span { class: "muted", style: "font-size: 11px;", "{delta_str}" }
                                            }
                                            input {
                                                class: "grade-input",
                                                r#type: "text",
                                                inputmode: "decimal",
                                                autocomplete: "off",
                                                maxlength: "6",
                                                placeholder: "0–100",
                                                value: "{val_str}",
                                                oninput: move |e| {
                                                    let cleaned = sanitize_decimal_input(&e.value(), 100.0);
                                                    let mut next = sem_texts.read().clone();
                                                    next[i] = cleaned;
                                                    sem_texts.set(next);
                                                },
                                                onblur: move |_| {
                                                    let mut next = sem_texts.read().clone();
                                                    if let Some(v) = parse_decimal_clamped(&next[i], 100.0) {
                                                        next[i] = format_clean_float(v);
                                                        sem_texts.set(next);
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Native SVG Trend Chart (Zero JS, live reactive)
                    div { class: "subcard",
                        div { class: "row-between", style: "margin-bottom: 6px;",
                            span { class: "label", style: "margin: 0;", "Grafik Tren Nilai Rapor Semester 1–5" }
                            span { class: "{trend_badge_cls}", "{trend_label} ({trend_slope:+.2}/sem)" }
                        }
                        svg {
                            view_box: "0 0 500 148",
                            style: "width: 100%; height: 148px;",
                            line { x1: "28", y1: "30", x2: "472", y2: "30", stroke: "#e2e8f0", stroke_width: "1" }
                            line { x1: "28", y1: "76", x2: "472", y2: "76", stroke: "#e2e8f0", stroke_width: "1" }
                            line { x1: "28", y1: "122", x2: "472", y2: "122", stroke: "#cbd5e1", stroke_width: "1" }
                            polygon {
                                fill: "rgba(37, 99, 235, 0.10)",
                                points: "{area_points}",
                            }
                            polyline {
                                fill: "none",
                                stroke: "#2563eb",
                                stroke_width: "3",
                                points: "{line_points}",
                            }
                            for (i, v) in sems.iter().enumerate() {
                                {
                                    let (x, y) = coords[i];
                                    rsx! {
                                        circle { cx: "{x:.1}", cy: "{y:.1}", r: "5.5", fill: "#1d4ed8", stroke: "#ffffff", stroke_width: "2" }
                                        text { x: "{x:.1}", y: "{(y - 11.0):.1}", text_anchor: "middle", font_size: "11.5", font_weight: "700", fill: "#0f172a", "{v:.1}" }
                                        text { x: "{x:.1}", y: "141", text_anchor: "middle", font_size: "11", fill: "#64748b", "Sem {i + 1}" }
                                    }
                                }
                            }
                        }
                    }

                    // Supporting Subject Numeric-Only Cards
                    div { class: "stack-sm",
                        div { class: "row-between",
                            label { class: "label", style: "margin: 0;", "Nilai Rata-rata Mata Pelajaran Utama / Pendukung Prodi" }
                            span { class: "input-hint", "Dipakai untuk mencocokkan 2 mapel pendukung prodi pilihanmu" }
                        }
                        div { class: "grid-4",
                            for idx in 0..sub_names_snapshot.len() {
                                {
                                    let name = sub_names_snapshot[idx].clone();
                                    let val_str = sub_texts_snapshot.get(idx).cloned().unwrap_or_default();
                                    let numeric_val = sub_vals.get(idx).copied().unwrap_or(0.0);
                                    let (tier_cls, tier_lbl) = grade_tier_badge(numeric_val);
                                    rsx! {
                                        div { class: "subject-card",
                                            div { class: "row-between", style: "gap: 6px;",
                                                span { style: "font-size: 12.5px; font-weight: 700; color: #1e293b; line-height: 1.25;", "{name}" }
                                                span { class: "{tier_cls}", style: "font-size: 10px; padding: 2px 7px;", "{tier_lbl}" }
                                            }
                                            input {
                                                class: "grade-input",
                                                style: "min-height: 42px; font-size: 17px;",
                                                r#type: "text",
                                                inputmode: "decimal",
                                                autocomplete: "off",
                                                maxlength: "6",
                                                placeholder: "0–100",
                                                value: "{val_str}",
                                                oninput: move |e| {
                                                    let cleaned = sanitize_decimal_input(&e.value(), 100.0);
                                                    subject_texts.write()[idx] = cleaned;
                                                },
                                                onblur: move |_| {
                                                    let cur = subject_texts.read()[idx].clone();
                                                    if let Some(v) = parse_decimal_clamped(&cur, 100.0) {
                                                        subject_texts.write()[idx] = format_clean_float(v);
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Prestasi
                    div { class: "subcard grid-2",
                        div {
                            label { class: "label", "Prestasi Terbaik (Opsional)" }
                            input {
                                class: "input",
                                placeholder: "Contoh: Juara 2 OSN Matematika",
                                value: "{ach_title}",
                                oninput: move |e| ach_title.set(e.value()),
                            }
                        }
                        div {
                            label { class: "label", "Tingkat Prestasi" }
                            select {
                                class: "select",
                                value: "{ach_level}",
                                onchange: move |e| ach_level.set(e.value()),
                                option { value: "Kabupaten/Kota", "Kabupaten/Kota" }
                                option { value: "Provinsi", "Provinsi" }
                                option { value: "Nasional", "Nasional" }
                                option { value: "Internasional", "Internasional" }
                            }
                        }
                    }

                    div { class: "row-between",
                        button { class: "btn btn-secondary", onclick: move |_| step.set(1), "← Kembali" }
                        button { class: "btn btn-primary", onclick: move |_| step.set(3), "Lanjut: Pilih Target PTN →" }
                    }
                }
            }

            // STEP 3
            if current_step == 3 {
                div { class: "card stack-md",
                    h3 { "Pilih Target PTN & Program Studi (Pilihan 1 & 2)" }
                    p { class: "muted", "Jika memilih 2 prodi, minimal 1 PTN wajib berada di provinsi yang sama dengan sekolah asal ({school_prov})." }
                    div { class: "grid-2",
                        div {
                            label { class: "label", "PILIHAN 1 (Prioritas Utama)" }
                            select {
                                class: "select",
                                value: "{choice1}",
                                onchange: move |e| choice1.set(e.value()),
                                for p in all_prodis.iter() {
                                    option { value: "{p.slug}", "{p.ptn_short_name} — {p.name} ({p.degree.as_str()}) · {p.ptn_province}" }
                                }
                            }
                        }
                        div {
                            label { class: "label", "PILIHAN 2 (Opsional)" }
                            select {
                                class: "select",
                                value: "{choice2}",
                                onchange: move |e| choice2.set(e.value()),
                                option { value: "", "-- Tidak memilih Pilihan 2 --" }
                                for p in all_prodis.iter() {
                                    option { value: "{p.slug}", "{p.ptn_short_name} — {p.name} ({p.degree.as_str()}) · {p.ptn_province}" }
                                }
                            }
                        }
                    }

                    div { class: "row-between",
                        button { class: "btn btn-secondary", onclick: move |_| step.set(2), "← Kembali" }
                        button { class: "btn btn-primary", onclick: move |_| run_calc(), "Hitung Rasionalisasi Sekarang" }
                    }
                }
            }

            // STEP 4: Results
            if current_step == 4 {
                if let Some(res) = result.read().clone() {
                    div { class: "stack-md",
                        div { class: "row-between",
                            button { class: "btn btn-secondary", onclick: move |_| step.set(3), "← Ubah Pilihan / Nilai" }
                            span { class: "badge badge-blue", "Rata-rata Rapor: {res.overall_average:.2} ({res.trend_label})" }
                        }

                        div { class: if res.province_rule_valid { "alert-green" } else { "alert-red" },
                            "{res.province_rule_message}"
                        }

                        div { class: "grid-2",
                            for item in &res.target_results {
                                div { class: "card stack-sm",
                                    div { class: "row-between",
                                        span { class: "badge badge-slate", "Pilihan {item.choice_order}" }
                                        span { class: "{item.chance_category.badge_class()}", "{item.chance_category.label()}" }
                                    }
                                    h3 { "{item.prodi.name} ({item.prodi.degree.as_str()})" }
                                    p { class: "muted", "{item.prodi.ptn_name} · {item.prodi.ptn_province}" }

                                    div { class: "row-between", style: "background: #f8fafc; padding: 14px; border-radius: 12px; border: 1px solid #e2e8f0;",
                                        div {
                                            div { class: "muted", "Skor Rasionalisasi" }
                                            strong { style: "font-size: 28px; color: #1d4ed8;", "{item.computed_score:.1} / 100" }
                                        }
                                        div { style: "text-align: right;",
                                            div { class: "muted", "Sampel Histori" }
                                            strong { "{item.alumni_benchmark.total_sample} data" }
                                        }
                                    }

                                    div { class: "grid-3", style: "text-align: center;",
                                        div { style: "background: #f8fafc; padding: 8px; border-radius: 8px;",
                                            div { style: "font-size: 11px; color: #64748b;", "Rapor (50%)" }
                                            strong { "{item.breakdown.rapor_score:.1}" }
                                        }
                                        div { style: "background: #f8fafc; padding: 8px; border-radius: 8px;",
                                            div { style: "font-size: 11px; color: #64748b;", "Mapel+Prest. (30%)" }
                                            strong { "{item.breakdown.supporting_score:.1}" }
                                        }
                                        div { style: "background: #f8fafc; padding: 8px; border-radius: 8px;",
                                            div { style: "font-size: 11px; color: #64748b;", "Eligible+Skl (20%)" }
                                            strong { "{item.breakdown.school_eligible_score:.1}" }
                                        }
                                    }

                                    div { class: "stack-sm", style: "margin-top: 6px;",
                                        strong { style: "font-size: 12.5px;", "Faktor Penentu:" }
                                        for f in &item.factors {
                                            p { class: "muted", style: "font-size: 12.5px;", "• {f}" }
                                        }
                                    }

                                    if !item.warnings.is_empty() {
                                        div { class: "alert-amber",
                                            for w in &item.warnings {
                                                p { "⚠ {w}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "card stack-md",
                            h3 { "Rekomendasi Alternatif PTN & Prodi yang Cocok" }
                            div { class: "grid-3",
                                for rec in &res.recommendations {
                                    div { style: "padding: 14px; border: 1px solid #e2e8f0; border-radius: 12px;",
                                        div { class: "row-between",
                                            span { class: "muted", style: "font-weight: 700;", "{rec.prodi.ptn_short_name} · {rec.prodi.degree.as_str()}" }
                                            span { class: "{rec.chance_category.badge_class()}", "{rec.chance_category.label()}" }
                                        }
                                        div { style: "font-weight: 700; margin-top: 6px;", "{rec.prodi.name}" }
                                        div { class: "row-between", style: "margin-top: 10px; font-size: 12.5px;",
                                            span { "Skor: " strong { style: "color: #1d4ed8;", "{rec.computed_score:.1}" } }
                                            span { class: "muted", "Keketatan: {rec.prodi.stats_yearly.last().map(|s| s.tightness_ratio).unwrap_or(0.0)}%" }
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
