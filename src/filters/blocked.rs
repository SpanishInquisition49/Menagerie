use std::hash::BuildHasher;
use std::{borrow::Borrow, hash::Hash, marker::PhantomData};

use sealed::sealed;

use crate::filters::error::FilterError;
use crate::filters::{
    filterbuilder::FilterBuilder,
    hash::DefaultBuildHasher,
    indexer::{BLOCK_BITS, BLOCK_WORDS, BlockedIndexer},
    stats::{fpr_estimate, len_estimate},
};

/// A block of bits the size of a cache line: 8 × 64 = 512.
#[repr(align(64))]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Block([u64; BLOCK_WORDS]);

#[doc = include_str!("docs/blocked.md")]
pub struct BlockedBloomFilter<T, S = DefaultBuildHasher> {
    blocks: Vec<Block>,
    indexer: BlockedIndexer<S>,
    _marker: PhantomData<fn(&T)>,
}

impl<T, S: BuildHasher> BlockedBloomFilter<T, S> {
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
        let (block, mask) = self.indexer.probe_from_hash(hash);
        for (word, m) in self.blocks[block].0.iter_mut().zip(mask) {
            *word |= m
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
        let (block, mut bits) = self.indexer.bits_from_hash(hash);
        let words = &self.blocks[block].0;
        bits.all(|b| words[b / 64] & (1 << (b % 64)) != 0)
    }

    /// Removes every key, keeping the allocation.
    pub fn clear(&mut self) {
        self.blocks
            .iter_mut()
            .for_each(|block| block.0.iter_mut().for_each(|v| *v = 0));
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
        self.blocks
            .iter_mut()
            .zip(&other.blocks)
            .for_each(|(block, other)| block.0.iter_mut().zip(other.0).for_each(|(s, o)| *s |= o));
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
        self.blocks
            .iter_mut()
            .zip(&other.blocks)
            .for_each(|(block, other)| block.0.iter_mut().zip(other.0).for_each(|(b, o)| *b &= o));

        Ok(())
    }

    /// Returns `true` if no key has been inserted.
    pub fn is_empty(&self) -> bool {
        self.blocks
            .iter()
            .all(|block| block.0.iter().all(|b| *b == 0))
    }

    /// The size of the filter in bits.
    pub fn num_bits(&self) -> usize {
        self.indexer.num_bits()
    }

    /// The number of positions used for each key (`k`).
    pub fn num_hashes(&self) -> u32 {
        self.indexer.k()
    }

    /// The fraction of bits that are set, from 0 to 1.
    pub fn fill_ratio(&self) -> f64 {
        let ones: u64 = self.block_ones().map(u64::from).sum();
        ones as f64 / self.num_bits() as f64
    }

    /// An estimate of the number of distinct keys; infinite if the filter is full.
    pub fn estimated_len(&self) -> f64 {
        let k = self.num_hashes();
        self.block_ones()
            .map(|ones| len_estimate(BLOCK_BITS, k, ones as usize))
            .sum()
    }

    /// An estimate of the current false positive rate.
    pub fn estimated_fpr(&self) -> f64 {
        let k = self.num_hashes();
        let sum: f64 = self
            .block_ones()
            .map(|ones| fpr_estimate(f64::from(ones) / BLOCK_BITS as f64, k))
            .sum();
        sum / self.blocks.len() as f64
    }

    fn block_ones(&self) -> impl Iterator<Item = u32> + '_ {
        self.blocks
            .iter()
            .map(|block| block.0.iter().map(|w| w.count_ones()).sum())
    }
}

impl_insert!([T, S: BuildHasher] BlockedBloomFilter<T, S>);

impl_membership!([T, S: BuildHasher] BlockedBloomFilter<T, S>);

impl_clear!([T, S: BuildHasher] BlockedBloomFilter<T, S>);

impl_set_ops!([T, S: BuildHasher + PartialEq] BlockedBloomFilter<T, S>);

impl<T, S: BuildHasher + Clone> Clone for BlockedBloomFilter<T, S> {
    fn clone(&self) -> Self {
        Self {
            blocks: self.blocks.clone(),
            indexer: self.indexer.clone(),
            _marker: PhantomData,
        }
    }
}

impl_inspectable!([T, S: BuildHasher] BlockedBloomFilter<T, S>);

impl<T, S: BuildHasher> std::fmt::Display for BlockedBloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "m: {}, k: {}, bit set to one: {:.2}%",
            self.num_bits(),
            self.num_hashes(),
            self.fill_ratio() * 100.0
        )
    }
}

impl<T, S: BuildHasher + std::fmt::Debug> std::fmt::Debug for BlockedBloomFilter<T, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlockedBloomFilter")
            .field("indexer", &self.indexer)
            .field("fill_ratio", &self.fill_ratio())
            .finish_non_exhaustive()
    }
}

impl<T, S: BuildHasher + PartialEq> PartialEq for BlockedBloomFilter<T, S> {
    fn eq(&self, other: &Self) -> bool {
        self.indexer == other.indexer && self.blocks == other.blocks
    }
}
impl<T, S: BuildHasher + PartialEq> Eq for BlockedBloomFilter<T, S> {}

impl<T: Hash, S: BuildHasher> Extend<T> for BlockedBloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        iter.into_iter().for_each(|key| self.insert(&key));
    }
}

impl<'a, T: Hash + 'a, S: BuildHasher> Extend<&'a T> for BlockedBloomFilter<T, S> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        iter.into_iter().for_each(|key| self.insert(key));
    }
}

#[sealed]
impl<T, S: BuildHasher + Clone> crate::filters::traits::FromBuilder for BlockedBloomFilter<T, S> {
    type Hasher = S;

    fn from_builder(n: usize, builder: &FilterBuilder<S>) -> Result<Self, FilterError> {
        let indexer = BlockedIndexer::with_rate(n, builder.fpr, builder.hasher.clone())?;
        builder.check_budget(indexer.num_blocks(), size_of::<Block>())?;
        Ok(Self {
            blocks: vec![Block([0; BLOCK_WORDS]); indexer.num_blocks()],
            indexer,
            _marker: PhantomData,
        })
    }
}
