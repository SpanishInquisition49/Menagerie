# Roadmap

`menagerie` implements the data structures of an Algorithm Engineering course
as well as possible, as a contribution to the Rust ecosystem: safe Rust, APIs
that behave like the standard collections, one Cargo feature per structure,
documented complexities and measured performance.

## Where things stand

- **Treaps** (`treap`, `random-treap`): insert, remove, lookup, split, join,
  `len` in `O(1)`, no recursion.
- **Bloom filters** (`bloom`, `spectral`): classic, blocked, atomic and
  spectral, with a replaceable hasher and a random default seed.

## Order of work

### 1. Foundations

- [ ] CI: `fmt`, `clippy`, `test` and `doc` over the feature combinations, and
      the minimum supported Rust version.
- [ ] Benchmarks in the repository: treaps against `BTreeSet`, filters against
      `fastbloom`.
- [ ] `CHANGELOG.md` for 0.2.0: features, `RandomTreap::new`, random seed.
- [ ] README, `description` and `keywords` that also present the filters.

### 2. Set operations on treaps

- [ ] Union, intersection and difference built on split and join, in
      `O(m log(n/m))`, without recursion.
- [ ] `join` gives both treaps back when it fails.

`indexset` already offers access by position and rank; its set operations are
linear merges. These operations are what sets the treaps apart.

### 3. Ternary search tree

- [ ] Map with an API close to `BTreeMap`, ordered iteration.
- [ ] Prefix, longest prefix, wildcard and near-neighbor (Hamming) queries.
- [ ] Byte keys, with `&str` as the convenient case. Decide early that a
      wildcard stands for one byte or for one character.
- [ ] Nodes in a vector and loops only: sorted insertions make long chains.

Existing crates (`tst`, `ternary-tree`) are little used.

### 4. Elias-Fano

- [ ] Bit vector with `rank` and `select`, as its own module.
- [ ] Compressed sorted sequence with `access(i)` and `next_geq(x)`.
- [ ] A cursor whose `next_geq` moves forward without starting over, for list
      intersections.
- [ ] Later: partitioned Elias-Fano.

`sux`, `vers-vecs` and `cseq` cover the basic structure; the cursor and the
partitioned variant are where there is room.

### 5. Cuckoo hashing and cuckoo filter

- [ ] Hash table with buckets of four slots, measured against `HashMap`.
- [ ] Cuckoo filter sharing the same logic.

`cuckoofilter` is widely downloaded and has had no release since 2020.

### 6. Skip list

- [ ] Indexable skip list, with the nodes in a vector and indices as links.

`skiplist` and `crossbeam-skiplist` already cover this ground: the aim here is
a good implementation more than filling a gap.

## Also wanted

- **Treaps:** `first`, `last`, `pop_first`, `pop_last`, `range`, `retain`,
  `get_index`, `rank`, `PartialEq`, `Extend` and `FromIterator` for `Treap`,
  double-ended and exact-size iterators, a map version, an implicit treap.
- **Filters:** persistence, explicit size and hash count in the builder, an
  atomic blocked filter, a scalable filter.

The notes on existing crates come from a survey of crates.io made on
2026-12-17; check them again before relying on them.
