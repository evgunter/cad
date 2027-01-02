//! Rows of the solid pairs of the backstop's second arm
//! ([`super::backstop_instance_containment`]): two solids that are shown
//! apart leave nothing on the record, whichever of the gate and the probe
//! shows it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::fixtures::refile_shells;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, holed_block, prism_ops, seamless_drum,
};
use crate::tier3_tests::{cube_solid, solids_of};
use geom_core::k_stats::{CandidateRead, MarkItem, Recorded};
use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A part that stands in or beside another and touches it nowhere, its foot
/// inside the other's height.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A square pin in a square hole.
    PinInHole,
    /// A round post in a square hole.
    PostInHole,
    /// A block in an angle's notch.
    BlockInNotch,
    /// A round post beside a corner cut off a cube.
    PostBesideCut,
}

const SHAPES: [Shape; 4] = [
    Shape::PinInHole,
    Shape::PostInHole,
    Shape::BlockInNotch,
    Shape::PostBesideCut,
];

/// The outline of an angle: a unit square less a notch of 0.6.
const NOTCHED: [(f64, f64); 6] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.4),
    (0.4, 0.4),
    (0.4, 1.0),
    (0.0, 1.0),
];

fn prism<T: crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    outline: &[(f64, f64)],
    (foot, top): (f64, T),
) {
    let at = T::from_f64;
    prism_ops(
        body,
        outline,
        (0.0, 1.0),
        |x, y, z| Point3::new(at(x), at(y), if z == 0.0 { at(foot) } else { top }),
        FaceGeometry::Certified,
        Tol::witness(),
    );
}

/// `shape`, the inner part's top `proud` over the outer's.
fn stood<T: crate::props::AtRestPolicy>(shape: Shape, proud: T) -> Body<T> {
    let (tol, at) = (Tol::witness(), T::from_f64);
    let mut body = Body::<T>::new();
    let square = |lo: f64, hi: f64| [(lo, lo), (hi, lo), (hi, hi), (lo, hi)];
    match shape {
        Shape::PinInHole | Shape::PostInHole => body = holed_block(2.0, &[1.0], tol),
        Shape::BlockInNotch => prism(&mut body, &NOTCHED, (0.0, at(1.0))),
        Shape::PostBesideCut => {
            prism(
                &mut body,
                &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
                (0.0, at(1.0)),
            );
        }
    }
    match shape {
        Shape::PinInHole => prism(&mut body, &square(0.7, 1.3), (0.5, at(2.0) + proud)),
        Shape::BlockInNotch => prism(&mut body, &square(0.6, 0.8), (0.25, at(1.0) + proud)),
        Shape::PostInHole | Shape::PostBesideCut => {
            // The post's closed edges are described as it is built.
            describe_as_intersections(&mut body, tol);
            let (radius, centre, foot, high) = match shape {
                Shape::PostInHole => (0.3, 1.0, 0.5, 1.5),
                _ => (0.12, 0.85, 0.25, 0.75),
            };
            let to = Vec3::new(at(centre), at(centre), at(foot) + proud);
            let post = seamless_drum::<T>(radius, high, tol);
            let to = RigidMotion::translation(to).unwrap();
            let post = crate::transform::transform_rigid(&post, &to).unwrap();
            crate::graft_disjoint_all_keyed(&mut body, &post).unwrap();
            return body;
        }
    }
    describe_as_intersections(&mut body, tol);
    body
}

/// The census of `body`: its findings, and what it leaves.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Sym<Interval>, calling the census at its own bound
fn census<T: Decide + crate::props::AtRestPolicy + Bounds>(
    body: &Body<T>,
) -> (Vec<ValidationError>, Recorded) {
    let lane = T::region_lane();
    let (found, log) = k_stats::detached(|| {
        census_and_certify(body, &Default::default(), band(), Tol::witness(), lane)
    });
    (found, log.recorded().clone())
}

/// What the search of the solid pairs leaves: its candidates' names, and how
/// many of its gate's readings.
fn left_of_the_pair(left: &Recorded) -> (Vec<CandidateRead>, usize) {
    let named = |mark: &k_stats::Mark| match mark.item {
        MarkItem::Named(read, _) if mark.site.name == "census_backstop_solids" => Some(read),
        _ => None,
    };
    let gate = Some(CensusRead::BackstopContainment.erased());
    let decided = left.verdicts.iter().filter(|v| Some(v.predicate) == gate);
    let open = (left.escalations.iter()).filter(|e| Some(e.source.predicate) == gate);
    let names = left.marks.iter().filter_map(named).collect();
    (names, decided.count() + open.count())
}

/// `read` of a height from `lo` to `hi`, one length wherever it is used.
fn over_box<R>((lo, hi): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let slid = || Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
    geom_core::sym::with_session(budget, || read(slid())).0
}

