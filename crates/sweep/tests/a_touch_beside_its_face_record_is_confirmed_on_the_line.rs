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
    /// An end of the faces' touch has no record.
    Unbounded,
}

/// The gate's answer on the record of the edge at `edge` against `face`,
/// beside `faces`'s.
fn gate(
    what: &str,
    p: &Pose,
    faces: Option<(FaceKey, FaceKey)>,
    at: (Point3<f64>, FaceKey),
) -> Gate {
    gate_beside(what, p, faces, at, &[])
}

/// [`gate`], beside a record of each edge at `ends` against the disc's wall
/// too.
fn gate_beside(
    what: &str,
    p: &Pose,
    faces: Option<(FaceKey, FaceKey)>,
    (edge, face): (Point3<f64>, FaceKey),
    ends: &[Point3<f64>],
) -> Gate {
    let edge = edge_mid(&p.body, edge);
    let pairs = [(Cell::Edge(edge), Cell::Face(face))]
        .into_iter()
        .chain(faces.map(|(a, b)| (Cell::Face(a), Cell::Face(b))))
        .chain(ends.iter().map(|&end| {
            let end = edge_mid(&p.body, end);
            (Cell::Edge(end), Cell::Face(p.wall))
        }));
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
        [
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::FaceFaceTangentEnd { .. },
                ..
            },
        ] => Gate::Unbounded,
        found => panic!("{what}: {found:?}"),
    }
}

const UP: Point3<f64> = Point3::new(1.0, 0.0, 0.8);
const DOWN: Point3<f64> = Point3::new(1.0, 0.0, 0.2);

/// **A true record finishes**: each of the two arcs of the boss's rim,
/// beside the other's, whichever face the faces' record names first. With
/// one arc's record alone the touch has no record at its other end, and
/// refuses on that (C3).
#[test]
fn the_record_of_an_edge_that_meets_the_line_in_the_face_is_confirmed() {
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    for (at, other) in [(UP, DOWN), (DOWN, UP)] {
        for faces in [(p.wall, p.cap), (p.cap, p.wall)] {
            let read = |ends: &[_]| gate_beside("the rim", &p, Some(faces), (at, p.wall), ends);
            assert_eq!(
                read(&[other]),
                Gate::Finishes,
                "the rim at {at:?}, {faces:?}"
            );
            assert_eq!(read(&[]), Gate::Unbounded, "{at:?} alone, {faces:?}");
        }
    }
}

/// **An edge that leaves the face more slowly than to second order is
/// left in band**, though it meets the line in the face: `κ_rel` is the
/// edge's own (C3). The rim of a bore is tangent to the ruling, so it
/// leaves the wall to fourth order. A straight
/// edge crosses the ruling so nearly along it that it stays in the band
/// of the wall from end to end; crossing it at a tenth it is confirmed.
/// The bore's union is right, and refuses
/// (`work/reachhold/a-rim-tangent-to-a-tangent-line-refuses-in-band.md`).
///
/// Mutant: the edge's `κ_rel` not asked, red: both finish.
#[test]
fn an_edge_that_leaves_the_face_past_second_order_is_left_in_band() {
    let q = bored(0.0);
    let at = (Point3::new(1.0, 0.0, 0.5), q.wall);
    let got = gate("the bore", &q, Some((q.wall, q.cap)), at);
    assert_eq!(got, Gate::InBand, "the bore's rim");
    let shallow = Band::linear(tol()).unwrap().zero().sqrt();
    for (slant, want) in [(0.1, Gate::Finishes), (shallow, Gate::InBand)] {
        let corners = [
            (-0.3 * slant, -0.3),
            (0.5, -0.3),
            (0.5, 0.3),
            (0.3 * slant, 0.3),
        ];
        let four = profile::test_support::bulge_loop(sweep::test_support::corners(&corners));
        let mut body = disc(1.0);
        let host = body.solids().next().unwrap().0;
        let piece = topo::graft_disjoint(&mut body, &boss(vec![four], 1.0)).unwrap();
        let p = Pose {
            wall: face_at(&body, host, Point3::new(1.0, 0.0, 0.4)),
            far: face_at(&body, host, Point3::new(-1.0, 0.0, 0.4)),
            cap: face_at(&body, piece, Point3::new(1.0, 0.1, 0.4)),
            body,
        };
        let at = (Point3::new(1.0, 0.0, 0.5), p.wall);
        // The touch's other end, on the cap's lower edge.
        let end = Point3::new(1.0, 0.25 - 0.15 * slant, 0.2);
        let got = gate_beside("the slant", &p, Some((p.wall, p.cap)), at, &[end]);
        assert_eq!(got, want, "an edge crossing the ruling at {slant:e}");
    }
}

