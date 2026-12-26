//! **A body that rests at a point is sound with what the census asks for on
//! record**, wherever a corner of it stands beside the touch. Whose the touch
//! is turns on how far the corner is from it (`crates/geom-brep/README.md` C5,
//! the end rule), from none to about `√(Rε)`, so each shape is stood on a slab
//! with its lowest point at steps of ε and of `√ε` past a corner. A pose that
//! is refused with nothing left to ask for has no way to be accepted.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{
    ball_poled, brick, extruded, lofted_cylinder, revolved_about_y, sketch_from_axes, turn_about,
};
use topo::{Body, Cell, VertexKey};

use crate::census_asks_support::{unread, with_all_asked_for};
use crate::line_contact_support::circle;

fn tol() -> Tol {
    Tol::witness()
}

/// How far the lowest point is past the corner.
fn steps() -> Vec<f64> {
    let eps = tol().eps();
    let near = [0.0, 1.0, 2.0, 5.0, 10.0, 30.0, 100.0].map(|k| k * eps);
    let far = [0.03, 0.1, 0.3, 0.6].map(|k| k * eps.sqrt());
    near.into_iter().chain(far).collect()
}

fn moved(m: &Affine3<f64>, body: &Body<f64>) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(m, tol())).unwrap()
}

/// `body` moved for its point `low` to stand on the slab.
fn standing(body: &Body<f64>, low: Point3<f64>) -> Body<f64> {
    let by = Point3::new(2.0, 2.0, 1.0) - low;
    moved(&Affine3::translation(by), body)
}

/// How far a body of revolution about z is tilted.
const LEAN: f64 = 0.6;

/// `body`, of revolution about z, tilted by `lean` on to its rim's point `low`
/// at azimuth −π/2, its corner `v` turned to `past` radians from there.
fn tilted(body: &Body<f64>, lean: f64, (v, past): (VertexKey, f64), low: Point3<f64>) -> Body<f64> {
    let at = point(body, v);
    let spin = past - FRAC_PI_2 - at.y.atan2(at.x);
    let tilt = turn_about([0.0; 3], [1.0, 0.0, 0.0], lean);
    let spun = moved(&turn_about([0.0; 3], [0.0, 0.0, 1.0], spin), body);
    standing(&moved(&tilt, &spun), tilt.transform_point(low))
}

fn point(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    body.vertex_points().find(|&(k, _)| k == v).unwrap().1
}

fn corner(body: &Body<f64>, off: impl Fn(Point3<f64>) -> f64) -> VertexKey {
    (body.vertex_points())
        .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
        .unwrap()
        .0
}

/// The slab with `body` beside it.
fn on_the_slab(body: &Body<f64>) -> Body<f64> {
    let mut both = brick::<f64>((-3.0, 7.0), (-3.0, 7.0), (0.0, 1.0), tol());
    topo::graft_disjoint_all_keyed(&mut both, body).unwrap();
    both
}

/// That `body` is sound with its corner on record, which is all it is asked.
#[track_caller]
fn sound(body: &Body<f64>, what: &str) {
    let (left, asked) = with_all_asked_for(&on_the_slab(body), &[]);
    assert_eq!((left, asked.len()), (vec![], 1), "{what}");
}

/// The corner of `body`, of revolution about z, on its rim of radius `r` at
/// the height `z`.
fn rims(body: &Body<f64>, r: f64, z: f64) -> VertexKey {
    corner(body, |p| (p.z - z).hypot(p.x.hypot(p.y) - r))
}

/// `body`, of revolution about z, stands on its rim of radius `r` at z = 0.
#[track_caller]
fn rim(body: &Body<f64>, r: f64) {
    let v = rims(body, r, 0.0);
    for step in steps() {
        for past in [step / r, -step / r] {
            let low = Point3::new(0.0, -r, 0.0);
            sound(
                &tilted(body, LEAN, (v, past), low),
                &format!("{past:e} rad"),
            );
        }
    }
}

