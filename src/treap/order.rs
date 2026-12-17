//! Heap orders for the priorities of a treap.
//!
//! An [`Order`] decides which of two priorities stays higher in the tree.
//! The orders are zero-sized types, so choosing one costs no memory and no
//! runtime check: the comparison is fixed at compile time.

#[doc = include_str!("docs/order.md")]
pub trait Order: Copy + Default {
    /// Returns `true` if a node with priority `a` must stay above a node with
    /// priority `b`.
    ///
    /// The comparison must be strict: equal priorities are never above each
    /// other.
    fn is_above<P: Ord>(self, a: &P, b: &P) -> bool;
}

#[doc = include_str!("docs/min_heap.md")]
#[derive(Clone, Copy, Debug, Default)]
pub struct MinHeap;

impl Order for MinHeap {
    fn is_above<P: Ord>(self, a: &P, b: &P) -> bool {
        a < b
    }
}

#[doc = include_str!("docs/max_heap.md")]
#[derive(Clone, Copy, Debug, Default)]
pub struct MaxHeap;

impl Order for MaxHeap {
    fn is_above<P: Ord>(self, a: &P, b: &P) -> bool {
        a > b
    }
}
