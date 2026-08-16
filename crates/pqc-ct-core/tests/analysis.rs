#![allow(clippy::unwrap_used)]

use pqc_ct_core::{analyze, RiskLevel, Samples};

#[test]
fn identical_distributions_are_low_risk() {
    let left = Samples::new(vec![100.0, 101.0, 99.0, 100.0, 100.0]).unwrap();
    let right = Samples::new(vec![100.0, 101.0, 99.0, 100.0, 100.0]).unwrap();
    assert_eq!(analyze(&left, &right).risk, RiskLevel::Low);
}

#[test]
fn clearly_separated_distributions_are_high_risk() {
    let left = Samples::new(vec![100.0, 101.0, 99.0, 100.0, 102.0]).unwrap();
    let right = Samples::new(vec![150.0, 151.0, 149.0, 152.0, 150.0]).unwrap();
    assert_eq!(analyze(&left, &right).risk, RiskLevel::High);
}

#[test]
fn non_finite_measurement_is_rejected() {
    assert!(Samples::new(vec![1.0, f64::NAN]).is_err());
}

#[test]
fn zero_variance_separation_stays_json_serializable() {
    let left = Samples::new(vec![100.0, 100.0]).unwrap();
    let right = Samples::new(vec![200.0, 200.0]).unwrap();
    let report = analyze(&left, &right);
    assert!(report.welch_t_abs.is_finite());
    assert!(serde_json::to_string(&report).is_ok());
}
