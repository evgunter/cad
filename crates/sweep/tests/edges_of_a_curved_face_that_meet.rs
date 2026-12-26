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
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey, LoopBoundary, RingContact, RingPairContact, ValidationError};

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

/// **A window planted on `face`** whose rim walks `corners` in turn, a plug
/// filling it and its loop a ring of `face`: grown off `face`'s outer loop
/// wherever the walk lies, since the Euler doors read no geometry.
fn plant<T: Scalar>(body: &mut Body<T>, face: FaceKey, frame: &Frame, corners: &[(f64, f64)]) {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the outer loop is a cycle")
    };
    let p = |k: usize| pt::<T>(frame.at(corners[k].0, corners[k].1));
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body.mev_line(fan(first), p(0), tol()).unwrap();
    let mut tip = strut.he_minus;
    let mut walked = Vec::new();
    for k in 1..corners.len() {
        let to = side(frame, corners[k - 1], corners[k]);
        let made = body.mev(fan(tip), p(k), to, tol()).unwrap();
        tip = made.he_minus;
        walked.push(made);
    }
    let close = body
        .mef(
            MefSite::Chords {
                he1: walked[0].he_plus,
                he2: tip,
            },
            side(frame, corners[0], corners[corners.len() - 1]),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    for edge in walked.iter().map(|made| made.edge).chain([close.edge]) {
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
        | ValidationError::LoopCrossesItself { face, .. } => Some(face),
        _ => None,
    };
    let errors = topo::validate_geometric_structural(body, tol()).err();
    let mut errors = errors.unwrap_or_default();

    errors.retain(|e| of(e) == Some(face));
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
        assert_eq!(
            topo::validate_geometric_structural(&beside, tol()),
            Ok(()),
            "{name}: beside"
        );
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
        assert_eq!(
            topo::validate_geometric_structural(&simple, tol()),
            Ok(()),
            "{name}: an ell"
        );
        let through = [
            (0.0, 0.5),
            (0.8, 0.5),
            (0.8, 1.0),
            (0.4, 1.0),
            (0.4, 0.0),
            (0.0, 0.0),
        ];
        let mut crossed = wall.body.clone();
        plant(&mut crossed, face, &wall.frame, &placed(&wall, &through));
        let found = found_on(&crossed, face);
        assert!(
            found
                .iter()
                .any(|e| matches!(e, ValidationError::LoopCrossesItself { .. })),
            "{name}: crossed: {found:?}"
        );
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
                assert_eq!(
                    topo::validate_geometric_structural(&body, tol()),
                    Ok(()),
                    "{name}"
                );
                continue;
            }
            let found = found_on(&body, face);
            assert!(
                found.iter().any(|e| matches!(
                    e,
                    ValidationError::RingMeetsRing {
                        contact: RingPairContact::EdgesMeet { .. },
                        ..
                    }
                )),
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
/// to `top`: the wall's outer loop, one of whose edges is its seam, twice,
/// runs round it.
fn notched<T: Scalar>(wall: &Wall<T>, low: f64, us: (f64, f64), top: f64) -> Body<T> {
    let (frame, face) = (&wall.frame, wall.face);
    let mut body = wall.body.clone();
    let feet = [us.0, us.1].map(|u| frame.at(u, low));
    for foot in feet {
        cut_at(&mut body, face, foot);
    }
    let [from, to] = feet.map(|foot| leaving(&body, face, foot));
    let corners = [(us.0, low), (us.0, top), (us.1, top), (us.1, low)];
    let p = |k: usize| pt::<T>(frame.at(corners[k].0, corners[k].1));
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let up = body
        .mev(fan(from), p(1), side(frame, corners[0], corners[1]), tol())
        .unwrap();
    let across = body
        .mev(
            fan(up.he_minus),
            p(2),
            side(frame, corners[1], corners[2]),
            tol(),
        )
        .unwrap();
    let close = body
        .mef(
            MefSite::Chords {
                he1: across.he_minus,
                he2: to,
            },
            side(frame, corners[2], corners[3]),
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
