//! Trait implementations that only forward to the inherent methods.
//!
//! Every macro takes the generic parameters in brackets, then the type.

macro_rules! impl_insert {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::filters::traits::Insert<T> for $ty {
            fn insert<Q>(&mut self, key: &Q)
            where
                T: std::borrow::Borrow<Q>,
                Q: std::hash::Hash + ?Sized,
            {
                Self::insert(self, key);
            }

            fn insert_hash(&mut self, hash: u64) {
                Self::insert_hash(self, hash);
            }
        }
    };
}

macro_rules! impl_membership {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::filters::traits::Membership<T> for $ty {
            fn contains<Q>(&self, key: &Q) -> bool
            where
                T: std::borrow::Borrow<Q>,
                Q: std::hash::Hash + ?Sized,
            {
                Self::contains(self, key)
            }

            fn contains_hash(&self, hash: u64) -> bool {
                Self::contains_hash(self, hash)
            }
        }
    };
}

macro_rules! impl_set_ops {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::filters::traits::SetOps for $ty {
            fn is_compatible(&self, other: &Self) -> bool {
                Self::is_compatible(self, other)
            }

            fn union_with(
                &mut self,
                other: &Self,
            ) -> Result<(), $crate::filters::error::FilterError> {
                Self::union_with(self, other)
            }

            fn intersect_with(
                &mut self,
                other: &Self,
            ) -> Result<(), $crate::filters::error::FilterError> {
                Self::intersect_with(self, other)
            }
        }
    };
}

macro_rules! impl_clear {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::filters::traits::Clear for $ty {
            fn clear(&mut self) {
                Self::clear(self);
            }
        }
    };
}

macro_rules! impl_inspectable {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::filters::traits::Inspectable for $ty {
            fn is_empty(&self) -> bool {
                Self::is_empty(self)
            }

            fn num_bits(&self) -> usize {
                Self::num_bits(self)
            }

            fn num_hashes(&self) -> u32 {
                Self::num_hashes(self)
            }

            fn fill_ratio(&self) -> f64 {
                Self::fill_ratio(self)
            }

            fn estimated_len(&self) -> f64 {
                Self::estimated_len(self)
            }

            fn estimated_fpr(&self) -> f64 {
                Self::estimated_fpr(self)
            }
        }
    };
}