/// **Two solids that touch nowhere leave the pair nothing**, over a box and at
/// drawn members of it, though the gate comes out one way where the inner
/// part's top is sunk in the outer's box, the other where it is proud of it,
/// and neither over a box that holds both. Red where the gate's own answer
/// names the pair, or leaves its readings.
#[test]
fn a_part_that_slides_through_flush_leaves_the_pair_nothing() {
    let eps = band().zero();
    for shape in SHAPES {
        for (lo, hi) in [
            (-1e-3, 1e-3),
            (-3e-3, -1e-3),
            (1e-3, 3e-3),
            (-60.0 * eps, 60.0 * eps),
        ] {
            let (_, left) = over_box((lo, hi), |proud| census(&stood(shape, proud)));
            assert_eq!(left_of_the_pair(&left), (vec![], 0), "{shape:?} {lo}..{hi}");
            for part in [0.0, 0.13, 0.37, 0.5, 0.61, 0.88, 1.0] {
                let proud = lo + (hi - lo) * part;
                let (_, left) = census(&stood(shape, proud));
                assert_eq!(left_of_the_pair(&left), (vec![], 0), "{shape:?} at {proud}");
            }
        }
    }
}

/// An angle whose arm ends in a point, and a block that rests on its top and
/// stands out over its notch, the block's end `slid` past the level of that
/// point.
fn block_over_the_notch<T: crate::props::AtRestPolicy>(slid: T) -> Body<T> {
    let (tol, at) = (Tol::witness(), T::from_f64);
    let mut body = Body::<T>::new();
    let pointed = [
        (0.0, 0.0),
        (0.9, 0.0),
        (1.0, 0.2),
        (0.9, 0.4),
        (0.4, 0.4),
        (0.4, 1.0),
        (0.0, 1.0),
    ];
    prism(&mut body, &pointed, (0.0, at(1.0)));
    prism_ops(
        &mut body,
        &[(0.2, 0.6), (1.0, 0.6), (1.0, 0.9), (0.2, 0.9)],
        (1.0, 1.5),
        |x, y, z| {
            let end = if x == 1.0 { slid } else { T::zero() };
            Point3::new(at(x) + end, at(y), at(z))
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

/// **Two solids that touch leave nothing of the gate**, over a box and at
/// drawn members of it: they are named for the touch, and the probe is asked of
/// them whatever the gate says. The block's end slides past the level of the
/// angle's point, so the gate's margin between the two is open over the box, and
/// neither touches the other there. The whole record is each member's. Red
/// where the gate is asked of a pair on record.
#[test]
fn two_solids_that_touch_leave_nothing_of_the_gate() {
    let shape = |left: &Recorded| {
        left.verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect()
    };
    for h in [1e-3, 60.0 * band().zero()] {
        let (found, left) = over_box((-h, h), |slid| {
            let (found, left) = census(&block_over_the_notch(slid));
            (found.len(), left)
        });
        assert_eq!(left_of_the_pair(&left), (vec![CandidateRead::Stands], 0));
        assert!(left.escalations.is_empty(), "{h}: {:?}", left.escalations);
        let over: Vec<_> = shape(&left);
        for part in [-1.0, -0.4, 0.0, 0.3, 1.0] {
            let (at, left) = census(&block_over_the_notch(h * part));
            let said = format!("{h} at {part}");
            assert_eq!(
                left_of_the_pair(&left),
                (vec![CandidateRead::Stands], 0),
                "{said}"
            );
            assert_eq!((at.len(), shape(&left)), (found, over.clone()), "{said}");
        }
    }
}

/// A round post in an angle's notch, sunk in it, its wall `off` the notch's
/// along a ruling. Its corners are on the side away from that ruling, and the
/// notch's corners are far from the post.
fn post_in_notch<T: crate::props::AtRestPolicy>(off: T) -> Body<T> {
    let (tol, at) = (Tol::witness(), T::from_f64);
    let mut body = Body::<T>::new();
    prism(&mut body, &NOTCHED, (0.0, at(1.0)));
    describe_as_intersections(&mut body, tol);
    let to = Vec3::new(at(0.4 + 0.1) + off, at(0.7), at(0.25));
    let post = seamless_drum::<T>(0.1, 0.5, tol);
    let to = RigidMotion::translation(to).unwrap();
    let post = crate::transform::transform_rigid(&post, &to).unwrap();
    crate::graft_disjoint_all_keyed(&mut body, &post).unwrap();
    body
}

/// **A wall pair that no reading parts keeps the pair's name**, though every
/// corner of the post and of the angle is decided outside the other. Red
/// where every corner outside is enough for the pair to be clear.
#[test]
fn a_post_whose_wall_is_left_unread_keeps_its_name() {
    let eps = band().zero();
    let (found, left) = census(&post_in_notch(5.0 * eps));
    assert!(!found.is_empty(), "the premise: the wall pair is unread");
    assert_eq!(left_of_the_pair(&left).0, [CandidateRead::Unread]);
    let (found, left) = census(&post_in_notch(1e-3));
    assert_eq!((found, left_of_the_pair(&left)), (vec![], (vec![], 0)));
}

/// **A box that leaves the pair open is unread, and not one that stands**, so
/// that the drive divides it: the post slides off the wall from within the
/// gap, and the part of the slide past the gap is shown apart. Red where the
/// gate's own answer names a pair that the probe left open.
#[test]
fn a_box_that_leaves_the_pair_open_is_unread() {
    let eps = band().zero();
    for (lo, hi, open) in [(5.0 * eps, 2e-3, true), (1e-3, 2e-3, false)] {
        let (_, left) = over_box((lo, hi), |off| census(&post_in_notch(off)));
        let names = left_of_the_pair(&left).0;
        let read =
            |name: &CandidateRead| matches!(name, CandidateRead::Unread | CandidateRead::Undecided);
        assert_eq!(names.len(), usize::from(open), "{lo}..{hi}: {names:?}");
        assert!(names.iter().all(read), "{lo}..{hi}: {names:?}");
    }
}

/// **The gate alone shows no two solids apart**: two cubes that cross at a
/// corner, their tops in the band of one plane and their undersides in the
/// band of another. Neither is inside the other's box, and whether they
/// overlap is left open at those faces, by the probe too, whose two margins
/// in the band stay on the record. Red where a pair that the gate separates is
/// clear over what was left open of it.
#[test]
fn two_cubes_that_cross_behind_the_gate_keep_their_name() {
    let tol = Tol::witness();
    let off = 0.5 * (band().zero() + band().escalate());
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.5, 0.5, off), 1.0, false, tol);
    let (found, left) = census(&body);
    let of_solids = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::CensusUndecidable {
                a: EntityId::Solid(_),
                ..
            }
        )
    };
    assert!(found.iter().any(of_solids), "left open: {found:?}");
    assert_eq!(left_of_the_pair(&left).0, [CandidateRead::Undecided]);
    // The probe's, one an ordering: a corner of each is in the band of the
    // other's top or underside.
    let probe = CensusRead::VertexInside.erased();
    let open = left.escalations.iter().map(|e| e.source.predicate);
    assert_eq!(open.filter(|&p| p == probe).count(), 2);
}

