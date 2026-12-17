//! Public API of the filters.
//!
//! The tests fix the seed of the default hasher, so the false positive rates
//! measured here are the same at every run.

use std::hash::{BuildHasherDefault, DefaultHasher};
use std::thread;

use menagerie::filters::{
    atomic::AtomicBloomFilter,
    blocked::BlockedBloomFilter,
    bloom::BloomFilter,
    error::FilterError,
    filterbuilder::FilterBuilder,
    traits::{Clear, Insert, Membership, SetOps},
};

/// A builder with a fixed seed.
fn builder() -> FilterBuilder {
    FilterBuilder::new().with_seed(42)
}

#[test]
fn builders_draw_different_seeds() {
    let first: BloomFilter<u64> = FilterBuilder::new().build(100).unwrap();
    let second: BloomFilter<u64> = FilterBuilder::new().build(100).unwrap();
    assert!(!first.is_compatible(&second));
}

/// Tests that every filter must pass.
macro_rules! common_tests {
    ($module:ident, $filter:ident, [$($counter:ty)?]) => {
        mod $module {
            #![allow(unused_mut)]
            use super::*;

            fn filled(keys: std::ops::Range<u64>) -> $filter<u64> {
                let mut filter: $filter<u64> = builder().build(1_000).unwrap();
                filter.extend(keys);
                filter
            }

            fn false_positive_rate(filter: &$filter<u64>) -> f64 {
                let absent = 1_000_000..1_200_000u64;
                let count = absent.clone().count();
                absent.filter(|key| filter.contains(key)).count() as f64 / count as f64
            }

            #[test]
            fn a_new_filter_is_empty() {
                let filter = filled(0..0);
                assert!(filter.is_empty());
                assert_eq!(filter.fill_ratio(), 0.0);
                assert!((0..1_000u64).all(|key| !filter.contains(&key)));
            }

            #[test]
            fn there_are_no_false_negatives() {
                let filter = filled(0..1_000);
                assert!(!filter.is_empty());
                assert!((0..1_000u64).all(|key| filter.contains(&key)));
            }

            #[test]
            fn the_false_positive_rate_is_close_to_the_target() {
                let rate = false_positive_rate(&filled(0..1_000));
                assert!(rate < 0.015, "rate {rate}");
            }

            #[test]
            fn a_lower_target_gives_fewer_false_positives() {
                let precise = builder().with_false_positive_rate(0.001);
                let mut filter: $filter<u64> = precise.build(1_000).unwrap();
                filter.extend(0..1_000u64);
                let rate = false_positive_rate(&filter);
                assert!(rate < 0.002, "rate {rate}");
                assert!(filter.num_bits() > filled(0..0).num_bits());
                assert!(filter.num_hashes() > filled(0..0).num_hashes());
            }

            #[test]
            fn the_estimates_are_close_to_the_truth() {
                let filter = filled(0..1_000);
                let len = filter.estimated_len();
                assert!((900.0..1_100.0).contains(&len), "len {len}");
                let rate = filter.estimated_fpr();
                assert!((0.003..0.02).contains(&rate), "rate {rate}");
                assert!((0.3..0.7).contains(&filter.fill_ratio()));
            }

            #[test]
            fn clear_removes_every_key_and_keeps_the_size() {
                let mut filter = filled(0..1_000);
                let bits = filter.num_bits();
                filter.clear();
                assert!(filter.is_empty());
                assert_eq!(filter.num_bits(), bits);
                filter.insert(&1);
                assert!(filter.contains(&1));
            }

            #[test]
            fn keys_can_be_borrowed() {
                let mut filter: $filter<String> = builder().build(100).unwrap();
                filter.insert("rust");
                filter.extend(["go".to_string()].iter());
                assert!(filter.contains("rust"));
                assert!(filter.contains(&"go".to_string()));
            }

            #[test]
            fn the_hash_methods_match_the_key_methods() {
                let mut by_key = filled(0..0);
                let mut by_hash = filled(0..0);
                for key in 0..500u64 {
                    by_key.insert(&key);
                    let hash = by_hash.hash_one(&key);
                    by_hash.insert_hash(hash);
                }
                assert!(by_key == by_hash);
                assert!((0..2_000u64).all(|key| {
                    by_key.contains(&key) == by_key.contains_hash(by_key.hash_one(&key))
                }));
            }

            #[test]
            fn a_clone_is_equal_and_independent() {
                let original = filled(0..100);
                let mut copy = original.clone();
                assert!(copy == original);
                copy.extend(100..200u64);
                assert!(copy != original);
            }

            #[test]
            fn the_union_holds_the_keys_of_both() {
                let mut union = filled(0..300);
                union.union_with(&filled(300..600)).unwrap();
                assert!((0..600u64).all(|key| union.contains(&key)));
            }

            #[test]
            fn the_intersection_holds_the_common_keys() {
                let mut common = filled(0..600);
                common.intersect_with(&filled(300..900)).unwrap();
                assert!((300..600u64).all(|key| common.contains(&key)));
                let kept = (0..300u64).filter(|key| common.contains(key)).count();
                assert!(kept < 30, "kept {kept}");
            }

            #[test]
            fn filters_with_different_parameters_cannot_be_combined() {
                let other_size: $filter<u64> = builder().build(2_000).unwrap();
                let other_seed: $filter<u64> =
                    builder().with_seed(7).build(1_000).unwrap();
                for other in [other_size, other_seed] {
                    let mut filter = filled(0..100);
                    assert!(!filter.is_compatible(&other));
                    assert_eq!(
                        filter.union_with(&other),
                        Err(FilterError::IncompatibleFilters)
                    );
                    assert_eq!(
                        filter.intersect_with(&other),
                        Err(FilterError::IncompatibleFilters)
                    );
                    assert!(filter == filled(0..100));
                }
            }

            #[test]
            fn invalid_parameters_are_rejected() {
                let build = |builder: FilterBuilder, n| builder.build::<$filter<u64>>(n).err();
                assert_eq!(
                    build(builder(), 0),
                    Some(FilterError::InvalidKeyEstimation)
                );
                for rate in [0.0, 1.0, -0.1, 1.5, f64::NAN] {
                    let precise = builder().with_false_positive_rate(rate);
                    assert_eq!(
                        build(precise, 100),
                        Some(FilterError::InvalidFalsePositiveRate),
                        "rate {rate}"
                    );
                }
                assert_eq!(
                    build(builder().with_max_bytes(16), 1_000),
                    Some(FilterError::ExceedsMemoryBudget)
                );
                assert_eq!(
                    build(builder(), usize::MAX),
                    Some(FilterError::ExceedsMemoryBudget)
                );
            }

            #[test]
            fn the_hasher_can_be_replaced() {
                let builder = builder()
                    .with_hasher(BuildHasherDefault::<DefaultHasher>::default());
                let mut filter: $filter<u64, $($counter,)? BuildHasherDefault<DefaultHasher>> =
                    builder.build(1_000).unwrap();
                filter.extend(0..1_000u64);
                assert!((0..1_000u64).all(|key| filter.contains(&key)));
            }
        }
    };
}

