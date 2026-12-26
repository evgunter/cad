//! **A rim's cuts, drawn**: that nothing read of them rests on which comes
//! first, and that the two lanes read one touch. The kinds each draw may
//! meet are written out in `super::first_cut_rows` and `super::cover_rows`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::cover_rows::unit_rim;
use super::first_cut_rows::{Pose, read};
use super::*;
use geom_core::Tol;

// Gated to the rim's reading, the containment door that reads a piece, and
// the fixtures.
test_utils::gated_to![
    "crates/topo/src/rim_wedge.rs",
    "crates/topo/src/contain.rs",
    "crates/topo/src/census/curved.rs",
    "crates/topo/src/test_support_fixtures.rs",
];

fn poses(n: usize, band: Band) -> Vec<Pose> {
    let mut draws = test_utils::fuzz::start("rim_wedge::a_touch_rests_on_no_first_cut");
    let mut arc = |from: Option<f64>| {
        let lo = from.unwrap_or_else(|| draws.range(0.0, 6.0));
        (lo, lo + draws.range(0.5, 5.5))
    };
    (0..n)
        .map(|draw| {
            let one = arc(None);
            if draw % 2 == 0 {
                // One that starts where the first one stops, in band of
                // it, or anywhere, run the first one's way or the other.
                let start = [Some(one.1), Some(one.1 + 3.0 * band.zero()), None];
                let (lo, hi) = arc(start[draw / 4 % 3]);
                if draw % 4 == 0 {
                    Pose::Arcs(one, 1.0, (lo, hi))
                } else {
                    Pose::Arcs(one, -1.0, (-hi, -lo))
                }
            } else {
                let off = [0.0, 20.0 * band.escalate(), 3.0 * band.zero()][draw / 2 % 3];
                let corner = |t: f64, r: f64| (r * t.cos(), r * t.sin());
                let (t, to) = arc(None);
                Pose::Block(
                    one,
                    [
                        corner(t, 1.0 + off),
                        corner(t + 1.5, 2.0),
                        corner(t + 3.0, 1.0),
                        corner(t + 4.5, 0.3 + 0.3 * (to - t)),
                    ],
                )
            }
        })
        .collect()
}

/// **The places a rim is cut at are the same whichever cut comes
/// first**: seeded lists of cuts, some twice over or within the zero of
/// another, one at the rim's own seam, each list read from every cut in
/// it. The places come in one order round the rim, each cut at the same
/// one; and two cuts whose gap is in band refuse on it from every cut.
/// At `f64` and at `Interval` alike.
#[test]
fn the_places_of_a_rims_cuts_rest_on_no_zero() {
    fn read<T: Decide>(angles: &[f64], band: Band) -> Result<Vec<usize>, RimWedgeRead> {
        let rim = unit_rim::<T>();
        let cuts: Vec<_> = angles
            .iter()
            .map(|&s| rim.point_at(T::from_f64(s)))
            .collect();
        CutOrder::over(rim, &cuts, band)
            .map(|places| places.of_cut)
            .map_err(|why| why.decision())
    }
    let band = Band::linear(Tol::witness()).unwrap();
    let mut draws = test_utils::fuzz::start("rim_wedge::the_places_of_a_rims_cuts_rest_on_no_zero");
    for draw in 0..test_utils::fuzz::scaled(64) {
        // One at the seam and the rest each in a sector of its own, off
        // its ends, in no order.
        let n = draws.below(5) + 2;
        let sector = core::f64::consts::TAU / n as f64;
        let mut angles = vec![0.0];
        for i in 1..n {
            let to = draws.below(angles.len() + 1);
            angles.insert(to, sector * (i as f64 + draws.range(0.25, 0.75)));
        }
        let beside = angles[draws.below(angles.len())];
        // The same place again, one within the zero of it, and one in
        // the band of it.
        let off = [0.0, 0.5 * band.zero(), 0.5 * band.escalate()][draw % 3];
        angles.push(beside + off);
        let n = angles.len();
        for first in 0..n {
            let mut turned = angles.clone();
            turned.rotate_left(first);
            let got = read::<f64>(&turned, band);
            assert_eq!(
                got,
                read::<geom_core::Interval>(&turned, band),
                "the two lanes part at {turned:?}"
            );
            if draw % 3 == 2 {
                assert_eq!(got, Err(RimWedgeRead::CoverPlace), "{turned:?}");
                continue;
            }
            let mut place = got.unwrap_or_else(|e| panic!("{turned:?}: {e:?}"));
            place.rotate_right(first);
            // Counted on from the seam's own place, round the rim.
            let places = n - 1;
            let seam = angles.iter().position(|&s| s == 0.0).unwrap();
            let turn = place[seam];
            let place: Vec<_> = place.iter().map(|p| (p + places - turn) % places).collect();
            let want: Vec<_> = angles
                .iter()
                .map(|&s| {
                    angles[..places]
                        .iter()
                        .filter(|&&t| t + 2.0 * band.zero() < s)
                        .count()
                })
                .collect();
            assert_eq!(place, want, "from cut {first} of {angles:?}");
        }
    }
}

/// **A touch has one answer and one record, whichever cut the rim is read
/// round from**: two caps that ride the unit rim, drawn, and a cap and a
/// block across the rim, some of whose corners stand on it or in band of
/// it. Read from each of the first face's cuts, with the two faces in
/// both orders. What the record holds of which place comes first is the
/// sort's own, and left out, as is what a refusal had decided before the
/// reading it stops on.
#[test]
fn a_touch_rests_on_no_first_cut() {
    let band = Band::linear(Tol::witness()).unwrap();
    for pose in poses(test_utils::fuzz::scaled(48), band) {
        for flipped in [false, true] {
            let mut first = None;
            for k in 0.. {
                let Some((got, open, verdicts)) = read::<f64>(&pose, flipped, k, band) else {
                    break;
                };
                let mut verdicts: Vec<_> = verdicts
                    .iter()
                    .filter(|v| got.is_ok() && v.predicate != RimWedgeRead::CoverOrder.erased())
                    .map(|v| format!("{v:?}"))
                    .collect();
                verdicts.sort_unstable();
                let got = (got, open, verdicts);
                let first = first.get_or_insert_with(|| got.clone());
                assert_eq!(&got, first, "{pose:?}, from cut {k}");
            }
        }
    }
}

/// **The two lanes read one touch**: the same poses at `Interval`. Where
/// it leaves nothing open it holds the answer `f64` gives, and its record,
/// verdict for verdict.
#[test]
fn a_touch_over_an_enclosure_has_its_members_record() {
    let band = Band::linear(Tol::witness()).unwrap();
    for pose in poses(test_utils::fuzz::scaled(48), band) {
        for flipped in [false, true] {
            let Some(boxed) = read::<geom_core::Interval>(&pose, flipped, 0, band) else {
                continue;
            };
            if boxed.1 == 0 {
                let member = read::<f64>(&pose, flipped, 0, band);
                assert_eq!(member.as_ref(), Some(&boxed), "{pose:?}, {flipped}");
            }
        }
    }
}
