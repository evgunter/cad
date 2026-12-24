//! **An edge–face record beside a face–face record of a tangent line is
//! confirmed where the edge meets that line** (`crates/topo/README.md`
//! C3). A round boss lies with its flat cap tangent to a disc's wall
//! along a ruling, and the cap's rim ends the touch at points inside
//! itself. Beside the ruling the rim leaves the wall to second order
//! only, so the crossing reading of the rim against the wall finds a
//! double root in band. The two faces' record says they touch, their
//! surfaces say along which line, and the rim meets the line cleanly.
//!
//! The rows ask the result gate ([`topo::finish`]) for records written by
//! hand, true ones and each altered in one respect, and then ask the
//! operations that write or carry such a record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Band, Point2, Point3, UnitVec3, Vec3};
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{extruded, sketch_from_axes};
use topo::{
    AtRestBody, Body, BooleanResult, Built, Cell, ContactKind, EdgeKey, FaceKey, StaleDeclaration,
    ValidationError,
};

use crate::common::operands::about_y;
use crate::line_contact_support::{circle, tol};

/// The unit disc about the `z` axis over `[0, h]`, two seams at
/// `y = ±1`.
fn disc(h: f64) -> Body<f64> {
    let plane = SketchPlane::xy_at(Point3::origin());
    extruded(plane, vec![circle((0.0, 0.0), 1.0, PI / 2.0)], h, tol())
}

/// The boss along `x` over `[x, x + 1]` whose profile is `loops`, in
/// `(y, z − 1/2)`.
fn boss(loops: Vec<ProfileLoop<f64>>, x: f64) -> Body<f64> {
    let at = Point3::new(x, 0.0, 0.5);
    let plane = sketch_from_axes(at, Vec3::unit_y(), Vec3::unit_z(), tol());
    extruded(plane, loops, 1.0, tol())
}

/// The boss's rim, `r = 0.3`: two arcs, their vertices at `seam`.
fn rim(seam: f64) -> ProfileLoop<f64> {
    circle((0.0, 0.0), 0.3, seam)
}

fn done(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(body), tol()).unwrap()
}

/// The face of `solid` holding `p` in its interior.
fn face_at(body: &Body<f64>, solid: topo::SolidKey, p: Point3<f64>) -> FaceKey {
    let band = Band::linear(tol()).unwrap();
    let on: Vec<_> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| body.solid_of_face(f) == Some(solid))
        .filter(|&f| {
            matches!(
                topo::test_support::face_holds(body, f, p, band),
                Ok(Some(topo::FaceContainment::In))
            )
        })
        .collect();
    assert_eq!(on.len(), 1, "one face holds {p:?}, got {on:?}");
    on[0]
}

