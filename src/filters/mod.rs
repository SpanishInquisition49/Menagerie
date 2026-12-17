#![doc = include_str!("docs/overview.md")]

#[macro_use]
mod macros;

/// Bloom filter that threads can share.
pub mod atomic;
/// Cache-friendly blocked Bloom filter.
pub mod blocked;
/// Classic Bloom filter.
pub mod bloom;
/// Errors of the filters.
pub mod error;
/// Construction of the filters.
pub mod filterbuilder;
mod hash;
mod indexer;
/// Counting filter that supports removal.
#[cfg(feature = "spectral")]
pub mod spectral;
mod stats;
/// Traits shared by the filters.
pub mod traits;

pub use hash::DefaultBuildHasher;
