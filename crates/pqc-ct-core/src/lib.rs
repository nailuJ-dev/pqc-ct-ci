//! Defensive statistical comparison of timing samples for constant-time regression gates.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

const MIN_SAMPLES: usize = 5;
const MAX_SAMPLES: usize = 10_000_000;

/// Input validation errors.
#[derive(Debug, Error, PartialEq)]
pub enum AnalysisError {
    /// Sample count is outside supported bounds.
    #[error("sample count must be between {MIN_SAMPLES} and {MAX_SAMPLES}")]
    Count,
    /// A timing sample was negative or non-finite.
    #[error("samples must be finite and non-negative")]
    InvalidValue,
}

/// Validated timing measurements in a consistent caller-defined unit.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(transparent)]
pub struct Samples(Vec<f64>);

impl Samples {
    /// Creates validated samples.
    pub fn new(values: Vec<f64>) -> Result<Self, AnalysisError> {
        if !(MIN_SAMPLES..=MAX_SAMPLES).contains(&values.len()) { return Err(AnalysisError::Count); }
        if values.iter().any(|value| !value.is_finite() || *value < 0.0) { return Err(AnalysisError::InvalidValue); }
        Ok(Self(values))
    }
    /// Measurements.
    #[must_use]
    pub fn values(&self) -> &[f64] { &self.0 }
}

/// Actionable regression classification.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// No strong evidence under the configured policy thresholds.
    Low,
    /// Evidence warrants manual investigation and controlled reruns.
    Review,
    /// Strong distribution separation detected by at least one policy metric.
    High,
}

/// Statistical evidence produced by the reference analyzer.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AnalysisReport {
    /// Welch t statistic magnitude.
    pub welch_t_abs: f64,
    /// Two-sample Kolmogorov-Smirnov distance.
    pub ks_distance: f64,
    /// Absolute standardized effect size using pooled variance.
    pub effect_size_abs: f64,
    /// Mean of class A.
    pub mean_a: f64,
    /// Mean of class B.
    pub mean_b: f64,
    /// Conservative policy classification.
    pub risk: RiskLevel,
    /// Stable SHA-256 over canonical input samples.
    pub evidence_sha256: String,
}

/// Compares two timing classes. Thresholds are policy defaults, not universal proofs.
#[must_use]
pub fn analyze(a: &Samples, b: &Samples) -> AnalysisReport {
    let (mean_a, var_a) = mean_variance(a.values());
    let (mean_b, var_b) = mean_variance(b.values());
    let denominator = (var_a / a.values().len() as f64 + var_b / b.values().len() as f64).sqrt();
    let welch_t_abs = if denominator > 0.0 { ((mean_a - mean_b) / denominator).abs() } else if mean_a == mean_b { 0.0 } else { f64::MAX };
    let pooled_denominator = (((var_a + var_b) / 2.0).max(f64::EPSILON)).sqrt();
    let effect_size_abs = ((mean_a - mean_b) / pooled_denominator).abs();
    let ks_distance = ks_distance(a.values(), b.values());
    let risk = if welch_t_abs >= 10.0 || effect_size_abs >= 1.0 || ks_distance >= 0.5 {
        RiskLevel::High
    } else if welch_t_abs >= 4.5 || effect_size_abs >= 0.2 || ks_distance >= 0.2 {
        RiskLevel::Review
    } else {
        RiskLevel::Low
    };
    AnalysisReport { welch_t_abs, ks_distance, effect_size_abs, mean_a, mean_b, risk, evidence_sha256: evidence_hash(a, b) }
}

fn mean_variance(values: &[f64]) -> (f64, f64) {
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    let variance = if values.len() > 1 {
        values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (count - 1.0)
    } else { 0.0 };
    (mean, variance)
}

fn ks_distance(a: &[f64], b: &[f64]) -> f64 {
    let mut left = a.to_vec();
    let mut right = b.to_vec();
    left.sort_by(f64::total_cmp);
    right.sort_by(f64::total_cmp);
    let mut i = 0_usize;
    let mut j = 0_usize;
    let mut max_distance = 0.0_f64;
    while i < left.len() || j < right.len() {
        let pivot = match (left.get(i), right.get(j)) {
            (Some(x), Some(y)) => if x <= y { *x } else { *y },
            (Some(x), None) => *x,
            (None, Some(y)) => *y,
            (None, None) => break,
        };
        while i < left.len() && left[i] <= pivot { i += 1; }
        while j < right.len() && right[j] <= pivot { j += 1; }
        let cdf_a = i as f64 / left.len() as f64;
        let cdf_b = j as f64 / right.len() as f64;
        max_distance = max_distance.max((cdf_a - cdf_b).abs());
    }
    max_distance
}

fn evidence_hash(a: &Samples, b: &Samples) -> String {
    let mut hasher = Sha256::new();
    hasher.update((a.values().len() as u64).to_be_bytes());
    for value in a.values() { hasher.update(value.to_bits().to_be_bytes()); }
    hasher.update((b.values().len() as u64).to_be_bytes());
    for value in b.values() { hasher.update(value.to_bits().to_be_bytes()); }
    hex::encode(hasher.finalize())
}