/// The edge whose span has its middle nearest `p`, which is there but
/// for rounding.
fn edge_mid(body: &Body<f64>, p: Point3<f64>) -> EdgeKey {
    let (off, edge) = body
        .edges()
        .filter_map(|(k, e)| {
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            let (a, b) = curve.params();
            Some(((curve.carrier().eval(0.5 * (a + b)) - p).norm(), k))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
        .unwrap();
    assert!(off < 1e-12, "no edge has its middle at {p:?}: {off:e} off");
    edge
}

/// A disc and a boss in one body, with the faces the rows name.
struct Pose {
    body: Body<f64>,
    /// The half of the disc's wall round `(1, 0)`, which the cap touches.
    wall: FaceKey,
    /// The other half.
    far: FaceKey,
    /// The boss's cap at its start.
    cap: FaceKey,
}

fn pose(disc: &Body<f64>, boss: &Body<f64>, x: f64) -> Pose {
    let mut body = disc.clone();
    let host = disc.solids().next().unwrap().0;
    let piece = topo::graft_disjoint(&mut body, boss).unwrap();
    let mid = 0.4;
    Pose {
        wall: face_at(&body, host, Point3::new(1.0, 0.0, mid)),
        far: face_at(&body, host, Point3::new(-1.0, 0.0, mid)),
        cap: face_at(&body, piece, Point3::new(x, -0.05, mid)),
        body,
    }
}

/// What the result gate says of a list of records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gate {
    /// The body finishes on them.
    Finishes,
    /// The edge–face record is stale.
    Stale,
    /// The edge–face record is left in band.
    InBand,
}

/// The gate's answer on the record of the edge at `edge` against `face`,
/// beside `faces`'s.
fn gate(
    what: &str,
    p: &Pose,
    faces: Option<(FaceKey, FaceKey)>,
    (edge, face): (Point3<f64>, FaceKey),
) -> Gate {
    let edge = edge_mid(&p.body, edge);
    let pairs = [(Cell::Edge(edge), Cell::Face(face))]
        .into_iter()
        .chain(faces.map(|(a, b)| (Cell::Face(a), Cell::Face(b))));
    let records = topo::test_support::records(&p.body, pairs);
    let built = Built::of(p.body.clone()).recording(records);
    let Err(refused) = topo::finish(built, tol()) else {
        return Gate::Finishes;
    };
    let stale = StaleDeclaration::EdgeFace { edge, face };
    let is_stale = |e: &ValidationError| matches!(e, ValidationError::StaleContactDeclaration { declaration } if *declaration == stale);
    let in_band = |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
    match refused.as_slice() {
        found if found.iter().any(is_stale) => Gate::Stale,
        found if found.iter().any(in_band) => Gate::InBand,
        found => panic!("{what}: {found:?}"),
    }
}

const UP: Point3<f64> = Point3::new(1.0, 0.0, 0.8);
const DOWN: Point3<f64> = Point3::new(1.0, 0.0, 0.2);

/// **A true record finishes**: each of the two arcs of the boss's rim,
/// and the rim of a bore through the boss that is tangent to the ruling.
#[test]
fn the_record_of_an_edge_that_meets_the_line_in_the_face_is_confirmed() {
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    for at in [UP, DOWN] {
        let got = gate("the rim", &p, Some((p.wall, p.cap)), (at, p.wall));
        assert_eq!(got, Gate::Finishes, "the rim at {at:?}");
        let got = gate("the rim", &p, Some((p.cap, p.wall)), (at, p.wall));
        assert_eq!(got, Gate::Finishes, "the rim at {at:?}, the faces swapped");
    }
    let q = bored(0.0);
    let at = (Point3::new(1.0, 0.0, 0.5), q.wall);
    let got = gate("the bore", &q, Some((q.wall, q.cap)), at);
    assert_eq!(got, Gate::Finishes, "the bore's rim");
}

/// The boss bored by `r = 0.1`, the bore's rim passing the ruling at `s`,
/// against the disc.
fn bored(s: f64) -> Pose {
    let bore = circle((0.1 + s, 0.0), 0.1, PI / 2.0);
    pose(&disc(1.0), &boss(vec![rim(0.0), bore], 1.0), 1.0)
}

/// **With no record that the edge's wall and the face touch, nothing says
/// the two are tangent**, and the record stays in band: no face–face
/// record, or one of the disc's other wall.
#[test]
fn an_edge_record_with_no_record_of_its_faces_beside_it_is_left_in_band() {
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    for (what, faces) in [
        ("no face record", None),
        ("a record of the other wall", Some((p.far, p.cap))),
    ] {
        assert_eq!(gate(what, &p, faces, (UP, p.wall)), Gate::InBand, "{what}");
    }
}

/// **An edge that does not meet the line inside itself is not confirmed**:
/// the bore's rim passing the ruling by `s`, whose least distance from the
/// wall is `s²/2`, in band of it at a small `s` and off it at `0.05`; the
/// rim of the boss's other cap; and an arc that meets the line at its two
/// ends alone.
#[test]
fn an_edge_that_misses_the_line_is_not_confirmed() {
    let zero = Band::linear(tol()).unwrap().zero();
    for (s, want) in [((0.8 * zero).sqrt(), Gate::InBand), (0.05, Gate::Stale)] {
        let q = bored(s);
        let at = (Point3::new(1.0, s, 0.5), q.wall);
        let got = gate("the bore", &q, Some((q.wall, q.cap)), at);
        assert_eq!(got, want, "the bore's rim {s:e} off the line");
    }
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    let at = (Point3::new(2.0, 0.0, 0.8), p.wall);
    let got = gate("the other cap", &p, Some((p.wall, p.cap)), at);
    assert_eq!(got, Gate::Stale, "the other cap's rim");
    let q = pose(&disc(1.0), &boss(vec![rim(PI / 2.0)], 1.0), 1.0);
    let at = (Point3::new(1.0, 0.3, 0.5), q.wall);
    let got = gate("the ends", &q, Some((q.wall, q.cap)), at);
    assert_eq!(got, Gate::InBand, "an arc with its ends on the line");
}

/// **A record of a face the edge does not touch is not confirmed**: the
/// disc's other wall, on the same cylinder, with the true face record
/// beside it or one naming that wall.
#[test]
fn a_record_of_another_face_on_the_carrier_is_not_confirmed() {
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    for (faces, want) in [
        ((p.wall, p.cap), Gate::InBand),
        ((p.far, p.cap), Gate::Stale),
    ] {
        let got = gate("the other wall", &p, Some(faces), (UP, p.far));
        assert_eq!(got, want, "beside {faces:?}");
    }
}

/// **A cap that is not tangent on this body is not confirmed**, whatever
/// the records say: the boss moved `1e-3` off the wall, or into it.
#[test]
fn a_tangency_that_does_not_hold_on_the_body_is_not_confirmed() {
    for x in [1.001, 0.999] {
        let p = pose(&disc(1.0), &boss(vec![rim(0.0)], x), x);
        let at = (Point3::new(x, 0.0, 0.8), p.wall);
        let got = gate("the moved cap", &p, Some((p.wall, p.cap)), at);
        assert_eq!(got, Gate::Stale, "the cap at x = {x}");
    }
}

/// **The face's trim is asked at each meeting.** The disc ends at `h`, so
/// the line runs on past its wall. A rim arc that meets the line in the
/// wall is confirmed, one that meets it past the wall is stale, and one
/// that meets it in band of the wall's end is left in band. One closed
/// rim meets the line twice, and either meeting confirms it. Each record
/// is asked alone, since the faces' own is in band where the rim's is.
#[test]
fn a_meeting_the_faces_trim_leaves_out_is_not_a_touch() {
    let alone = |p: &Pose, at: Point3<f64>| {
        let pair = (edge_mid(&p.body, at), p.wall);
        let faces = [(p.wall, p.cap)];
        topo::test_support::edge_face_record_confirms(&p.body, pair, &faces, tol())
    };
    let gap = 3.0 * Band::linear(tol()).unwrap().zero();
    let p = pose(&disc(0.7), &boss(vec![rim(0.0)], 1.0), 1.0);
    assert_eq!(alone(&p, DOWN), Ok(true), "the lower arc, in the wall");
    assert_eq!(alone(&p, UP), Ok(false), "the upper arc, past the wall");
    let faces = Some((p.wall, p.cap));
    assert_eq!(gate("up", &p, faces, (UP, p.wall)), Gate::Stale);
    let p = pose(&disc(0.8 + gap), &boss(vec![rim(0.0)], 1.0), 1.0);
    let up = alone(&p, UP);
    assert!(
        matches!(up, Err(ValidationError::CensusEscalated { .. })),
        "the upper arc, in band of the wall's end: {up:?}"
    );
    let turn = geom_core::Arc2 {
        centre: Point2::origin(),
        radius: 0.3,
        sweep: 2.0 * PI,
    };
    let start = Point2::new(0.3, 0.0);
    let whole = profile::RawLoop::new([(start, profile::Segment::Arc(turn))]);
    let p = pose(&disc(0.7), &boss(vec![whole], 1.0), 1.0);
    let got = alone(&p, Point3::new(1.0, -0.3, 0.5));
    assert_eq!(
        got,
        Ok(true),
        "one closed rim, its upper meeting past the wall"
    );
}

/// Whether `edge` passes through `p`, read at samples a thousandth apart.
fn passes(body: &Body<f64>, edge: EdgeKey, p: Point3<f64>) -> bool {
    let curve = body.get_edge(edge).unwrap().curve;
    let curve = body.get_curve_geom(curve).unwrap().certified().unwrap();
    let (a, b) = curve.params();
    (0..=4096)
        .any(|i| (curve.carrier().eval(a + (b - a) * f64::from(i) / 4096.0) - p).norm() < 1e-3)
}

/// `body`'s records hold a face–face touch, and an edge–face one at each
/// of `ends`, every edge–face one at one of them.
fn holds_the_touch(what: &str, body: &AtRestBody<f64>, ends: &[Point3<f64>]) {
    let kinds: Vec<_> = topo::FinishedBody::records(body).kinds().collect();
    let edges: Vec<_> = kinds
        .iter()
        .filter_map(|k| match k {
            ContactKind::EdgeFace(e, _) => Some(*e),
            _ => None,
        })
        .collect();
    for &p in ends {
        let at = edges.iter().any(|&e| passes(body, e, p));
        assert!(at, "{what}: no edge–face record at {p:?} in {kinds:?}");
    }
    for &e in &edges {
        let at = ends.iter().any(|&p| passes(body, e, p));
        assert!(at, "{what}: {e:?} is recorded off the touch's ends");
    }
    let faces = |k: &ContactKind| matches!(k, ContactKind::FaceFace(..));
    assert_eq!(
        kinds.iter().any(faces),
        !ends.is_empty(),
        "{what}: {kinds:?}"
    );
}

/// **A rod lying on a puck's flat builds in both orders**, on a whole puck
/// and on three quarters of one, whose rims cross the ruling the rod
/// touches with no vertex at one or both of the crossings.
#[test]
fn a_rod_on_a_puck_builds() {
    let lay = Affine3::translation(Vec3::new(0.0, 0.25, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -PI / 2.0);
    let rod = topo::transform_rigid(
        &about_y(tol(), (0.0, 0.25), (-1.5, 1.5), None, 0.7, 0.0),
        &geom_core::test_support::rigid(&lay, tol()),
    );
    let rod = done(rod.unwrap());
    let ends = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
    let (whole, part) = (None, Some(1.5 * PI));
    for (what, turn, ends) in [
        ("a whole puck", whole, &ends[..]),
        ("three quarters", part, &ends[1..]),
    ] {
        let puck = done(about_y(tol(), (0.0, 1.0), (-0.3, 0.0), turn, 0.4, 0.0));
        for (a, b) in [(&puck, &rod), (&rod, &puck)] {
            let got = topo::union(a, b, tol());
            let Ok(BooleanResult::Body(r)) = got else {
                panic!("{what}: {got:?}");
            };
            holds_the_touch(what, &r.body, ends);
        }
    }
}

/// **An operation that divides such a touch carries its records.** The
/// boss on the disc, cut by a plane and by a block across the ruling and
/// beside it: each result holds the records of the touch's ends that are
/// left, and those of the ends that went are used up.
///
/// Mutant: the carry reading an edge's piece with no face record beside
/// it, red: every cut refuses `Unread`. The same for the pieces the cut
/// takes away, red: the block round the upper end refuses `Unread`.
#[test]
fn a_touch_divided_by_an_operation_keeps_its_records() {
    let (disc, boss) = (done(disc(1.0)), done(boss(vec![rim(0.0)], 1.0)));
    let Ok(BooleanResult::Body(touching)) = topo::union(&disc, &boss, tol()) else {
        panic!("the boss on the disc");
    };
    holds_the_touch("the union", &touching.body, &[UP, DOWN]);
    let across = (Point3::new(0.0, 0.0, 0.6), UnitVec3::exact_z());
    let along = (Point3::new(0.0, 0.1, 0.0), UnitVec3::exact_y());
    for ((origin, normal), above, below) in
        [(across, &[UP][..], &[DOWN][..]), (along, &[], &[UP, DOWN])]
    {
        let plane = topo::splitting::SplitPlane { origin, normal };
        let cut = topo::split(&touching.body, &plane, tol()).unwrap();
        holds_the_touch("above", cut.above.body().unwrap(), above);
        holds_the_touch("below", cut.below.body().unwrap(), below);
    }
    let square = crate::line_contact_support::rect(-3.0, -3.0, 3.0, 3.0);
    for (z, h, ends) in [(0.6, 1.0, &[DOWN][..]), (0.45, 0.1, &[UP, DOWN])] {
        let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        let tool = done(extruded(at, vec![square.clone()], h, tol()));
        let got = topo::subtract(&touching.body, &tool, tol());
        let Ok(BooleanResult::Body(r)) = got else {
            panic!("less a slab from {z}: {got:?}");
        };
        holds_the_touch("less a slab", &r.body, ends);
    }
    // A block that takes the upper end and leaves both faces standing.
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.7));
    let block = crate::line_contact_support::rect(0.9, -0.1, 1.1, 0.12);
    let tool = done(extruded(at, vec![block], 0.2, tol()));
    let got = topo::subtract(&touching.body, &tool, tol());
    let Ok(BooleanResult::Body(r)) = got else {
        panic!("less a block round the upper end: {got:?}");
    };
    holds_the_touch("less a block", &r.body, &[DOWN]);
}

