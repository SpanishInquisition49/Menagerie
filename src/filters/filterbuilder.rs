use rand::Rng;
use std::hash::BuildHasher;

use crate::filters::{error::FilterError, hash::DefaultBuildHasher, traits::FromBuilder};

/// Parameters shared by the filters; [`build`](Self::build) creates one.
#[derive(Debug, Copy, Clone)]
#[must_use]
pub struct FilterBuilder<S = DefaultBuildHasher> {
    pub(crate) max_bytes: usize,
    pub(crate) fpr: f64,
    pub(crate) hasher: S,
}

impl Default for FilterBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl FilterBuilder {
    /// A builder with a 1% false positive rate, 64 MiB of budget and a random seed.
    pub fn new() -> Self {
        Self {
            max_bytes: 64 << 20, // 64 megabytes
            fpr: 0.01,
            hasher: DefaultBuildHasher::new(rand::rng().next_u64()),
        }
    }

    /// Sets the seed of the default hasher.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.hasher = DefaultBuildHasher::new(seed);
        self
    }
}

impl<S> FilterBuilder<S> {
    /// Sets the largest memory a filter may allocate, in bytes.
    pub fn with_max_bytes(mut self, max: usize) -> Self {
        self.max_bytes = max;
        self
    }

    /// Sets the target false positive rate, strictly between 0 and 1.
    pub fn with_false_positive_rate(mut self, fpr: f64) -> Self {
        self.fpr = fpr;
        self
    }
    /// Creates a filter sized for `n` keys.
    ///
    /// # Errors
    ///
    /// [`FilterError`] if `n` is zero, the rate is out of range or the memory budget is exceeded.
    pub fn build<F: FromBuilder<Hasher = S>>(&self, n: usize) -> Result<F, FilterError> {
        F::from_builder(n, self)
    }

    /// Fails if `len` elements of `elem_size` bytes exceed the memory budget.
    pub(crate) fn check_budget(&self, len: usize, elem_size: usize) -> Result<(), FilterError> {
        match len.checked_mul(elem_size) {
            Some(bytes) if bytes <= self.max_bytes => Ok(()),
            _ => Err(FilterError::ExceedsMemoryBudget),
        }
    }

    /// Replaces the hasher.
    pub fn with_hasher<S2: BuildHasher>(self, hasher: S2) -> FilterBuilder<S2> {
        FilterBuilder {
            max_bytes: self.max_bytes,
            fpr: self.fpr,
            hasher,
        }
    }
}
