//! **The edges of a curved face meet at shared vertices alone** (tier 3,
//! check 9; `docs/DESIGN.md` `[topology.tiers]`): windows planted through
//! the Euler doors on a cylinder's, a cone's, a sphere's and a torus's
//! wall, so that where a window's sides run is all that is wrong with a
//! body. One loop of the wall crosses itself or the wall's seam, or two of
//! its loops cross, with no vertex where they do. A spline's are in
//! `a_body_with_a_ringed_spline_face_is_usable`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Conic, Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Point3};
use topo::construction::{Construct, FaceSurface, MefSite, MevCreated, MevSite};
use topo::test_support::share_a_point_key;
use topo::{Body, Cell, FaceKey, LoopBoundary, RingContact, RingPairContact, ValidationError};

use crate::one_region_rows::{
    Frame, Scalar, donut, is_cone, is_cylinder, is_sphere, is_torus, pt, revolved, revolved_disc,
    revolved_polygon, same_face, tol, wall,
};

/// The side of a walk on `frame`'s wall from `a` to `b`, which share their
/// azimuth or their meridian's parameter.
fn side<T: Scalar>(frame: &Frame, a: (f64, f64), b: (f64, f64)) -> EdgeCurveSpec<T> {
    if a.1.to_bits() == b.1.to_bits() {
        return frame.arc(a.1, (a.0.min(b.0), a.0.max(b.0)), a.0 < b.0);
    }
    assert!(a.0.to_bits() == b.0.to_bits(), "{a:?} to {b:?}");
    frame.meridian(a.0, (a.1, b.1))
}

/// The curve on `face`'s surface through `at` of the shares from 0 to 1, a
/// spline through so many of them that it lies on the surface at the run's
/// tolerance.
fn drawn<T: Scalar>(
    body: &Body<T>,
    face: FaceKey,
    at: impl Fn(f64) -> Point3<f64>,
) -> EdgeCurveSpec<T> {
    // A cubic's error falls by the fourth power of its step.
    let finer = (1e-9 / tol().eps()).powf(0.25).max(1.0).ceil();
    let n = 256.0 * finer;
    let shares = core::iter::successors(Some(0.0), |k| (*k < n).then_some(k + 1.0));
    let through: Vec<_> = shares.map(|k| at(k / n)).collect();
    let curve = geom::NurbsCurve3::interpolate(&through, 3).unwrap();
    on_the_chart(
        body,
        face,
        Curve3::Nurbs(curve.fixture_at(T::from_f64).into()),
        1.0,
    )
}

/// `frame`'s parallel at `s` from the first azimuth to the second, less than
/// half a turn on, as one rational quadratic piece.
fn parallel(frame: &Frame, s: f64, (from, to): (f64, f64)) -> geom::NurbsCurve3<f64> {
    let (mid, half) = (0.5 * (from + to), 0.5 * (to - from));
    let across = frame.at(mid + PI, s);
    let center = across + (frame.at(mid, s) - across) * 0.5;
    let pole = center + (frame.at(mid, s) - center) * (1.0 / half.cos());
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    geom::NurbsCurve3::new(
        knots.unwrap(),
        vec![frame.at(from, s), pole, frame.at(to, s)],
        vec![1.0, half.cos(), 1.0],
    )
    .unwrap()
}

/// `carrier` over the parameters from 0 to `end`, described by `face`'s own
/// surface.
fn on_the_chart<T: Scalar>(
    body: &Body<T>,
    face: FaceKey,
    carrier: Curve3<T>,
    end: f64,
) -> EdgeCurveSpec<T> {
    EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Chart {
            surface: body.get_face(face).unwrap().surface,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: T::zero(),
        param_end: T::from_f64(end),
    }
}

/// **A window planted on `face`** whose rim walks `corners` in turn, along
/// azimuths and meridians ([`plant_by`]).
fn plant<T: Scalar>(body: &mut Body<T>, face: FaceKey, frame: &Frame, corners: &[(f64, f64)]) {
    plant_by(body, face, frame, corners, |_, _, a, b| side(frame, a, b));
}

/// **A window planted on `face`** whose rim walks `corners` in turn, the
/// `k`th side `by` of the body, `k` and its two corners, the last run from
/// the first corner back to the last. A plug
/// fills it and its loop is a ring of `face`: grown off `face`'s outer loop
/// wherever the walk lies, since the Euler doors read no geometry.
fn plant_by<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: &Frame,
    corners: &[(f64, f64)],
    by: impl Fn(&Body<T>, usize, (f64, f64), (f64, f64)) -> EdgeCurveSpec<T>,
) {
    plant_through(body, face, frame, corners, None, by);
}

