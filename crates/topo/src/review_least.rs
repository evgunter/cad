//! Review only: what the record of a least along a segment leaves open.
use super::*;
use geom_core::k_stats::{Bracket, review};

/// Segments through an edge's own middle, or by it: the answer and what its
/// record leaves open, here and as the base read it.
#[test]
fn review_a_least_through_the_apex_leaves_a_question_open() {
    let z = band().zero();
    let mut n = [0usize; 4];
    for trough in [false, true] {
        for a in [(-0.5, -0.5, -0.5), (0.0, -1.0, 0.0), (-1.0, 0.0, 0.0), (-1.0, 0.3, 1.0), (0.2, 0.4, 0.9)] {
            for off in [0.0, 0.3 * z, 0.9 * z, 5.0 * z, 30.0 * z] {
                let at = |s: f64| pt::<f64>(a.0 * s + off, a.1 * s, a.2 * s);
                let link = edge::<f64>(trough, 0.0);
                let read = |base: bool| {
                    review::BASE.with(|b| b.set(base));
                    let bracket = Bracket::open();
                    let got = link.lowest_on((at(1.0), at(-1.0)), band());
                    let log = bracket.finish();
                    review::BASE.with(|b| b.set(false));
                    (got.ok(), log)
                };
                let ((new, nl), (old, ol)) = (read(false), read(true));
                assert_eq!(new, old, "the answer");
                n[0] += usize::from(new.is_some());
                n[1] += usize::from(new.is_some() && !ol.left_open().any());
                let bad = new.is_some() && !ol.left_open().any() && nl.left_open().any();
                n[2] += usize::from(bad);
                if bad {
                    eprintln!("REVIEW least: trough {trough} along {a:?} off {off:e}: {new:?}, here {:?} with {} verdicts, on the base {:?} with {}", nl.left_open(), nl.verdicts.len(), ol.left_open(), ol.verdicts.len());
                }
            }
        }
    }
    eprintln!("REVIEW least eps {:e}: answered, closed on the base, of those open here: {n:?}", z);
}
