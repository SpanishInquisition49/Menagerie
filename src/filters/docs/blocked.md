A blocked Bloom filter: all the bits of a key lie in one cache line.

The bit array is split into blocks of 512 bits, aligned to 64 bytes. A hash
picks one block and at most 16 bits inside it, so an operation touches a
single cache line. This makes large filters much faster than the classic ones.

The price is a higher false positive rate for the same memory, because the
keys are not spread evenly over the blocks. The filter compensates with 10%
more bits. That is enough for targets around 1% and 0.1%; for very small
targets (0.01% and below) the real rate can exceed the requested one.

Two filters with the same number of blocks, `k` and hasher can be combined.

# Examples

```
use menagerie::filters::{blocked::BlockedBloomFilter, filterbuilder::FilterBuilder};

let mut filter: BlockedBloomFilter<u64> = FilterBuilder::new().build(100_000)?;
filter.insert(&42);
assert!(filter.contains(&42));
# Ok::<(), menagerie::filters::error::FilterError>(())
```
