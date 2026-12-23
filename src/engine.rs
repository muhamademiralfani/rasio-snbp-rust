use std::collections::{HashMap, HashSet};

use crate::models::{
    Accreditation, AchievementInput, AlumniBenchmarkSummary, AlumniHistoryRecord, ChanceCategory,
    ConflictAlert, CurriculumType, EligibleSummary, ProdiRationalizationResult, ProdiRecord,
    RationalizationInput, RationalizationResponse, ScoreBreakdown, ScoringWeights,
    StudentCompareRow, StudentEvalResult, SubjectScoreInput, VerificationStatus,
};

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn calculate_eligible_quota(
    accreditation: Accreditation,
    total_students: u32,
    uses_erapor: bool,
    student_rank: u32,
) -> EligibleSummary {
    let base: u32 = match accreditation {
        Accreditation::A => 40,
        Accreditation::B => 30,
        Accreditation::C | Accreditation::Lainnya => 20,
    };
    let quota_percent = base + if uses_erapor { 5 } else { 0 };
    let quota_count = (((quota_percent as f64 / 100.0) * total_students as f64).ceil() as u32).max(1);
    let is_eligible = student_rank <= quota_count;
    let percentile_in_eligible = if is_eligible {
        round1((student_rank as f64 / quota_count as f64) * 100.0)
    } else {
        100.0
    };

    EligibleSummary {
        is_eligible,
        quota_percent,
        quota_count,
        student_rank,
        percentile_in_eligible,
    }
}

pub fn compute_trend(semesters: [f64; 5]) -> (f64, String, f64) {
    let mean_x = 3.0;
    let mean_y = semesters.iter().sum::<f64>() / 5.0;
    let mut num = 0.0;
    let mut den = 0.0;
    for (i, val) in semesters.iter().enumerate() {
        let x = (i + 1) as f64;
        num += (x - mean_x) * (val - mean_y);
        den += (x - mean_x) * (x - mean_x);
    }
    let slope = round2(num / den);
    let label = if slope >= 0.35 {
        "Meningkat"
    } else if slope <= -0.35 {
        "Menurun"
    } else {
        "Stabil"
    };
    (slope, label.to_string(), round2(mean_y))
}

fn achievement_bonus(achievements: &[AchievementInput]) -> f64 {
    let total: f64 = achievements
        .iter()
        .take(3)
        .map(|a| match a.level.as_str() {
            "Internasional" => 10.0,
            "Nasional" => 7.0,
            "Provinsi" => 4.0,
            "Kabupaten/Kota" => 2.0,
            _ => 0.0,
        })
        .sum();
    total.min(12.0)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (sorted.len() - 1) as f64 * p;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        return sorted[lo];
    }
    round2(sorted[lo] + (sorted[hi] - sorted[lo]) * (idx - lo as f64))
}

fn supporting_subject_avg(
    prodi: &ProdiRecord,
    curriculum: CurriculumType,
    subjects: &[SubjectScoreInput],
    fallback_avg: f64,
) -> (Vec<String>, f64) {
    let required: Vec<String> = prodi
        .supporting_subjects
        .iter()
        .find(|s| s.curriculum == curriculum)
        .or_else(|| prodi.supporting_subjects.first())
        .map(|s| s.subjects.clone())
        .unwrap_or_default();

    if required.is_empty() || subjects.is_empty() {
        return (required, fallback_avg);
    }

    let mut matched = Vec::new();
    for req in &required {
        let req_l = req.to_lowercase();
        if let Some(found) = subjects.iter().find(|s| {
            let sl = s.name.to_lowercase();
            sl == req_l || sl.contains(&req_l) || req_l.contains(&sl)
        }) {
            let avg = found.semesters.iter().sum::<f64>() / 5.0;
            matched.push(avg);
        }
    }

    if matched.is_empty() {
        (required, fallback_avg)
    } else {
        let avg = round2(matched.iter().sum::<f64>() / matched.len() as f64);
        (required, avg)
    }
}

