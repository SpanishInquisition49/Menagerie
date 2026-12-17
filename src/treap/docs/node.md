Treap nodes and the algorithms on them.

Everything here is internal to the crate: the public treaps own a `Link` to
the root and delegate every operation to the functions of `TreapNode`. A
`Link` is an owning pointer to a subtree, and `None` is the empty subtree.

# Invariants

A subtree is a binary search tree on the keys and a heap on the priorities, in
the `Order` passed to each operation: a node is above its children in that
order. The order is not stored in the nodes, so every operation on the same
tree must receive the same one. Duplicate keys are not supported.

With random priorities the expected depth is `O(log n)`, so every operation
that walks one path takes `O(log n)` expected time. With priorities chosen by
the caller the tree can be a single path, of depth `n`.

# Recursion

Every operation that changes the tree is recursive, and so are `clone` and the
deallocation: on a very deep tree they can overflow the stack. `get`, `first`,
`last` and the iterators use loops.

# Insertion

The new node is attached as a leaf in its binary search tree position, then
rotated up while it is above its parent. The rotations swap the contents of
the two nodes, so the link of the parent never needs updating. A duplicate key
is found on the way down, before any change, and the tree is left untouched.

# Removal

The node with the key is rotated down, each time lifting the child that is
above the other, until it is a leaf; then the leaf is detached from its link.

# Rotations

```text
      y      rotate right      x
     / \    ------------->    / \
    x   C                    A   y
   / \      <-------------      / \
  A   B       rotate left      B   C
```

The contents of the root and of the child are swapped, so after a right
rotation the root holds `x` and the old root `y` is its right child. A left
rotation is the mirror image. Rotating without the child that must go up is a
bug, and panics.

# Split

`split_off` divides a subtree into the keys smaller than `key` and the keys
greater than or equal to it: `key` itself, if present, goes to the second
part, as in `BTreeSet::split_off`. A node only ever receives as a child a part
of its own subtree, so both the key order and the heap order are kept without
comparing priorities.

# Join

`try_join` checks once that the greatest key of `t1` is smaller than the
smallest key of `t2`, then calls `join`, which assumes it. The root that is
above the other becomes the root of the result, and the merge continues one
level down, so no rotation is needed. With distinct priorities, joining the two
parts of a `split_off` rebuilds the original tree.

# Lookup

`get` accepts any borrowed form of the key type, as in the standard
collections: a treap of `String` can be searched with a `&str`. The borrowed
form must be ordered like the key itself. The same holds for `remove` and
`split_off`.

# Iterators

The stack of an iterator holds the nodes whose key has not been returned yet,
along the path to the next one, so its size is at most the depth of the tree.
The `Debug` implementations print the pairs not returned yet, without
consuming them, as the iterators of the standard collections do.
