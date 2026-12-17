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
        let mut link = link;
        // Go down while the current node stays above the new one.
        while link
            .as_ref()
            .is_some_and(|n| !order.is_above(&node.priority, &n.priority))
        {
            let n = link.as_mut().expect("checked by the condition");
            if node.key == n.key {
                return Err(TreapError::DuplicateKey);
            }
            link = if node.key < n.key {
                &mut n.left
            } else {
                &mut n.right
            };
        }
        // The key can also be further down: check before changing anything.
        if link.as_ref().is_some_and(|n| n.get(&node.key).is_some()) {
            return Err(TreapError::DuplicateKey);
        }
        // The rest of the subtree is split around the new node.
        (node.left, node.right) = Self::split_off(link.take(), &node.key);
        *link = Some(Box::new(node));
        Ok(())
    }

    /// Remove the key equal to `key` and return it.
    pub fn remove<Q, O>(link: &mut Link<T, P>, key: &Q, order: O) -> Option<T>
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
        O: Order,
    {
        let mut link = link;
        while link.as_ref().is_some_and(|n| n.key.borrow() != key) {
            let n = link.as_mut().expect("checked by the condition");
            link = if key < n.key.borrow() {
                &mut n.left
            } else {
                &mut n.right
            };
        }
        let node = *link.take()?;
        *link = Self::join(node.left, node.right, order);
        Some(node.key)
    }

    /// Split into the keys smaller than `key` and the others.
    pub fn split_off<Q>(mut node: Link<T, P>, key: &Q) -> (Link<T, P>, Link<T, P>)
    where
        T: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (mut smaller, mut greater) = (None, None);
        let (mut small_end, mut great_end) = (&mut smaller, &mut greater);

        while let Some(mut n) = node {
            if n.key.borrow() < key {
                node = n.right.take();
                small_end = &mut small_end.insert(n).right;
            } else {
                node = n.left.take();
                great_end = &mut great_end.insert(n).left;
            }
        }
        (smaller, greater)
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
                    t1 = a.right.take();
                    t2 = Some(b);
                    end = &mut end.insert(a).right;
                }
                (Some(a), Some(mut b)) => {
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
            left: None,
            right: None,
        }
    }
}

#[cfg(test)]
mod tests;
