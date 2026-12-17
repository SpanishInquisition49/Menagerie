A Bloom filter that threads can share: insertions take `&self`.

It places keys like [`BloomFilter`](crate::filters::bloom::BloomFilter), on an
array of atomic words.

# Concurrency

All accesses use relaxed ordering. A key inserted by one thread is seen by
another one once the two have synchronized, for example by joining the first
or through a channel or a lock. While an insertion is in progress, the key may
still be reported absent.

The statistics and [`snapshot`](Self::snapshot) read the words one at a
time: taken during concurrent insertions, they do not describe a single
instant.

# Generic code

[`Insert`](crate::filters::traits::Insert) and
[`Membership`](crate::filters::traits::Membership) are implemented for
`&AtomicBloomFilter`, so a shared reference can be used where a filter is
expected.

# Examples

```
use menagerie::filters::{atomic::AtomicBloomFilter, filterbuilder::FilterBuilder};

let filter: AtomicBloomFilter<u64> = FilterBuilder::new().build(1_000)?;
std::thread::scope(|scope| {
    for thread in 0..4u64 {
        let filter = &filter;
        scope.spawn(move || filter.insert(&thread));
    }
});
assert!((0..4).all(|key| filter.contains(&key)));
# Ok::<(), menagerie::filters::error::FilterError>(())
```