fn cylinder(h: f64) -> Body<f64> {
    let origin = Point3::new(0.0, 0.0, 0.0);
    let plane = sketch_from_axes(origin, Vec3::unit_x(), Vec3::unit_y(), tol());
    extruded(plane, vec![circle((0.0, 0.0), 0.5, 0.0)], h, tol())
}

/// A profile turned a whole turn about z.
fn turned(outline: Vec<(Point2<f64>, f64)>) -> Body<f64> {
    let up = turn_about([0.0; 3], [1.0, 0.0, 0.0], FRAC_PI_2);
    moved(&up, &revolved_about_y(outline, Revolution::Full, tol()))
}

#[test]
fn a_disc_stands_on_its_rim() {
    rim(&cylinder(0.05), 0.5);
}

#[test]
fn a_cylinder_stands_on_its_rim() {
    rim(&cylinder(0.6), 0.5);
}

#[test]
fn a_cone_stands_on_its_rim() {
    let outline = [(0.0, 0.0), (0.5, 0.0), (0.3, 0.5), (0.0, 0.5)];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0));
    rim(&turned(outline.to_vec()), 0.5);
}

#[test]
fn a_spline_wall_stands_on_its_rim() {
    rim(&lofted_cylinder(0.6, tol()), 1.0);
}

#[test]
fn a_ball_stands_beside_its_pole() {
    for step in steps() {
        for (x, y) in [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8)] {
            let pole = Vec3::new(2.0 * step * x, 2.0 * step * y, 1.0);
            let ball = ball_poled(0.5, Vec3::new(2.0, 2.0, 1.5), pole, tol());
            sound(&ball, &format!("{step:e} towards {x}, {y}"));
        }
    }
}

/// A ring that leans by `lean`, its lowest point `along` radians along the ring
/// from its corner and `round` radians round its section.
fn ring(lean: f64, along: f64, round: f64) -> Body<f64> {
    let (big, small) = (0.5, 0.2);
    let (across, down) = lean.sin_cos();
    let (r, z) = (big + small * across, -small * down);
    let from = (-down).atan2(across) + round;
    let third = 2.0 * PI / 3.0;
    let section = [0.0, 1.0, 2.0].map(|i| {
        let (s, c) = (from + third * i).sin_cos();
        (Point2::new(big + small * c, small * s), (third / 4.0).tan())
    });
    let ring = turned(section.to_vec());
    let v = rims(&ring, r, z);
    tilted(&ring, lean, (v, along), Point3::new(0.0, -r, z))
}

/// Its corner beside the lowest point along the ring, round its section, and
/// both.
///
/// Mutant: a torus's lowest point is never on record, red.
#[test]
fn a_leaning_ring_stands_beside_its_corner() {
    for step in steps() {
        for (round, along) in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0), (0.7, 0.7)] {
            let ring = ring(LEAN, along * step / 0.6, round * step / 0.2);
            sound(&ring, &format!("{step:e}: {round} round, {along} along"));
        }
    }
}

/// How far round a circle of radius `r` that leans by `lean` a point stands
/// `height` over its lowest one.
fn round_to(height: f64, r: f64, lean: f64) -> f64 {
    2.0 * (height / (2.0 * r * lean.sin())).sqrt().asin()
}

