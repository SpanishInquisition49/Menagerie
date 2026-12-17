A spectral Bloom filter: counters instead of bits, to count and remove keys.

Each key increments `k` counters of type `C` (`u16` by default). The count of
a key is the smallest of its counters. It is never smaller than the number of
times the key was inserted, up to the maximum of `C`, but it can be larger
because of collisions.

# Saturation

A counter that reaches the maximum of `C` stays there: it is neither
incremented nor decremented. [`saturated_counters`](Self::saturated_counters)
tells how many are stuck; if there are many, use a wider type.

# Removal

Remove only keys that were inserted. Removing a key that was never inserted,
but looks present because of a false positive, lowers the counters of other
keys and can cause **false negatives**.

# Set operations

The union adds the counters. The intersection keeps the smaller counter of
each pair.

# Examples

```
use menagerie::filters::{filterbuilder::FilterBuilder, spectral::SpectralBloomFilter};

let mut filter: SpectralBloomFilter<String, u8> = FilterBuilder::new().build(1_000)?;
filter.insert("cat");
filter.insert("cat");
assert_eq!(filter.count("cat"), 2);

assert!(filter.remove("cat"));
assert_eq!(filter.count("cat"), 1);
# Ok::<(), menagerie::filters::error::FilterError>(())
```
