//! Traits shared by the treaps.

use std::borrow::Borrow;

/// Collections that answer membership queries.
pub trait Membership<T> {
    /// Returns `true` if `key` is present.
    fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized;
}

/// Collections that can be emptied.
pub trait Clear {
    /// Removes every key.
    fn clear(&mut self);
}

/// Collections that know their size.
pub trait Inspectable {
    /// The number of keys.
    fn len(&self) -> usize;
    /// Returns `true` if there are no keys.
    fn is_empty(&self) -> bool;
}
