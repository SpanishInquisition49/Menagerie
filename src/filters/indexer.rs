use std::hash::{BuildHasher, Hash};

use crate::filters::error::FilterError;

const OVERHEAD: f64 = 1.10;
const MAX_POSITIONS: u32 = 16;

pub(crate) const BLOCK_BITS: usize = 512;
pub(crate) const BLOCK_WORDS: usize = BLOCK_BITS / 64;

#[inline(always)]
fn reduce(x: u64, n: usize) -> usize {
    ((u128::from(x) * n as u128) >> 64) as usize
}

#[inline(always)]
fn second(h: u64) -> u64 {
    h.rotate_left(32).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1
}

/// Checks the parameters and returns the bits of an optimal Bloom filter.
fn optimal_bits(n: usize, p: f64) -> Result<f64, FilterError> {
    if n == 0 {
        return Err(FilterError::InvalidKeyEstimation);
    }
    if !(p > 0.0 && p < 1.0) {
        return Err(FilterError::InvalidFalsePositiveRate);
    }
    let ln2 = std::f64::consts::LN_2;
    Ok((-(n as f64) * p.ln() / (ln2 * ln2)).ceil())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Indexer<S> {
    size: usize,
    positions: u32,
    hasher: S,
}

impl<S: BuildHasher> Indexer<S> {
    pub fn with_rate(n: usize, p: f64, hasher: S) -> Result<Self, FilterError> {
        let size = optimal_bits(n, p)? as usize;
        let positions = ((size as f64 / n as f64) * std::f64::consts::LN_2)
            .round()
            .max(1.0) as u32;
        Ok(Self {
            size: size.max(512),
            positions,
            hasher,
        })
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn k(&self) -> u32 {
        self.positions
    }

    #[inline(always)]
    pub fn hash_one<Q: Hash + ?Sized>(&self, key: &Q) -> u64 {
        self.hasher.hash_one(key)
    }

    #[inline]
    pub fn positions_from_hash(&self, hash: u64) -> impl Iterator<Item = usize> + use<S> {
        let mut x = hash;
        let mut y = second(x);
        let size = self.size;
        (0..u64::from(self.positions)).map(move |i| {
            let pos = reduce(x, size);
            x = x.wrapping_add(y);
            y = y.wrapping_add(i);
            pos
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct BlockedIndexer<S> {
    num_blocks: usize,
    positions: u32,
    hasher: S,
}

impl<S: BuildHasher> BlockedIndexer<S> {
    pub fn with_rate(n: usize, p: f64, hasher: S) -> Result<Self, FilterError> {
        let bits = optimal_bits(n, p)? * OVERHEAD;
        let num_blocks = ((bits / BLOCK_BITS as f64).ceil() as usize).max(1);
        let total_bits = num_blocks as f64 * BLOCK_BITS as f64;
        let positions = (total_bits / n as f64 * std::f64::consts::LN_2)
            .round()
            .clamp(1.0, f64::from(MAX_POSITIONS)) as u32;
        if num_blocks > usize::MAX / BLOCK_BITS {
            return Err(FilterError::ExceedsMemoryBudget);
        }

        Ok(Self {
            num_blocks,
            positions,
            hasher,
        })
    }

    pub fn num_blocks(&self) -> usize {
        self.num_blocks
    }

    pub fn num_bits(&self) -> usize {
        self.num_blocks * BLOCK_BITS
    }

    pub fn k(&self) -> u32 {
        self.positions
    }

    #[inline(always)]
    pub fn hash_one<Q: Hash + ?Sized>(&self, key: &Q) -> u64 {
        self.hasher.hash_one(key)
    }

    #[inline(always)]
    pub fn bits_from_hash(&self, hash: u64) -> (usize, impl Iterator<Item = usize> + use<S>) {
        let block = reduce(hash, self.num_blocks);
        let mut x = second(hash);
        let bits = (0..self.positions).map(move |_| {
            x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            (x >> (64 - BLOCK_BITS.trailing_zeros())) as usize
        });
        (block, bits)
    }

    #[inline(always)]
    pub fn probe_from_hash(&self, hash: u64) -> (usize, [u64; BLOCK_WORDS]) {
        let (block, bits) = self.bits_from_hash(hash);
        let mut mask = [0u64; BLOCK_WORDS];
        for bit in bits {
            mask[bit / 64] |= 1 << (bit % 64);
        }
        (block, mask)
    }
}