/// [`plant_by`], the two corners of `twice` one vertex that the rim passes
/// twice, the first of them not the walk's first. A plug of its own fills the
/// lobe between the two.
fn plant_through<T: Scalar>(
    body: &mut Body<T>,
    face: FaceKey,
    frame: &Frame,
    corners: &[(f64, f64)],
    twice: Option<[usize; 2]>,
    by: impl Fn(&Body<T>, usize, (f64, f64), (f64, f64)) -> EdgeCurveSpec<T>,
) {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the outer loop is a cycle")
    };
    let p = |k: usize| pt::<T>(frame.at(corners[k].0, corners[k].1));
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body.mev_line(fan(first), p(0), tol()).unwrap();
    let mut tip = strut.he_minus;
    let mut walked: Vec<MevCreated> = Vec::new();
    let mut closed = None;
    for k in 1..corners.len() {
        if let Some([first, _]) = twice.filter(|&[_, second]| second == k) {
            // `walked[first]` leaves the vertex.
            let closing = by(body, k - 1, corners[first], corners[k - 1]);
            let sites = MefSite::Chords {
                he1: walked[first].he_plus,
                he2: tip,
            };
            let made = body
                .mef(sites, closing, FaceSurface::Inherit, tol())
                .unwrap();
            tip = made.he_plus;
            closed = Some(made.edge);
            continue;
        }
        let to = by(body, k - 1, corners[k - 1], corners[k]);
        let made = body.mev(fan(tip), p(k), to, tol()).unwrap();
        tip = made.he_minus;
        walked.push(made);
    }
    let last = corners.len() - 1;
    let closing = by(body, last, corners[0], corners[last]);
    let close = body
        .mef(
            MefSite::Chords {
                he1: walked[0].he_plus,
                he2: tip,
            },
            closing,
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let edges = walked.iter().map(|made| made.edge);
    for edge in edges.chain(closed).chain([close.edge]) {
        body.describe_at_rest(edge, tol()).unwrap();
    }
    topo::mint_pcurves(body, tol()).unwrap();
}

/// The rectangle `us` × `ss`, walked as a window's rim is.
fn window(us: (f64, f64), ss: (f64, f64)) -> [(f64, f64); 4] {
    [(us.0, ss.0), (us.1, ss.0), (us.1, ss.1), (us.0, ss.1)]
}

/// One wall: its name, its body, the face, its frame, the azimuth
/// of a meridian that bounds it, and a stretch of its
/// meridian that a window has room in.
struct Wall<T: Scalar> {
    name: &'static str,
    body: Body<T>,
    face: FaceKey,
    frame: Frame,
    bound: f64,
    room: (f64, f64),
}

/// The tube's outer wall: its bore is a wall that faces the axis.
fn is_the_outer(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Cylinder { radius, .. } if radius.get() > 1.5)
}

type Picks = fn(&Surface<f64>) -> bool;

/// Whether an edge of `face`'s outer loop runs through `p`.
fn runs_through(body: &Body<f64>, face: FaceKey, p: Point3<f64>) -> bool {
    let LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the outer loop is a cycle")
    };
    body.loop_cycle(first).unwrap().into_iter().any(|he| {
        let edge = body.get_half_edge(he).unwrap().edge;
        let curve = body.get_curve_geom(body.get_edge(edge).unwrap().curve);
        let curve = curve.unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let at = |k: u32| curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 1000.0);
        (0..=1000).any(|k| (at(k) - p).norm() < 0.005)
    })
}

/// The walls whose edges are lines and circles: a tube's, a rod's with a
/// seam, a cone's band, a ball's and a donut's.
fn round_walls<T: Scalar>() -> Vec<Wall<T>> {
    let poly = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>();
    let tube = poly(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]);
    let rod = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let (c, s) = (0.5_f64.cos(), 0.5_f64.sin());
    let band = poly(&[(s, c), (2.0 * s, 2.0 * c), (0.0, 2.0 * c), (0.0, c)]);
    let made = |name, at_f64: Body<f64>, body: Body<T>, picks: Picks, room: (f64, f64)| {
        let (face, frame) = wall(&at_f64, picks);
        let bound = [FRAC_PI_2, -FRAC_PI_2, PI]
            .into_iter()
            .find(|&u| runs_through(&at_f64, face, frame.at(u, 0.5 * (room.0 + room.1))))
            .expect("a meridian bounds the wall");
        Wall {
            name,
            face: same_face(&at_f64, face, &body),
            body,
            frame,
            bound,
            room,
        }
    };
    vec![
        made(
            "tube",
            revolved(&tube),
            revolved(&tube),
            is_the_outer,
            (0.2, 0.8),
        ),
        made(
            "rod",
            revolved(&rod),
            revolved(&rod),
            is_cylinder,
            (0.2, 0.8),
        ),
        made(
            "cone",
            revolved(&band),
            revolved(&band),
            is_cone,
            (1.2, 1.8),
        ),
        made(
            "ball",
            revolved_disc(),
            revolved_disc(),
            is_sphere,
            (1.0, 2.0),
        ),
        made("donut", donut(), donut(), is_torus, (-0.5, 0.5)),
    ]
}

/// What tier 3 finds on `face`.
fn found_on<T: Scalar>(body: &Body<T>, face: FaceKey) -> Vec<ValidationError> {
    let of = |e: &ValidationError| match *e {
        ValidationError::RingMeetsOuter { face, .. }
        | ValidationError::RingMeetsRing { face, .. }
        | ValidationError::LoopCrossesItself { face, .. }
        | ValidationError::LoopSelfMeetingUndecided { face, .. }
        | ValidationError::PinchCornerCrossed { face, .. }
        | ValidationError::PinchCornerEscalated { face, .. }
        | ValidationError::CycleOffFaceSide { face, .. }
        | ValidationError::CycleSideUndecided { face, .. } => Some(face),
        _ => None,
    };
    let errors = topo::validate_geometric_structural(body, tol()).err();
    let mut errors = errors.unwrap_or_default();
    errors.retain(|e| of(e) == Some(face));
    errors
}

/// What tier 3 finds, but that a window's plug and the wall it fills are two
/// faces of one surface, which some walls' merge would make one.
fn but_the_plug<T: Scalar>(body: &Body<T>) -> Vec<ValidationError> {
    let errors = topo::validate_geometric_structural(body, tol()).err();
    let mut errors = errors.unwrap_or_default();
    errors.retain(|e| !matches!(e, ValidationError::MergeableFacesAtRest { .. }));
    errors
}

