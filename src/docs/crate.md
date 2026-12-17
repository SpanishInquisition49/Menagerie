A collection of data structures, classic and randomized.

- `treap`: a generic `Treap`, where the caller chooses every priority, and a
  `RandomTreap`, which draws the priorities at random. Both are also
  re-exported at the crate root.
- `filters`: probabilistic membership filters of the Bloom family.

# Features

Nothing is enabled by default: choose the structures you need.

| Feature | Enables |
| --- | --- |
| `treap` | `Treap` |
| `random-treap` | `RandomTreap` (and `treap`) |
| `bloom` | classic, blocked and atomic Bloom filters |
| `spectral` | the counting filter (and `bloom`) |

# Examples

With the `random-treap` feature:

```
# #[cfg(feature = "random-treap")]
# {
use menagerie::RandomTreap;

let mut treap: RandomTreap<&str> = ["b", "c", "a"].into_iter().collect();
assert_eq!(treap.remove("b"), Some("b"));
assert!(treap.iter().eq(&["a", "c"]));
# }
```