/// **However gently it leans**: the gentler, the further the lowest point is
/// from a corner that stands within ε, up to a tenth of the way round. A rod's
/// rim and a ring, each with its corner 0.05 ε and 0.5 ε over the slab.
///
/// Mutant: an edge's lowest point is its end's only where the way to it is
/// certified piece by piece, red at the gentle leans.
#[test]
fn a_gentle_lean_stands_beside_its_corner() {
    let eps = tol().eps();
    let rod = cylinder(0.6);
    let v = rims(&rod, 0.5, 0.0);
    let leans = [30.0 * eps, 1e3 * eps];
    for lean in leans.into_iter().chain((-7..=0).map(|k| 10f64.powi(k))) {
        // One whose far side is hardly over the band is told neither level nor
        // leaning.
        if lean < 25.0 * eps {
            continue;
        }
        for up in [0.05, 0.5] {
            for way in [1.0, -1.0] {
                let what = format!("a lean of {lean:e}, {up} ε up, {way}");
                let past = way * round_to(up * eps, 0.5, lean);
                let low = Point3::new(0.0, -0.5, 0.0);
                sound(
                    &tilted(&rod, lean, (v, past), low),
                    &format!("a rod, {what}"),
                );
                let past = way * round_to(up * eps, 0.5 + 0.2 * lean.sin(), lean);
                sound(&ring(lean, past, 0.0), &format!("a ring, {what}"));
            }
        }
    }
}

/// **Where the way from the lowest point to one corner goes over the top of
/// the rim, the other corner answers**: a disc with a slot cut in from its rim,
/// both of the slot's corners within ε of the slab and on one side of the
/// lowest point, so that one arc runs all the way round between them.
#[test]
fn a_disc_beside_a_slot_stands_with_both_corners_on_record() {
    let (r, up) = (0.5, Vec3::new(0.0, 0.6, 0.8));
    let at = |a: f64| Point2::new(r * a.sin(), -r * a.cos());
    let [near, far] = [0.2, 0.8].map(|k| (2.0 * k * tol().eps() / (0.8 * r)).sqrt());
    // A profile holds no arc so near a whole turn; the sweep joins these two.
    let outline = vec![
        (at(far), ((PI - far) / 4.0).tan()),
        (at(PI), ((PI + near) / 4.0).tan()),
        (at(near), 0.0),
        (Point2::new(0.0, -0.3), 0.0),
    ];
    let centre = Point3::new(2.0, 2.0, 1.0) + up * r;
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let body = on_the_slab(&extruded(plane, vec![bulge_loop(outline)], 0.25, tol()));
    let tall = (body.vertex_points()).filter(|(_, p)| p.z > 1.5).count();
    assert_eq!(tall, 0, "the rim is one arc");
    let (left, asked) = with_all_asked_for(&body, &[]);
    assert_eq!((left, asked.len()), (vec![], 2));
    for corner in asked {
        assert!(!all(&body, &[corner]).is_empty(), "with one corner alone");
    }
}

/// The gate's findings with `held` alone on record.
fn all(body: &Body<f64>, held: &[(Cell, Cell)]) -> Vec<topo::ValidationError> {
    let records = topo::test_support::records(body, held.iter().copied());
    topo::validate_pseudomanifold(body, &records, tol())
        .err()
        .unwrap_or_default()
}

/// **Sunk past the band beside a corner that stands on the slab, each is
/// refused whatever is on record**: the corner's record is confirmed, and says
/// nothing of the material below the slab's top.
#[test]
fn a_body_sunk_beside_its_corner_is_refused() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let cone = [(0.0, 0.0), (0.5, 0.0), (0.3, 0.5), (0.0, 0.5)];
    let cone = turned(cone.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec());
    for depth in [1.1, 2.0, 100.0].map(|k| k * band.escalate()) {
        let past = round_to(depth, 0.5, LEAN);
        let on_its_rim = |body: &Body<f64>| {
            let v = rims(body, 0.5, 0.0);
            tilted(body, LEAN, (v, past), Point3::new(0.0, -0.5, 0.0))
        };
        // A ball's pole stands over its lowest point as a rim's corner would
        // that stood upright.
        let lean = round_to(depth, 0.5, FRAC_PI_2);
        let pole = Vec3::new(lean.sin(), 0.0, lean.cos());
        let r = 0.5 + 0.2 * LEAN.sin();
        for (what, body) in [
            ("a disc", on_its_rim(&cylinder(0.05))),
            ("a cylinder", on_its_rim(&cylinder(0.6))),
            ("a cone", on_its_rim(&cone)),
            ("a ring", ring(LEAN, round_to(depth, r, LEAN), 0.0)),
            (
                "a ball",
                ball_poled(0.5, Vec3::new(2.0, 2.0, 1.5), pole, tol()),
            ),
        ] {
            let body = moved(&Affine3::translation(Vec3::new(0.0, 0.0, -depth)), &body);
            let (left, asked) = with_all_asked_for(&on_the_slab(&body), &[]);
            assert!(
                !asked.is_empty(),
                "{what}, {depth:e}: its corner is asked for"
            );
            assert!(!left.is_empty(), "{what}, {depth:e}: it is sunk");
        }
    }
}

