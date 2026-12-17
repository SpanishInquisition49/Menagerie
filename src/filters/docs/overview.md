Probabilistic membership filters of the Bloom family.

A filter answers "is this key in the set?" using a few bits per key, without
storing the keys. It can report a **false positive** (a key that was never
inserted looks present), but never a false negative.

# Which filter

| Filter | Use it when | Cost |
|---|---|---|
| [`BloomFilter`](bloom::BloomFilter) | the default choice | about 9.6 bits per key at 1% |
| [`BlockedBloomFilter`](blocked::BlockedBloomFilter) | the filter is large and does not fit in cache | about 10% more bits |
| [`AtomicBloomFilter`](atomic::AtomicBloomFilter) | several threads insert and query at once | same as the Bloom filter |
| [`SpectralBloomFilter`](spectral::SpectralBloomFilter) | keys must be counted or removed | one counter instead of each bit |

# Building a filter

Every filter is built by a [`FilterBuilder`](filterbuilder::FilterBuilder)
from the expected number of keys. By default the false positive rate is 1%,
the memory budget 64 MiB and the seed random.

Because of the random seed, two filters can be combined or compared only if
they are built by the **same builder**, or by builders given the same seed with
`with_seed`. A fixed seed also makes the false positives reproducible, but lets
whoever knows it choose keys that collide.

```
use menagerie::filters::{bloom::BloomFilter, filterbuilder::FilterBuilder};

let mut filter: BloomFilter<String> = FilterBuilder::new()
    .with_false_positive_rate(0.001)
    .with_max_bytes(1 << 20)
    .build(10_000)?;

filter.insert("menagerie");
assert!(filter.contains("menagerie"));
# Ok::<(), menagerie::filters::error::FilterError>(())
```

Keys can be given in any borrowed form, as in the standard collections.
Inserting more keys than expected works, but raises the false positive rate.

# Hashers

The default hasher, [`DefaultBuildHasher`], is SipHash-1-3 with a seed. Any
[`BuildHasher`](std::hash::BuildHasher) can replace it; the filter type then
needs its hasher parameter, which can be left to inference:

```
use std::hash::RandomState;
use menagerie::filters::{bloom::BloomFilter, filterbuilder::FilterBuilder};

let builder = FilterBuilder::new().with_hasher(RandomState::new());
let mut filter = builder.build::<BloomFilter<u64, _>>(1_000)?;
filter.insert(&7);
assert!(filter.contains(&7));
# Ok::<(), menagerie::filters::error::FilterError>(())
```

Set operations and `==` need a hasher that implements [`PartialEq`], to check
that two filters place keys in the same way. `RandomState` does not.

# Precomputed hashes

`insert_hash` and `contains_hash` take a hash computed beforehand, which is
useful to query several filters with a single hashing of the key. The hash
must come from `hash_one` of the same filter, or of a compatible one;
otherwise keys are not found.

# Traits

The methods are available directly on each filter. The traits in [`traits`]
expose the same operations to generic code.
