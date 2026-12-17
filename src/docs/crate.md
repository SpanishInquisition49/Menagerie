A collection of data structures, classic and randomized.

- [`treap`]: a generic [`Treap`], where the caller chooses every priority, and
  a [`RandomTreap`], which draws the priorities at random. Both are also
  re-exported at the crate root.
- [`filters`]: probabilistic membership filters of the Bloom family.

# Examples

```
use menagerie::RandomTreap;

let mut treap: RandomTreap<&str> = ["b", "c", "a"].into_iter().collect();
assert_eq!(treap.remove("b"), Some("b"));
assert!(treap.iter().eq(&["a", "c"]));
```
