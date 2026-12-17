use std::hash::BuildHasher;
use std::hash::Hash;
use std::{borrow::Borrow, marker::PhantomData};

use num_traits::{PrimInt, Unsigned};
use sealed::sealed;

use crate::filters::{
    error::FilterError,
    filterbuilder::FilterBuilder,
    hash::DefaultBuildHasher,
    indexer::Indexer,
    stats::{fpr_estimate, len_estimate},
    traits::{Countable, Removable},
};

#[doc = include_str!("docs/spectral.md")]
pub struct SpectralBloomFilter<T, C = u16, S = DefaultBuildHasher> {
    counters: Vec<C>,
    indexer: Indexer<S>,
    _marker: PhantomData<fn(&T)>,
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher> SpectralBloomFilter<T, C, S> {
    fn count_equal(&self, value: C) -> usize {
        self.counters
            .iter()
            .fold(0, |acc, val| if *val == value { acc + 1 } else { acc })
    }

    fn nonzero(&self) -> usize {
        self.counters.len() - self.count_equal(C::zero())
    }

    /// Hashes `key` with the hasher of the filter, for the `*_hash` methods.
    pub fn hash_one<Q>(&self, key: &Q) -> u64
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.indexer.hash_one(key)
    }

    /// Inserts `key`, increasing its counters.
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
        for i in self.indexer.positions_from_hash(hash) {
            self.counters[i] = self.counters[i].saturating_add(C::one());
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
            .all(|i| self.counters[i] > C::zero())
    }

    /// An estimate of how many times `key` was inserted; see the type documentation.
    pub fn count<Q>(&self, key: &Q) -> C
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        self.count_hash(self.hash_one(key))
    }

    /// Like [`count`](Self::count), with a hash from [`hash_one`](Self::hash_one).
    pub fn count_hash(&self, hash: u64) -> C {
        self.indexer
            .positions_from_hash(hash)
            .map(|i| self.counters[i])
            .min()
            .unwrap_or(C::zero())
    }

    /// Removes one occurrence of `key`; returns `false` if it is absent.
    ///
    /// Remove only keys that were inserted, or false negatives may follow.
    pub fn remove<Q>(&mut self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        let hash = self.hash_one(key);
        self.remove_hash(hash)
    }

    /// Like [`remove`](Self::remove), with a hash from [`hash_one`](Self::hash_one).
    pub fn remove_hash(&mut self, hash: u64) -> bool {
        if self.count_hash(hash) == C::zero() {
            false
        } else {
            for i in self.indexer.positions_from_hash(hash) {
                if self.counters[i] != C::max_value() {
                    self.counters[i] = self.counters[i].saturating_sub(C::one());
                }
            }
            true
        }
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
            return Err(FilterError::IncompatibleFilters);
        }
        for (i, val) in self.counters.iter_mut().enumerate() {
            *val = val.saturating_add(other.counters[i])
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
        for (i, val) in self.counters.iter_mut().enumerate() {
            *val = (*val).min(other.counters[i])
        }
        Ok(())
    }

    /// Removes every key, keeping the allocation.
    pub fn clear(&mut self) {
        self.counters.iter_mut().for_each(|v| *v = C::zero());
    }

    /// Returns `true` if no key has been inserted.
    pub fn is_empty(&self) -> bool {
        self.counters.iter().all(|val| *val == C::zero())
    }

    /// The size of the counter array in bits.
    pub fn num_bits(&self) -> usize {
        self.indexer.size() * self.counter_bits() as usize
    }

    /// The number of positions used for each key (`k`).
    pub fn num_hashes(&self) -> u32 {
        self.indexer.k()
    }

    /// The fraction of counters greater than zero, from 0 to 1.
    pub fn fill_ratio(&self) -> f64 {
        self.nonzero() as f64 / self.counters.len() as f64
    }

    /// An estimate of the number of distinct keys; infinite if the filter is full.
    pub fn estimated_len(&self) -> f64 {
        len_estimate(self.indexer.size(), self.indexer.k(), self.nonzero())
    }

    /// An estimate of the current false positive rate.
    pub fn estimated_fpr(&self) -> f64 {
        fpr_estimate(self.fill_ratio(), self.indexer.k())
    }

    /// The number of counters stuck at the maximum of `C`.
    pub fn saturated_counters(&self) -> usize {
        self.count_equal(C::max_value())
    }

    /// The width of a counter in bits.
    pub fn counter_bits(&self) -> u32 {
        C::zero().count_zeros()
    }
}

