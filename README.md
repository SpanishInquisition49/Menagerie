# menagerie

A collection of data structures in safe Rust, classic and randomized, each
documented with its algorithms and complexities.

> **Status:** early development (`0.2`). The API may still change.

## Data structures

| Structure     | Type                    | Status  |
| ------------- | ----------------------- | ------- |
| Treap         | `Treap<T, P, O>`        | ready   |
| Random treap  | `RandomTreap<T>`        | ready   |
| Bloom filter  | `BloomFilter<T>`        | ready   |
| Atomic Bloom filter | `AtomicBloomFilter<T>` | ready |
| Blocked Bloom filter | `BlockedBloomFilter<T>` | ready |
| Spectral Bloom filter | `SpectralBloomFilter<T, C>` | ready |
| Skip list     |                         | planned |
| Elias-Fano sequence |                   | planned |
| Cuckoo hashing and cuckoo filter |      | planned |
| Ternary search tree |                   | planned |
| Patricia trie |                         | planned |

### Treaps

A treap is a binary search tree on the keys that is also a heap on the
priorities. With random priorities its expected depth is `O(log n)`, whatever
the order of the insertions.

- `Treap<T, P, O>`: the caller chooses every priority, and the heap order `O`
  (`MinHeap` by default, or `MaxHeap`), a zero-sized type fixed at compile
  time.
- `RandomTreap<T>`: draws a random priority for every key.

| Operation          | Expected time (random priorities) |
| ------------------ | --------------------------------- |
| `get`              | `O(log n)`                        |
| `insert`           | `O(log n)`                        |
| `remove`           | `O(log n)`                        |
| `contains`         | `O(log n)`                        |
| `len`, `is_empty`  | `O(1)`                            |
| `clear`            | `O(n)`                            |
| `split_off`        | `O(log n)`                        |
| `join`             | `O(log n)`                        |
| `iter` (whole set) | `O(n)`                            |

No operation recurses, deallocation included, so a `Treap` with
caller-chosen priorities can be arbitrarily deep.

The `Membership`, `Clear` and `Inspectable` traits of `treap::traits` expose
these operations to generic code.

`split_off`, `join` and `clone` are available on both treaps, and
both start empty with `new()`.

Lookups take any borrowed form of the key, as in the standard collections: a
treap of `String` can be searched with a `&str`.

### Bloom filters

A filter answers "is this key in the set?" with a few bits per key: it can
report false positives, never false negatives. Filters are built by a
`FilterBuilder` from the expected number of keys and a false positive rate,
take any `BuildHasher` and draw a random seed by default: combine only
filters built by the same builder, or with the same seed.

- `BloomFilter<T>`: the classic filter.
- `AtomicBloomFilter<T>`: insertions through a shared reference, for threads.
- `BlockedBloomFilter<T>`: all the bits of a key in one cache line.
- `SpectralBloomFilter<T, C>`: counters instead of bits, to count and remove keys.

The order of work is in [ROADMAP.md](ROADMAP.md).

## Features

Nothing is enabled by default.

| Feature        | Enables                                   |
| -------------- | ----------------------------------------- |
| `treap`        | `Treap`                                   |
| `random-treap` | `RandomTreap` (and `treap`)               |
| `bloom`        | classic, blocked and atomic Bloom filters |
| `spectral`     | the counting filter (and `bloom`)         |

## Usage

```toml
[dependencies]
menagerie = { version = "0.2", features = ["random-treap"] }
```

```rust
use menagerie::{RandomTreap, Treap};

// Random priorities.
let mut treap: RandomTreap<i32> = (1..=10).collect();
assert_eq!(treap.remove(&4), Some(4));
assert_eq!(treap.get(&4), None);

// Split at a key, then join the halves back.
let mut generic: Treap<&str, u32> = Treap::new();
for (key, priority) in [("a", 3), ("c", 1), ("e", 2)] {
    generic.insert(key, priority).unwrap();
}
let greater = generic.split_off("c");
let joined = Treap::join(generic, greater).unwrap();
assert!(joined.iter().map(|(key, _)| *key).eq(["a", "c", "e"]));
```

The API documentation is built with `cargo doc --open`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
