//! **A body that rests at a point is sound with what the census asks for on
//! record**, wherever a corner of it stands beside the touch. Whose the touch
//! is turns on how far the corner is from it (`crates/geom-brep/README.md` C5,
//! the end rule), from none to about `√(Rε)`, so each shape is stood on a slab
//! with its lowest point at steps of ε and of `√ε` past a corner. A pose that
//! is refused with nothing left to ask for has no way to be accepted.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled, brick, extruded, lofted_cylinder, revolved_about_y, sketch_from_axes, turn_about,
};
use topo::{Body, ContactRecords, ValidationError, VertexKey};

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

/// `body`, of revolution about z, tilted on to its rim's point `low` at
/// azimuth −π/2, its corner `v` turned to `past` radians from there.
fn tilted(body: &Body<f64>, v: VertexKey, past: f64, low: Point3<f64>) -> Body<f64> {
    let at = point(body, v);
    let spin = past - FRAC_PI_2 - at.y.atan2(at.x);
    let tilt = turn_about([0.0; 3], [1.0, 0.0, 0.0], LEAN);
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

/// What the gate leaves of `body` on the slab with all that it asks for on
/// record, and how much that was.
fn left(body: &Body<f64>) -> (Vec<ValidationError>, usize) {
    let mut both = brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol());
    topo::graft_disjoint_all_keyed(&mut both, body).unwrap();
    let mut asked = vec![];
    loop {
        let held: ContactRecords = (asked.iter())
            .map(|&[x, y]: &[topo::Cell; 2]| {
                let pair = topo::Contact::new(&both, x, y).unwrap();
                topo::Cited::new(pair, topo::Cites::decided(0))
            })
            .collect();
        let found = topo::validate_pseudomanifold(&both, &held, tol())
            .err()
            .unwrap_or_default();
        let more: Vec<_> = (found.iter())
            .filter_map(topo::census_contact_row)
            .map(|row| [row.cells[0], row.cells[1]])
            .filter(|cells| !asked.contains(cells))
            .collect();
        if more.is_empty() {
            return (found, asked.len());
        }
        asked.extend(more);
    }
}

/// That `body` is sound with its corner on record, which is all it is asked.
#[track_caller]
fn sound(body: &Body<f64>, what: &str) {
    assert_eq!(left(body), (vec![], 1), "{what}");
}

/// `body`, of revolution about z, stands on its rim of radius `r` at z = 0.
#[track_caller]
fn rim(body: &Body<f64>, r: f64) {
    let v = corner(body, |p| p.z.abs() + (p.x.hypot(p.y) - r).abs());
    for step in steps() {
        for past in [step / r, -step / r] {
            let low = Point3::new(0.0, -r, 0.0);
            sound(&tilted(body, v, past, low), &format!("{past:e} rad"));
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

/// Its corner beside the lowest point along the ring, round its section, and
/// both.
///
/// Mutant: a torus's lowest point is never on record, red.
#[test]
fn a_leaning_ring_stands_beside_its_corner() {
    let (big, small) = (0.5, 0.2);
    let (across, down) = LEAN.sin_cos();
    let (r, z) = (big + small * across, -small * down);
    for step in steps() {
        for (round, along) in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0), (0.7, 0.7)] {
            let from = (-down).atan2(across) + round * step / small;
            let third = 2.0 * PI / 3.0;
            let section = [0.0, 1.0, 2.0].map(|i| {
                let (s, c) = (from + third * i).sin_cos();
                (Point2::new(big + small * c, small * s), (third / 4.0).tan())
            });
            let ring = turned(section.to_vec());
            let v = corner(&ring, |p| (p.x.hypot(p.y) - r).hypot(p.z - z));
            let low = Point3::new(0.0, -r, z);
            let ring = tilted(&ring, v, along * step / r, low);
            sound(&ring, &format!("{step:e}: {round} round, {along} along"));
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
    let (found, asked) = left(&tube_on_its_keel(far));
    assert_eq!((found.len(), asked), (3, 1), "{found:?}");
    let unread = |e: &ValidationError| matches!(e, ValidationError::CensusUndecidable { .. });
    assert!(found.iter().all(unread), "{found:?}");
}