/// The boss bored by `r = 0.1`, the bore's rim passing the ruling at `s`,
/// against the disc.
fn bored(s: f64) -> Pose {
    let bore = circle((0.1 + s, 0.0), 0.1, PI / 2.0);
    pose(&disc(1.0), &boss(vec![rim(0.0), bore], 1.0), 1.0)
}

/// **With no record that the edge's wall and the face touch, nothing says
/// the two are tangent**, and the record stays in band: no face–face
/// record, one of the disc's other wall, or one of the wall and a face
/// the edge does not bound, the boss's far cap.
#[test]
fn an_edge_record_with_no_record_of_its_faces_beside_it_is_left_in_band() {
    let p = pose(&disc(1.0), &boss(vec![rim(0.0)], 1.0), 1.0);
    let piece = p.body.solid_of_face(p.cap).unwrap();
    let end = face_at(&p.body, piece, Point3::new(2.0, -0.05, 0.4));
    for (what, faces) in [
        ("no face record", None),
        ("a record of the other wall", Some((p.far, p.cap))),
        ("a record of the far cap", Some((p.wall, end))),
    ] {
        assert_eq!(gate(what, &p, faces, (UP, p.wall)), Gate::InBand, "{what}");
    }
}

/// **An edge that does not meet the line inside itself is not confirmed**:
/// the bore's rim passing the ruling by `s`, whose least distance from the
/// wall is `s²/2`, in band of it at a small `s` and off it at `0.05`; the
/// rim of the boss's other cap; and an arc that meets the line at its two
/// ends alone, whose touches are its vertices'.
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
    assert_eq!(got, Gate::Stale, "an arc with its ends on the line");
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
            .map_err(Box::new)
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
        matches!(
            up.as_ref().map_err(|e| &**e),
            Err(ValidationError::CensusEscalated { .. })
        ),
        "the upper arc, in band of the wall's end: {up:?}"
    );
    let turn = geom_core::Arc2 {
        centre: Point2::origin(),
        radius: 0.3,
        sweep: 2.0 * PI,
    };
    let start = Point2::new(0.3, 0.0);
    let whole: ProfileLoop<f64> = profile::RawLoop::new([(start, profile::Segment::Arc(turn))]);
    let p = pose(&disc(0.7), &boss(vec![whole.clone()], 1.0), 1.0);
    let got = alone(&p, Point3::new(1.0, -0.3, 0.5));
    assert_eq!(
        got,
        Ok(true),
        "one closed rim, its upper meeting past the wall"
    );
    let p = pose(&disc(0.8 + gap), &boss(vec![whole], 1.0), 1.0);
    let got = alone(&p, Point3::new(1.0, -0.3, 0.5));
    assert_eq!(
        got,
        Ok(true),
        "one closed rim, its upper meeting in band of the wall's end"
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

/// **An operation that divides such a touch carries its records**, in
/// either order of the union before it. The boss on the disc, cut by a
/// plane and by a block across the ruling and beside it: each result
/// holds the records of the touch's ends that are left, and those of the
/// ends that went are used up.
///
/// This row asks for the ends that were there;
/// [`a_cut_across_a_touch_records_the_ends_it_makes`] for the new ones.
///
/// Mutant: the carry reading an edge's piece with no face record beside
/// it, red: every cut refuses `Unread`. The same for the pieces the cut
/// takes away, red: the block round the upper end refuses `Unread`. The
/// face pair handed over in one order, red in one of the unions.
#[test]
fn a_touch_divided_by_an_operation_keeps_its_records() {
    let (disc, boss) = (done(disc(1.0)), done(boss(vec![rim(0.0)], 1.0)));
    for (order, a, b) in [("disc first", &disc, &boss), ("boss first", &boss, &disc)] {
        let Ok(BooleanResult::Body(touching)) = topo::union(a, b, tol()) else {
            panic!("the boss on the disc, {order}");
        };
        holds_the_touch(order, &touching.body, &[UP, DOWN]);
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
        // The last leaves both faces standing round the end it takes.
        let round = crate::line_contact_support::rect(0.9, -0.1, 1.1, 0.12);
        for (what, tool, (z, h), ends) in [
            ("top", &square, (0.6, 1.0), &[DOWN][..]),
            ("slab", &square, (0.45, 0.1), &[UP, DOWN]),
            ("block round the upper end", &round, (0.7, 0.2), &[DOWN]),
        ] {
            let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
            let tool = done(extruded(at, vec![tool.clone()], h, tol()));
            let got = topo::subtract(&touching.body, &tool, tol());
            let Ok(BooleanResult::Body(r)) = got else {
                panic!("{order}, less the {what}: {got:?}");
            };
            holds_the_touch(what, &r.body, ends);
        }
    }
}

/// Where the edge or vertex `cell` passes `(1, 0, z)`, each `z` once: an
/// edge where `y` changes sign along it, or is zero at an end. Of an edge
/// along the ruling, its two ends.
fn passes_the_ruling_at(body: &Body<f64>, cell: Cell) -> Vec<f64> {
    let on = |p: Point3<f64>| (p.x - 1.0).hypot(p.y) < 1e-9;
    let mut at: Vec<f64> = Vec::new();
    match cell {
        Cell::Vertex(v) => {
            let (_, p) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
            at.extend(on(p).then_some(p.z));
        }
        Cell::Edge(e) => {
            let curve = body.get_edge(e).unwrap().curve;
            let curve = body.get_curve_geom(curve).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let point = |t: f64| curve.carrier().eval(t);
            let n = 257;
            let step = (t1 - t0) / f64::from(n);
            let samples: Vec<_> = (0..=n).map(|i| point(t0 + step * f64::from(i))).collect();
            at.extend(
                [samples[0], point(t1)]
                    .into_iter()
                    .filter(|&p| on(p))
                    .map(|p| p.z),
            );
            if runs_along_the_ruling(body, e) {
                at.sort_by(f64::total_cmp);
                return at;
            }
            // A crossing right on a sample.
            for w in samples.windows(3) {
                if w[0].y * w[2].y < 0.0 && on(w[1]) {
                    at.push(w[1].z);
                }
            }
            for i in 0..n {
                let (mut a, mut b) = (t0 + step * f64::from(i), t0 + step * f64::from(i + 1));
                if point(a).y * point(b).y < 0.0 {
                    for _ in 0..60 {
                        let m = 0.5 * (a + b);
                        if point(a).y * point(m).y <= 0.0 {
                            b = m;
                        } else {
                            a = m;
                        }
                    }
                    at.extend(on(point(a)).then_some(point(a).z));
                }
            }
        }
        Cell::Face(_) => {}
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    at
}

/// Whether `edge` lies along the ruling: its ends and its middle are on it.
fn runs_along_the_ruling(body: &Body<f64>, edge: EdgeKey) -> bool {
    let curve = body.get_edge(edge).unwrap().curve;
    let curve = body.get_curve_geom(curve).unwrap().certified().unwrap();
    let (t0, t1) = curve.params();
    [t0, 0.5 * (t0 + t1), t1].into_iter().all(|t| {
        let p = curve.carrier().eval(t);
        (p.x - 1.0).hypot(p.y) < 1e-9
    })
}

/// **`body` records a touch at each of `ends` on the ruling `x = 1`,
/// `y = 0`, and at no other point of it**. A record is placed by the
/// vertex it holds, else by what its two edges both pass, an edge along the
/// ruling passing all of it between its ends, else by where the inside of
/// its edge passes the ruling. The face of a record is not read, nor the
/// edge beside a vertex, and a face–face record places nothing: whether a
/// record's two cells meet is the gate's reading.
fn bounded_at(what: &str, body: &AtRestBody<f64>, ends: &[f64]) {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let mut found: Vec<f64> = Vec::new();
    for (a, b) in topo::FinishedBody::records(body).cell_pairs() {
        let at = |c| passes_the_ruling_at(body, c);
        let point = [a, b].into_iter().find(|c| matches!(c, Cell::Vertex(_)));
        found.extend(match (point, a, b) {
            (Some(v), ..) => at(v),
            (None, Cell::Edge(x), Cell::Edge(y)) => {
                // Whether edge `e`, which passes the ruling at `ends`,
                // passes it at `z`.
                let passes = |e, ends: &[f64], z: f64| match (runs_along_the_ruling(body, e), ends)
                {
                    (true, &[lo, hi]) => (lo - 1e-9..=hi + 1e-9).contains(&z),
                    _ => ends.iter().any(|&w| near(z, w)),
                };
                let (p, q) = (at(a), at(b));
                let both = |&z: &f64| passes(x, &p, z) && passes(y, &q, z);
                p.iter().chain(&q).copied().filter(both).collect()
            }
            // Of an edge and a face, the meetings inside the edge.
            (None, Cell::Edge(e), Cell::Face(_)) | (None, Cell::Face(_), Cell::Edge(e)) => {
                let (u, v) = body.edge_vertices(e).unwrap();
                let its_ends = [at(Cell::Vertex(u)), at(Cell::Vertex(v))].concat();
                let inside = |z: &f64| !its_ends.iter().any(|&w| near(*z, w));
                at(Cell::Edge(e)).into_iter().filter(inside).collect()
            }
            _ => Vec::new(),
        });
    }
    found.sort_by(f64::total_cmp);
    found.dedup_by(|a, b| near(*a, *b));
    let same = found.len() == ends.len() && found.iter().zip(ends).all(|(&a, &b)| near(a, b));
    assert!(same, "{what}: records at {found:?}, for ends at {ends:?}");
}

/// The upright cylinder of radius `r` about `(x, 0)`, its seam at the
/// angle `seam`, from `z` up by `h`.
fn round(x: f64, r: f64, seam: f64, (z, h): (f64, f64)) -> AtRestBody<f64> {
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    done(extruded(at, vec![circle((x, 0.0), r, seam)], h, tol()))
}

/// The unions of the unit disc with what touches it along `x = 1`,
/// `y = 0`, each with the touch's two ends: another disc, the boss with
/// its rim's vertices off the ruling and on it, in both orders, and a
/// square-ended rod.
fn touching() -> Vec<(&'static str, AtRestBody<f64>, [f64; 2])> {
    let wall = done(disc(1.0));
    let (off, on) = [0.0, PI / 2.0]
        .map(|seam| done(boss(vec![rim(seam)], 1.0)))
        .into();
    let (other, rod) = (
        round(2.0, 1.0, PI / 2.0, (0.0, 1.0)),
        round(1.25, 0.25, PI / 2.0, (0.2, 0.6)),
    );
    [
        ("two discs", &wall, &other, [0.0, 1.0]),
        ("the boss", &wall, &off, [0.2, 0.8]),
        ("the boss first", &off, &wall, [0.2, 0.8]),
        (
            "the boss with its vertices on the ruling",
            &wall,
            &on,
            [0.2, 0.8],
        ),
        ("the rod", &wall, &rod, [0.2, 0.8]),
    ]
    .into_iter()
    .map(|(what, a, b, ends)| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(u)) => (what, u.body, ends),
        other => panic!("{what}: {other:?}"),
    })
    .collect()
}

