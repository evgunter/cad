//! Rows of two faces that stand clear of each other ([`super::stand_clear`]),
//! whatever Door 1 reads of their carriers ([`super::door_one`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, PrismOps, arc_cap, describe_as_intersections, identity_map, plant_disc_face,
    prism_ops,
};
use geom_core::k_stats::Recorded;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

const EPS: f64 = 1e-9;
const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
/// [`SQUARE`] halved along a diagonal.
const HALF: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
/// Beside the cut of [`HALF`], 0.3 off it.
const BESIDE: [(f64, f64); 2] = [(0.7, 0.95), (0.75, 0.95)];

fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}

/// `outline` a metre high, and a block over `x` and `y`, its underside over
/// the plane of the other's top by `heights` at its two ends along `x`.
fn block_over<T: crate::props::AtRestPolicy>(
    outline: &[(f64, f64)],
    [x, y]: [(f64, f64); 2],
    [near, far]: [T; 2],
) -> (Body<T>, [PrismOps; 2]) {
    let tol = Tol::witness();
    let at = T::from_f64;
    let mut body = Body::<T>::new();
    let under = prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        |x, y, z| Point3::new(at(x), at(y), at(z)),
        FaceGeometry::Certified,
        tol,
    );
    let height = |u: f64| if u == x.0 { near } else { far };
    let over = prism_ops(
        &mut body,
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        (0.0, 1.0),
        |x, y, z| {
            let foot = at(1.0) + height(x);
            Point3::new(at(x), at(y), if z == 0.0 { foot } else { at(2.0) })
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    (body, [under, over])
}

/// What [`door_one`] says of a pair, what it leaves on the record, and
/// whether that is what Door 1's own reading leaves.
type Read = (&'static str, Recorded, bool);

/// [`Read`] of `fa` and `fb`.
fn read<T: crate::props::AtRestPolicy>(body: &Body<T>, (fa, fb): (FaceKey, FaceKey)) -> Read {
    let geo = snapshot(body);
    let mut regions = FaceRegions::of_a_search(body, band());
    let planar = || planar_face(&geo, fa).zip(planar_face(&geo, fb));
    let (one, log) = k_stats::detached(|| door_one(&mut regions, &geo, (fa, fb), planar));
    let name = match one {
        DoorOne::One { .. } => "one",
        DoorOne::Undecided(_) => "undecided",
        DoorOne::Two => "two",
        DoorOne::TwoKinds => "two kinds",
        DoorOne::Clear => "clear",
        DoorOne::Splines => "splines",
        DoorOne::Unread(_) => "unread",
    };
    let mut regions = FaceRegions::of_a_search(body, band());
    let (_, own) = k_stats::detached(|| door_one_read(&mut regions, fa, fb));
    (
        name,
        log.recorded().clone(),
        log.recorded() == own.recorded(),
    )
}

/// The top of the lower solid and the underside of the block, in both orders.
fn both_orders<T: crate::props::AtRestPolicy>(
    outline: &[(f64, f64)],
    over: [(f64, f64); 2],
    heights: [T; 2],
) -> [Read; 2] {
    let (body, [low, high]) = block_over(outline, over, heights);
    let (top, foot) = (low.seed.face, high.bottom.face);
    [(top, foot), (foot, top)].map(|pair| read(&body, pair))
}

/// Both orders are clear, and leave nothing at all on the record.
#[track_caller]
fn assert_clear(read: [Read; 2]) {
    for (one, left, _) in read {
        assert_eq!(one, "clear", "{left:?}");
        let on_record = left.verdicts.len() + left.escalations.len() + left.marks.len();
        assert_eq!(on_record, 0, "{left:?}");
    }
}

/// Both orders are undecided, and what they leave is Door 1's own.
#[track_caller]
fn assert_left_to_door_one(read: [Read; 2]) {
    for (one, left, own) in read {
        assert_eq!(one, "undecided", "{left:?}");
        assert!(!left.escalations.is_empty());
        assert!(own, "{left:?}");
    }
}

/// Both orders are two carriers, by a point known past the band, and what
/// they leave is Door 1's own, nothing undecided.
#[track_caller]
fn assert_two_by_door_one(read: [Read; 2]) {
    for (one, left, own) in read {
        assert_eq!(one, "two", "{left:?}");
        assert!(left.escalations.is_empty(), "{left:?}");
        assert!(own, "{left:?}");
    }
}

/// `read` of a height from `lo` to `hi`, in ε, that is one length at every
/// place it is used.
fn over_box<R>((lo, hi): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (lo * EPS, hi * EPS);
    let slid = || Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
    geom_core::sym::with_session(budget, || read(slid())).0
}

/// **Two faces that stand clear leave nothing on the record**, no verdict and
/// no escalation: one beside the other, on its plane or through it. Red where
/// anything that Door 1 or the proof read stays.
#[test]
fn two_faces_that_stand_clear_leave_nothing() {
    assert_clear(both_orders(&HALF, BESIDE, [5.0 * EPS; 2]));
    for slid in [(-60.0, 60.0), (-3.0, 3.0), (4.0, 6.0)] {
        assert_clear(over_box(slid, |h| both_orders(&HALF, BESIDE, [h; 2])));
    }
}

/// **A flat face that leans clear over another is two by its far end**: past
/// the band at every point they share, it has a corner that is further still,
/// so Door 1 decides the pair and the proof is not asked. Red where Door 1
/// leaves anything undecided beside the point.
#[test]
fn a_face_that_leans_clear_over_another_is_two() {
    let leaning = [(-1.0, 2.0), (0.4, 0.6)];
    let near = 5.0 * EPS;
    assert_two_by_door_one(both_orders(&SQUARE, leaning, [near, 22.0 * EPS]));
    assert_two_by_door_one(over_box((21.0, 24.0), |far| {
        both_orders(&SQUARE, leaning, [Sym::from_f64(near), far])
    }));
}

/// **A direction square to a side of either parts two faces beside each
/// other**, wherever along the side they stand: one near the end of the cut,
/// where neither the line between the two nor either face's normal parts
/// them. Red where the sides' own directions are not read.
#[test]
fn a_face_beside_the_end_of_a_side_is_clear() {
    let near_the_end = [(0.34, 0.476), (0.698, 0.969)];
    assert_clear(both_orders(&HALF, near_the_end, [5.0 * EPS; 2]));
    assert_clear(over_box((-60.0, 60.0), |h| {
        both_orders(&HALF, near_the_end, [h; 2])
    }));
}

/// **A face that touches the other's rim in the gap is left undecided**, with
/// Door 1's reading alone on the record: no smaller box shows it clear. Red
/// where a side that two faces share parts them.
#[test]
fn a_face_along_the_rim_in_the_gap_is_left_undecided() {
    let beside = [(1.0, 2.0), (0.25, 0.75)];
    assert_left_to_door_one(both_orders(&SQUARE, beside, [5.0 * EPS; 2]));
    let read = over_box((4.0, 6.0), |h| both_orders(&SQUARE, beside, [h; 2]));
    assert_left_to_door_one(read);
}

/// **Two faces beside each other are clear from a band and their own error,
/// 2ε each** (`docs/DESIGN.md` `[verdicts.apart]`), and left to Door 1 under
/// it. Red at 16ε where the sweep's pad is taken off, and at 12ε where nothing
/// is.
#[test]
fn a_face_beside_another_is_clear_from_a_band_and_their_own_error() {
    let beside = |gap: f64| {
        let along = (1.0 + gap * EPS, 2.0);
        both_orders(&SQUARE, [along, (0.25, 0.75)], [5.0 * EPS; 2])
    };
    assert_clear(beside(16.0));
    assert_left_to_door_one(beside(12.0));
}

/// **A corner on the plane or in the gap over it is no corner past the
/// band**: a small face whose corners all lie within ε of the other's plane,
/// and one over the other of which one end is past the band and the other in
/// the gap, whichever comes first. The end past the band says that the two
/// are on two carriers, and not that they stand clear. Red where a zero
/// counts as a side of the plane, or where the first corner speaks for one
/// that is undecided.
#[test]
fn a_corner_that_is_not_past_the_band_shows_nothing() {
    let small = [(0.4, 0.6), (0.4, 0.6)];
    assert_left_to_door_one(both_orders(&SQUARE, small, [0.0, 0.9 * EPS]));
    let wide = [(0.1, 0.9), (0.4, 0.6)];
    for ends in [[11.0, 7.0], [7.0, 11.0]] {
        let read = both_orders(&SQUARE, wide, ends.map(|h| h * EPS));
        assert_two_by_door_one(read);
    }
}

/// **What a smaller box may show clear speaks ahead of Door 1**: the leaning
/// face over a box that is clear in part, over all of which Door 1 knows no
/// point past the band. Red where the proof leaves nothing, or leaves it
/// after Door 1's.
#[test]
fn a_proof_that_a_smaller_box_may_close_speaks_first() {
    let leaning = [(-1.0, 2.0), (0.4, 0.6)];
    let read = over_box((9.0, 24.0), |far| {
        both_orders(&SQUARE, leaning, [Sym::from_f64(5.0 * EPS), far])
    });
    for (one, left, _) in read {
        assert_eq!(one, "undecided", "{left:?}");
        let [first, rest @ ..] = &left.escalations[..] else {
            panic!("{left:?}")
        };
        let ours = CensusRead::CornerOffPlane.erased();
        assert_eq!(first.source.predicate, ours, "{left:?}");
        assert!(!first.source.terminal_sliver, "{left:?}");
        let door_ones = |e: &k_stats::Escalation| e.source.predicate != ours;
        assert!(rest.iter().any(door_ones), "{left:?}");
    }
}

/// **A face with a curved edge is read clear by the separation reading**,
/// since its corners do not bound it: a disc beside the other face, on its
/// plane at the nominal and through it over the box. At the nominal Door 1
/// decides one carrier, and is not asked again.
#[test]
fn a_disc_beside_a_face_is_clear_over_the_box() {
    fn disc<T: crate::props::AtRestPolicy>(height: T) -> &'static str {
        let at = T::from_f64;
        let (mut body, [low, high]) = block_over(&HALF, BESIDE, [height; 2]);
        let foot = high.bottom.he_minus;
        let centre = Point3::new(at(0.825), at(0.85), at(1.0) + height);
        let disc = plant_disc_face(&mut body, foot, centre, at(0.05), Tol::witness());
        read(&body, (low.seed.face, disc.face)).0
    }
    assert_eq!(disc(0.0), "one");
    assert_eq!(over_box((-60.0, 60.0), disc), "clear");
}

/// **The corners of a face with a curved edge do not bound it**: a leaning
/// cap over the other face, its two corners past the band and the arc between
/// them down in the gap. The corners say that the two are on two carriers,
/// and no more. Red where they alone say that it is clear.
#[test]
fn a_cap_whose_arc_dips_into_the_gap_is_not_shown_clear() {
    let (radius, tol) = (0.4, Tol::witness());
    // In ε: the corners, half the radius up the lean, stand 11 over the
    // plane, and the far side of the arc 7.7. The lean is slight enough
    // that whether the planes are parallel is undecided.
    let (middle, lean) = (9.9, 2.2);
    let slope = lean * EPS / radius;
    let along = Vec3::new(1.0, 0.0, slope).normalize();
    let circle = geom::Curve3::circle(
        Point3::new(0.5, 0.5, 1.0 + middle * EPS),
        along.cross(Vec3::unit_y()),
        geom_core::Size::fixture(radius),
        along,
    );
    let sixth = core::f64::consts::FRAC_PI_3;
    let (mut body, cap) = arc_cap(circle, (sixth, 5.0 * sixth), Vec3::unit_y() * 0.0, tol);
    let faces = FaceGeometry::Certified;
    let low = prism_ops(&mut body, &SQUARE, (0.0, 1.0), identity_map, faces, tol);
    assert_two_by_door_one([(low.seed.face, cap), (cap, low.seed.face)].map(|p| read(&body, p)));
}

/// The unit sphere's face below its rim at height `rim`, and a block whose
/// underside faces the sphere from `at` along the direction `lean` off `+z`,
/// the block's own key of it.
fn cap_and_block<T: crate::props::AtRestPolicy>(
    rim: f64,
    (lean, at): (T, f64),
) -> (Body<T>, [FaceKey; 2]) {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_brep::FaceSense;
    let tol = Tol::witness();
    let c = T::from_f64;
    let up = Vec3::new(T::zero(), T::zero(), T::one());
    let across = Vec3::new(T::one(), T::zero(), T::zero());
    let mut body = Body::<T>::new();
    let (r, rim) = (c((1.0 - rim * rim).sqrt()), c(rim));
    let on = |u: f64| Point3::new(r * c(u.cos()), r * c(u.sin()), rim);
    let centre = Point3::new(T::zero(), T::zero(), rim);
    let seed = body.mvfs(on(0.0), FaceSense::ALONG).unwrap();
    let plane = body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(centre, up, across),
    });
    let sense = FaceSense::ALONG;
    let flat = crate::euler::FaceSurface::Shared { key: plane, sense };
    body.set_face_surface(seed.face, flat).unwrap();
    let sphere = body.add_surface(geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), up, across),
        radius: geom::Radius::fixture(T::one(), tol),
    });
    let half = |u0: f64| crate::EdgeCurveSpec {
        description: crate::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(sphere, plane),
            selector: geom_brep::CurveSelector::Witness(on(u0 + FRAC_PI_2)),
        },
        carrier: geom_brep::StatedCurve::new(geom::Curve3::circle(
            centre,
            up,
            geom_core::Size::fixture(r),
            across,
        )),
        param_start: c(u0),
        param_end: c(u0 + PI),
    };
    let lone = crate::euler::MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let e = body.mev(lone, on(PI), half(0.0), tol).unwrap();
    let chords = crate::euler::MefSite::Chords {
        he1: e.he_minus,
        he2: e.he_plus,
    };
    let round = crate::euler::FaceSurface::Shared { key: sphere, sense };
    let cap = body
        .lifting_rechart_refusals_for_tests(|body| body.mef(chords, half(PI), round, tol))
        .unwrap()
        .face;
    let (s, k) = (lean.sin(), lean.cos());
    let block = prism_ops(
        &mut body,
        &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)],
        (0.0, 1.0),
        |x, y, z| {
            let out = at + z;
            Point3::new(k * c(x) + s * c(out), c(y), k * c(out) - s * c(x))
        },
        FaceGeometry::Certified,
        tol,
    );
    (body, [cap, block.bottom.face])
}

