//! Estimates shared by the filters.

/// Number of keys that would set `ones` of `m` bits with `k` hashes each.
pub(crate) fn len_estimate(m: usize, k: u32, ones: usize) -> f64 {
    -(m as f64 / f64::from(k)) * (1.0 - ones as f64 / m as f64).ln()
}

/// Probability that `k` probes all land on a set position.
pub(crate) fn fpr_estimate(fill_ratio: f64, k: u32) -> f64 {
    fill_ratio.powi(i32::try_from(k).unwrap_or(i32::MAX))
}
