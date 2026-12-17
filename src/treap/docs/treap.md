A treap with keys of type `T`, priorities of type `P` and heap order `O`.

The keys are kept in binary search tree order and the priorities in heap
order, so the shape of the tree depends only on the keys and the
priorities, not on the order of the insertions. With random priorities the
expected depth is `O(log n)`; see [`RandomTreap`] for a treap that draws
them itself.

`O` defaults to [`MinHeap`], so `Treap<T, P>` is `Treap<T, P, MinHeap>`.
Duplicate keys are not supported.

[`RandomTreap`]: super::RandomTreap

# Examples

```
use menagerie::treap::{MaxHeap, Treap};

let mut treap = Treap::with_order(MaxHeap);
treap.insert("b", 10).unwrap();
treap.insert("a", 20).unwrap();

assert_eq!(treap.get("a"), Some(&"a"));
assert!(treap.insert("a", 30).is_err());
```

# Methods

## `fmt`

Format the treap as a map from keys to priorities, in increasing key
order, like a `BTreeMap`: the shape of the tree is not shown.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<char, u32> = Treap::new();
treap.insert('b', 1).unwrap();
treap.insert('a', 2).unwrap();

assert_eq!(format!("{treap:?}"), "{'a': 2, 'b': 1}");
```

## `new`

Create an empty treap with the default order.

The order comes from the type, so it may need an annotation:

```
use menagerie::treap::{MaxHeap, Treap};

let treap: Treap<i32, u32, MaxHeap> = Treap::new();
assert_eq!(treap.get(&1), None);
```

## `get`

Return a reference to the key equal to `key`, or `None` if it is not
in the treap.

`key` may be any borrowed form of the key type, as in the standard
collections, but it must be ordered like the key itself. Expected time
`O(log n)` with random priorities.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<String, u32> = Treap::new();
treap.insert("rust".to_string(), 1).unwrap();

assert_eq!(treap.get("rust").map(String::as_str), Some("rust"));
assert_eq!(treap.get("go"), None);
```

## `insert`

Insert `key` with the given `priority`.

Expected time `O(log n)` with random priorities.

**Errors.**

[`TreapError::DuplicateKey`] if `key` is already in the treap, even
with a different priority. The treap is then left unchanged.

## `remove`

Remove the key equal to `key` from the treap and return it, or `None`
if it is not there.

`key` may be any borrowed form of the key type, as in [`Treap::get`].
Expected time `O(log n)` with random priorities.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<i32, u32> = Treap::new();
treap.insert(1, 7).unwrap();

assert_eq!(treap.remove(&1), Some(1));
assert_eq!(treap.remove(&1), None);
```

## `split_off`

Split the treap in two at `key`: `self` keeps the keys smaller than
`key`, and the keys greater than or equal to `key` are returned in a
new treap with the same order. As in `BTreeSet::split_off`, `key`
itself, if present, goes to the returned treap.

`key` may be any borrowed form of the key type, as in [`Treap::get`].
Expected time `O(log n)` with random priorities.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<i32, u32> = Treap::new();
for (key, priority) in [(1, 40), (3, 10), (5, 30)] {
    treap.insert(key, priority).unwrap();
}

let greater = treap.split_off(&3);
assert!(treap.get(&1).is_some() && treap.get(&3).is_none());
assert!(greater.get(&3).is_some() && greater.get(&5).is_some());
```

## `join`

Join two treaps into one: the inverse of [`Treap::split_off`].

Every key of `t1` must be smaller than every key of `t2`. The result
has the order of `t1` (the same as `t2`, since the order is part of
the type). Expected time `O(log n)` with random priorities.

With distinct priorities, joining a treap with the one split off from
it by [`Treap::split_off`] rebuilds exactly the original tree.

**Errors.**

[`TreapError::UnjoinableTreaps`] if some key of `t1` is not smaller
than some key of `t2`. Both treaps are consumed, so they are then
lost.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<i32, u32> = Treap::new();
for (key, priority) in [(1, 40), (3, 10), (5, 30), (7, 5)] {
    treap.insert(key, priority).unwrap();
}

let greater = treap.split_off(&4);
let joined = Treap::join(treap, greater).unwrap();
let keys: Vec<_> = joined.iter().map(|(key, _)| *key).collect();
assert_eq!(keys, [1, 3, 5, 7]);

let (mut low, mut high) = (Treap::new(), Treap::new());
low.insert(5, 1).unwrap();
high.insert(2, 2).unwrap();
assert!(Treap::<i32, u32>::join(low, high).is_err());
```

## `iter`

An iterator over the keys and their priorities, in increasing key
order.

Visiting the whole treap takes `O(n)` time.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<char, u32> = Treap::new();
for (key, priority) in [('c', 1), ('a', 3), ('b', 2)] {
    treap.insert(key, priority).unwrap();
}

let pairs: Vec<_> = treap.iter().collect();
assert_eq!(pairs, [(&'a', &3), (&'b', &2), (&'c', &1)]);
```

## `pub struct Iter<'a, T, P> {`

Iterator over the keys and priorities of a [`Treap`], by reference, in
increasing key order.

Created by [`Treap::iter`].

## `into_iter`

Consume the treap and yield its keys and priorities, in increasing key
order.

**Examples.**

```
use menagerie::treap::Treap;

let mut treap: Treap<String, u32> = Treap::new();
treap.insert("b".to_string(), 1).unwrap();
treap.insert("a".to_string(), 2).unwrap();

let keys: Vec<String> = treap.into_iter().map(|(key, _)| key).collect();
assert_eq!(keys, ["a", "b"]);
```
