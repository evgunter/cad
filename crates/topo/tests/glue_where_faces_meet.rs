//! **Two faces on one carrier are glued only where they meet**, and a leaf
//! that certifies holds no member glued otherwise.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::{
    Bounds, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymRetry, SymRules, Tol,
};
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
/// nothing.** A prism beside the unit cube on one ground plane, its top 0.4 ε
/// above the cube's, that meets it over a side, in an edge on a side, or in
/// two edges, and is then moved off by a gap. The gap inside the band is
/// refused by the readings that place one body's cells on the other's, and
/// was before the glue door asked whether two faces meet: those lines hold
/// that a gap the door leaves unread is still refused by a later stage.
#[test]
fn a_gap_past_the_band_glues_nothing_and_a_touch_glues() {
    let eps = Tol::witness().eps();
    let square: Corners<'_> = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let cube = prism::<f64>(square, (0.0, 1.0), 0.0);
    let over_a_side: Corners<'_> = &[(1.0, 0.25), (2.0, 0.25), (2.0, 0.75), (1.0, 0.75)];
    let on_a_side: Corners<'_> = &[(1.0, 0.5), (2.0, 0.0), (2.0, 1.0)];
    let at_an_edge: Corners<'_> = &[(1.0, 1.0), (2.0, 1.25), (2.0, 2.0)];
    let beside = |sides: Corners<'_>, gap: f64| {
        let other = prism::<f64>(sides, (0.0, 1.0 + 0.4 * eps), gap * eps);
        faces_and_records(&cube, &other)
    };
    for (sides, touching) in [(over_a_side, 9), (on_a_side, 9), (at_an_edge, 9)] {
        let (_, records) = beside(sides, 0.5).expect("a touch builds");
        assert_eq!(records, touching, "{sides:?}: the tops and bottoms glue");
        for gap in [1.5, 9.0] {
            assert_eq!(beside(sides, gap), None, "{sides:?} at {gap} ε");
        }
    }
    // Not `at_an_edge`: its slanted side passes 2.7 ε from the cube's edge
    // where the gap is 11 ε, so it is still in the band.
    for (sides, own) in [(over_a_side, 12), (on_a_side, 11)] {
        assert_eq!(beside(sides, 11.0), Some((own, own)), "{sides:?} apart");
    }
}

/// **Which pairs of caps are read to meet and which apart, where no direction
/// parts them**: two bars that cross with no corner of either in the other, a
/// post in the notch of a U, and a post in a frame's hole. The two prisms of
/// each stand on one plane and are equally tall, so each of their two cap
/// pairs is asked once.
#[test]
fn caps_that_no_direction_parts_are_read_by_their_boundaries() {
    let tol = Tol::witness();
    let on_one_plane = |sides: Corners<'_>| prism::<f64>(sides, (0.0, 1.0), 0.0);
    let rect = |x: (f64, f64), y: (f64, f64)| [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let post = on_one_plane(&rect((1.25, 1.75), (1.25, 1.75)));
    let u = on_one_plane(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ]);
    let hole = prism::<f64>(&rect((1.0, 2.0), (1.0, 2.0)), (-1.0, 2.0), 0.0);
    let block = on_one_plane(&rect((0.0, 3.0), (0.0, 3.0)));
    let Ok(BooleanResult::Body(frame)) = topo::subtract(&block, &hole, tol) else {
        panic!("the hole cuts the block");
    };
    let bars = [
        on_one_plane(&rect((0.0, 3.0), (1.0, 2.0))),
        on_one_plane(&rect((1.0, 2.0), (0.0, 3.0))),
    ];
    let read = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| -> Vec<Sign> {
        let bracket = Bracket::open();
        assert!(matches!(topo::union(a, b, tol), Ok(BooleanResult::Body(_))));
        let verdicts = bracket.finish().verdicts.into_iter();
        let apart = topo::OneCarrierRead::Apart.erased();
        verdicts
            .filter(|v| v.predicate == apart)
            .map(|v| v.sign)
            .collect()
    };
    assert_eq!(read(&bars[0], &bars[1]), [Sign::Zero; 2], "crossed bars");
    // Shown apart, the post's caps are a clear pair, and since PR 10503 the
    // glue search's clear pair leaves no verdict on the record (it keeps the
    // parted fact beside it, F71). The crossed bars meet, and keep theirs.
    assert_eq!(read(&u, &post), [], "a post in a U");
    assert_eq!(read(&frame.body, &post), [], "in a hole");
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
const SIDE_BY_SIDE: [Pose; 2] = [
    Pose {
        first: &[(1.0, 2.5), (1.5, 2.0), (2.0, 2.5), (1.5, 3.0)],
        second: &[(2.0, 0.0), (2.6, 0.0), (2.6, 2.9)],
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
    let (mid, half) = (-1e-3, 2e-3);
    for pose in SIDE_BY_SIDE {
        let witness = united(pose, mid).expect("the witness builds");
        let leaf = over(pose, mid - half, mid + half).expect("the leaf builds");
        assert_eq!(leaf.undecided, 0, "{pose:?}");
        assert!(
            leaf.compared == witness.compared,
            "{pose:?}: the leaf certifies"
        );
        for k in [0, 2, 5, 8] {
            let by = mid - half + half * f64::from(k) / 4.0;
            let member = united(pose, by).expect("a member builds");
            assert_eq!(member.on, witness.on, "{pose:?}: the member at {by}");
        }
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
    for lift in [0.0, 0.4] {
        for d in [-1e-3, 1e-3] {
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