fn a_window_across_the_walls_own_edge<T: Scalar>() {
    for Wall {
        name,
        body,
        face,
        frame,
        bound,
        room,
    } in round_walls::<T>()
    {
        let (mid, by) = (0.5 * (room.0 + room.1), 0.2 * (room.1 - room.0));
        // Beside the edge, past the escalation: an azimuth, on walls of a
        // radius from half to two.
        let gap = 3.0 * Band::linear(tol()).unwrap().escalate();
        let mut beside = body.clone();
        plant(
            &mut beside,
            face,
            &frame,
            &window((bound - 0.4, bound - gap), (mid - by, mid + by)),
        );
        assert_eq!(but_the_plug(&beside), vec![], "{name}: beside");
        let mut across = body;
        plant(
            &mut across,
            face,
            &frame,
            &window((bound - 0.4, bound + 0.3), (mid - by, mid + by)),
        );
        let found = found_on(&across, face);
        assert!(
            found.iter().any(|e| matches!(
                e,
                ValidationError::RingMeetsOuter {
                    contact: RingContact::EdgesMeet { .. },
                    ..
                }
            )),
            "{name}: across: {found:?}"
        );
    }
}

/// **A window whose rim runs across the wall's own edge**, a seam's or the
/// edge to the next wall's, refuses as its ring meeting the outer loop, and
/// the same window a few eps short of the edge finishes.
#[test]
fn a_window_across_the_walls_own_edge_refuses() {
    a_window_across_the_walls_own_edge::<f64>();
}

#[test]
fn a_window_across_the_walls_own_edge_refuses_at_the_certified_scalar() {
    a_window_across_the_walls_own_edge::<geom_core::Interval>();
}

/// `at` of the wall's room, both ways: from `0` to `1` each.
fn placed<T: Scalar>(wall: &Wall<T>, at: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let share = |(lo, hi): (f64, f64), x: f64| lo + (hi - lo) * x;
    at.iter()
        .map(|&(u, s)| (share((-0.5, 0.5), u), share(wall.room, s)))
        .collect()
}

fn a_rim_that_crosses_itself<T: Scalar>() {
    for wall in round_walls::<T>() {
        let (name, face) = (wall.name, wall.face);
        // Round an ell, and the same walk with its inner corner pulled
        // through the far side.
        let ell = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 0.5),
            (0.5, 0.5),
            (0.5, 1.0),
            (0.0, 1.0),
        ];
        let mut simple = wall.body.clone();
        plant(&mut simple, face, &wall.frame, &placed(&wall, &ell));
        assert_eq!(but_the_plug(&simple), vec![], "{name}: an ell");
        let through = [
            (0.0, 0.5),
            (0.8, 0.5),
            (0.8, 1.0),
            (0.4, 1.0),
            (0.4, 0.0),
            (0.0, 0.0),
        ];
        // Through itself the same way round, so that it winds twice about a
        // square and no side of it comes out wrong.
        let (t, w) = (1.0 / 3.0, 2.0 / 3.0);
        let twice = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (t, 1.0),
            (t, t),
            (w, t),
            (w, w),
            (0.0, w),
        ];
        for (how, rim) in [("through", &through[..]), ("twice", &twice)] {
            let mut crossed = wall.body.clone();
            plant(&mut crossed, face, &wall.frame, &placed(&wall, rim));
            let found = found_on(&crossed, face);
            let crosses = |e: &_| matches!(e, ValidationError::LoopCrossesItself { .. });
            assert!(found.iter().any(crosses), "{name}, {how}: {found:?}");
        }
    }
}

#[test]
fn a_rim_that_crosses_itself_refuses() {
    a_rim_that_crosses_itself::<f64>();
}

#[test]
fn a_rim_that_crosses_itself_refuses_at_the_certified_scalar() {
    a_rim_that_crosses_itself::<geom_core::Interval>();
}

/// **A rim that touches itself at one place covers nothing twice**: two
/// blocks of a window, corner to corner, on two vertices. The same place
/// passed straight through both ways is crossed.
#[test]
fn a_rim_that_touches_itself_is_no_crossing() {
    let touch = [
        (0.0, 0.0),
        (0.5, 0.0),
        (0.5, 0.5),
        (1.0, 0.5),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.5, 0.5),
        (0.0, 0.5),
    ];
    let cross = [
        (0.0, 0.5),
        (0.5, 0.5),
        (1.0, 0.5),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.5, 0.5),
        (0.5, 0.0),
        (0.0, 0.0),
    ];
    for wall in round_walls::<f64>() {
        let read = |rim: &[(f64, f64)], back: bool| {
            let mut rim = placed(&wall, rim);
            if back {
                rim.reverse();
            }
            let mut body = wall.body.clone();
            plant(&mut body, wall.face, &wall.frame, &rim);
            found_on(&body, wall.face)
        };
        // Walked backward the ring bounds the other side of the wall, which is
        // another finding's.
        assert_eq!(read(&touch, false), vec![], "{}: touched", wall.name);
        let back = read(&touch, true);
        let meets = |e: &_| {
            matches!(
                e,
                ValidationError::LoopCrossesItself { .. }
                    | ValidationError::LoopSelfMeetingUndecided { .. }
            )
        };
        assert!(!back.iter().any(meets), "{}: {back:?}", wall.name);
        // Walked backward it leaves the ball's wall inside out, which is
        // refused before its loops are read.
        let found = read(&cross, false);
        let crosses = |e: &_| matches!(e, ValidationError::LoopCrossesItself { .. });
        assert!(found.iter().any(crosses), "{}: {found:?}", wall.name);
    }
}

