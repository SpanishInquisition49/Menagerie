//! Degenerate trees: with caller-chosen priorities a `Treap` can be a path.
//! No operation may recurse on it, or the stack overflows.

use menagerie::Treap;

const N: u32 = 300_000;

// Decreasing priorities: each key becomes the new root, so the treap is a path built in O(n).
fn left_path() -> Treap<u32, u32> {
    let mut treap = Treap::new();
    for key in 0..N {
        treap.insert(key, N - key).unwrap();
    }
    treap
}

#[test]
fn every_operation_on_a_path() {
    let mut treap = left_path();
    assert_eq!(treap.get(&0), Some(&0));
    let copy = treap.clone();
    assert!(treap.insert(N, N + 5).is_ok()); // goes to the bottom
    assert!(treap.insert(0, 1).is_err());
    assert_eq!(treap.remove(&(N / 2)), Some(N / 2));
    let greater = treap.split_off(&(N / 3));
    let joined = Treap::join(treap, greater).unwrap();
    assert_eq!(joined.iter().count(), N as usize);
    assert!(Treap::join(joined, copy.clone()).is_err()); // drops both
    let mut emptied = copy.clone();
    emptied.clear();
    assert!(emptied.is_empty());
    let mut half = copy.into_iter();
    half.next();
    drop(half);
}
