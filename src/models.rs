use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accreditation {
    A,
    B,
    C,
    Lainnya,
}

impl Accreditation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Accreditation::A => "A",
            Accreditation::B => "B",
            Accreditation::C => "C",
            Accreditation::Lainnya => "Lainnya",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "A" => Accreditation::A,
            "B" => Accreditation::B,
            "C" => Accreditation::C,
            _ => Accreditation::Lainnya,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchoolType {
    SMA,
    SMK,
    MA,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurriculumType {
    Merdeka,
    K13Ipa,
    K13Ips,
    K13Bhs,
    Smk,
}

impl CurriculumType {
    pub fn label(&self) -> &'static str {
        match self {
            CurriculumType::Merdeka => "Kurikulum Merdeka",
            CurriculumType::K13Ipa => "Kurikulum 2013 (IPA)",
            CurriculumType::K13Ips => "Kurikulum 2013 (IPS)",
            CurriculumType::K13Bhs => "Kurikulum 2013 (Bahasa)",
            CurriculumType::Smk => "SMK / MAK",
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            CurriculumType::Merdeka => "Merdeka",
            CurriculumType::K13Ipa => "K13_IPA",
            CurriculumType::K13Ips => "K13_IPS",
            CurriculumType::K13Bhs => "K13_BHS",
            CurriculumType::Smk => "SMK",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s {
            "K13_IPA" => CurriculumType::K13Ipa,
            "K13_IPS" => CurriculumType::K13Ips,
            "K13_BHS" => CurriculumType::K13Bhs,
            "SMK" => CurriculumType::Smk,
            _ => CurriculumType::Merdeka,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PtnCategory {
    Akademik,
    Vokasi,
    PTKIN,
}

impl PtnCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            PtnCategory::Akademik => "Akademik",
            PtnCategory::Vokasi => "Vokasi",
            PtnCategory::PTKIN => "PTKIN",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DegreeLevel {
    S1,
    D4,
    D3,
}

impl DegreeLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            DegreeLevel::S1 => "S1",
            DegreeLevel::D4 => "D4",
            DegreeLevel::D3 => "D3",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationStatus {
    Verified,
    Pending,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChanceCategory {
    SangatRasional,
    RasionalKompetitif,
    CukupKetat,
    RisikoTinggi,
}

impl ChanceCategory {
    pub fn label(&self) -> &'static str {
        match self {
            ChanceCategory::SangatRasional => "Sangat Rasional",
            ChanceCategory::RasionalKompetitif => "Rasional / Kompetitif",
            ChanceCategory::CukupKetat => "Cukup Ketat",
            ChanceCategory::RisikoTinggi => "Risiko Tinggi",
        }
    }

    pub fn badge_class(&self) -> &'static str {
        match self {
            ChanceCategory::SangatRasional => "badge badge-green",
            ChanceCategory::RasionalKompetitif => "badge badge-blue",
            ChanceCategory::CukupKetat => "badge badge-amber",
            ChanceCategory::RisikoTinggi => "badge badge-red",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchoolRecord {
    pub npsn: String,
    pub name: String,
    pub school_type: SchoolType,
    pub accreditation: Accreditation,
    pub province: String,
    pub city: String,
    pub uses_erapor_default: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PtnRecord {
    pub code: String,
    pub pddikti_code: String,
    pub slug: String,
    pub name: String,
    pub short_name: String,
    pub category: PtnCategory,
    pub province: String,
    pub accreditation: String,
    pub official_url: String,
    pub snpmb_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportingSubjectMap {
    pub curriculum: CurriculumType,
    pub subjects: Vec<String>,
    pub regulation_ref: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YearlyProdiStat {
    pub year: u16,
    pub capacity: u32,
    pub applicants_prev_year: u32,
    pub tightness_ratio: f64,
    pub source_url: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProdiRecord {
    pub snpmb_code: String,
    pub slug: String,
    pub ptn_code: String,
    pub ptn_name: String,
    pub ptn_short_name: String,
    pub ptn_category: PtnCategory,
    pub ptn_province: String,
    pub name: String,
    pub degree: DegreeLevel,
    pub field_group: String,
    pub accreditation: String,
    pub accreditation_body: String,
    pub requires_portfolio: bool,
    pub supporting_subjects: Vec<SupportingSubjectMap>,
    pub stats_yearly: Vec<YearlyProdiStat>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlumniHistoryRecord {
    pub id: String,
    pub school_npsn: String,
    pub school_name: String,
    pub school_province: String,
    pub school_accreditation: Accreditation,
    pub prodi_slug: String,
    pub prodi_name: String,
    pub ptn_short_name: String,
    pub year: u16,
    pub choice_order: u8,
    pub avg_rapor: f64,
    pub avg_supporting_subjects: f64,
    pub eligible_rank: u32,
    pub total_eligible: u32,
    pub achievement_score: f64,
    pub is_accepted: bool,
    pub verification_status: VerificationStatus,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubjectScoreInput {
    pub name: String,
    pub semesters: [f64; 5],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AchievementInput {
    pub title: String,
    pub level: String,    // Kabupaten/Kota, Provinsi, Nasional, Internasional
    pub category: String, // Akademik, Non-Akademik
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScoringWeights {
    pub rapor_weight: f64,
    pub supporting_weight: f64,
    pub school_weight: f64,
}

impl Default for ScoringWeights {
    fn default() -> Self {
        Self {
            rapor_weight: 0.50,
            supporting_weight: 0.30,
            school_weight: 0.20,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RationalizationInput {
    pub student_label: String,
    pub school_npsn: String,
    pub school_name: String,
    pub school_accreditation: Accreditation,
    pub school_province: String,
    pub total_students: u32,
    pub student_rank: u32,
    pub uses_erapor: bool,
    pub curriculum: CurriculumType,
    pub tka_complete: bool,
    pub has_portfolio: bool,
    pub semester_averages: [f64; 5],
    pub subjects: Vec<SubjectScoreInput>,
    pub achievements: Vec<AchievementInput>,
    pub target_prodi_slugs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EligibleSummary {
    pub is_eligible: bool,
    pub quota_percent: u32,
    pub quota_count: u32,
    pub student_rank: u32,
    pub percentile_in_eligible: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlumniBenchmarkSummary {
    pub sample_source: String, // same_school, peer_schools, national_tightness
    pub total_sample: usize,
    pub accepted_count: usize,
    pub median_accepted_rapor: Option<f64>,
    pub q1_accepted_rapor: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreBreakdown {
    pub rapor_score: f64,
    pub supporting_score: f64,
    pub school_eligible_score: f64,
    pub calibration_adjustment: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProdiRationalizationResult {
    pub prodi: ProdiRecord,
    pub choice_order: u8,
    pub computed_score: f64,
    pub breakdown: ScoreBreakdown,
    pub required_subjects: Vec<String>,
    pub supporting_avg: f64,
    pub chance_category: ChanceCategory,
    pub alumni_benchmark: AlumniBenchmarkSummary,
    pub factors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RationalizationResponse {
    pub eligible_summary: EligibleSummary,
    pub overall_average: f64,
    pub semester_averages: [f64; 5],
    pub trend_slope: f64,
    pub trend_label: String,
    pub province_rule_valid: bool,
    pub province_rule_message: String,
    pub target_results: Vec<ProdiRationalizationResult>,
    pub recommendations: Vec<ProdiRationalizationResult>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentCompareRow {
    pub student_label: String,
    pub school_npsn: String,
    pub student_rank: u32,
    pub avg_rapor: f64,
    pub supporting_score: f64,
    pub target_prodi_slug: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentEvalResult {
    pub student_label: String,
    pub student_rank: u32,
    pub percentile_in_eligible: f64,
    pub overall_average: f64,
    pub target_prodi_name: String,
    pub computed_score: f64,
    pub chance_category: ChanceCategory,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConflictAlert {
    pub prodi_label: String,
    pub message: String,
}