common_tests!(classic, BloomFilter, []);
common_tests!(blocked, BlockedBloomFilter, []);
common_tests!(atomic, AtomicBloomFilter, []);

/// Inserts, queries, combines and empties a filter through the traits.
fn use_traits<F: Insert<u64> + Membership<u64> + SetOps + Clear>(mut first: F, mut second: F) {
    first.insert(&1);
    second.insert(&2);
    first.union_with(&second).unwrap();
    assert!(first.contains(&1) && first.contains(&2));
    first.clear();
    assert!(!first.contains(&1));
}

#[test]
fn the_filters_work_through_the_traits() {
    let builder = builder();
    let classic = || builder.build::<BloomFilter<u64>>(100).unwrap();
    use_traits(classic(), classic());
    let blocked = || builder.build::<BlockedBloomFilter<u64>>(100).unwrap();
    use_traits(blocked(), blocked());
}

#[test]
fn a_shared_atomic_filter_works_through_the_traits() {
    fn insert_and_find<F: Insert<u64> + Membership<u64>>(mut filter: F) {
        filter.insert(&1);
        assert!(filter.contains(&1));
    }
    let filter: AtomicBloomFilter<u64> = builder().build(100).unwrap();
    insert_and_find(&filter);
    assert!(filter.contains(&1));
}

#[test]
fn threads_can_share_an_atomic_filter() {
    let builder = builder();
    let shared: AtomicBloomFilter<u64> = builder.build(40_000).unwrap();
    thread::scope(|scope| {
        for t in 0..4u64 {
            let shared = &shared;
            scope.spawn(move || {
                for key in t * 10_000..(t + 1) * 10_000 {
                    shared.insert(&key);
                    assert!(shared.contains(&key));
                }
            });
        }
    });
    // No bit is lost: the result is the same as with one thread.
    let mut sequential: BloomFilter<u64> = builder.build(40_000).unwrap();
    sequential.extend(0..40_000u64);
    assert_eq!(shared.snapshot(), sequential);
}