/// **A solid that crosses itself is not shown apart from another**: an angle
/// of two lumps that cross far from the block in its notch, every corner of
/// the block outside the angle and of the angle outside the block. Red where
/// what is left open about one of the two alone is not heard.
#[test]
fn a_solid_that_crosses_itself_is_not_shown_apart() {
    let tol = Tol::witness();
    for (at, crosses) in [(0.9, true), (1.5, false)] {
        let mut body = stood(Shape::BlockInNotch, -0.1);
        let &[angle, _] = &solids_of(&body)[..] else {
            panic!("two solids");
        };
        cube_solid(&mut body, (at, 0.1, 0.4), 0.2, false, tol);
        let &[_, _, lump] = &solids_of(&body)[..] else {
            panic!("three solids");
        };
        refile_shells(&mut body, lump, angle);
        let (found, left) = census(&body);
        assert_eq!(!found.is_empty(), crosses, "{at}: {found:?}");
        let names = left_of_the_pair(&left).0;
        let unread: &[_] = if crosses {
            &[CandidateRead::Unread]
        } else {
            &[]
        };
        assert_eq!(names, unread, "{at}: {found:?}");
    }
}

/// **Every shell of the two is asked**: a cube in another's void is apart from
/// it, and one in its material is not; and a solid of two lumps is apart from
/// an angle where both are outside it, and not where one is inside. Red where
/// one shell speaks for its solid.
#[test]
fn a_solid_of_several_shells_is_apart_where_each_of_them_is() {
    let tol = Tol::witness();
    let hollow = |at: f64, side: f64| {
        let mut body = Body::<f64>::new();
        cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
        cube_solid(&mut body, (0.2, 0.2, 0.2), 0.5, true, tol);
        let [keeper, void] = solids_of(&body)[..] else {
            panic!("two cubes are two solids");
        };
        refile_shells(&mut body, void, keeper);
        cube_solid(&mut body, (at, at, at), side, false, tol);
        body
    };
    let lumps = |second: f64| {
        let mut body = stood(Shape::BlockInNotch, -0.1);
        let [_, block] = solids_of(&body)[..] else {
            panic!("two solids");
        };
        cube_solid(&mut body, (second, second, 0.4), 0.1, false, tol);
        let &[_, _, lump] = &solids_of(&body)[..] else {
            panic!("three solids");
        };
        refile_shells(&mut body, lump, block);
        body
    };
    for (what, body, apart) in [
        ("a cube in the void", hollow(0.3, 0.2), true),
        ("a cube in the wall", hollow(0.05, 0.1), false),
        ("two lumps outside", lumps(0.45), true),
        ("one lump inside", lumps(0.1), false),
    ] {
        let (found, left) = census(&body);
        let inside =
            |e: &ValidationError| matches!(e, ValidationError::InstanceInterference { .. });
        assert_eq!(found.iter().any(inside), !apart, "{what}: {found:?}");
        assert_eq!(
            left_of_the_pair(&left).0.is_empty(),
            apart,
            "{what}: {left:?}"
        );
    }
}
