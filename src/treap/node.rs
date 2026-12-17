#![doc = include_str!("docs/node.md")]

use std::borrow::Borrow;
use std::fmt::{self, Debug};
use std::iter;

use super::error::TreapError;
use super::order::Order;

/// An owning pointer to a subtree; `None` is the empty subtree.
pub(crate) type Link<T, P> = Option<Box<TreapNode<T, P>>>;

/// A node of a treap.
pub(crate) struct TreapNode<T, P> {
    key: T,
    priority: P,
    /// Number of nodes in this subtree, this one included.
    size: usize,
    left: Link<T, P>,
    right: Link<T, P>,
}

/// Formats the items of a cloneable iterator as a list.
pub(crate) struct DebugList<I>(pub(crate) I);

impl<I> Debug for DebugList<I>
where
    I: Iterator + Clone,
    I::Item: Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.0.clone()).finish()
    }
}

/// In-order iterator over a subtree, by reference.
pub(crate) struct Iter<'a, T, P> {
    stack: Vec<&'a TreapNode<T, P>>,
}

impl<'a, T, P> Iter<'a, T, P> {
    pub(crate) fn new(root: &'a Link<T, P>) -> Self {
        let mut iter = Self { stack: Vec::new() };
        iter.push_left_spine(root.as_deref());
        iter
    }

    /// Push a node and all its left descendants.
    fn push_left_spine(&mut self, mut node: Option<&'a TreapNode<T, P>>) {
        while let Some(n) = node {
            self.stack.push(n);
            node = n.left.as_deref();
        }
    }
}

impl<T, P> Clone for Iter<'_, T, P> {
    fn clone(&self) -> Self {
        Self {
            stack: self.stack.clone(),
        }
    }
}

impl<T: Debug, P: Debug> Debug for Iter<'_, T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        DebugList(self.clone()).fmt(f)
    }
}

impl<'a, T, P> Iterator for Iter<'a, T, P> {
    type Item = (&'a T, &'a P);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left_spine(node.right.as_deref());
        Some((&node.key, &node.priority))
    }
}

/// In-order iterator over a subtree, by value.
pub(crate) struct IntoIter<T, P> {
    stack: Vec<Box<TreapNode<T, P>>>,
}

impl<T, P> IntoIter<T, P> {
    pub(crate) fn new(root: Link<T, P>) -> Self {
        let mut iter = Self { stack: Vec::new() };
        iter.push_left_spine(root);
        iter
    }

    /// The pairs not returned yet, without consuming them.
    pub(crate) fn remaining(&self) -> impl Iterator<Item = (&T, &P)> + Clone + '_ {
        self.stack
            .iter()
            .rev()
            .flat_map(|node| iter::once((&node.key, &node.priority)).chain(Iter::new(&node.right)))
    }

    /// Push a node and all its left descendants.
    fn push_left_spine(&mut self, mut link: Link<T, P>) {
        while let Some(mut node) = link {
            link = node.left.take();
            self.stack.push(node);
        }
    }
}

impl<T: Debug, P: Debug> Debug for IntoIter<T, P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        DebugList(self.remaining()).fmt(f)
    }
}

impl<T, P> Iterator for IntoIter<T, P> {
    type Item = (T, P);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        let TreapNode {
            key,
            priority,
            right,
            ..
        } = *node;
        self.push_left_spine(right);
        Some((key, priority))
    }
}

impl<T, P> Drop for IntoIter<T, P> {
    fn drop(&mut self) {
        while self.next().is_some() {}
    }
}

