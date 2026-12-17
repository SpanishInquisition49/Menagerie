Min-heap order: the smallest priority is at the root.

# Examples

```
use menagerie::treap::{MinHeap, Order};

assert!(MinHeap.is_above(&1, &2));
assert!(!MinHeap.is_above(&2, &2));
```
