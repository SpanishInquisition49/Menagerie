#![doc = include_str!("docs/overview.md")]

#[macro_use]
mod macros;

mod error;
mod generic;
mod node;
mod order;
#[cfg(feature = "random-treap")]
pub mod random;
pub mod traits;

pub use error::TreapError;
pub use generic::{IntoIter, Iter, Treap};
pub use order::{MaxHeap, MinHeap, Order};
#[cfg(feature = "random-treap")]
pub use random::RandomTreap;