/// **A rim that crosses itself along a stretch it runs twice refuses**: a
/// figure of eight whose two passes run one arc opposite ways and change sides
/// over it, though at either end alone they read as touching. One pass turns at
/// the arc's ends, or both do, one may take the arc in two edges, and both may
/// run a spline in its place. Two that keep their sides touch.
#[test]
fn a_rim_that_changes_sides_over_a_shared_run_refuses() {
    let straight = [
        (0.4, 0.8),
        (0.4, 0.5),
        (0.6, 0.5),
        (0.6, 0.0),
        (1.0, 0.0),
        (1.0, 0.5),
        (0.6, 0.5),
        (0.4, 0.5),
        (0.2, 0.5),
        (0.2, 0.8),
    ];
    // Round the right lobe one way, and round the left either way.
    let round = |[first, last]: [f64; 2]| {
        [
            (0.4, first),
            (0.4, 0.5),
            (0.6, 0.5),
            (0.6, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.6, 1.0),
            (0.6, 0.5),
            (0.4, 0.5),
            (0.4, last),
            (0.2, last),
            (0.2, first),
        ]
    };
    let (waist, bent) = (round([0.2, 0.8]), round([0.8, 0.2]));
    let halved = |rim: &[(f64, f64)]| {
        let mut halved = rim.to_vec();
        halved.insert(8, (0.5, 0.5));
        halved
    };
    let mut other = Vec::new();
    for wall in round_walls::<f64>() {
        let (face, frame) = (wall.face, &wall.frame);
        let read = |rim: &[(f64, f64)]| {
            let mut body = wall.body.clone();
            plant(&mut body, face, frame, &placed(&wall, rim));
            found_on(&body, face)
        };
        // Both passes on a spline.
        let splined = |rim: &[(f64, f64)]| {
            let mut body = wall.body.clone();
            let rim = placed(&wall, rim);
            plant_by(&mut body, face, frame, &rim, |body, k, a, b| {
                if !matches!(k, 1 | 7) {
                    return side(frame, a, b);
                }
                let arc = Curve3::Nurbs(parallel(frame, a.1, (a.0, b.0)).into());
                on_the_chart(body, face, arc, 1.0)
            });
            found_on(&body, face)
        };
        for (how, found) in [
            ("whole", read(&waist)),
            ("halved", read(&halved(&waist))),
            ("splined", splined(&waist)),
        ] {
            assert_eq!(found, vec![], "{}: the waist, {how}", wall.name);
        }
        let figures = [
            ("bent", read(&bent)),
            ("straight", read(&straight)),
            ("halved", read(&halved(&bent))),
            ("splined", splined(&bent)),
        ];
        for (how, found) in figures {
            let crosses = |e: &_| matches!(e, ValidationError::LoopCrossesItself { .. });
            if !found.iter().any(crosses) {
                other.push((wall.name, how, found));
            }
        }
    }
    assert_eq!(other, vec![], "each names the crossing");
}

/// **A rim that comes twice to one place, and does not cross itself there,
/// touches**, whether the place is two vertices, two on one point key, or one
/// vertex; and one that crosses itself there refuses. A neck of no width has a
/// vertex halfway along it on each pass, and so has a figure of eight whose
/// passes change sides over the run. Two lobes meet at a corner, and so do two
/// whose passes go straight on through each other. Each stands along the wall's
/// parallels and along its meridians, which are lines on a cylinder and a cone.
///
/// Of a rim with a third pass between the two, the corners at the place are
/// refused, and no run: the third runs along one pass with the void between
/// them and along the other with the face between, which do not go on from each
/// other.
///
/// Red where one key or one vertex is taken for a pinch, or asks nothing, where
/// two lines from one vertex are not read, and where a run goes on from every
/// other that ends at its vertex.
#[test]
fn a_rim_that_comes_twice_to_one_place_touches_or_crosses_there() {
    // The run is along the second coordinate at a half, and the place on it.
    let neck = |[first, last]: [f64; 2]| {
        vec![
            (0.4, first),
            (0.4, 0.5),
            (0.5, 0.5),
            (0.6, 0.5),
            (0.6, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.6, 1.0),
            (0.6, 0.5),
            (0.5, 0.5),
            (0.4, 0.5),
            (0.4, last),
            (0.2, last),
            (0.2, first),
        ]
    };
    let lobes = |out: (f64, f64), back: (f64, f64)| {
        let (place, far) = ((0.7, 0.7), (0.9, 0.9));
        vec![
            (0.2, 0.2),
            (0.7, 0.2),
            place,
            out,
            far,
            back,
            place,
            (0.2, 0.7),
        ]
    };
    let (up, right) = ((0.7, 0.9), (0.9, 0.7));
    // In thirds, but for the margin.
    let thirds = [
        (2, 0),
        (2, 1),
        (0, 1),
        (0, 2),
        (1, 2),
        (1, 1),
        (3, 1),
        (3, 2),
        (0, 2),
        (0, 1),
        (1, 1),
        (1, 0),
    ];
    let third = |k: i32| 0.2 + 0.2 * f64::from(k);
    let parted = thirds.map(|(u, s)| (third(u), third(s))).to_vec();
    let figures = [
        ("a neck", (0.5, 0.5), neck([0.2, 0.8]), false),
        ("an eight", (0.5, 0.5), neck([0.8, 0.2]), true),
        ("two lobes", (0.7, 0.7), lobes(right, up), false),
        ("two lobes crossed", (0.7, 0.7), lobes(up, right), true),
        ("parted", (third(1), third(1)), parted, false),
    ];
    let mut other = Vec::new();
    for wall in round_walls::<f64>() {
        for (figure, place, rim, crossed) in &figures {
            for upright in [false, true] {
                // Over the diagonal, and walked backward to go round as before.
                let over = |&(u, s): &(f64, f64)| if upright { (s, u) } else { (u, s) };
                let mut rim: Vec<_> = rim.iter().map(over).collect();
                if upright {
                    rim.reverse();
                }
                let rim = placed(&wall, &rim);
                let place = placed(&wall, &[over(place)])[0];
                let mut passes = (0..rim.len()).filter(|&k| rim[k] == place);
                let twice = [(); 2].map(|()| passes.next().expect("passed twice"));
                for at in ["two keys", "one key", "one vertex"] {
                    let mut body = wall.body.clone();
                    let (face, frame) = (wall.face, &wall.frame);
                    let once = (at == "one vertex").then_some(twice);
                    let by = |_: &_, _, a, b| side(frame, a, b);
                    plant_through(&mut body, face, frame, &rim, once, by);
                    let p = frame.at(place.0, place.1);
                    let there: Vec<_> = body
                        .vertex_points()
                        .filter(|(_, q)| (*q - p).norm() < 1e-3)
                        .map(|(v, _)| v)
                        .collect();
                    assert_eq!(there.len(), if once.is_some() { 1 } else { 2 });
                    if at == "one key" {
                        share_a_point_key(&mut body, [there[0], there[1]]);
                    }
                    let found = found_on(&body, wall.face);
                    let crosses = |e: &_| {
                        matches!(
                            e,
                            ValidationError::LoopCrossesItself { .. }
                                | ValidationError::PinchCornerCrossed { .. }
                        )
                    };
                    let vertices = |e: &_| match e {
                        ValidationError::PinchCornerCrossed { .. } => true,
                        ValidationError::LoopCrossesItself { parts, .. } => {
                            matches!(parts, [Cell::Vertex(_), Cell::Vertex(_)])
                        }
                        _ => false,
                    };
                    let right = if *figure == "parted" {
                        !found.is_empty() && found.iter().all(vertices)
                    } else if *crossed {
                        found.iter().any(crosses)
                    } else {
                        found.is_empty()
                    };
                    if !right {
                        other.push((wall.name, *figure, upright, at, found));
                    }
                }
            }
        }
    }
    assert!(other.is_empty(), "{} of them: {other:#?}", other.len());
}

