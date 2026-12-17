use std::hash::BuildHasher;

use siphasher::sip::SipHasher13;

/// The default hasher of the filters: SipHash-1-3 keyed with a seed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DefaultBuildHasher {
    seed: u64,
}

impl BuildHasher for DefaultBuildHasher {
    type Hasher = SipHasher13;
    fn build_hasher(&self) -> Self::Hasher {
        SipHasher13::new_with_keys(self.seed, 0)
    }
}

impl DefaultBuildHasher {
    /// A hasher with the given seed.
    pub fn new(seed: u64) -> Self {
        Self { seed }
    }
}