/// **A cut across a line touch records the ends it makes** (C3): each
/// union of [`touching`], less a block that takes the top, a slab that
/// parts the touch in two, and, for the boss, a block whose lower face is
/// tilted, and its intersection with each. Every end is on record, the new
/// and the old.
///
/// Mutant: a section edge's twins read as every edge between its two ends,
/// red: each wall's half of the cut's circle counts for the other half,
/// and the new end is on no record.
#[test]
fn a_cut_across_a_touch_records_the_ends_it_makes() {
    let square = || vec![crate::line_contact_support::rect(-3.0, -3.0, 3.0, 3.0)];
    let level = |z: f64, h: f64| {
        let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        done(extruded(at, square(), h, tol()))
    };
    let c = core::f64::consts::FRAC_1_SQRT_2;
    let (u, v) = (Vec3::unit_x(), Vec3::new(0.0, c, c));
    let tilted = sketch_from_axes(Point3::new(0.0, 0.0, 0.5), u, v, tol());
    let tilted = done(extruded(tilted, square(), 2.0, tol()));
    for (what, body, [lo, hi]) in touching() {
        for (cut, tool, less, common) in [
            ("top", &level(0.6, 1.0), vec![lo, 0.6], vec![0.6, hi]),
            (
                "slab",
                &level(0.45, 0.1),
                vec![lo, 0.45, 0.55, hi],
                vec![0.45, 0.55],
            ),
            ("tilted block", &tilted, vec![lo, 0.5], vec![0.5, hi]),
        ] {
            if cut == "tilted block" && what != "the boss" {
                continue;
            }
            for (op, got, ends) in [
                ("less", topo::subtract(&body, tool, tol()), less),
                ("∩", topo::intersect(&body, tool, tol()), common),
            ] {
                let what = format!("{what} {op} the {cut}");
                match got {
                    Ok(BooleanResult::Body(r)) => bounded_at(&what, &r.body, &ends),
                    other => panic!("{what}: {other:?}"),
                }
            }
        }
    }
}

