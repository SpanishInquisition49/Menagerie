/// An error returned by a filter or by its builder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FilterError {
    /// The expected number of keys is zero.
    InvalidKeyEstimation,
    /// The false positive rate is not strictly between 0 and 1.
    InvalidFalsePositiveRate,
    /// The filter would need more memory than allowed.
    ExceedsMemoryBudget,
    /// The filters differ in size, hash count or hasher.
    IncompatibleFilters,
    /// The data does not describe a filter.
    InvalidData,
}

impl std::fmt::Display for FilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FilterError::InvalidKeyEstimation => {
                write!(f, "key estimation must be a positive number")
            }
            FilterError::InvalidFalsePositiveRate => write!(
                f,
                "the false positive rate must be a number between 0 and 1"
            ),
            FilterError::ExceedsMemoryBudget => {
                write!(f, "the filter would exceed the memory budget")
            }
            FilterError::IncompatibleFilters => {
                write!(f, "filters have different size, hash count or seed")
            }
            FilterError::InvalidData => {
                write!(f, "filter data is possibly corrupted")
            }
        }
    }
}

impl std::error::Error for FilterError {}
