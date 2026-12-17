A classic Bloom filter.

Each key sets `k` bits of a bit array. A key is reported present if all its
bits are set. For `n` expected keys and a false positive rate `p`, the array
has `-n ln p / (ln 2)²` bits (at least 512) and `k` is about `(m / n) ln 2`.

Insertion and lookup take `O(k)`. Keys cannot be removed: see
[`SpectralBloomFilter`](crate::filters::spectral::SpectralBloomFilter).

# Set operations

Two filters with the same size, `k` and hasher can be combined. The union
holds the keys of both. The intersection holds every key inserted in both, but
may have more false positives than a filter built from those keys alone.

# Examples

```
use menagerie::filters::{bloom::BloomFilter, filterbuilder::FilterBuilder};

let builder = FilterBuilder::new();
let mut first: BloomFilter<u64> = builder.build(1_000)?;
let mut second: BloomFilter<u64> = builder.build(1_000)?;
first.extend(0..100u64);
second.extend(100..200u64);

first.union_with(&second)?;
assert!((0..200).all(|key| first.contains(&key)));
# Ok::<(), menagerie::filters::error::FilterError>(())
```