/// A spline tube that rises from its end, with an edge along its keel, turned
/// for the keel's lowest point to be `step` in from the end.
fn tube_on_its_keel(step: f64) -> Body<f64> {
    let path: [(f64, f64, f64, f64); 3] = [
        (0.0, 0.0, 1.0, 0.0),
        (0.5, 0.15, 0.9, 0.4),
        (1.0, 0.7, 0.6, 0.8),
    ];
    let places = path.map(|(x, z, tx, tz)| {
        let down = Vec3::new(tz, 0.0, -tx);
        sketch_from_axes(Point3::new(x, 0.0, z), down, Vec3::unit_y(), tol())
    });
    let sections = path.map(|_| vec![circle((0.0, 0.0), 0.2, 0.0)]);
    let tube = sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol());
    let tube = tube.unwrap().body.into_body();
    let v = corner(&tube, |p| p.x.abs() + (p.z + 0.2).abs());
    let start = point(&tube, v);
    let (keel, from, way) = (tube.edges())
        .filter(|&(k, _)| <[_; 2]>::from(tube.edge_vertices(k).unwrap()).contains(&v))
        .find_map(|(k, _)| {
            let curve = tube.edge(k).unwrap().certified().unwrap();
            let (a, b) = curve.params();
            let [p, q] = [a, b].map(|t| curve.carrier().eval(t));
            let (from, way) = if (p - start).norm() < 1e-9 {
                (a, 1.0)
            } else {
                (b, -1.0)
            };
            ((p.x - q.x).abs() > 0.3).then(|| (curve.carrier().clone(), from, way))
        })
        .unwrap();
    let on = |t: f64| keel.eval(from + way * t);
    let t = step * 1e-4 / (on(1e-4) - on(0.0)).norm();
    // The keel's direction there, by a one-sided difference of second order.
    let (a, b, c) = (on(t), on(t + 1e-4), on(t + 2e-4));
    let along = (b - a) * 4.0 - (c - a);
    let slope = along.z.atan2(along.x);
    let turn = turn_about([start.x, 0.0, start.z], [0.0, 1.0, 0.0], slope);
    standing(&moved(&turn, &tube), turn.transform_point(a))
}

/// Up to 0.3·√ε in. At 0.6·√ε, its corner 0.1·ε over the slab, it is refused
/// with nothing left to ask for
/// (`work/scalar/a-spline-keel-beside-its-corner-is-refused-with-nothing-left-to-record.md`).
#[test]
fn a_spline_tube_stands_on_its_keel_near_its_end() {
    let mut steps = steps();
    let far = steps.pop().unwrap();
    for step in steps {
        sound(&tube_on_its_keel(step), &format!("{step:e}"));
    }
    let body = on_the_slab(&tube_on_its_keel(far));
    let (left, asked) = with_all_asked_for(&body, &[]);
    let pairs = unread(&body, &left);
    assert_eq!((left.len(), asked.len()), (3, 1), "{left:?}");
    assert_eq!(pairs, ["Nurbs-Plane", "Nurbs-Plane", "Solid-Solid"]);
}
