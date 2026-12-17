#![doc = include_str!("docs/overview.md")]

#[macro_use]
mod macros;

mod error;
mod generic;
mod node;
mod order;
pub mod random;
pub mod traits;

pub use error::TreapError;
pub use generic::{IntoIter, Iter, Treap};
pub use order::{MaxHeap, MinHeap, Order};
pub use random::RandomTreap;
