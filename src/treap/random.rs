//! Treap with random priorities.

use rand::Rng;

use std::borrow::Borrow;
use std::fmt::{self, Debug};

use super::error::TreapError;
use super::generic::{self, Treap};
use super::node::DebugList;
use super::order::MinHeap;

#[doc = include_str!("docs/random_treap.md")]
#[derive(Clone)]
pub struct RandomTreap<T> {
    treap: Treap<T, u32, MinHeap>,
}

impl<T: Debug> Debug for RandomTreap<T> {
    /// Formats the treap as a set of keys, in increasing order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<T> Default for RandomTreap<T>
where
    T: Ord,
{
    /// An empty treap.
    fn default() -> Self {
        Self {
            treap: Treap::new(),
        }
    }
}

impl<T> From<T> for RandomTreap<T>
where
    T: Ord,
{
    /// A treap holding only `key`; same as [`RandomTreap::new`].
    fn from(key: T) -> Self {
        Self::new(key)
    }
}

impl<T> Extend<T> for RandomTreap<T>
where
    T: Ord,
{
    /// Insert every key of `iter`.
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for key in iter {
            let _ = self.insert(key);
        }
    }
}

impl<T> FromIterator<T> for RandomTreap<T>
where
    T: Ord,
{
    /// Build a treap from the keys of `iter`.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut treap = Self::default();
        treap.extend(iter);
        treap
    }
}

impl<T: Ord> RandomTreap<T> {
    /// Create a treap holding only `key`.
    pub fn new(key: T) -> Self {
        let mut treap = Self::default();
        // An empty treap cannot contain a duplicate, so this cannot fail.
        let _ = treap.insert(key);
        treap
    }

    /// Returns the key equal to `key`, if present.
    pub fn get<Q>(&self, key: &Q) -> Option<&T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.treap.get(key)
    }

    /// Remove all the keys from the treap.
    pub fn clear(&mut self) {
        self.treap.clear();
    }

    /// Returns `true` if `key` is present in the treap.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.treap.contains(key)
    }

    /// Returns `true` if the treap holds no keys.
    pub fn is_empty(&self) -> bool {
        self.treap.is_empty()
    }

    /// The number of keys, in `O(1)`.
    pub fn len(&self) -> usize {
        self.treap.len()
    }

    /// Insert `key` with a fresh random priority.
    ///
    /// # Errors
    ///
    /// [`TreapError::DuplicateKey`] if `key` is already in the treap. The
    /// treap is then left unchanged.
    pub fn insert(&mut self, key: T) -> Result<(), TreapError> {
        self.treap.insert(key, rand::rng().next_u32())
    }

    /// Removes and returns the key equal to `key`, if present.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.treap.remove(key)
    }

    /// Splits at `key`: the keys greater than or equal to it move to the returned treap.
    pub fn split_off<Q>(&mut self, key: &Q) -> Self
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        Self {
            treap: self.treap.split_off(key),
        }
    }

    /// Joins two treaps; every key of `t1` must be smaller than every key of `t2`.
    ///
    /// # Errors
    ///
    /// [`TreapError::UnjoinableTreaps`] if some key of `t1` is not smaller
    /// than some key of `t2`. Both treaps are consumed, so they are then
    /// lost.
    pub fn join(t1: Self, t2: Self) -> Result<Self, TreapError> {
        Ok(Self {
            treap: Treap::join(t1.treap, t2.treap)?,
        })
    }
}

impl<T> RandomTreap<T> {
    /// An iterator over the keys, in increasing order.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            inner: self.treap.iter(),
        }
    }
}

/// Iterator over the keys of a [`RandomTreap`], by reference, in increasing
/// order.
pub struct Iter<'a, T> {
    inner: generic::Iter<'a, T, u32>,
}

impl<T> Clone for Iter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T: Debug> Debug for Iter<'_, T> {
    /// The keys not returned yet, as `Iter([key, ...])`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Iter")
            .field(&DebugList(self.clone()))
            .finish()
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(key, _)| key)
    }
}

/// Iterator over the keys of a [`RandomTreap`], by value, in increasing
/// order.
///
/// Created by the [`IntoIterator`] implementation of [`RandomTreap`], which
/// consumes the treap.
pub struct IntoIter<T> {
    inner: generic::IntoIter<T, u32>,
}

impl<T: Debug> Debug for IntoIter<T> {
    /// The keys not returned yet, as `IntoIter([key, ...])`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keys = self.inner.remaining().map(|(key, _)| key);
        f.debug_tuple("IntoIter").field(&DebugList(keys)).finish()
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(key, _)| key)
    }
}

impl<'a, T> IntoIterator for &'a RandomTreap<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    /// Same as [`RandomTreap::iter`]: enables `for key in &treap`.
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T> IntoIterator for RandomTreap<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    /// Consume the treap and yield its keys in increasing order.
    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            inner: self.treap.into_iter(),
        }
    }
}

impl_membership!([T: Ord] RandomTreap<T>);

impl_clear!([T: Ord] RandomTreap<T>);

impl_inspectable!([T: Ord] RandomTreap<T>);