/// **The ends of a run are read each where it stands**: the figure of eight and
/// the waist of [`a_rim_that_changes_sides_over_a_shared_run_refuses`], the run
/// 2.5 rad round the wall. Red where one end's normal reads both, which stands
/// the other way at the far end.
#[test]
fn a_run_most_of_the_way_round_a_wall_is_read_at_each_end() {
    for wall in round_walls::<f64>() {
        let read = |[first, last]: [f64; 2]| {
            let rim = [
                (0.0, first),
                (0.0, 0.5),
                (2.5, 0.5),
                (2.5, 0.0),
                (3.0, 0.0),
                (3.0, 1.0),
                (2.5, 1.0),
                (2.5, 0.5),
                (0.0, 0.5),
                (0.0, last),
                (-0.5, last),
                (-0.5, first),
            ];
            let (lo, hi) = wall.room;
            let rim = rim.map(|(u, s)| (u, lo + (hi - lo) * s));
            let mut body = wall.body.clone();
            plant(&mut body, wall.face, &wall.frame, &rim);
            of_the_loop(found_on(&body, wall.face))
        };
        assert_eq!(read([0.2, 0.8]), vec![], "{}: the waist", wall.name);
        let found = read([0.8, 0.2]);
        let crosses = |e: &_| matches!(e, ValidationError::LoopCrossesItself { .. });
        assert!(found.iter().any(crosses), "{}: {found:?}", wall.name);
    }
}

/// What of `found` a loop read against itself says. A rim right round a wall
/// goes over the wall's own edges too, which is another finding.
fn of_the_loop(found: Vec<ValidationError>) -> Vec<ValidationError> {
    let of_it = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::LoopCrossesItself { .. }
                | ValidationError::LoopSelfMeetingUndecided { .. }
        )
    };
    found.into_iter().filter(of_it).collect()
}

/// **Two arcs that go all round a wall between them run together twice, each run
/// for itself**: the rim goes 4 rad along a parallel and up, on over the wall,
/// down to the parallel a half past the full turn, back along it to 3, and down.
/// The runs over `(3, 4)` and `(0, 0.5)` have the window between the two passes
/// and the wall between them, and the rim crosses itself nowhere. Red where the
/// two are taken for one run.
#[test]
fn a_rim_that_runs_along_itself_at_both_ends_of_an_arc_is_no_crossing() {
    for wall in round_walls::<f64>() {
        let (lo, hi) = wall.room;
        let [low, mid, high] = [0.25, 0.5, 0.75].map(|s| lo + (hi - lo) * s);
        let far = 2.0 * PI + 0.5;
        let rim = [
            (0.0, mid),
            (4.0, mid),
            (4.0, high),
            (far, high),
            (far, mid),
            (3.0, mid),
            (3.0, low),
            (0.0, low),
        ];
        let mut body = wall.body.clone();
        plant(&mut body, wall.face, &wall.frame, &rim);
        let found = of_the_loop(found_on(&body, wall.face));
        assert_eq!(found, vec![], "{}", wall.name);
    }
}