/// **A cut exactly through a touch's end keeps it on record, or
/// refuses.** A plane through the upper end, or along the ruling, leaves
/// the rim's piece touching at its own end alone, so the touch is that
/// vertex's on each side of a split. Two poses do not read, and refuse:
/// the two discs parted by a plane through the end at their tops, whose
/// upper sides touch at that point alone, and a block up from the end's
/// own level, which leaves the boss's rim whole and tangent to the cut's
/// new edge.
///
/// Mutants: an edge that meets the line at its ends alone left to the
/// surface's reading, red: the splits refuse `Unread`. An edge's minted
/// vertices read off the ends of its pieces by the pieces' own keys, red:
/// the split along the ruling refuses `Stale`.
#[test]
fn a_cut_through_a_touchs_end_keeps_it_or_refuses() {
    let c = core::f64::consts::FRAC_1_SQRT_2;
    let unread = |r: &topo::CarryRefusal| matches!(r, topo::CarryRefusal::Unread { .. });
    let split = |body: &AtRestBody<f64>, z: f64, normal: UnitVec3<f64>| {
        let origin = Point3::new(1.0, 0.0, z);
        let plane = topo::splitting::SplitPlane { origin, normal };
        topo::split(body, &plane, tol())
    };
    let tilted = UnitVec3::squared(Vec3::new(0.0, c, c));
    for (what, body, [lo, hi]) in touching() {
        for (cut, z, normal, above) in [
            ("through the end", hi, tilted, vec![hi]),
            ("along the ruling", 0.0, UnitVec3::exact_y(), vec![lo, hi]),
        ] {
            let sides = split(&body, z, normal);
            if (what, cut) == ("two discs", "through the end") {
                let Err(topo::SplitError::Finish(topo::SplitFinishError::Carry { refusal })) =
                    &sides
                else {
                    panic!("{what} {cut}: {sides:?}");
                };
                assert!(unread(refusal), "{what} {cut}: {refusal:?}");
                continue;
            }
            let sides = sides.unwrap_or_else(|e| panic!("{what} {cut}: {e:?}"));
            for (side, body, ends) in [
                ("above", sides.above.body(), &above),
                ("below", sides.below.body(), &vec![lo, hi]),
            ] {
                bounded_at(&format!("{what} {cut}, {side}"), body.unwrap(), ends);
            }
        }
    }
    let up = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.8));
    let up = extruded(
        up,
        vec![crate::line_contact_support::rect(0.5, -0.1, 1.5, 0.12)],
        0.5,
        tol(),
    );
    let boss = done(boss(vec![rim(0.0)], 1.0));
    let Ok(BooleanResult::Body(touching)) = topo::union(&done(disc(1.0)), &boss, tol()) else {
        panic!("the boss on the disc");
    };
    let got = topo::subtract(&touching.body, &done(up), tol());
    assert!(
        matches!(&got, Err(topo::BooleanError::CarryRefused { refusal, .. }) if unread(refusal)),
        "a block up from the end's level: {got:?}"
    );
}

