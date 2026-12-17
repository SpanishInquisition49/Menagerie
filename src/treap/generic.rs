//! Generic treap: the caller chooses the key, the priority and the heap order.

use std::borrow::Borrow;
use std::fmt::{self, Debug};

use super::error::TreapError;
use super::node::{self, Link, TreapNode};
use super::order::{MinHeap, Order};

#[doc = include_str!("docs/treap.md")]
#[derive(Clone)]
pub struct Treap<T, P, O = MinHeap> {
    root: Link<T, P>,
    order: O,
}

impl<T: Debug, P: Debug, O> Debug for Treap<T, P, O> {
    /// Formats the treap as a map from keys to priorities, in key order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<T, P, O> Default for Treap<T, P, O>
where
    T: Ord,
    P: Ord,
    O: Order,
{
    /// An empty treap with the default order.
    fn default() -> Self {
        Self::with_order(O::default())
    }
}

impl<T, P, O> Treap<T, P, O>
where
    T: Ord,
    P: Ord,
    O: Order,
{
    /// Create an empty treap with the default order.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty treap with the given order.
    pub fn with_order(order: O) -> Self {
        Self { root: None, order }
    }

    /// Remove all the keys from the treap.
    pub fn clear(&mut self) {
        drop(node::IntoIter::new(self.root.take()));
    }

    /// Returns `true` if the `key` is present in the treap.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Returns `true` if the treap holds no keys.
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Returns the number of keys stored in the treap in O(1) time.
    pub fn len(&self) -> usize {
        node::size(&self.root)
    }

    /// Returns the key equal to `key`, if present.
    pub fn get<Q>(&self, key: &Q) -> Option<&T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.root.as_ref()?.get(key)
    }

    /// Insert `key` with the given `priority`.
    ///
    /// # Errors
    ///
    /// [`TreapError::DuplicateKey`] if `key` is already in the treap, even
    /// with a different priority. The treap is then left unchanged.
    pub fn insert(&mut self, key: T, priority: P) -> Result<(), TreapError> {
        TreapNode::insert(&mut self.root, TreapNode::new(key, priority), self.order)
    }

    /// Removes and returns the key equal to `key`, if present.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        TreapNode::remove(&mut self.root, key, self.order)
    }

    /// Splits at `key`: the keys greater than or equal to it move to the returned treap.
    pub fn split_off<Q>(&mut self, key: &Q) -> Self
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (smaller, greater) = TreapNode::split_off(self.root.take(), key);
        self.root = smaller;
        Self {
            root: greater,
            order: self.order,
        }
    }

    /// Joins two treaps; every key of `t1` must be smaller than every key of `t2`.
    ///
    /// # Errors
    ///
    /// [`TreapError::UnjoinableTreaps`] if some key of `t1` is not smaller
    /// than some key of `t2`. Both treaps are consumed, so they are then
    /// lost.
    pub fn join(mut t1: Self, mut t2: Self) -> Result<Self, TreapError> {
        let joined = TreapNode::try_join(t1.root.take(), t2.root.take(), t1.order)?;
        Ok(Self {
            root: joined,
            order: t1.order,
        })
    }
}

impl<T, P, O> Treap<T, P, O> {
    /// An iterator over the keys and their priorities, in increasing key
    /// order.
    pub fn iter(&self) -> Iter<'_, T, P> {
        Iter {
            inner: node::Iter::new(&self.root),
        }
    }
}

/// Iterator over the keys and priorities of a [`Treap`], by reference, in
/// increasing key order.
pub struct Iter<'a, T, P> {
    inner: node::Iter<'a, T, P>,
}

impl<T, P> Clone for Iter<'_, T, P> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T: Debug, P: Debug> Debug for Iter<'_, T, P> {
    /// The pairs not returned yet, as `Iter([(key, priority), ...])`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Iter").field(&self.inner).finish()
    }
}

impl<'a, T, P> Iterator for Iter<'a, T, P> {
    type Item = (&'a T, &'a P);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

/// Iterator over the keys and priorities of a [`Treap`], by value, in
/// increasing key order.
///
/// Created by the [`IntoIterator`] implementation of [`Treap`], which
/// consumes the treap.
pub struct IntoIter<T, P> {
    inner: node::IntoIter<T, P>,
}

impl<T, P> IntoIter<T, P> {
    /// The pairs not returned yet, by reference, without consuming them.
    #[cfg(feature = "random-treap")]
    pub(crate) fn remaining(&self) -> impl Iterator<Item = (&T, &P)> + Clone + '_ {
        self.inner.remaining()
    }
}

impl<T: Debug, P: Debug> Debug for IntoIter<T, P> {
    /// The pairs not returned yet, as `IntoIter([(key, priority), ...])`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("IntoIter").field(&self.inner).finish()
    }
}

impl<T, P> Iterator for IntoIter<T, P> {
    type Item = (T, P);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

impl<'a, T, P, O> IntoIterator for &'a Treap<T, P, O> {
    type Item = (&'a T, &'a P);
    type IntoIter = Iter<'a, T, P>;

    /// Same as [`Treap::iter`]: enables `for (key, priority) in &treap`.
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T, P, O> IntoIterator for Treap<T, P, O> {
    type Item = (T, P);
    type IntoIter = IntoIter<T, P>;

    /// Consume the treap and yield its keys and priorities, in increasing key
    /// order.
    fn into_iter(mut self) -> Self::IntoIter {
        IntoIter {
            inner: node::IntoIter::new(self.root.take()),
        }
    }
}

impl<T, P, O> Drop for Treap<T, P, O> {
    fn drop(&mut self) {
        drop(node::IntoIter::new(self.root.take()))
    }
}

impl_membership!([T: Ord, P: Ord, O: Order] Treap<T, P, O>);

impl_clear!([T: Ord, P: Ord, O: Order] Treap<T, P, O>);

impl_inspectable!([T: Ord, P: Ord, O: Order] Treap<T, P, O>);
