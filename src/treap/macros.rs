//! Trait implementations that only forward to the inherent methods.
//!
//! Every macro takes the generic parameters in brackets, then the type.

macro_rules! impl_membership {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::treap::traits::Membership<T> for $ty {
            fn contains<Q>(&self, key: &Q) -> bool
            where
                T: std::borrow::Borrow<Q>,
                Q: std::cmp::Ord + ?Sized,
            {
                Self::contains(self, key)
            }
        }
    };
}

macro_rules! impl_clear {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::treap::traits::Clear for $ty {
            fn clear(&mut self) {
                Self::clear(self);
            }
        }
    };
}

macro_rules! impl_inspectable {
    ([$($g:tt)*] $ty:ty) => {
        impl<$($g)*> $crate::treap::traits::Inspectable for $ty {
            fn is_empty(&self) -> bool {
                Self::is_empty(self)
            }

            fn len(&self) -> usize {
                Self::len(self)
            }
        }
    };
}
