Max-heap order: the greatest priority is at the root.

# Examples

```
use menagerie::treap::{MaxHeap, Order};

assert!(MaxHeap.is_above(&2, &1));
assert!(!MaxHeap.is_above(&2, &2));
```