fn build_alumni_benchmark(
    prodi: &ProdiRecord,
    school_npsn: &str,
    school_acc: Accreditation,
    school_prov: &str,
    all_alumni: &[AlumniHistoryRecord],
) -> AlumniBenchmarkSummary {
    let prodi_alumni: Vec<&AlumniHistoryRecord> = all_alumni
        .iter()
        .filter(|a| {
            a.verification_status == VerificationStatus::Verified && a.prodi_slug == prodi.slug
        })
        .collect();

    let same_school: Vec<&AlumniHistoryRecord> = prodi_alumni
        .iter()
        .copied()
        .filter(|a| a.school_npsn == school_npsn)
        .collect();

    let peer_schools: Vec<&AlumniHistoryRecord> = prodi_alumni
        .iter()
        .copied()
        .filter(|a| {
            a.school_accreditation == school_acc
                && a.school_province.eq_ignore_ascii_case(school_prov)
        })
        .collect();

    let (selected, sample_source) = if same_school.len() >= 3 {
        (same_school, "same_school".to_string())
    } else if !peer_schools.is_empty() {
        (peer_schools, "peer_schools".to_string())
    } else if !prodi_alumni.is_empty() {
        (prodi_alumni, "peer_schools".to_string())
    } else {
        (Vec::new(), "national_tightness".to_string())
    };

    let mut accepted: Vec<f64> = selected
        .iter()
        .filter(|a| a.is_accepted)
        .map(|a| a.avg_rapor)
        .collect();
    accepted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    AlumniBenchmarkSummary {
        sample_source,
        total_sample: selected.len(),
        accepted_count: accepted.len(),
        median_accepted_rapor: if accepted.is_empty() {
            None
        } else {
            Some(percentile(&accepted, 0.5))
        },
        q1_accepted_rapor: if accepted.is_empty() {
            None
        } else {
            Some(percentile(&accepted, 0.25))
        },
    }
}

pub fn evaluate_prodi_fit(
    input: &RationalizationInput,
    prodi: &ProdiRecord,
    choice_order: u8,
    all_alumni: &[AlumniHistoryRecord],
    weights: ScoringWeights,
) -> ProdiRationalizationResult {
    let eligible = calculate_eligible_quota(
        input.school_accreditation,
        input.total_students,
        input.uses_erapor,
        input.student_rank,
    );
    let (_slope, trend_label, overall_avg) = compute_trend(input.semester_averages);
    let (required_subjects, supporting_avg) = supporting_subject_avg(
        prodi,
        input.curriculum,
        &input.subjects,
        overall_avg,
    );
    let ach_bonus = achievement_bonus(&input.achievements);
    let trend_bonus = match trend_label.as_str() {
        "Meningkat" => 2.5,
        "Menurun" => -2.0,
        _ => 0.5,
    };

    let rapor_score = (overall_avg + trend_bonus).clamp(0.0, 100.0);
    let supporting_score = (supporting_avg + ach_bonus * 0.6).clamp(0.0, 100.0);

    let acc_base = match input.school_accreditation {
        Accreditation::A => 92.0,
        Accreditation::B => 84.0,
        _ => 76.0,
    };
    let rank_factor = if eligible.is_eligible {
        (100.0 - eligible.percentile_in_eligible * 0.45).max(0.0)
    } else {
        45.0
    };
    let same_school_ptn = all_alumni
        .iter()
        .filter(|a| {
            a.verification_status == VerificationStatus::Verified
                && a.school_npsn == input.school_npsn
                && a.ptn_short_name == prodi.ptn_short_name
                && a.is_accepted
        })
        .count();
    let track_bonus = ((same_school_ptn * 2) as f64).min(8.0);
    let school_eligible_score = (acc_base * 0.45 + rank_factor * 0.55 + track_bonus).min(100.0);

    let raw_score = rapor_score * weights.rapor_weight
        + supporting_score * weights.supporting_weight
        + school_eligible_score * weights.school_weight;

    let tightness = prodi
        .stats_yearly
        .last()
        .map(|s| s.tightness_ratio)
        .unwrap_or(10.0);
    let benchmark = build_alumni_benchmark(
        prodi,
        &input.school_npsn,
        input.school_accreditation,
        &input.school_province,
        all_alumni,
    );

    let mut calibration = 0.0;
    let mut factors = Vec::new();
    let mut warnings = Vec::new();

    if tightness <= 2.0 {
        calibration -= 11.0;
        factors.push(format!(
            "Keketatan prodi sangat tinggi ({tightness}% — 1 kursi diperebutkan ~{} pendaftar).",
            (100.0 / tightness).round() as u32
        ));
    } else if tightness <= 5.0 {
        calibration -= 6.5;
        factors.push(format!("Keketatan prodi tergolong sangat ketat ({tightness}%)."));
    } else if tightness <= 12.0 {
        calibration -= 2.0;
        factors.push(format!("Keketatan prodi berada di level sedang ({tightness}%)."));
    } else {
        calibration += 3.5;
        factors.push(format!(
            "Keketatan prodi relatif longgar ({tightness}%), peluang lebih terbuka."
        ));
    }

    if let Some(median) = benchmark.median_accepted_rapor {
        let diff = round2(overall_avg - median);
        let src_label = if benchmark.sample_source == "same_school" {
            format!("alumni sekolahmu ({} diterima)", benchmark.accepted_count)
        } else {
            format!("histori sekolah setara ({} diterima)", benchmark.accepted_count)
        };
        if diff >= 0.8 {
            calibration += 5.0;
            factors.push(format!(
                "Rata-rata rapormu ({overall_avg}) unggul +{diff} poin di atas median {src_label} ({median})."
            ));
        } else if diff >= -0.8 {
            calibration += 1.5;
            factors.push(format!(
                "Rata-rata rapormu ({overall_avg}) sejajar dengan rentang aman {src_label} (median {median})."
            ));
        } else {
            calibration -= (diff.abs() * 2.2).min(10.0);
            factors.push(format!(
                "Rata-rata rapormu ({overall_avg}) masih {:.2} poin di bawah median {src_label} ({median}).",
                diff.abs()
            ));
        }
    } else {
        factors.push(format!(
            "Belum ada sampel histori alumni untuk prodi ini; kalibrasi memakai rasio keketatan nasional SNPMB ({tightness}%)."
        ));
    }

    if !required_subjects.is_empty() {
        let diff = round2(supporting_avg - overall_avg);
        let req_str = required_subjects.join(", ");
        if diff >= 1.0 {
            factors.push(format!(
                "Mapel pendukung ({req_str}) kuat di angka {supporting_avg} (+{diff} di atas rata-rata rapor)."
            ));
        } else if diff <= -1.5 {
            factors.push(format!(
                "Mapel pendukung ({req_str}) di angka {supporting_avg}, di bawah rata-rata rapor umum."
            ));
        } else {
            factors.push(format!(
                "Mapel pendukung ({req_str}) stabil di angka {supporting_avg}."
            ));
        }
    }

    if choice_order == 2 && tightness <= 5.0 {
        calibration -= 3.0;
        warnings.push(
            "Prodi sangat ketat sebaiknya ditempatkan di Pilihan 1, karena banyak PTN memprioritaskan Pilihan 1.".into()
        );
    }
    if !eligible.is_eligible {
        warnings.push(format!(
            "Peringkatmu (#{}) berada di luar estimasi kuota eligible sekolah ({} siswa / {}%).",
            input.student_rank, eligible.quota_count, eligible.quota_percent
        ));
    }
    if !input.tka_complete {
        warnings.push(
            "Syarat SNBP 2027: Nilai lengkap TKA Kemendikdasmen wajib dimiliki untuk mendaftar.".into()
        );
    }
    if prodi.requires_portfolio && !input.has_portfolio {
        warnings.push(
            "Prodi ini mewajibkan unggahan Portofolio (Seni/Olahraga) saat pendaftaran SNBP.".into()
        );
    }

    let computed_score = round1((raw_score + calibration).clamp(15.0, 99.0));
    let chance_category = if !eligible.is_eligible {
        ChanceCategory::RisikoTinggi
    } else if computed_score >= 86.0 {
        ChanceCategory::SangatRasional
    } else if computed_score >= 79.0 {
        ChanceCategory::RasionalKompetitif
    } else if computed_score >= 72.0 {
        ChanceCategory::CukupKetat
    } else {
        ChanceCategory::RisikoTinggi
    };

    ProdiRationalizationResult {
        prodi: prodi.clone(),
        choice_order,
        computed_score,
        breakdown: ScoreBreakdown {
            rapor_score: round1(rapor_score),
            supporting_score: round1(supporting_score),
            school_eligible_score: round1(school_eligible_score),
            calibration_adjustment: round1(calibration),
        },
        required_subjects,
        supporting_avg,
        chance_category,
        alumni_benchmark: benchmark,
        factors,
        warnings,
    }
}