#[sealed]
impl<T, C: PrimInt + Unsigned, S: BuildHasher + Clone> crate::filters::traits::FromBuilder
    for SpectralBloomFilter<T, C, S>
{
    type Hasher = S;

    fn from_builder(n: usize, builder: &FilterBuilder<S>) -> Result<Self, FilterError> {
        let indexer = Indexer::with_rate(n, builder.fpr, builder.hasher.clone())?;
        builder.check_budget(indexer.size(), size_of::<C>())?;
        Ok(Self {
            counters: vec![C::zero(); indexer.size()],
            indexer,
            _marker: PhantomData,
        })
    }
}

impl_insert!([T, C: PrimInt + Unsigned, S: BuildHasher] SpectralBloomFilter<T, C, S>);

impl_membership!([T, C: PrimInt + Unsigned, S: BuildHasher] SpectralBloomFilter<T, C, S>);

impl<T, C: PrimInt + Unsigned, S: BuildHasher> Countable<T> for SpectralBloomFilter<T, C, S> {
    type Count = C;
    fn count<Q>(&self, key: &Q) -> C
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        Self::count(self, key)
    }

    fn count_hash(&self, hash: u64) -> C {
        Self::count_hash(self, hash)
    }
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher> Removable<T> for SpectralBloomFilter<T, C, S> {
    fn remove<Q>(&mut self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        Self::remove(self, key)
    }

    fn remove_hash(&mut self, hash: u64) -> bool {
        Self::remove_hash(self, hash)
    }
}

impl_set_ops!([T, C: PrimInt + Unsigned, S: BuildHasher + PartialEq] SpectralBloomFilter<T, C, S>);

impl_clear!([T, C: PrimInt + Unsigned, S: BuildHasher] SpectralBloomFilter<T, C, S>);

impl_inspectable!([T, C: PrimInt + Unsigned, S: BuildHasher] SpectralBloomFilter<T, C, S>);

impl<T, C: PrimInt + Unsigned, S: BuildHasher + Clone> Clone for SpectralBloomFilter<T, C, S> {
    fn clone(&self) -> Self {
        Self {
            counters: self.counters.clone(),
            indexer: self.indexer.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher> std::fmt::Display for SpectralBloomFilter<T, C, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "m: {}, k: {}, counters greater than zero: {:.2}%",
            self.indexer.size(),
            self.indexer.k(),
            self.fill_ratio() * 100.0
        )
    }
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher + std::fmt::Debug> std::fmt::Debug
    for SpectralBloomFilter<T, C, S>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpectralBloomFilter")
            .field("indexer", &self.indexer)
            .field("fill_ratio", &self.fill_ratio())
            .field("saturated", &self.saturated_counters())
            .finish_non_exhaustive()
    }
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher + PartialEq> PartialEq
    for SpectralBloomFilter<T, C, S>
{
    fn eq(&self, other: &Self) -> bool {
        self.indexer == other.indexer && self.counters == other.counters
    }
}

impl<T, C: PrimInt + Unsigned, S: BuildHasher + PartialEq> Eq for SpectralBloomFilter<T, C, S> {}

impl<T: Hash, C: PrimInt + Unsigned, S: BuildHasher> Extend<T> for SpectralBloomFilter<T, C, S> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(&item);
        }
    }
}

impl<'a, T: Hash, C: PrimInt + Unsigned, S: BuildHasher> Extend<&'a T>
    for SpectralBloomFilter<T, C, S>
{
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(item)
        }
    }
}
