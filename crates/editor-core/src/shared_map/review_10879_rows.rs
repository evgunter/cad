//! **Review of PR 10879**: a shared map against plain maps, over random
//! writes to random copies of copies, any of them dropped between.

#![allow(clippy::expect_used)]

use std::collections::BTreeMap;

use test_utils::fuzz::Rng;

use super::SharedMap;

type Pair = (SharedMap<u32, u32>, BTreeMap<u32, u32>);

/// Two of the maps, compared every way they can be.
fn compares(a: &Pair, b: &Pair) {
    let same = a.1 == b.1;
    assert_eq!(a.0 == b.0, same, "{:?} {:?}", a.0, b.0);
    assert_eq!(a.0.same_by(&b.0, |v, w| v == w), same);
    assert_eq!(b.0.same_by(&a.0, |v, w| v == w), same);
}

#[test]
fn copies_of_copies_read_as_plain_maps() {
    let mut rng = Rng::from_seed(10879);
    for _ in 0..300 {
        let start: BTreeMap<u32, u32> = (0..6).map(|k| (2 * k, k)).collect();
        let mut held: Vec<Pair> = vec![(SharedMap::from(start.clone()), start)];
        for step in 0..60 {
            let at = rng.below(held.len());
            let key = u32::try_from(rng.below(14)).expect("small");
            match rng.below(6) {
                0 => {
                    let copy = held[at].clone();
                    held.push(copy);
                }
                1 if held.len() > 1 => drop(held.swap_remove(at)),
                2 => {
                    held[at].0.remove(&key);
                    held[at].1.remove(&key);
                }
                3 => {
                    let (shared, plain) = &mut held[at];
                    let (a, b) = (shared.get_mut(&key), plain.get_mut(&key));
                    assert_eq!(a, b);
                    for value in [a, b].into_iter().flatten() {
                        *value += 1;
                    }
                }
                // Few values, so that two maps are often one.
                _ => {
                    held[at].0.insert(key, step % 2);
                    held[at].1.insert(key, step % 2);
                }
            }
            for (shared, plain) in &held {
                assert!(shared.iter().eq(plain.iter()), "{shared:?} {plain:?}");
                assert!(shared.keys().eq(plain.keys()));
                for key in 0..14 {
                    assert_eq!(shared.get(&key), plain.get(&key));
                    assert_eq!(shared.contains_key(&key), plain.contains_key(&key));
                }
            }
            let other = rng.below(held.len());
            compares(&held[0], &held[other]);
        }
    }
}