/// **A split across a line touch that lies along a seam records its new
/// end on each side** (C3). A slanted plane leaves walls whose halves the
/// split merges, so the seam goes, and the cut's vertex with it into the
/// section's edge. Each body holds its old end and the new one on each
/// side, whichever of the two has a seam on the ruling.
///
/// Mutants: an edge's minted vertices read off its pieces' ends on each
/// side, red at the two discs, since the merge has taken the seam's pieces.
/// The seam's record in the cap left out of the face pairs that the rim is
/// read beside, red at the boss on the disc's seam, which refuses `Unread`.
#[test]
fn a_split_across_a_seams_touch_records_the_new_end_on_each_side() {
    let (on, off, all) = (0.0, PI / 2.0, (0.0, 1.0));
    let part = (0.2, 0.6);
    let [boss, turned] = [0.0, PI / 2.0].map(|at| done(boss(vec![rim(at)], 1.0)));
    let c = core::f64::consts::FRAC_1_SQRT_2;
    let normal = UnitVec3::squared(Vec3::new(0.0, c, c));
    let union = |a, b| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(u)) => u.body,
        other => panic!("the two touch: {other:?}"),
    };
    let split = |touching: &AtRestBody<f64>, z: f64| {
        let origin = Point3::new(1.0, 0.0, z);
        topo::split(
            touching,
            &topo::splitting::SplitPlane { origin, normal },
            tol(),
        )
    };
    let seamed = round(0.0, 1.0, on, all);
    let plain = round(0.0, 1.0, off, all);
    let beside = [
        round(2.0, 1.0, off, all),
        round(2.0, 1.0, on, all),
        round(1.25, 0.25, off, part),
        round(1.25, 0.25, on, part),
    ];
    for (what, a, b, [lo, hi], at) in [
        ("one seam", &seamed, &beside[0], [0.0, 1.0], &[0.5, 0.8][..]),
        ("both seams", &seamed, &beside[1], [0.0, 1.0], &[0.5, 0.8]),
        ("the boss", &plain, &boss, [0.2, 0.8], &[0.5]),
        (
            "the boss, the disc's seam",
            &seamed,
            &boss,
            [0.2, 0.8],
            &[0.5],
        ),
        (
            "the boss turned, the disc's seam",
            &seamed,
            &turned,
            [0.2, 0.8],
            &[0.5],
        ),
        ("the rod", &plain, &beside[2], [0.2, 0.8], &[0.5]),
        ("the rod's seam", &plain, &beside[3], [0.2, 0.8], &[0.5]),
        (
            "the rod, the disc's seam",
            &seamed,
            &beside[2],
            [0.2, 0.8],
            &[0.5],
        ),
    ] {
        for (order, a, b) in [("disc first", a, b), ("disc second", b, a)] {
            let touching = union(a, b);
            for &z in at {
                let what = format!("{what}, {order}, at {z}");
                let sides = split(&touching, z).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let body = sides.above.body().unwrap();
                bounded_at(&format!("{what}, above"), body, &[z, hi]);
                let body = sides.below.body().unwrap();
                bounded_at(&format!("{what}, below"), body, &[lo, z]);
            }
        }
    }
}