pub fn run_full_rationalization(
    input: &RationalizationInput,
    all_prodis: &[ProdiRecord],
    all_alumni: &[AlumniHistoryRecord],
    weights: ScoringWeights,
) -> RationalizationResponse {
    let eligible_summary = calculate_eligible_quota(
        input.school_accreditation,
        input.total_students,
        input.uses_erapor,
        input.student_rank,
    );
    let (trend_slope, trend_label, overall_average) = compute_trend(input.semester_averages);

    let selected_prodis: Vec<&ProdiRecord> = input
        .target_prodi_slugs
        .iter()
        .filter_map(|slug| all_prodis.iter().find(|p| p.slug == *slug))
        .collect();

    let (province_rule_valid, province_rule_message) = if selected_prodis.len() >= 2 {
        let same_prov = selected_prodis
            .iter()
            .any(|p| p.ptn_province.eq_ignore_ascii_case(&input.school_province));
        if same_prov {
            (
                true,
                format!(
                    "Aturan provinsi SNBP terpenuhi (minimal 1 PTN berada di {}).",
                    input.school_province
                ),
            )
        } else {
            (
                false,
                format!(
                    "Perhatian: Jika memilih 2 prodi di SNBP, minimal salah satu PTN wajib berada di provinsi sekolah asal ({}).",
                    input.school_province
                ),
            )
        }
    } else {
        (true, "Aturan provinsi SNBP terpenuhi.".to_string())
    };

    let target_results: Vec<ProdiRationalizationResult> = selected_prodis
        .iter()
        .enumerate()
        .map(|(i, p)| evaluate_prodi_fit(input, p, (i + 1) as u8, all_alumni, weights))
        .collect();

    let target_fields: HashSet<String> = selected_prodis
        .iter()
        .map(|p| p.field_group.clone())
        .collect();
    let target_slugs: HashSet<String> = selected_prodis
        .iter()
        .map(|p| p.slug.clone())
        .collect();

    let mut recs: Vec<ProdiRationalizationResult> = all_prodis
        .iter()
        .filter(|p| !target_slugs.contains(&p.slug))
        .map(|p| evaluate_prodi_fit(input, p, 1, all_alumni, weights))
        .collect();

    recs.sort_by(|a, b| {
        let a_same = target_fields.contains(&a.prodi.field_group);
        let b_same = target_fields.contains(&b.prodi.field_group);
        b_same.cmp(&a_same).then_with(|| {
            b.computed_score
                .partial_cmp(&a.computed_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    recs.truncate(6);

    RationalizationResponse {
        eligible_summary,
        overall_average,
        semester_averages: input.semester_averages,
        trend_slope,
        trend_label,
        province_rule_valid,
        province_rule_message,
        target_results,
        recommendations: recs,
    }
}

pub fn compare_students(
    rows: &[StudentCompareRow],
    all_prodis: &[ProdiRecord],
    all_alumni: &[AlumniHistoryRecord],
    weights: ScoringWeights,
) -> (Vec<StudentEvalResult>, Vec<ConflictAlert>) {
    let mut evals = Vec::new();
    let mut conflict_map: HashMap<String, Vec<String>> = HashMap::new();

    for row in rows {
        let Some(prodi) = all_prodis.iter().find(|p| p.slug == row.target_prodi_slug) else {
            continue;
        };
        let input = RationalizationInput {
            student_label: row.student_label.clone(),
            school_npsn: row.school_npsn.clone(),
            school_name: "Sekolah Simulasi".into(),
            school_accreditation: Accreditation::A,
            school_province: "Jawa Barat".into(),
            total_students: 320,
            student_rank: row.student_rank,
            uses_erapor: true,
            curriculum: CurriculumType::Merdeka,
            tka_complete: true,
            has_portfolio: false,
            semester_averages: [
                row.avg_rapor - 0.6,
                row.avg_rapor - 0.3,
                row.avg_rapor,
                row.avg_rapor + 0.3,
                row.avg_rapor + 0.6,
            ],
            subjects: vec![
                SubjectScoreInput {
                    name: "Matematika Tingkat Lanjut".into(),
                    semesters: [row.supporting_score; 5],
                },
                SubjectScoreInput {
                    name: "Biologi".into(),
                    semesters: [row.supporting_score; 5],
                },
                SubjectScoreInput {
                    name: "Ekonomi".into(),
                    semesters: [row.supporting_score; 5],
                },
            ],
            achievements: vec![],
            target_prodi_slugs: vec![row.target_prodi_slug.clone()],
        };
        let eligible = calculate_eligible_quota(Accreditation::A, 320, true, row.student_rank);
        let fit = evaluate_prodi_fit(&input, prodi, 1, all_alumni, weights);

        let key = format!("{}::{}", row.school_npsn, row.target_prodi_slug);
        conflict_map
            .entry(key)
            .or_default()
            .push(row.student_label.clone());

        evals.push(StudentEvalResult {
            student_label: row.student_label.clone(),
            student_rank: row.student_rank,
            percentile_in_eligible: eligible.percentile_in_eligible,
            overall_average: row.avg_rapor,
            target_prodi_name: format!("{} — {}", prodi.ptn_short_name, prodi.name),
            computed_score: fit.computed_score,
            chance_category: fit.chance_category,
        });
    }

    evals.sort_by(|a, b| {
        b.computed_score
            .partial_cmp(&a.computed_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut conflicts = Vec::new();
    for (key, names) in conflict_map {
        if names.len() > 1 {
            let slug = key.split("::").nth(1).unwrap_or("");
            let label = all_prodis
                .iter()
                .find(|p| p.slug == slug)
                .map(|p| format!("{} — {}", p.ptn_short_name, p.name))
                .unwrap_or_else(|| slug.to_string());
            conflicts.push(ConflictAlert {
                prodi_label: label.clone(),
                message: format!(
                    "Terdeteksi {} siswa dari sekolah yang sama memilih {} ({}). Pertimbangkan distribusi pilihan untuk menghindari persaingan internal.",
                    names.len(),
                    label,
                    names.join(", ")
                ),
            });
        }
    }

    (evals, conflicts)
}
