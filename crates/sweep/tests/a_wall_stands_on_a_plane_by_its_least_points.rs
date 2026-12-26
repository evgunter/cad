//! **One wall read against one plane** (`topo`'s
//! `test_support::stands_as_recorded`): each row has a wall that goes below
//! the plane, or touches it off the record, in one way alone, and the same
//! wall where it stands clear or its touch is on record. A body that is wrong
//! is wrong in several ways at once, so a row over the whole census does not
//! say which reading refused it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom::Surface;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{ball_poled, brick, extruded, revolved_about_y, sketch_at, turn_about};
use topo::test_support::stands_as_recorded;
use topo::{Body, EdgeKey, FaceKey, VertexKey};

type Outline = Vec<(f64, f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

/// What of a wall is on record: its corners, the edges of its seat, and
/// other edges.
#[derive(Default)]
struct Record {
    corners: Vec<VertexKey>,
    seats: Vec<EdgeKey>,
    edges: Vec<EdgeKey>,
}

/// Whether `wall` stands on the plane at height `at`, its outward side up.
fn stands((body, wall): (&Body<f64>, FaceKey), at: f64, held: &Record) -> bool {
    let plate = brick((-5.0, 5.0), (-5.0, 5.0), (at - 1.0, at), tol());
    let top = the(&plate, |s| {
        matches!(s, Surface::Plane { frame, .. }
            if frame.axis().z.abs() > 0.9 && (frame.origin().z - at).abs() < 1e-12)
    });
    let record = (&held.corners[..], &held.seats[..], &held.edges[..]);
    stands_as_recorded((body, wall), (&plate, top), record, tol())
}

/// The faces whose surface `is`.
fn faces(body: &Body<f64>, is: impl Fn(&Surface<f64>) -> bool) -> Vec<FaceKey> {
    (body.faces().map(|(f, _)| f))
        .filter(|&f| is(body.face_surface(f).unwrap()))
        .collect()
}

/// The one face whose surface `is`.
fn the(body: &Body<f64>, is: impl Fn(&Surface<f64>) -> bool) -> FaceKey {
    let [f] = faces(body, is)[..] else {
        panic!("one such face")
    };
    f
}

/// `face`'s edges that go down to height `at` or lie at it, by samples.
fn edges_at(body: &Body<f64>, face: FaceKey, at: f64) -> Vec<EdgeKey> {
    (body.edges().map(|(e, _)| e))
        .filter(|&e| {
            let (a, b) = topo::readback::edge_sides(body, e).unwrap().faces();
            (a == face || b == face) && (least(body, e) - at).abs() < 1e-9
        })
        .collect()
}

/// The least height of an edge, by a sample and a search about it.
fn least(body: &Body<f64>, e: EdgeKey) -> f64 {
    let curve = body.edge(e).unwrap().certified().unwrap();
    let (a, b) = curve.params();
    let z = |s: f64| curve.carrier().eval(a + (b - a) * s).z;
    let n = 2000;
    let k = (0..=n)
        .min_by(|&i, &j| z(f64::from(i) / f64::from(n)).total_cmp(&z(f64::from(j) / f64::from(n))))
        .unwrap();
    let at = |k: i32| (f64::from(k) / f64::from(n)).clamp(0.0, 1.0);
    let (mut lo, mut hi) = (at(k - 1), at(k + 1));
    for _ in 0..100 {
        let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if z(p) <= z(q) { hi = q } else { lo = p }
    }
    z(lo).min(z(hi)).min(z(0.5 * (lo + hi)))
}

fn ends(body: &Body<f64>, e: EdgeKey) -> [VertexKey; 2] {
    body.edge_vertices(e).unwrap().into()
}

/// A circle of three arcs, from azimuth `from`.
fn round((x, y): (f64, f64), r: f64, from: f64) -> Outline {
    (0..3)
        .map(|i| {
            let t = from + 2.0 * PI * f64::from(i) / 3.0;
            (x + r * t.cos(), y + r * t.sin(), (PI / 6.0).tan())
        })
        .collect()
}

fn corners(outline: &Outline) -> Vec<(Point2<f64>, f64)> {
    (outline.iter())
        .map(|&(x, y, b)| (Point2::new(x, y), b))
        .collect()
}

/// `outline`, along x and up, extruded along y.
fn lying(outline: &Outline) -> Body<f64> {
    let plane = SketchPlane::from_frame(RigidMotion::squared(
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
    ));
    extruded(plane, vec![bulge_loop(corners(outline))], 1.0, tol())
}

/// A round bar of radius 0.5 lying with its lowest line at height 1.5: inside
/// one of its three walls, or `split` between two.
fn bar(split: bool) -> Body<f64> {
    let from = if split { -PI / 2.0 } else { PI / 2.0 };
    lying(&round((0.5, 2.0), 0.5, from))
}

fn is_plane(s: &Surface<f64>) -> bool {
    matches!(s, Surface::Plane { .. })
}

fn round_walls(body: &Body<f64>) -> Vec<FaceKey> {
    faces(body, |s| !is_plane(s))
}

/// Every wall of `walls` stands or not, as `want` says.
fn all(body: &Body<f64>, walls: &[FaceKey], at: f64, held: &Record, want: bool, why: &str) {
    assert!(!walls.is_empty(), "{why}: the premise");
    for &w in walls {
        assert_eq!(stands((body, w), at, held), want, "{why}: {w:?} at {at}");
    }
}

/// How many of `walls` do not stand.
fn fallen(body: &Body<f64>, walls: &[FaceKey], at: f64) -> usize {
    (walls.iter())
        .filter(|&&w| !stands((body, w), at, &Record::default()))
        .count()
}

/// The flat end of a bar is as low as the trough of its arc.
#[test]
fn a_flat_wall_is_read_along_its_arcs() {
    let bar = bar(false);
    let ends = faces(&bar, is_plane);
    let none = Record::default();
    all(&bar, &ends, 1.4, &none, true, "clear");
    all(
        &bar,
        &ends,
        1.6,
        &none,
        false,
        "its arc below, its corners above",
    );
    all(&bar, &ends, 1.5, &none, false, "its arc touches");
    for &end in &ends {
        let edges = edges_at(&bar, end, 1.5);
        assert_eq!(edges.len(), 1, "one arc comes down");
        let held = Record {
            edges,
            ..Record::default()
        };
        all(
            &bar,
            &[end],
            1.5,
            &held,
            true,
            "its arc's touch is on record",
        );
        let below = "its arc is on record, and below";
        all(&bar, &[end], 1.6, &held, false, below);
    }
}

/// A round wall touches along a line between two arcs that touch each at a
/// point: with the arcs on record, the line is not.
#[test]
fn a_round_wall_is_read_along_its_lowest_line() {
    let whole = bar(false);
    let walls = round_walls(&whole);
    assert_eq!(fallen(&whole, &walls, 1.4), 0);
    assert_eq!(fallen(&whole, &walls, 1.5), 1);
    let low = *(walls.iter())
        .find(|&&w| !stands((&whole, w), 1.5, &Record::default()))
        .unwrap();
    let edges = edges_at(&whole, low, 1.5);
    assert_eq!(edges.len(), 2, "both its arcs");
    let held = Record {
        edges,
        ..Record::default()
    };
    all(
        &whole,
        &[low],
        1.5,
        &held,
        false,
        "the line between the arcs",
    );
    // The line an edge of two walls, and on record.
    let split = bar(true);
    let beside: Vec<_> = (round_walls(&split).into_iter())
        .filter(|&w| !stands((&split, w), 1.5, &Record::default()))
        .collect();
    assert_eq!(beside.len(), 2);
    for &w in &beside {
        let edges = edges_at(&split, w, 1.5);
        let line = (edges.into_iter())
            .find(|&e| {
                ends(&split, e).iter().all(|&v| {
                    let (_, p) = split.vertex_points().find(|&(u, _)| u == v).unwrap();
                    (p.z - 1.5).abs() < 1e-9
                })
            })
            .unwrap();
        let held = Record {
            edges: vec![line],
            ..Record::default()
        };
        all(&split, &[w], 1.5, &held, true, "the line is on record");
        all(&split, &[w], 1.6, &held, false, "it is, and below");
        let held = Record {
            corners: ends(&split, line).to_vec(),
            ..Record::default()
        };
        all(
            &split,
            &[w],
            1.5,
            &held,
            false,
            "its two ends are, and not it",
        );
    }
}

/// The lowest point of a ball is inside its one face, whose boundary is its
/// two poles.
#[test]
fn a_ball_is_read_at_its_lowest_point() {
    let (centre, pole) = (Vec3::new(0.0, 0.0, 2.0), Vec3::new(1.0, 0.0, 0.0));
    let ball = ball_poled(0.5, centre, pole, tol());
    let wall = [the(&ball, |_| true)];
    let none = Record::default();
    all(&ball, &wall, 1.4, &none, true, "clear");
    all(&ball, &wall, 1.5, &none, false, "it touches");
    all(&ball, &wall, 1.6, &none, false, "below by 0.1");
}

/// A part of a ring, the circle of its section 0.3 in radius about height
/// 1.5: its lowest circle is at 1.2, inside a wall, or `split` between two.
fn ring(split: bool, turn: Revolution<f64>) -> Body<f64> {
    ring_from(if split { -PI / 2.0 } else { PI / 2.0 }, turn)
}

/// [`ring`], its section's arcs begun at the angle `from`.
fn ring_from(from: f64, turn: Revolution<f64>) -> Body<f64> {
    let outline = corners(&round((1.0, 1.5), 0.3, from));
    let body = revolved_about_y(outline, turn, tol());
    let up = turn_about([0.0; 3], [1.0, 0.0, 0.0], PI / 2.0);
    topo::transform_rigid(&body, &geom_core::test_support::rigid(&up, tol())).unwrap()
}

/// A ring's wall touches along an arc between two edges that touch each at a
/// point, the short way round or the long: with the edges on record, the arc
/// is not.
#[test]
fn a_rings_wall_is_read_along_its_lowest_circle() {
    for turn in [Revolution::Partial(5.0), Revolution::Full] {
        let round = ring(false, turn);
        for &w in &round_walls(&round) {
            if stands((&round, w), 1.2, &Record::default()) {
                continue;
            }
            let held = Record {
                edges: edges_at(&round, w, 1.2),
                ..Record::default()
            };
            all(&round, &[w], 1.2, &held, false, "the long way round");
        }
        assert!(fallen(&round, &round_walls(&round), 1.2) > 0);
    }
    let whole = ring(false, Revolution::Partial(1.0));
    let walls = round_walls(&whole);
    assert_eq!(fallen(&whole, &walls, 1.1), 0);
    assert_eq!(fallen(&whole, &walls, 1.2), 1);
    assert_eq!(fallen(&whole, &walls, 1.22), 1);
    let low = *(walls.iter())
        .find(|&&w| !stands((&whole, w), 1.2, &Record::default()))
        .unwrap();
    let edges = edges_at(&whole, low, 1.2);
    assert_eq!(edges.len(), 2, "both its ends");
    let held = Record {
        edges,
        ..Record::default()
    };
    all(&whole, &[low], 1.2, &held, false, "the arc between them");
    let split = ring(true, Revolution::Partial(1.0));
    let beside: Vec<_> = (round_walls(&split).into_iter())
        .filter(|&w| !stands((&split, w), 1.2, &Record::default()))
        .collect();
    assert_eq!(beside.len(), 2);
    for &w in &beside {
        let edges = edges_at(&split, w, 1.2);
        let low = (split.vertex_points())
            .filter(|(_, p)| (p.z - 1.2).abs() < 1e-9)
            .map(|(v, _)| v);
        let mut held = Record {
            corners: low.collect(),
            edges,
            ..Record::default()
        };
        assert_eq!(held.corners.len(), 2, "the two ends of the circle");
        all(&split, &[w], 1.2, &held, true, "the circle is on record");
        all(&split, &[w], 1.22, &held, false, "it is, and below");
        held.edges.clear();
        all(
            &split,
            &[w],
            1.2,
            &held,
            false,
            "its two ends are, and not it",
        );
    }
}

/// The lowest point of a ring that leans is inside one wall, clear of its
/// edges, where the ring turns through it: that wall is below a plane between
/// the two, and the others are not.
#[test]
fn a_leaning_ring_is_read_at_its_lowest_point() {
    let upright = ring(false, Revolution::Partial(1.0));
    // The one with every corner below the ring's own plane: the lowest circle
    // is in it, upright or leaning.
    let under: Vec<_> = (round_walls(&upright).into_iter())
        .filter(|&w| {
            (edges_of(&upright, w).into_iter())
                .flat_map(|e| ends(&upright, e))
                .all(|v| upright.vertex_points().any(|(u, p)| u == v && p.z < 1.5))
        })
        .collect();
    let [under] = under[..] else {
        panic!("one wall under the ring: {under:?}")
    };
    // The part's middle, about the ring's axis.
    let ends = upright.vertex_points().map(|(_, p)| p);
    let (x, y) = ends.fold((0.0, 0.0), |(x, y), p| (x + p.x, y + p.y));
    let middle = y.atan2(x);
    for off in [0.0, 0.3, -0.3, PI / 2.0, PI] {
        // Downhill at `off` from the middle.
        let downhill = middle + off;
        let axis = [-downhill.sin(), downhill.cos(), 0.0];
        let lean = geom_core::test_support::rigid(&turn_about([0.0; 3], axis, 0.3), tol());
        let ring = topo::transform_rigid(&upright, &lean).unwrap();
        let (low, at) = lowest_of(&ring, under);
        assert!(
            (at.y.atan2(at.x) - downhill).sin().abs() < 1e-9
                && at.x * downhill.cos() + at.y * downhill.sin() > 0.0,
            "the premise: {at:?} is downhill"
        );
        for &w in &round_walls(&ring) {
            let edges = (edges_of(&ring, w).into_iter())
                .map(|e| least(&ring, e))
                .fold(f64::INFINITY, f64::min);
            assert!(edges > low + 1e-3, "{off}: clear of the edges");
            let holds = w == under && off.abs() < 0.5;
            let none = Record::default();
            all(&ring, &[w], low - 1e-4, &none, true, "clear");
            for at in [0.5 * (low + edges), edges - 1e-4] {
                all(&ring, &[w], at, &none, !holds, "below its edges");
            }
            all(&ring, &[w], edges + 1e-4, &none, false, "above them");
        }
    }
}

fn edges_of(body: &Body<f64>, face: FaceKey) -> Vec<EdgeKey> {
    (body.edges().map(|(e, _)| e))
        .filter(|&e| {
            let (a, b) = topo::readback::edge_sides(body, e).unwrap().faces();
            a == face || b == face
        })
        .collect()
}

/// **A ring holds its lowest point by the corner beside it only where it is
/// decided to lean**: a whole ring, one corner beside its lowest point on
/// record, whose rise from its lowest side to its highest is some ε. Within
/// the band it touches along a circle, and the corner is a point of that
/// (`circle_between`); in the band's gap whether it leans does not read; past
/// it the lowest point is one, and the corner's (`crests_held`).
///
/// Mutant: no ring's lowest point is on record, red at the last two. One that
/// does not ask whether the ring leans is not red: `circle_between` refuses the
/// level ones by itself.
#[test]
fn a_ring_a_few_eps_off_level_is_not_held_by_a_corner() {
    let eps = tol().eps();
    let beside = 0.1 * eps.sqrt();
    let level = ring_from(-PI / 2.0 + beside, Revolution::Full);
    for (rise, clears) in [
        (0.1, false),
        (0.5, false),
        (1.9, false),
        (5.0, false),
        (18.0, false),
        (22.0, true),
        (100.0, true),
    ] {
        let corner = (level.vertex_points())
            .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
            .unwrap();
        // The ring's lowest side is a little past the corner's azimuth.
        let downhill = corner.1.y.atan2(corner.1.x) + beside;
        let axis = [-downhill.sin(), downhill.cos(), 0.0];
        let turn = turn_about([0.0; 3], axis, rise * eps / 2.0);
        let turn = geom_core::test_support::rigid(&turn, tol());
        let ring = topo::transform_rigid(&level, &turn).unwrap();
        let held = Record {
            corners: vec![corner.0],
            ..Record::default()
        };
        let walls = round_walls(&ring);
        let (low, _) = lowest_of(&ring, walls[0]);
        let refused = (walls.iter())
            .filter(|&&w| !stands((&ring, w), low, &held))
            .count();
        assert_eq!(
            refused == 0,
            clears,
            "a rise of {rise} ε: {refused} refused"
        );
        let off = Record::default();
        assert!(
            walls.iter().any(|&w| !stands((&ring, w), low, &off)),
            "{rise}"
        );
    }
}

/// The lowest point of a torus wall's carrier, after its height.
fn lowest_of(body: &Body<f64>, wall: FaceKey) -> (f64, Point3<f64>) {
    let Ok(surface @ Surface::Torus { frame, .. }) = body.face_surface(wall) else {
        panic!("a torus")
    };
    let (major, minor) = surface.revolved_radii();
    let (up, axis) = (Vec3::new(0.0, 0.0, 1.0), frame.axis());
    // `up` off the axis, with no `1 - axis.z²` to cancel where it hardly leans.
    let level = axis.x * axis.x + axis.y * axis.y;
    let across = Vec3::new(-axis.x * axis.z, -axis.y * axis.z, level);
    let core = frame.origin() - across * (major / across.norm());
    let at = core - up * minor;
    (at.z, at)
}

/// A post's foot: the wall's edge along it, the foot itself, and a corner.
#[test]
fn a_foot_is_on_record_or_it_is_a_touch() {
    let up = corners(&round((0.0, 0.0), 0.5, 0.2));
    let post = extruded(sketch_at(1.0), vec![bulge_loop(up)], 0.8, tol());
    for &w in &round_walls(&post) {
        let foot = edges_at(&post, w, 1.0);
        let along: Vec<_> = (foot.iter().copied())
            .filter(|&e| {
                ends(&post, e).iter().all(|&v| {
                    let (_, p) = post.vertex_points().find(|&(u, _)| u == v).unwrap();
                    (p.z - 1.0).abs() < 1e-9
                })
            })
            .collect();
        assert_eq!(along.len(), 1);
        let corners = ends(&post, along[0]).to_vec();
        let seat = Record {
            seats: along,
            ..Record::default()
        };
        all(&post, &[w], 1.0, &seat, true, "it stands on its seat");
        let held = Record {
            corners,
            ..Record::default()
        };
        all(
            &post,
            &[w],
            1.0,
            &held,
            false,
            "the edge between its corners",
        );
        all(
            &post,
            &[w],
            1.0,
            &Record::default(),
            false,
            "nothing on record",
        );
    }
    // The foot lies in the plane whole, whatever of its edge is on record.
    let foot: Vec<_> = (faces(&post, is_plane).into_iter())
        .filter(|&f| !edges_at(&post, f, 1.0).is_empty())
        .collect();
    let [foot] = foot[..] else { panic!("one foot") };
    let seat = Record {
        seats: edges_at(&post, foot, 1.0),
        ..Record::default()
    };
    all(&post, &[foot], 1.0, &seat, false, "the foot in the plane");

    // A square bar on its edge: its ends come down at a corner.
    let bar = lying(&vec![
        (0.5, 1.0, 0.0),
        (0.9, 1.4, 0.0),
        (0.5, 1.8, 0.0),
        (0.1, 1.4, 0.0),
    ]);
    for f in faces(
        &bar,
        |s| matches!(s, Surface::Plane { frame, .. } if frame.axis().y.abs() > 0.9),
    ) {
        let low: Vec<_> = (edges_at(&bar, f, 1.0).iter())
            .flat_map(|&e| ends(&bar, e))
            .filter(|&v| bar.vertex_points().any(|(u, p)| u == v && p.z < 1.0 + 1e-9))
            .collect();
        let held = Record {
            corners: low,
            ..Record::default()
        };
        all(&bar, &[f], 1.0, &held, true, "its corner is on record");
        all(&bar, &[f], 1.0, &Record::default(), false, "it is not");
    }
}

/// A tube with a spline wall that comes down between two high ends, the
/// middle of its section 0.2 above its lowest line at 1.0: that line inside a
/// wall (the loft makes two of each arc), or a `keel` between two.
fn tube(keel: bool) -> Body<f64> {
    let path = [
        (0.0, 2.0, 0.6, -0.8),
        (0.5, 1.4, 0.8, -0.6),
        (1.0, 1.2, 1.0, 0.0),
        (1.5, 1.4, 0.8, 0.6),
        (2.0, 2.0, 0.6, 0.8),
    ];
    let places: Vec<_> = (path.iter())
        .map(|&(x, z, tx, tz)| {
            SketchPlane::from_frame(RigidMotion::squared(
                Point3::new(x, 0.0, z),
                Vec3::new(tx, 0.0, tz),
                Vec3::new(tz, 0.0, -tx),
            ))
        })
        .collect();
    let section = round((0.0, 0.0), 0.2, if keel { 0.0 } else { PI / 6.0 });
    let sections: Vec<_> = (path.iter())
        .map(|_| vec![bulge_loop(corners(&section))])
        .collect();
    sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol())
        .unwrap()
        .body
        .into_body()
}

/// A spline wall is read inside, and along its edge.
#[test]
fn a_spline_wall_is_read_inside_and_along_its_edges() {
    let round = tube(false);
    let walls = round_walls(&round);
    assert_eq!(fallen(&round, &walls, 0.95), 0, "clear");
    assert_eq!(fallen(&round, &walls, 1.02), 1, "the one between its edges");
    let keel = tube(true);
    let walls = round_walls(&keel);
    let low = (keel.edges())
        .map(|(e, _)| least(&keel, e))
        .fold(f64::INFINITY, f64::min);
    assert!((low - 1.0).abs() < 0.01, "the keel's least height: {low}");
    let below = 1e-6_f64.max(1e3 * tol().eps());
    assert_eq!(fallen(&keel, &walls, low - below), 0, "clear");
    assert_eq!(fallen(&keel, &walls, low), 2, "the keel touches");
}