/// **Two faces shown apart over a box are apart at every member**, whatever the
/// proof read past, which [`stand_clear`] drops. A sphere's face and a flat one
/// toward which its crest is on the face at some members and off it
/// at others, or far inside with the flat face cutting into it. Red where the
/// crest is taken as off the face.
///
/// A crest that no reading places stays on the face. Taken as off, it would
/// lose nothing here: it is unplaced where the box holds a member that puts it
/// on the rim, and the rim reaches as far there.
#[test]
fn a_cap_shown_apart_from_a_block_over_a_box_is_apart_at_every_member() {
    use geom_core::test_support::members::{Tally, trial};
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::start("a cap apart from a block");
    let dropped = core::cell::Cell::new(0);
    fn apart<T: crate::props::AtRestPolicy>(
        (body, [a, b]): (Body<T>, [FaceKey; 2]),
    ) -> (Option<()>, Wanting) {
        let (read, left) = Wanting::reading("the row counts what is left", || {
            faces_apart((&body, a), (&body, b), &[], sweep_pad(band()), band())
        });
        (read.then_some(()), left)
    }
    // Of the boxes shown apart, those with the crest on the face at some members.
    let mut mixed = 0;
    let mut tally = Tally::default();
    for n in 0..test_utils::fuzz::scaled(36) {
        let rim = rng.range(0.2, 0.9);
        // The rim's own lean, past which the crest is on the face, and the box
        // of the block's about it.
        let edge = rim.acos();
        let was = tally.answered;
        let half = [EPS, 1e-7, 1e-4, 1e-3, 1e-2][rng.below(5)];
        // One in three leans well past the rim's, the crest far inside the face.
        let inside = n % 3 == 0;
        let lean = if inside {
            edge + rng.range(0.1, 0.5)
        } else {
            edge + half * rng.range(-3.0, 3.0)
        };
        // How far the face reaches toward the block.
        let reach = |lean: f64| {
            if lean >= edge {
                1.0
            } else {
                (edge - lean).cos()
            }
        };
        // About where the proofs begin to hold, past the pads and by the box.
        let gap = rng.range(10.0, 60.0) * EPS + half * [0.1, 0.3, 1.0, 3.0][rng.below(4)];
        let at = if inside {
            // Into the face, and past all that its rim reaches.
            1.0 - rng.range(0.1, 0.9) * (1.0 - (lean - edge).cos())
        } else {
            reach(lean + half * [-1.0, 0.0, 1.0][n / 3 % 3]) + gap
        };
        trial(
            &mut tally,
            (half, tol),
            |x| {
                let budget = SymBudget {
                    max_terms: 64,
                    max_degree: 8,
                };
                geom_core::sym::with_session(budget, || {
                    let x = Interval::from_bounds(lean, lean) + x;
                    let lean = Sym::param_over(ParamSymbol::new(1), x, lean - half, lean + half);
                    let (read, left) = apart(cap_and_block(rim, (lean, at)));
                    if read.is_some() && left.undecided().is_some() {
                        dropped.set(dropped.get() + 1);
                    }
                    read
                })
                .0
            },
            |x| {
                let read = apart(cap_and_block(rim, (lean + x, at))).0;
                read.filter(|()| at > reach(lean + x))
            },
            || format!("rim {rim}, leaning {lean} ± {half:e}, {gap:e} off"),
        );
        let on = |x: f64| lean + x >= edge;
        if tally.answered > was {
            mixed += usize::from(on(half) && !on(-half));
        }
    }
    println!(
        "{tally:?}, {mixed} with the crest on and off, {} with something dropped",
        dropped.get()
    );
    tally.answers_alike(&test_utils::fuzz::replay(), 4);
}
