//! **Two faces on one carrier are glued only where they meet**, and a leaf
//! that certifies holds no member glued otherwise.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestPolicy, Body, BooleanResult, SurfaceKey};

type Corners<'a> = &'a [(f64, f64)];

/// A prism over `sides`, `z` in `heights`, moved by `by` along `x`.
fn prism<T: AtRestPolicy + Decide + Bounds>(
    sides: Corners<'_>,
    heights: (f64, f64),
    by: T,
) -> T::Finished {
    let tol = Tol::witness();
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| Point3::new(k(x) + by, k(y), k(z));
    prism_ops(&mut body, sides, heights, at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    finished("a prism", body, tol)
}

/// How `union(a, b)` builds: its faces and the surface records they lie on.
fn faces_and_records(
    a: &topo::AtRestBody<f64>,
    b: &topo::AtRestBody<f64>,
) -> Option<(usize, usize)> {
    let Ok(BooleanResult::Body(out)) = topo::union(a, b, Tol::witness()) else {
        return None;
    };
    let on: std::collections::BTreeSet<_> = out.body.faces().map(|(_, f)| f.surface).collect();
    Some((out.body.faces().count(), on.len()))
}

/// **A touch glues, a gap inside the band refuses, and a gap past it glues
/// nothing.** A prism beside the unit cube on one ground plane and `lift`
/// epsilons taller, meeting it in an edge, or in a corner on an edge, and
/// then moved off by a gap. The gap inside the band is refused by the
/// readings that place one body's cells on the other's.
#[test]
fn a_gap_past_the_band_glues_nothing_and_a_touch_glues() {
    let eps = Tol::witness().eps();
    let cube = prism::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        0.0,
    );
    let on_an_edge: Corners<'_> = &[(1.0, 0.25), (2.0, 0.25), (2.0, 0.75), (1.0, 0.75)];
    let at_a_corner: Corners<'_> = &[(1.0, 0.5), (2.0, 0.0), (2.0, 1.0)];
    let at_corners: Corners<'_> = &[(1.0, 1.0), (2.0, 1.25), (2.0, 2.0)];
    let own = |sides: Corners<'_>| 6 + sides.len() + 2;
    // The two tops and the two bottoms each share a record, and a side the
    // two meet over shares one more or is gone.
    let touching = |sides: Corners<'_>| own(sides) - 2 - usize::from(sides.len() == 4);
    for lift in [0.0, 0.4] {
        for sides in [on_an_edge, at_a_corner, at_corners] {
            let beside = |gap: f64| {
                let other = prism::<f64>(sides, (0.0, 1.0 + lift * eps), gap * eps);
                faces_and_records(&cube, &other)
            };
            for gap in [0.0, 0.5] {
                let (_, records) = beside(gap).expect("a touch builds");
                assert_eq!(
                    records,
                    touching(sides),
                    "{sides:?} at {gap} ε, lift {lift}"
                );
            }
            for gap in [1.5, 3.0, 9.0] {
                assert_eq!(beside(gap), None, "{sides:?} at {gap} ε is in the band");
            }
        }
        for sides in [on_an_edge, at_a_corner] {
            for gap in [11.0, 13.0, 1e4] {
                let other = prism::<f64>(sides, (0.0, 1.0 + lift * eps), gap * eps);
                let apart = (own(sides), own(sides));
                assert_eq!(
                    faces_and_records(&cube, &other),
                    Some(apart),
                    "{sides:?} at {gap} ε, lift {lift}"
                );
            }
        }
    }
}

/// A pose of two unit-high prisms, the second moved along `x` by the pose's
/// parameter and `lift` epsilons taller.
#[derive(Clone, Copy, Debug)]
struct Pose {
    first: Corners<'static>,
    second: Corners<'static>,
    lift: f64,
}

/// What a certificate compares of a record: its decisions, and its marks.
type Compared = (Vec<Verdict>, Vec<Mark>);

/// A union's record, what is undecided in it, and the surface record that
/// each face of the result lies on.
struct Record {
    compared: Compared,
    undecided: usize,
    on: Vec<SurfaceKey>,
}

