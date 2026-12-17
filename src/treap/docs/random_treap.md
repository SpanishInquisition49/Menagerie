A treap that draws a random `u32` priority for every inserted key.

With random priorities the tree has the shape of a binary search tree
built by inserting the keys in random order, whatever the real order of the
insertions: search, insertion, deletion and splitting take `O(log n)` expected
time.

It is a thin wrapper around a [`Treap`] with `u32` priorities in
[`MinHeap`] order. Duplicate keys are not supported.

# Examples

```
use menagerie::treap::RandomTreap;

let mut treap: RandomTreap<i32> = (1..=10).collect();

assert_eq!(treap.get(&4), Some(&4));
assert!(treap.insert(4).is_err());
assert_eq!(treap.remove(&4), Some(4));
assert_eq!(treap.get(&4), None);
```

# Methods

## `fmt`

Format the treap as a set of keys, in increasing order, like a
`BTreeSet`: the random priorities and the shape are not shown.

**Examples.**

```
use menagerie::treap::RandomTreap;

let treap: RandomTreap<i32> = [3, 1, 2].into_iter().collect();

assert_eq!(format!("{treap:?}"), "{1, 2, 3}");
```

## `extend`

Insert every key of `iter`.

Keys already in the treap are silently skipped: `Extend` cannot return
errors. Use [`RandomTreap::insert`] to detect them.

## `from_iter`

Build a treap from the keys of `iter`.

Duplicate keys are silently skipped, as in [`Extend`].

## `new`

Create an empty treap, as [`Treap::new`] does. For a treap holding one key use
`RandomTreap::from`.

## `get`

Return a reference to the key equal to `key`, or `None` if it is not
in the treap.

`key` may be any borrowed form of the key type, as in [`Treap::get`].

## `remove`

Remove the key equal to `key` from the treap and return it, or `None`
if it is not there.

`key` may be any borrowed form of the key type, as in [`Treap::get`].

## `split_off`

Split the treap in two at `key`: `self` keeps the keys smaller than
`key`, and the keys greater than or equal to `key` are returned in a
new treap. As in `BTreeSet::split_off`, `key` itself, if present, goes
to the returned treap.

`key` may be any borrowed form of the key type, as in [`Treap::get`].

**Examples.**

```
use menagerie::treap::RandomTreap;

let mut treap: RandomTreap<i32> = (1..=6).collect();
let greater = treap.split_off(&4);

assert!(treap.iter().eq(&[1, 2, 3]));
assert!(greater.iter().eq(&[4, 5, 6]));
```

## `join`

Join two treaps into one: the inverse of [`RandomTreap::split_off`]. The
priorities are kept, so the result is still a random treap. Expected time
`O(log n)`.

**Examples.**

```
use menagerie::treap::RandomTreap;

let mut treap: RandomTreap<i32> = (1..=6).collect();
let greater = treap.split_off(&4);
let joined = RandomTreap::join(treap, greater).unwrap();
assert!(joined.iter().eq(&[1, 2, 3, 4, 5, 6]));
```

## `iter`

An iterator over the keys, in increasing order.

The random priorities are an implementation detail and are not
returned. Visiting the whole treap takes `O(n)` time.

**Examples.**

```
use menagerie::treap::RandomTreap;

let treap: RandomTreap<i32> = [3, 1, 2].into_iter().collect();

assert!(treap.iter().eq(&[1, 2, 3]));
```

## `pub struct Iter<'a, T> {`

Iterator over the keys of a [`RandomTreap`], by reference, in increasing
order.

Created by [`RandomTreap::iter`].

## `into_iter`

Consume the treap and yield its keys in increasing order.

**Examples.**

```
use menagerie::treap::RandomTreap;

let treap: RandomTreap<i32> = [3, 1, 2].into_iter().collect();

assert_eq!(treap.into_iter().collect::<Vec<_>>(), [1, 2, 3]);
```