#[test]
fn a_shared_union_adds_the_keys() {
    let builder = builder();
    let first: AtomicBloomFilter<u64> = builder.build(1_000).unwrap();
    let second: AtomicBloomFilter<u64> = builder.build(1_000).unwrap();
    first.insert(&1);
    second.insert(&2);
    first.union_shared(&second).unwrap();
    assert!(first.contains(&1) && first.contains(&2));
}

#[test]
fn classic_and_atomic_filters_convert_into_each_other() {
    let mut classic: BloomFilter<u64> = builder().build(1_000).unwrap();
    classic.extend(0..500u64);
    let atomic = AtomicBloomFilter::from(classic.clone());
    assert_eq!(atomic.snapshot(), classic);
    assert_eq!(BloomFilter::from(atomic.clone()), classic);
    assert_eq!(atomic.into_bloom_filter(), classic);
}

#[cfg(feature = "spectral")]
mod spectral {
    use super::*;
    use menagerie::filters::{
        spectral::SpectralBloomFilter,
        traits::{Countable, Removable},
    };

    common_tests!(common, SpectralBloomFilter, [u16]);

    fn new<C>() -> SpectralBloomFilter<u64, C>
    where
        C: num_traits::PrimInt + num_traits::Unsigned,
    {
        builder().build(1_000).unwrap()
    }

    #[test]
    fn counts_are_never_underestimated() {
        let mut filter = new::<u16>();
        for key in 0..500u64 {
            for _ in 0..=key % 4 {
                filter.insert(&key);
            }
        }
        let exact = (0..500u64)
            .filter(|key| {
                let expected = (key % 4) as u16 + 1;
                assert!(filter.count(key) >= expected, "key {key}");
                filter.count(key) == expected
            })
            .count();
        assert!(exact > 480, "exact {exact}");
    }

    #[test]
    fn remove_takes_one_occurrence_at_a_time() {
        let mut filter = new::<u16>();
        filter.insert(&1);
        filter.insert(&1);
        assert_eq!(filter.count(&1), 2);
        assert!(filter.remove(&1));
        assert!(filter.contains(&1));
        assert!(filter.remove(&1));
        assert!(!filter.contains(&1));
        assert!(filter.is_empty());
        assert!(!filter.remove(&1));
    }

    #[test]
    fn removing_some_keys_keeps_the_others() {
        let mut filter = new::<u16>();
        filter.extend(0..1_000u64);
        for key in 0..500u64 {
            assert!(filter.remove(&key));
        }
        assert!((500..1_000u64).all(|key| filter.contains(&key)));
        let left = (0..500u64).filter(|key| filter.contains(key)).count();
        assert!(left < 30, "left {left}");
    }

    #[test]
    fn a_saturated_counter_stays_at_the_maximum() {
        let mut filter = new::<u8>();
        assert_eq!(filter.saturated_counters(), 0);
        for _ in 0..300 {
            filter.insert(&1);
        }
        assert_eq!(filter.count(&1), u8::MAX);
        assert!(filter.saturated_counters() > 0);
        for _ in 0..300 {
            filter.remove(&1);
        }
        assert_eq!(filter.count(&1), u8::MAX);
    }

    #[test]
    fn the_union_adds_and_the_intersection_takes_the_minimum() {
        let mut twice = new::<u16>();
        let mut once = new::<u16>();
        twice.extend([1u64, 1]);
        once.insert(&1);

        let mut union = twice.clone();
        union.union_with(&once).unwrap();
        assert_eq!(union.count(&1), 3);

        twice.intersect_with(&once).unwrap();
        assert_eq!(twice.count(&1), 1);
    }

    #[test]
    fn the_size_counts_the_width_of_the_counters() {
        let narrow = new::<u8>();
        let wide = new::<u32>();
        assert_eq!((narrow.counter_bits(), wide.counter_bits()), (8, 32));
        assert_eq!(wide.num_bits(), 4 * narrow.num_bits());
    }

    #[test]
    fn counting_and_removal_work_through_the_traits() {
        fn check<F: Insert<u64> + Countable<u64, Count = u16> + Removable<u64>>(mut filter: F) {
            filter.insert(&1);
            assert_eq!(filter.count(&1), 1);
            assert!(filter.remove(&1));
            assert_eq!(filter.count(&1), 0);
        }
        check(new::<u16>());
        let filter = || new::<u16>();
        use_traits(filter(), filter());
    }
}