fn a_window_between_two_conics_that_touch<T: Scalar>() {
    let round = |wall: &Wall<T>| matches!(wall.name, "rod" | "tube");
    for wall in round_walls::<T>().into_iter().filter(round) {
        let (face, frame) = (wall.face, &wall.frame);
        let (foot, top) = wall.room;
        let (from, to) = (0.0, FRAC_PI_2);
        // The section by the plane that touches the parallel at `foot` at the
        // azimuth `from`, and stands at `top` at `to`.
        let middle = |s: f64| frame.at(from, s) + (frame.at(PI, s) - frame.at(from, s)) * 0.5;
        let center = middle(top);
        let (long, short) = (frame.at(from, foot) - center, frame.at(to, top) - center);
        let section = geom::Ellipse::anchored(
            pt::<T>(frame.at(from, foot)),
            long.cross(short).normalize().map(T::from_f64),
            long.normalize().map(T::from_f64),
            geom_core::Size::fixture(T::from_f64(long.norm())),
            geom_core::Size::fixture(T::from_f64(short.norm())),
        );
        let mut body = wall.body.clone();
        let corners = [(from, foot), (to, foot), (to, top)];
        plant_by(&mut body, face, frame, &corners, |body, k, a, b| {
            if k < 2 {
                return side(frame, a, b);
            }
            on_the_chart(body, face, Curve3::Ellipse(section), to)
        });
        assert_eq!(found_on(&body, face), vec![], "{}", wall.name);
    }
}

/// **A window between a wall's parallel and a section that touches it
/// is no crossing**: the two leave the corner where they touch along one ray.
#[test]
fn a_window_between_two_conics_that_touch_is_no_crossing() {
    a_window_between_two_conics_that_touch::<f64>();
}

#[test]
fn a_window_between_two_conics_that_touch_is_no_crossing_at_the_certified_scalar() {
    a_window_between_two_conics_that_touch::<geom_core::Interval>();
}

fn a_window_with_a_cusp<T: Scalar>() {
    let round = |wall: &Wall<T>| matches!(wall.name, "rod" | "tube");
    for wall in round_walls::<T>().into_iter().filter(round) {
        let (face, frame) = (wall.face, &wall.frame);
        let (foot, top) = wall.room;
        // The ruling up from the cusp, and a curve that leaves the cusp along
        // it: how far `across` in azimuth it stands at each share of the way.
        let read = |across: &dyn Fn(f64) -> f64| {
            let corners = [(0.0, foot), (0.0, top), (across(1.0), top)];
            let mut body = wall.body.clone();
            plant_by(&mut body, face, frame, &corners, |body, k, a, b| {
                if k < 2 {
                    return side(frame, a, b);
                }
                drawn(body, face, |t| frame.at(across(t), foot + (top - foot) * t))
            });
            body
        };
        let leaves = read(&|t| -0.3 * t * t);
        assert_eq!(found_on(&leaves, face), vec![], "{}: a cusp", wall.name);
        // To the other side of the ruling first, and across it a twelfth of
        // the way up.
        let crosses = read(&|t| 0.03 * t * t * (1.0 - 12.0 * t));
        let found = found_on(&crosses, face);
        // It leaves the ruling by thirty microns before it crosses back,
        // three escalations at a coarse ε, where that may be undecided.
        let coarse = tol().eps() > 1e-7;
        let refused = |e: &_| match e {
            ValidationError::LoopCrossesItself { .. } => true,
            ValidationError::LoopSelfMeetingUndecided { .. } => coarse,
            _ => false,
        };
        assert!(found.iter().any(refused), "{}: {found:?}", wall.name);
    }
}

/// **A window whose rim has a cusp finishes, and one whose rim crosses itself
/// just past its cusp refuses**: a ruling and a curve that leave one vertex
/// along one ray. The curve keeps to one side of the ruling, or passes over
/// to the other side a little way up.
#[test]
fn a_rim_that_crosses_itself_past_its_cusp_refuses() {
    a_window_with_a_cusp::<f64>();
}

#[test]
fn a_rim_that_crosses_itself_past_its_cusp_refuses_at_the_certified_scalar() {
    a_window_with_a_cusp::<geom_core::Interval>();
}

/// **A pass over and back beside a cusp is refused where the rim's edge is read
/// in parts**: a spline that turns 140° round the wall over a parallel, and
/// keeps in the band of it for half the way, so that a part of it is cut there.
/// It finishes as it is. With a dip under the parallel, three escalations
/// deep and a twenty-fifth of the way long, it does not, wherever the dip is.
///
/// Asked at a coarse ε alone. At a finer one two edges a band apart over a
/// metre spend the search, and the loop is undecided with a dip or without.
#[test]
fn a_dip_beside_a_cusp_refuses_on_an_edge_read_in_parts() {
    if tol().eps() < 1e-7 {
        return;
    }
    let e = Band::linear(tol()).unwrap().escalate();
    let round = |wall: &Wall<f64>| matches!(wall.name, "rod" | "tube");
    for wall in round_walls::<f64>().into_iter().filter(round) {
        let (face, frame, (foot, top)) = (wall.face, &wall.frame, wall.room);
        let long = (frame.at(0.0, top) - frame.at(0.0, foot)).norm();
        let found = |dip: &dyn Fn(f64) -> f64| {
            // An escalation at the half, and a thousand at the end.
            let rise = |t: f64| (e * (2.0 * t).powi(10) - dip(t)) / long;
            let at = |t: f64| (2.4 * t, foot + (top - foot) * rise(t));
            let mut body = wall.body.clone();
            let corners = [(0.0, foot), (2.4, foot), at(1.0)];
            plant_by(&mut body, face, frame, &corners, |body, k, a, b| {
                if k < 2 {
                    return side(frame, a, b);
                }
                drawn(body, face, |t| frame.at(at(t).0, at(t).1))
            });
            found_on(&body, face)
        };
        assert_eq!(found(&|_| 0.0), vec![], "{}: no dip", wall.name);
        for middle in [0.1, 0.23, 0.38] {
            let found = found(&|t| {
                let near = ((t - middle) / 0.02).abs().min(1.0);
                3.0 * e * (1.0 - near * near).powi(3)
            });
            let refused = |e: &_| {
                matches!(
                    e,
                    ValidationError::LoopCrossesItself { .. }
                        | ValidationError::LoopSelfMeetingUndecided { .. }
                )
            };
            assert!(
                found.iter().any(refused),
                "{} at {middle}: {found:?}",
                wall.name
            );
        }
    }
}

