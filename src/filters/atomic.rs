use std::hash::BuildHasher;
use std::{
    borrow::Borrow,
    hash::Hash,
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
};

use sealed::sealed;

use crate::filters::{
    bloom::BloomFilter,
    error::FilterError,
    filterbuilder::FilterBuilder,
    hash::DefaultBuildHasher,
    indexer::Indexer,
    stats::{fpr_estimate, len_estimate},
    traits::{Insert, Membership},
};

#[doc = include_str!("docs/atomic.md")]
pub struct AtomicBloomFilter<T, S = DefaultBuildHasher> {
    words: Vec<AtomicU64>,
    indexer: Indexer<S>,
    _marker: PhantomData<fn(&T)>,
}

impl<T, S: BuildHasher> AtomicBloomFilter<T, S> {
    fn count_ones(&self) -> usize {
        self.words
            .iter()
            .map(|w| w.load(Ordering::Relaxed).count_ones() as usize)
            .sum()
    }

    /// Hashes `key` with the hasher of the filter, for the `*_hash` methods.
    pub fn hash_one<Q>(&self, key: &Q) -> u64
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.indexer.hash_one(key)
    }

    /// Inserts `key`; safe to call from several threads.
    pub fn insert<Q>(&self, key: &Q)
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.insert_hash(self.hash_one(key))
    }

    /// Inserts a key given its hash from [`hash_one`](Self::hash_one).
    pub fn insert_hash(&self, hash: u64) {
        for pos in self.indexer.positions_from_hash(hash) {
            self.words[pos / 64].fetch_or(1u64 << (pos % 64), Ordering::Relaxed);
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
            .all(|pos| self.words[pos / 64].load(Ordering::Relaxed) & (1u64 << (pos % 64)) != 0)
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
        self.union_shared(other)
    }

    /// Like [`union_with`](Self::union_with), through a shared reference.
    ///
    /// # Errors
    ///
    /// [`FilterError::IncompatibleFilters`] if the filters are not compatible.
    pub fn union_shared(&self, other: &Self) -> Result<(), FilterError>
    where
        S: PartialEq,
    {
        if !self.is_compatible(other) {
            return Err(FilterError::IncompatibleFilters);
        }
        for (word, o) in self.words.iter().zip(&other.words) {
            word.fetch_or(o.load(Ordering::Relaxed), Ordering::Relaxed);
        }
        Ok(())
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
            return Err(FilterError::IncompatibleFilters);
        }
        for (word, o) in self.words.iter_mut().zip(&other.words) {
            *word.get_mut() &= o.load(Ordering::Relaxed)
        }
        Ok(())
    }

    /// Removes every key, keeping the allocation.
    pub fn clear(&mut self) {
        self.words
            .iter_mut()
            .for_each(|val| val.store(0, Ordering::Relaxed));
    }

    /// Returns `true` if no key has been inserted.
    pub fn is_empty(&self) -> bool {
        self.words
            .iter()
            .all(|val| val.load(Ordering::Relaxed) == 0)
    }

    /// The size of the filter in bits.
    pub fn num_bits(&self) -> usize {
        self.indexer.size()
    }

    /// The number of positions used for each key (`k`).
    pub fn num_hashes(&self) -> u32 {
        self.indexer.k()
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

    /// Converts into a [`BloomFilter`] with the same keys, without copying through atomics.
    pub fn into_bloom_filter(self) -> BloomFilter<T, S> {
        BloomFilter {
            words: self.words.into_iter().map(AtomicU64::into_inner).collect(),
            indexer: self.indexer,
            _marker: PhantomData,
        }
    }

    /// Copies the current content into a [`BloomFilter`].
    pub fn snapshot(&self) -> BloomFilter<T, S>
    where
        S: Clone,
    {
        BloomFilter {
            words: self
                .words
                .iter()
                .map(|w| w.load(Ordering::Relaxed))
                .collect(),
            indexer: self.indexer.clone(),
            _marker: PhantomData,
        }
    }
}

#[sealed]
impl<T, S: BuildHasher + Clone> crate::filters::traits::FromBuilder for AtomicBloomFilter<T, S> {
    type Hasher = S;

    fn from_builder(n: usize, builder: &FilterBuilder<S>) -> Result<Self, FilterError> {
        let indexer = Indexer::with_rate(n, builder.fpr, builder.hasher.clone())?;
        let len = indexer.size().div_ceil(64);
        builder.check_budget(len, size_of::<AtomicU64>())?;
        Ok(Self {
            words: (0..len).map(|_| AtomicU64::new(0)).collect(),
            indexer,
            _marker: PhantomData,
        })
    }
}

impl<T, S: BuildHasher> Membership<T> for &AtomicBloomFilter<T, S> {
    fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        (**self).contains(key)
    }

    fn contains_hash(&self, hash: u64) -> bool {
        (**self).contains_hash(hash)
    }
}

impl<T, S: BuildHasher> Insert<T> for &AtomicBloomFilter<T, S> {
    fn insert<Q>(&mut self, key: &Q)
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        (**self).insert(key);
    }

    fn insert_hash(&mut self, hash: u64) {
        (**self).insert_hash(hash);
    }
}

impl_set_ops!([T, S: BuildHasher + PartialEq] AtomicBloomFilter<T, S>);

impl_clear!([T, S: BuildHasher] AtomicBloomFilter<T, S>);

impl_inspectable!([T, S: BuildHasher] AtomicBloomFilter<T, S>);

impl<T, S: BuildHasher + PartialEq> PartialEq for AtomicBloomFilter<T, S> {
    fn eq(&self, other: &Self) -> bool {
        self.indexer == other.indexer
            && self
                .words
                .iter()
                .zip(&other.words)
                .all(|(s, o)| s.load(Ordering::Relaxed) == o.load(Ordering::Relaxed))
    }
}

impl<T, S: BuildHasher + PartialEq> Eq for AtomicBloomFilter<T, S> {}

impl<T: Hash, S: BuildHasher> Extend<T> for AtomicBloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(&item);
        }
    }
}

impl<'a, T: Hash, S: BuildHasher> Extend<&'a T> for AtomicBloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(item);
        }
    }
}

impl<T, S: BuildHasher> From<BloomFilter<T, S>> for AtomicBloomFilter<T, S> {
    fn from(value: BloomFilter<T, S>) -> Self {
        Self {
            words: value.words.into_iter().map(AtomicU64::new).collect(),
            indexer: value.indexer,
            _marker: PhantomData,
        }
    }
}

impl<T, S: BuildHasher + std::fmt::Debug> std::fmt::Debug for AtomicBloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AtomicBloomFilter")
            .field("indexer", &self.indexer)
            .field("fill_ratio", &self.fill_ratio())
            .finish_non_exhaustive()
    }
}

impl<T, S: BuildHasher + Clone> Clone for AtomicBloomFilter<T, S> {
    fn clone(&self) -> Self {
        Self {
            words: self
                .words
                .iter()
                .map(|w| AtomicU64::new(w.load(Ordering::Relaxed)))
                .collect(),
            indexer: self.indexer.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T, S: BuildHasher> std::fmt::Display for AtomicBloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let filled = self.count_ones() as f64 / self.indexer.size() as f64 * 100.0;
        write!(
            f,
            "m: {}, k: {}, bit set to one: {filled:.2}%",
            self.indexer.size(),
            self.indexer.k(),
        )
    }
}