mod r2 {
    use super::*;
    fn full(p: &Pose, faces: (FaceKey, FaceKey), (e, f): (EdgeKey, FaceKey)) -> String {
        let with = |cells: Vec<(Cell, Cell)>| {
            let r = topo::test_support::records(&p.body, cells);
            match topo::finish(Built::of(p.body.clone()).recording(r), tol()) {
                Ok(_) => "FINISHES".to_string(),
                Err(e) => format!("{e:?}").chars().take(420).collect(),
            }
        };
        let ff = (Cell::Face(faces.0), Cell::Face(faces.1));
        let ef = (Cell::Edge(e), Cell::Face(f));
        let alone = topo::test_support::edge_face_record_confirms(&p.body, (e, f), &[faces], tol());
        let bare = topo::test_support::edge_face_record_confirms(&p.body, (e, f), &[], tol());
        let s = |r: Result<bool, ValidationError>| match r {
            Ok(b) => format!("{b}"),
            Err(e) => format!("{e:?}").chars().take(160).collect(),
        };
        format!(
            "\n   beside: {}\n   bare:   {}\n   gate EF+FF: {}\n   gate FF: {}",
            s(alone),
            s(bare),
            with(vec![ef, ff]),
            with(vec![ff])
        )
    }
    /// A plane tilted by `d` about the disc's lower rim point.
    #[test]
    fn tilted() {
        for d in [0.0, 1e-9, 1e-8, 1e-7, 1e-6, 1e-4, 1e-2, -1e-8, -1e-6, -1e-4] {
            let mut disc = extruded(
                SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.2)),
                vec![circle((0.0, 0.0), 1.0, PI / 2.0)],
                0.6,
                tol(),
            );
            let host = disc.solids().next().unwrap().0;
            let plane = sketch_from_axes(
                Point3::new(1.0, 0.0, 0.2),
                Vec3::unit_y(),
                Vec3::new(d, 0.0, 1.0),
                tol(),
            );
            let block = extruded(
                plane,
                vec![crate::line_contact_support::rect(-2.0, -1.0, 2.0, 3.0)],
                1.0,
                tol(),
            );
            let piece = topo::graft_disjoint(&mut disc, &block).unwrap();
            let k = (1.0 + d * d).sqrt();
            let at = |v: f64| Point3::new(1.0 + d * v / k, -0.05, 0.2 + v / k);
            let p = Pose {
                wall: face_at(&disc, host, Point3::new(1.0, 0.0, 0.5)),
                far: face_at(&disc, host, Point3::new(-1.0, 0.0, 0.5)),
                cap: face_at(&disc, piece, at(0.3)),
                body: disc,
            };
            for (n, z) in [("up", 0.8), ("low", 0.2)] {
                let e = edge_mid(&p.body, Point3::new(1.0, 0.0, z));
                println!(
                    "## tilt {d:e} {n}: {}",
                    full(&p, (p.wall, p.cap), (e, p.cap))
                );
            }
        }
    }
    /// A straight edge of the cap crossing the ruling at angle `th`.
    #[test]
    fn slanted() {
        for th in [1e-1, 1e-3, 1e-4, 1e-5, 1e-6, 1e-8] {
            let l = profile::test_support::bulge_loop(sweep::test_support::corners(&[
                (-0.3 * th, -0.3),
                (0.5, -0.3),
                (0.5, 0.3),
                (0.3 * th, 0.3),
            ]));
            let mut body = disc(1.0);
            let host = body.solids().next().unwrap().0;
            let b = boss(vec![l], 1.0);
            let piece = topo::graft_disjoint(&mut body, &b).unwrap();
            let p = Pose {
                wall: face_at(&body, host, Point3::new(1.0, 0.0, 0.4)),
                far: face_at(&body, host, Point3::new(-1.0, 0.0, 0.4)),
                cap: face_at(&body, piece, Point3::new(1.0, 0.1, 0.4)),
                body,
            };
            let e = edge_mid(&p.body, Point3::new(1.0, 0.0, 0.5));
            println!(
                "## slant {th:e}: {}",
                full(&p, (p.wall, p.cap), (e, p.wall))
            );
            for (o, a, c) in [("d+b", disc(1.0), b.clone()), ("b+d", b.clone(), disc(1.0))] {
                match topo::union(&done(a), &done(c), tol()) {
                    Ok(BooleanResult::Body(r)) => println!(
                        "   union {o}: {:?}",
                        crate::line_contact_support::records_of(&r.body)
                    ),
                    Ok(_) => println!("   union {o}: ?"),
                    Err(e) => println!(
                        "   union {o}: REFUSES {}",
                        format!("{e:?}").chars().take(250).collect::<String>()
                    ),
                }
            }
        }
    }
    /// The wall with a hole round the upper meeting.
    #[test]
    fn hole() {
        for (n, z) in [("hole on the upper meeting", 0.8), ("hole elsewhere", 0.5)] {
            let drill = done({
                let plane = sketch_from_axes(
                    Point3::new(0.5, 0.0, z),
                    Vec3::unit_y(),
                    Vec3::unit_z(),
                    tol(),
                );
                extruded(plane, vec![circle((0.0, 0.0), 0.05, 0.3)], 1.0, tol())
            });
            let Ok(BooleanResult::Body(d)) = topo::subtract(&done(disc(1.0)), &drill, tol()) else {
                panic!()
            };
            let mut body = (*d.body).clone();
            let host = body.solids().next().unwrap().0;
            let piece = topo::graft_disjoint(&mut body, &boss(vec![rim(0.0)], 1.0)).unwrap();
            let p = Pose {
                wall: face_at(&body, host, Point3::new(1.0, 0.0, 0.3)),
                far: face_at(&body, host, Point3::new(-1.0, 0.0, 0.4)),
                cap: face_at(&body, piece, Point3::new(1.0, -0.05, 0.4)),
                body,
            };
            for at in [UP, DOWN] {
                let e = edge_mid(&p.body, at);
                println!("## {n} {at:?}: {}", full(&p, (p.wall, p.cap), (e, p.wall)));
            }
        }
    }
    /// The stale face records: the disc too short for the cap, or another solid's face.
    #[test]
    fn stale_faces() {
        for h in [0.1, 0.25] {
            let p = pose_at(&disc(h), &boss(vec![rim(0.0)], 1.0), 0.05);
            for at in [UP, DOWN] {
                let e = edge_mid(&p.body, at);
                println!(
                    "## h={h} {at:?}: {}",
                    full(&p, (p.wall, p.cap), (e, p.wall))
                );
            }
        }
        let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    }
    fn pose_at(disc: &Body<f64>, boss: &Body<f64>, z: f64) -> Pose {
        let mut body = disc.clone();
        let host = disc.solids().next().unwrap().0;
        let piece = topo::graft_disjoint(&mut body, boss).unwrap();
        Pose {
            wall: face_at(&body, host, Point3::new(1.0, 0.0, z)),
            far: face_at(&body, host, Point3::new(-1.0, 0.0, z)),
            cap: face_at(&body, piece, Point3::new(1.0, -0.05, 0.4)),
            body,
        }
    }
}
