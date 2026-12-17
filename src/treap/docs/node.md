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

# No recursion

With priorities chosen by the caller a path can be as long as the tree, so
every operation, deallocation included, uses a loop and cannot overflow the
stack.

# Subtree sizes

Every node stores the number of nodes of its subtree, so the number of keys is
read at the root in `O(1)`. The sizes are updated on the way down, since no
loop goes back up.

# Insertion

The loop goes down while the current node stays above the new one, adding one
to each size. The subtree found there is searched for the key, counting at the
same time the keys smaller than it, then split at the new key: the two parts
become the children of the new node. A duplicate, on the way or below, is found
before the tree changes shape, and a second descent restores the sizes.

# Removal

The loop goes down to the node with the key, taking one from each size, and
replaces it with the join of its two children. If the key is not there, a
second descent restores the sizes.

# Split

`split_off` divides a subtree into the keys smaller than `key` and the keys
greater than or equal to it: `key` itself, if present, goes to the second
part, as in `BTreeSet::split_off`.

The loop goes down one path, keeping for each part the empty link where its
next node goes. A node smaller than `key` belongs to the first part, together
with its left subtree; its right subtree is still to be split, and its smaller
keys will go there. The other case is the mirror image. A node only ever
receives as a child a part of its own subtree, so both the key order and the
heap order are kept without comparing priorities.

Before splitting, the number of keys smaller than `key` is counted, so each
part knows how many keys it still has to receive: that is the size of the next
node it gets.

# Join

`try_join` checks once that the greatest key of `t1` is smaller than the
smallest key of `t2`, then calls `join`, which assumes it. If the check fails,
both trees are dropped through `IntoIter`.

`join` builds the result from the top. The root that is above the other goes
in the empty link of the result, and the merge continues with its right
subtree if it comes from `t1`, or with its left subtree if it comes from `t2`.
The root
that goes first gains the whole other tree, and its size grows by as much. When
one tree is empty, the other is attached as it is.

With distinct priorities the result is the only treap with these keys and
priorities, so joining the two parts of a `split_off` rebuilds the original
tree.

# Lookup

`get` accepts any borrowed form of the key type, as in the standard
collections: a treap of `String` can be searched with a `&str`. The borrowed
form must be ordered like the key itself. The same holds for `remove` and
`split_off`.

# Clone and drop

`clone` copies the nodes one at a time, with an explicit stack of pairs: a
subtree to copy and the empty link where its copy goes.

`IntoIter` owns the nodes and frees each one when its key is returned. Its
`Drop` consumes what is left, and the treaps are dropped through it, so no
deallocation is recursive.

# Iterators

The stack of an iterator holds the nodes whose key has not been returned yet,
along the path to the next one, so its size is at most the depth of the tree.
The `Debug` implementations print the pairs not returned yet, without
consuming them, as the iterators of the standard collections do.