impl<T, P> TreapNode<T, P>
where
    T: Ord,
    P: Ord,
{
    /// Create a leaf.
    pub fn new(key: T, priority: P) -> Self {
        Self {
            key,
            priority,
            size: 1,
            left: None,
            right: None,
        }
    }

    /// Insert `node` behind `link`, or fail if its key is already there.
    pub fn insert<O: Order>(
        link: &mut Link<T, P>,
        mut node: Self,
        order: O,
    ) -> Result<(), TreapError> {
        // One descent, growing the sizes on the way; undone for a duplicate.
        let mut end = &mut *link;
        // Go down while the current node stays above the new one.
        while end
            .as_ref()
            .is_some_and(|n| !order.is_above(&node.priority, &n.priority) && node.key != n.key)
        {
            let n = end.as_mut().expect("checked by the condition");
            n.size += 1;
            end = if node.key < n.key {
                &mut n.left
            } else {
                &mut n.right
            };
        }
        // The key is either where the loop stopped or somewhere below.
        let (found, smaller) = Self::locate(end, &node.key);
        if found {
            Self::shrink_path(link, &node, order);
            return Err(TreapError::DuplicateKey);
        }
        // The rest of the subtree is split around the new node.
        node.size = size(end) + 1;
        (node.left, node.right) = Self::split_at_rank(end.take(), &node.key, smaller);
        *end = Some(Box::new(node));
        Ok(())
    }

    /// Undo the growth of the sizes made while looking for the place of `node`.
    fn shrink_path<O: Order>(mut link: &mut Link<T, P>, node: &Self, order: O) {
        while link
            .as_ref()
            .is_some_and(|n| !order.is_above(&node.priority, &n.priority) && node.key != n.key)
        {
            let n = link.as_mut().expect("checked by the condition");
            n.size -= 1;
            link = if node.key < n.key {
                &mut n.left
            } else {
                &mut n.right
            };
        }
    }

    /// Remove the key equal to `key` and return it.
    pub fn remove<Q, O>(link: &mut Link<T, P>, key: &Q, order: O) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
        O: Order,
    {
        // One descent, shrinking the sizes on the way; undone if `key` is absent.
        let mut end = &mut *link;
        while end.as_ref().is_some_and(|n| n.key.borrow() != key) {
            let n = end.as_mut().expect("checked by the condition");
            n.size -= 1;
            end = if key < n.key.borrow() {
                &mut n.left
            } else {
                &mut n.right
            };
        }
        let Some(node) = end.take() else {
            Self::grow_path(link, key);
            return None;
        };
        let node = *node;
        *end = Self::join(node.left, node.right, order);
        Some(node.key)
    }

    /// Undo the shrinking of the sizes on the path to the absent `key`.
    fn grow_path<Q>(mut link: &mut Link<T, P>, key: &Q)
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        while let Some(n) = link {
            n.size += 1;
            link = if key < n.key.borrow() {
                &mut n.left
            } else {
                &mut n.right
            };
        }
    }

    /// Split into the keys smaller than `key` and the others.
    pub fn split_off<Q>(node: Link<T, P>, key: &Q) -> (Link<T, P>, Link<T, P>)
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (_, smaller) = Self::locate(&node, key);
        Self::split_at_rank(node, key, smaller)
    }

    /// `split_off`, given the number of keys smaller than `key`.
    fn split_at_rank<Q>(
        mut node: Link<T, P>,
        key: &Q,
        mut small_left: usize,
    ) -> (Link<T, P>, Link<T, P>)
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (mut smaller, mut greater) = (None, None);
        let (mut small_end, mut great_end) = (&mut smaller, &mut greater);
        // `small_left` and `great_left`: keys that each part still has to receive.
        let mut great_left = size(&node) - small_left;

        while let Some(mut n) = node {
            if n.key.borrow() < key {
                // All the smaller keys still to come go below `n`.
                n.size = small_left;
                small_left -= 1 + size(&n.left);
                node = n.right.take();
                small_end = &mut small_end.insert(n).right;
            } else {
                n.size = great_left;
                great_left -= 1 + size(&n.right);
                node = n.left.take();
                great_end = &mut great_end.insert(n).left;
            }
        }
        (smaller, greater)
    }

    /// Whether `key` is in the subtree, and how many keys are smaller.
    fn locate<Q>(mut link: &Link<T, P>, key: &Q) -> (bool, usize)
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (mut found, mut smaller) = (false, 0);
        while let Some(n) = link {
            let here = n.key.borrow();
            if here < key {
                smaller += size(&n.left) + 1;
                link = &n.right;
            } else {
                found |= here == key;
                link = &n.left;
            }
        }
        (found, smaller)
    }

    /// Join two subtrees, if every key of `t1` is smaller than every key of `t2`.
    pub fn try_join<O: Order>(
        t1: Link<T, P>,
        t2: Link<T, P>,
        order: O,
    ) -> Result<Link<T, P>, TreapError> {
        match (&t1, &t2) {
            (Some(a), Some(b)) if a.last() >= b.first() => {
                // Dropping the links directly would recurse.
                drop(IntoIter::new(t1));
                drop(IntoIter::new(t2));
                Err(TreapError::UnjoinableTreaps)
            }
            _ => Ok(Self::join(t1, t2, order)),
        }
    }

    /// Join two subtrees, assuming their keys are in order.
    fn join<O: Order>(mut t1: Link<T, P>, mut t2: Link<T, P>, order: O) -> Link<T, P> {
        let mut root = None;
        let mut end = &mut root;
        loop {
            match (t1, t2) {
                (Some(mut a), Some(b)) if order.is_above(&a.priority, &b.priority) => {
                    // The whole of `b` ends up below `a`.
                    a.size += b.size;
                    t1 = a.right.take();
                    t2 = Some(b);
                    end = &mut end.insert(a).right;
                }
                (Some(a), Some(mut b)) => {
                    b.size += a.size;
                    t2 = b.left.take();
                    t1 = Some(a);
                    end = &mut end.insert(b).left;
                }
                (rest, None) | (None, rest) => {
                    *end = rest;
                    return root;
                }
            }
        }
    }

    /// Returns the key equal to `key`, if present.
    pub fn get<Q>(&self, key: &Q) -> Option<&T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let mut node = self;
        loop {
            let here = node.key.borrow();
            let next = if here == key {
                return Some(&node.key);
            } else if here > key {
                &node.left
            } else {
                &node.right
            };
            node = next.as_deref()?;
        }
    }

    /// The smallest key.
    pub fn first(&self) -> &T {
        let mut node = self;
        while let Some(left) = node.left.as_deref() {
            node = left;
        }
        &node.key
    }

    /// The greatest key.
    pub fn last(&self) -> &T {
        let mut node = self;
        while let Some(right) = node.right.as_deref() {
            node = right;
        }
        &node.key
    }
}

impl<T: Clone, P: Clone> Clone for TreapNode<T, P> {
    fn clone(&self) -> Self {
        let mut copy = self.clone_without_children();
        let mut stack = vec![(&self.left, &mut copy.left), (&self.right, &mut copy.right)];

        while let Some((source, target)) = stack.pop() {
            let Some(n) = source else {
                continue;
            };
            let node = target.insert(Box::new(n.clone_without_children()));
            stack.push((&n.left, &mut node.left));
            stack.push((&n.right, &mut node.right));
        }
        copy
    }
}

impl<T: Clone, P: Clone> TreapNode<T, P> {
    fn clone_without_children(&self) -> Self {
        Self {
            key: self.key.clone(),
            priority: self.priority.clone(),
            size: self.size,
            left: None,
            right: None,
        }
    }
}

/// Number of keys in the subtree behind `link`.
pub(crate) fn size<T, P>(link: &Link<T, P>) -> usize {
    link.as_ref().map_or(0, |n| n.size)
}

#[cfg(test)]
mod tests;
