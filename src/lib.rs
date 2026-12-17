#![doc = include_str!("docs/crate.md")]
#![warn(missing_debug_implementations, missing_docs)]

pub mod treap;

pub use treap::{RandomTreap, Treap};

// Compile and run the examples of the README as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
#[derive(Debug)]
#[allow(missing_docs)]
pub struct ReadmeDoctests;

pub mod filters;