/// The pose's union at `by`, where it builds.
fn united<T: AtRestPolicy + Decide + Bounds>(pose: Pose, by: T) -> Option<Record> {
    let tol = Tol::witness();
    let a = prism(pose.first, (0.0, 1.0), T::zero());
    let b = prism(pose.second, (0.0, 1.0 + pose.lift * tol.eps()), by);
    let bracket = Bracket::open();
    let built = topo::union(&a, &b, tol);
    let record = bracket.finish();
    let on = match built {
        Ok(BooleanResult::Body(body)) => body.body.faces().map(|(_, f)| f.surface).collect(),
        Ok(_) => panic!("two prisms unite in a body"),
        Err(_) => return None,
    };
    Some(Record {
        compared: (record.verdicts, record.marks),
        undecided: record.escalations.len(),
        on,
    })
}

/// Bodies side by side that never touch, whose boxes part where the
/// parameter is 0.
const SIDE_BY_SIDE: [Pose; 4] = [
    Pose {
        first: &[(1.0, 2.0), (2.0, 2.0), (2.0, 3.0), (1.0, 3.0)],
        second: &[(2.0, 0.0), (2.5, 0.0), (2.5, 2.0)],
        lift: 0.0,
    },
    Pose {
        first: &[(1.0, 2.5), (1.5, 2.0), (2.0, 2.5), (1.5, 3.0)],
        second: &[(2.0, 0.0), (2.6, 0.0), (2.6, 2.9)],
        lift: 0.0,
    },
    Pose {
        first: &[(0.0, 0.0), (1.0, -1.0), (2.0, 0.0), (1.0, 1.0)],
        second: &[(2.0, 0.9), (4.0, -0.6), (4.3, 2.1)],
        lift: 0.0,
    },
    Pose {
        first: &[(0.0, 0.0), (1.0, -1.0), (2.0, 0.0), (1.0, 1.0)],
        second: &[(2.0, 0.9), (4.0, -0.6), (4.3, 2.1)],
        lift: 0.4,
    },
];

fn over(pose: Pose, lo: f64, hi: f64) -> Option<Record> {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let read = || {
        let symbol = ParamSymbol::new(0xd1);
        united(
            pose,
            Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi),
        )
    };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
}

/// **A leaf that certifies holds no member laid on other records.** Over
/// each leaf the boxes of the two bodies part at some member, and the glue
/// door once put the second body's caps on the first's planes wherever the
/// boxes met: the witness and the leaf both named the pair, and a member
/// whose boxes miss was never asked.
#[test]
fn a_leaf_that_certifies_holds_no_member_on_other_records() {
    for pose in SIDE_BY_SIDE {
        let mut certified = 0;
        for (mid, half) in [(0.0, 2e-2), (-1e-3, 2e-3), (-0.01, 0.005)] {
            let witness = united(pose, mid).expect("the witness builds");
            let certifies = over(pose, mid - half, mid + half)
                .is_some_and(|leaf| leaf.undecided == 0 && leaf.compared == witness.compared);
            if !certifies {
                continue;
            }
            certified += 1;
            for k in 0..=8 {
                let by = mid - half + half * f64::from(k) / 4.0;
                let member = united(pose, by).expect("a member builds");
                assert_eq!(
                    member.on, witness.on,
                    "{pose:?}, {mid} ± {half}: the member at {by}"
                );
            }
        }
        assert!(
            certified > 0,
            "{pose:?}: no leaf certifies, so nothing is held"
        );
    }
}

/// **A face keeps its plane where the other body never touches it**, though
/// their boxes meet. The block's slot leaves its top two faces on one plane,
/// and the arm, `lift` epsilons off that plane, meets the first of them
/// alone: the second is about one unit from it. Their boxes meet where
/// `d >= 0`.
#[test]
fn a_face_the_other_body_never_touches_keeps_its_own_plane() {
    let tol = Tol::witness();
    let block = prism::<f64>(
        &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)],
        (0.0, 1.0),
        0.0,
    );
    let slot = prism::<f64>(
        &[(1.0, -1.0), (2.0, -1.0), (2.0, 4.0), (1.0, 4.0)],
        (0.5, 2.0),
        0.0,
    );
    let Ok(BooleanResult::Body(slotted)) = topo::subtract(&block, &slot, tol) else {
        panic!("the slot cuts the block");
    };
    for lift in [-0.4, 0.0, 0.4] {
        for d in [-1e-2, -1e-3, 0.0, 1e-3, 1e-2, 0.3] {
            let sides = [(0.5, 2.5), (2.0 + d, 5.0), (0.5, 5.0)];
            let arm = prism::<f64>(&sides, (0.2, 1.0 + lift * tol.eps()), 0.0);
            assert_eq!(
                faces_and_records(&arm, &slotted.body),
                Some((14, 14)),
                "lift {lift}, d {d}"
            );
        }
    }
}
