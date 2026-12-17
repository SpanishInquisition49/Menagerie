use std::{
    borrow::Borrow,
    fmt::Debug,
    hash::{BuildHasher, Hash},
    marker::PhantomData,
};

use sealed::sealed;

use crate::filters::{
    atomic::AtomicBloomFilter,
    error::FilterError,
    filterbuilder::FilterBuilder,
    hash::DefaultBuildHasher,
    indexer::Indexer,
    stats::{fpr_estimate, len_estimate},
};

#[doc = include_str!("docs/bloom.md")]
pub struct BloomFilter<T, S = DefaultBuildHasher> {
    pub(crate) words: Vec<u64>,
    pub(crate) indexer: Indexer<S>,
    pub(crate) _marker: PhantomData<fn(&T)>,
}

impl<T, S: BuildHasher> BloomFilter<T, S> {
    /// Hashes `key` with the hasher of the filter, for the `*_hash` methods.
    pub fn hash_one<Q>(&self, key: &Q) -> u64
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.indexer.hash_one(key)
    }

    /// Inserts `key`.
    pub fn insert<Q>(&mut self, key: &Q)
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        let hash = self.hash_one(key);
        self.insert_hash(hash)
    }

    /// Inserts a key given its hash from [`hash_one`](Self::hash_one).
    pub fn insert_hash(&mut self, hash: u64) {
        for pos in self.indexer.positions_from_hash(hash) {
            self.words[pos / 64] |= 1 << (pos % 64);
        }
    }

    /// Returns `false` if `key` is certainly absent, `true` if it is probably present.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.contains_hash(self.hash_one(key))
    }

    /// Like [`contains`](Self::contains), with a hash from [`hash_one`](Self::hash_one).
    pub fn contains_hash(&self, hash: u64) -> bool {
        self.indexer
            .positions_from_hash(hash)
            .all(|pos| self.words[pos / 64] & (1 << (pos % 64)) != 0)
    }

    /// Returns `true` if the two filters can be combined: same size, `k` and hasher.
    pub fn is_compatible(&self, other: &Self) -> bool
    where
        S: PartialEq,
    {
        self.indexer == other.indexer
    }

    /// Adds to `self` the keys of `other`.
    ///
    /// # Errors
    ///
    /// [`FilterError::IncompatibleFilters`] if the filters are not compatible.
    pub fn union_with(&mut self, other: &Self) -> Result<(), FilterError>
    where
        S: PartialEq,
    {
        if !self.is_compatible(other) {
            Err(FilterError::IncompatibleFilters)
        } else {
            self.words
                .iter_mut()
                .zip(&other.words)
                .for_each(|(w, o)| *w |= o);
            Ok(())
        }
    }

    /// Keeps in `self` what is also in `other`.
    ///
    /// # Errors
    ///
    /// [`FilterError::IncompatibleFilters`] if the filters are not compatible.
    pub fn intersect_with(&mut self, other: &Self) -> Result<(), FilterError>
    where
        S: PartialEq,
    {
        if !self.is_compatible(other) {
            Err(FilterError::IncompatibleFilters)
        } else {
            self.words
                .iter_mut()
                .zip(&other.words)
                .for_each(|(w, o)| *w &= o);
            Ok(())
        }
    }

    /// Removes every key, keeping the allocation.
    pub fn clear(&mut self) {
        self.words.fill(0);
    }

    /// Returns `true` if no key has been inserted.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    /// The size of the filter in bits.
    pub fn num_bits(&self) -> usize {
        self.indexer.size()
    }

    /// The number of positions used for each key (`k`).
    pub fn num_hashes(&self) -> u32 {
        self.indexer.k()
    }

    fn count_ones(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// The fraction of bits that are set, from 0 to 1.
    pub fn fill_ratio(&self) -> f64 {
        self.count_ones() as f64 / self.indexer.size() as f64
    }

    /// An estimate of the number of distinct keys; infinite if the filter is full.
    pub fn estimated_len(&self) -> f64 {
        len_estimate(self.indexer.size(), self.indexer.k(), self.count_ones())
    }

    /// An estimate of the current false positive rate.
    pub fn estimated_fpr(&self) -> f64 {
        fpr_estimate(self.fill_ratio(), self.indexer.k())
    }
}

#[sealed]
impl<T, S: BuildHasher + Clone> crate::filters::traits::FromBuilder for BloomFilter<T, S> {
    type Hasher = S;
    fn from_builder(n: usize, builder: &FilterBuilder<S>) -> Result<Self, FilterError> {
        let indexer = Indexer::with_rate(n, builder.fpr, builder.hasher.clone())?;
        let len = indexer.size().div_ceil(64);
        builder.check_budget(len, size_of::<u64>())?;
        Ok(Self {
            words: vec![0; len],
            indexer,
            _marker: PhantomData,
        })
    }
}

impl_insert!([T, S: BuildHasher] BloomFilter<T, S>);

impl_membership!([T, S: BuildHasher] BloomFilter<T, S>);

impl_set_ops!([T, S: BuildHasher + PartialEq] BloomFilter<T, S>);

impl_clear!([T, S: BuildHasher] BloomFilter<T, S>);

impl_inspectable!([T, S: BuildHasher] BloomFilter<T, S>);

impl<T, S: BuildHasher + Clone> Clone for BloomFilter<T, S> {
    fn clone(&self) -> Self {
        Self {
            words: self.words.clone(),
            indexer: self.indexer.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T, S: BuildHasher> std::fmt::Display for BloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ones = (self.count_ones() as f64 / self.indexer.size() as f64) * 100.0;
        write!(
            f,
            "m: {}, k: {}, bit set to one: {:.2}%",
            self.indexer.size(),
            self.indexer.k(),
            ones
        )
    }
}

impl<T, S: BuildHasher + Debug> std::fmt::Debug for BloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BloomFilter")
            .field("indexer", &self.indexer)
            .field("fill_ratio", &self.fill_ratio())
            .finish_non_exhaustive()
    }
}

impl<T, S: BuildHasher + PartialEq> PartialEq for BloomFilter<T, S> {
    fn eq(&self, other: &Self) -> bool {
        self.indexer == other.indexer && self.words == other.words
    }
}

impl<T, S: BuildHasher + Eq> Eq for BloomFilter<T, S> {}

impl<T: Hash, S: BuildHasher> Extend<T> for BloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(&item);
        }
    }
}

impl<'a, T: Hash, S: BuildHasher> Extend<&'a T> for BloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(item);
        }
    }
}

impl<T, S: BuildHasher> From<AtomicBloomFilter<T, S>> for BloomFilter<T, S> {
    fn from(value: AtomicBloomFilter<T, S>) -> Self {
        value.into_bloom_filter()
    }
}
