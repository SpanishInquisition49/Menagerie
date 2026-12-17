#![doc = include_str!("docs/crate.md")]
#![warn(missing_debug_implementations, missing_docs)]

#[cfg(feature = "bloom")]
pub mod filters;
#[cfg(feature = "treap")]
pub mod treap;

#[cfg(feature = "random-treap")]
pub use treap::RandomTreap;
#[cfg(feature = "treap")]
pub use treap::Treap;

// Compile and run the examples of the README as doctests.
#[doc = include_str!("../README.md")]
#[cfg(all(doctest, feature = "random-treap"))]
#[derive(Debug)]
#[allow(missing_docs)]
pub struct ReadmeDoctests;