/// **A cut through a touch's end records the end on a side that keeps
/// nothing else of the touch** (C3), where the touch lay along the disc's
/// seam. The boss on the disc's seam, in each order of the union, cut
/// through each end by a plane tilted 45° along `y` and by one less steep,
/// which merges the seam only on the side that keeps the end alone. A split
/// records the whole touch on its other side. A block takes one side away,
/// by a subtract or an intersection.
///
/// Mutant: the seam's record in the cap naming the wall and the cap only
/// where the two confirm as a face–face record, red: at the less steep tilt
/// and at each block, no side holds a stretch of the line and the merged
/// seam, and the rim refuses `Unread`.
#[test]
fn a_side_left_only_the_end_of_a_seams_touch_records_it() {
    let [lo, hi] = [0.2, 0.8];
    let seamed = round(0.0, 1.0, 0.0, (0.0, 1.0));
    let boss = done(boss(vec![rim(0.0)], 1.0));
    let made = |what: &str, got| match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    // The block on the side of the plane through `at` that `n` points to.
    let block = |at: Point3<f64>, n: Vec3<f64>| {
        let n = n.normalize();
        let u = Vec3::unit_x().cross(n);
        let plane = sketch_from_axes(at, u, n.cross(u), tol());
        let rect = crate::line_contact_support::rect(-5.0, -5.0, 5.0, 5.0);
        done(extruded(plane, vec![rect], 5.0, tol()))
    };
    for (order, a, b) in [
        ("disc first", &seamed, &boss),
        ("disc second", &boss, &seamed),
    ] {
        let touching = made(order, topo::union(a, b, tol()));
        for tilt in [1.0, 0.3] {
            for (z, past) in [(hi, 1.0), (lo, -1.0)] {
                let what = format!("{order}, tilt {tilt}, through {z}");
                let origin = Point3::new(1.0, 0.0, z);
                // Out of the touch, past its end.
                let out = Vec3::new(0.0, tilt, 1.0) * past;
                let normal = UnitVec3::squared(out);
                let plane = topo::splitting::SplitPlane { origin, normal };
                let sides = topo::split(&touching, &plane, tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let [end, rest] = [&sides.above, &sides.below].map(|s| s.body().unwrap());
                bounded_at(&format!("{what}, the end's side"), end, &[z]);
                bounded_at(&format!("{what}, the other side"), rest, &[lo, hi]);
                for (op, got) in [
                    (
                        "less",
                        topo::subtract(&touching, &block(origin, -out), tol()),
                    ),
                    (
                        "meet",
                        topo::intersect(&touching, &block(origin, out), tol()),
                    ),
                ] {
                    let what = format!("{what}, {op}");
                    bounded_at(&what, &made(&what, got), &[z]);
                }
            }
        }
    }
}