fn two_windows_that_cross<T: Scalar>() {
    for wall in round_walls::<T>() {
        let (name, face) = (wall.name, wall.face);
        let gap = 40.0 * Band::linear(tol()).unwrap().escalate();
        let first = window((0.0, 0.5), (0.0, 0.6));
        for (second, meet) in [
            (window((0.5 + gap, 1.0), (0.2, 0.8)), false),
            (window((0.3, 1.0), (0.2, 0.8)), true),
        ] {
            let mut body = wall.body.clone();
            plant(&mut body, face, &wall.frame, &placed(&wall, &first));
            plant(&mut body, face, &wall.frame, &placed(&wall, &second));
            if !meet {
                assert_eq!(but_the_plug(&body), vec![], "{name}");
                continue;
            }
            // The pair is named once: which side of the one the other lies on
            // is no further finding.
            let found = found_on(&body, face);
            assert!(
                matches!(
                    found.as_slice(),
                    [ValidationError::RingMeetsRing {
                        contact: RingPairContact::EdgesMeet { .. },
                        ..
                    }]
                ),
                "{name}: {found:?}"
            );
        }
    }
}

#[test]
fn two_windows_that_cross_refuse() {
    two_windows_that_cross::<f64>();
}

#[test]
fn two_windows_that_cross_refuse_at_the_certified_scalar() {
    two_windows_that_cross::<geom_core::Interval>();
}

fn lo<T: Scalar>(x: T) -> f64 {
    x.ends().unwrap().lo()
}

fn hi<T: Scalar>(x: T) -> f64 {
    x.ends().unwrap().hi()
}

/// `face`'s outer loop, a half-edge at a time.
fn round_the_outline<T: Scalar>(body: &Body<T>, face: FaceKey) -> Vec<topo::HalfEdgeKey> {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the outer loop is a cycle")
    };
    body.loop_cycle(first).unwrap()
}

/// A vertex at `p` cut into the arc of `face`'s outer loop that runs through
/// it.
fn cut_at<T: Scalar>(body: &mut Body<T>, face: FaceKey, p: Point3<f64>) {
    let cut = |he| {
        let edge = body.get_half_edge(he).unwrap().edge;
        let curve = body.get_curve_geom(body.get_edge(edge).unwrap().curve);
        let curve = curve.unwrap().certified().unwrap();
        let Curve3::Circle(circle) = curve.carrier() else {
            return None;
        };
        let (u, v) = (circle.u_ref(), circle.axis().cross(circle.u_ref()));
        let w = pt::<T>(p) - circle.center();
        let turn = w.dot(v).atan2(w.dot(u));
        let (t0, t1) = curve.params();
        [-1.0, 0.0, 1.0]
            .map(|k| turn + T::from_f64(2.0 * PI * k))
            .into_iter()
            .find(|&t| hi(t0) < lo(t) && hi(t) < lo(t1))
            .filter(|&t| hi((curve.carrier().eval(t) - pt::<T>(p)).norm()) < 1e-6)
            .map(|t| (edge, t))
    };
    let (edge, t) = round_the_outline(body, face)
        .into_iter()
        .find_map(cut)
        .expect("a rim through the point");
    body.split_edge(edge, t, tol()).unwrap();
}

/// The half-edge of `face`'s outer loop that leaves its vertex nearest `p`.
fn leaving<T: Scalar>(body: &Body<T>, face: FaceKey, p: Point3<f64>) -> topo::HalfEdgeKey {
    let off = |&he: &topo::HalfEdgeKey| {
        let vertex = body.get_half_edge(he).unwrap().start;
        let at = *body
            .get_point(body.get_vertex(vertex).unwrap().point)
            .unwrap();
        hi((at - pt::<T>(p)).norm())
    };
    round_the_outline(body, face)
        .into_iter()
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .unwrap()
}

/// A notch cut into a wall from its lower rim, over the azimuths `us` and up
/// to `top` ([`notched_by`]).
fn notched<T: Scalar>(wall: &Wall<T>, low: f64, us: (f64, f64), top: f64) -> Body<T> {
    let corners = [(us.0, low), (us.0, top), (us.1, top), (us.1, low)];
    notched_by(wall, corners, |_, a, b| side(&wall.frame, a, b))
}

