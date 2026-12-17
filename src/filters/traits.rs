use std::{borrow::Borrow, hash::Hash};

#[cfg(feature = "spectral")]
use num_traits::{PrimInt, Unsigned};
use sealed::sealed;

use crate::filters::{error::FilterError, filterbuilder::FilterBuilder};

/// Filters that accept keys.
pub trait Insert<T> {
    /// Inserts `key`.
    fn insert<Q>(&mut self, key: &Q)
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized;

    /// Inserts a key given its hash.
    fn insert_hash(&mut self, hash: u64);
}

/// Filters that answer membership queries.
pub trait Membership<T> {
    /// Returns `false` if `key` is certainly absent.
    fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized;

    /// Like `contains`, given the hash of the key.
    fn contains_hash(&self, hash: u64) -> bool;
}

#[cfg(feature = "spectral")]
/// Filters that estimate how many times a key was inserted.
pub trait Countable<T> {
    /// The type of the counts.
    type Count: PrimInt + Unsigned;
    /// An estimate of how many times `key` was inserted.
    fn count<Q>(&self, key: &Q) -> Self::Count
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized;

    /// Like `count`, given the hash of the key.
    fn count_hash(&self, hash: u64) -> Self::Count;
}

#[cfg(feature = "spectral")]
/// Filters that can remove keys.
pub trait Removable<T>: Countable<T> {
    /// Removes one occurrence of `key`; `false` if it is absent.
    fn remove<Q>(&mut self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized;

    /// Like `remove`, given the hash of the key.
    fn remove_hash(&mut self, hash: u64) -> bool;
}

/// Filters that can be emptied.
pub trait Clear {
    /// Removes every key.
    fn clear(&mut self);
}

/// Set operations between filters built with the same parameters.
pub trait SetOps: Sized {
    /// Returns `true` if the two filters can be combined.
    fn is_compatible(&self, other: &Self) -> bool;
    /// Adds to `self` the keys of `other`.
    fn union_with(&mut self, other: &Self) -> Result<(), FilterError>;
    /// Keeps in `self` what is also in `other`.
    fn intersect_with(&mut self, other: &Self) -> Result<(), FilterError>;

    /// Like `union_with`, consuming and returning `self`.
    fn union(mut self, other: &Self) -> Result<Self, FilterError> {
        self.union_with(other)?;
        Ok(self)
    }

    /// Like `intersect_with`, consuming and returning `self`.
    fn intersection(mut self, other: &Self) -> Result<Self, FilterError> {
        self.intersect_with(other)?;
        Ok(self)
    }
}

/// Size and statistics of a filter.
pub trait Inspectable {
    /// Returns `true` if no key has been inserted.
    fn is_empty(&self) -> bool;
    /// The size of the filter in bits.
    fn num_bits(&self) -> usize;
    /// The number of positions used for each key.
    fn num_hashes(&self) -> u32;
    /// The fraction of the filter in use, from 0 to 1.
    fn fill_ratio(&self) -> f64;
    /// An estimate of the number of distinct keys.
    fn estimated_len(&self) -> f64;
    /// An estimate of the current false positive rate.
    fn estimated_fpr(&self) -> f64;
}

/// A filter that can be constructed by a [`FilterBuilder`].
#[sealed(pub(crate))]
pub trait FromBuilder: Sized {
    /// The hasher of the filter.
    type Hasher;
    /// Creates a filter for `n` keys; use [`FilterBuilder::build`].
    fn from_builder(n: usize, builder: &FilterBuilder<Self::Hasher>) -> Result<Self, FilterError>;
}