/// A notch cut into a wall from its lower rim, round `corners`, the first and
/// the last on that rim, each side `by` of the body and its corners: the
/// wall's outer loop, one of whose edges is its seam, twice, runs round it.
fn notched_by<T: Scalar>(
    wall: &Wall<T>,
    corners: [(f64, f64); 4],
    by: impl Fn(&Body<T>, (f64, f64), (f64, f64)) -> EdgeCurveSpec<T>,
) -> Body<T> {
    let (frame, face) = (&wall.frame, wall.face);
    let mut body = wall.body.clone();
    let feet = [corners[0], corners[3]].map(|(u, s)| frame.at(u, s));
    for foot in feet {
        cut_at(&mut body, face, foot);
    }
    let [from, to] = feet.map(|foot| leaving(&body, face, foot));
    let sides = [0, 1, 2].map(|k| by(&body, corners[k], corners[k + 1]));
    let [first, second, third] = sides;
    let p = |k: usize| pt::<T>(frame.at(corners[k].0, corners[k].1));
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let up = body.mev(fan(from), p(1), first, tol()).unwrap();
    let across = body.mev(fan(up.he_minus), p(2), second, tol()).unwrap();
    let close = body
        .mef(
            MefSite::Chords {
                he1: across.he_minus,
                he2: to,
            },
            third,
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    for edge in [up.edge, across.edge, close.edge] {
        body.describe_at_rest(edge, tol()).unwrap();
    }
    topo::mint_pcurves(&mut body, tol()).unwrap();
    body
}

fn an_outer_loop_across_its_own_seam<T: Scalar>() {
    let seamed = |wall: &Wall<T>| matches!(wall.name, "rod" | "cone");
    for wall in round_walls::<T>().into_iter().filter(seamed) {
        let low = if wall.name == "cone" { 1.0 } else { 0.0 };
        let top = 0.5 * (wall.room.0 + wall.room.1);
        let gap = 3.0 * Band::linear(tol()).unwrap().escalate();
        let short = notched(&wall, low, (wall.bound - 0.6, wall.bound - gap), top);
        assert_eq!(
            topo::validate_geometric_structural(&short, tol()),
            Ok(()),
            "{}: short of the seam",
            wall.name
        );
        let across = notched(&wall, low, (wall.bound - 0.6, wall.bound + 0.3), top);
        let errors = topo::validate_geometric_structural(&across, tol()).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::LoopCrossesItself { .. })),
            "{}: across the seam: {errors:?}",
            wall.name
        );
    }
}

/// **A notch whose rim runs across the wall's seam** refuses as the outer
/// loop crossing itself: the seam is an edge of that loop, and the face lies
/// on both sides of it. A notch a few eps short of the seam finishes.
#[test]
fn an_outer_loop_across_its_own_seam_refuses() {
    an_outer_loop_across_its_own_seam::<f64>();
}

#[test]
fn an_outer_loop_across_its_own_seam_refuses_at_the_certified_scalar() {
    an_outer_loop_across_its_own_seam::<geom_core::Interval>();
}

/// **A notch whose corner stands on the wall's seam** is refused by the same
/// finding, from either side of it: the face is all round the place on the
/// seam, whose half-discs no reading of two sides parts.
#[test]
fn an_outer_loop_with_a_corner_on_its_own_seam_refuses() {
    let seamed = |wall: &Wall<f64>| matches!(wall.name, "rod" | "cone");
    for wall in round_walls::<f64>().into_iter().filter(seamed) {
        let low = if wall.name == "cone" { 1.0 } else { 0.0 };
        let (mid, by) = (
            0.5 * (wall.room.0 + wall.room.1),
            0.2 * (wall.room.1 - wall.room.0),
        );
        for way in [-1.0, 1.0] {
            let at = |off: f64, s: f64| (wall.bound + way * off, s);
            // Up a meridian, to the seam and back below, and down another:
            // the walk runs toward increasing azimuth.
            let read = |tip: f64| {
                let corners = [at(0.6, low), at(0.6, mid), at(tip, mid - by), at(0.4, low)];
                let mut corners = corners;
                if way > 0.0 {
                    corners.reverse();
                }
                notched_by(&wall, corners, |body, (u, s), (v, t)| {
                    if u.to_bits() == v.to_bits() {
                        return side(&wall.frame, (u, s), (v, t));
                    }
                    let share = |x: f64| wall.frame.at(u + (v - u) * x, s + (t - s) * x);
                    drawn(body, wall.face, share)
                })
            };
            let short = found_on(&read(0.1), wall.face);
            assert_eq!(short, vec![], "{}, {way}: short of the seam", wall.name);
            let found = found_on(&read(0.0), wall.face);
            let crossed = |e: &_| matches!(e, ValidationError::LoopCrossesItself { .. });
            assert!(found.iter().any(crossed), "{}, {way}: {found:?}", wall.name);
        }
    }
}

/// **A seam beside its own narrow rim is decided wherever the body builds**:
/// a turned part whose cone, or whose cylinder, runs down to a rim of a few
/// times the band's escalation, its seam ending on that rim. The profile's
/// own gates refuse a narrower one.
#[test]
fn a_seam_beside_a_rim_a_few_eps_wide_finishes() {
    let escalate = Band::linear(tol()).unwrap().escalate();
    for (rise, run, times) in [
        (1.0, 0.0, 1.2),
        (0.866, 0.5, 2.0),
        (0.5, 0.866, 4.0),
        (0.17, 0.985, 10.0),
    ] {
        let r = times * escalate;
        let foot = r + run;
        let mut profile = vec![(0.0, 0.0), (r, 0.0), (foot, rise)];
        profile.extend([(foot, 2.0), (0.0, 2.0)].iter().filter(|_| run > 0.0));
        if run == 0.0 {
            profile.push((0.0, rise));
        }
        let body = revolved_polygon(&profile);
        assert_eq!(
            topo::validate_geometric_structural(&body, tol()),
            Ok(()),
            "a rise of {rise} from a rim of radius {r}"
        );
    }
}
