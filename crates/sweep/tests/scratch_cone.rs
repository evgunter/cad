use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use crate::revolve_common::{axis_y, validated};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH};
use topo::{AtRestBody, Body, LeafBody as _};

fn moved(body: &Body<f64>, map: &Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("moved", topo::transform_rigid(body, &geom_core::test_support::rigid(map, tol)).unwrap(), tol)
}
fn reads(what: &str, body: &AtRestBody<f64>) {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let of = body.geometric();
    for (solid, _) in of.body().solids() {
        let faces = of.body().faces_of_solid(solid).unwrap_or_default();
        let budgets = Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 1 << 16 };
        let was = std::time::Instant::now();
        eprintln!("BODY {what}: {:?} in {:?}", topo::clearance::embedded(&of, faces, band, budgets).verdict, was.elapsed());
    }
}
fn cut(pose: usize) {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 10f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.0, 0.5, 0.0)) * turn;
    let half = moved(&brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol), &place);
    let loop_ = ProfileLoop::polygon([(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)));
    let mut body = revolve(&validated(vec![loop_]), axis_y(), Revolution::Full, tol).unwrap().body.into_body();
    body.merge_coplanar_faces(tol).unwrap();
    let a = finished("frustum", body, tol);
    let Ok(topo::BooleanResult::Body(r)) = topo::intersect(&a, &half, tol) else { panic!() };
    let posed = match pose {
        0 => r.body,
        1 => moved(&r.body, &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)),
        _ => moved(&r.body, &Affine3::translation(Vec3::new(100.0, -100.0, 100.0))),
    };
    reads(&format!("cone cut pose {pose}"), &posed);
}
#[test]
fn cone_as_built() { cut(0) }
#[test]
fn cone_turned() { cut(1) }
#[test]
fn cone_far() { cut(2) }

/// A frustum of two half walls (the union of two half revolves, each cut by the tilted plane), so
/// each wall's ellipse arc runs on along the other wall's carrier.
fn halves(pose: usize) {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 10f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.0, 0.5, 0.0)) * turn;
    let half = moved(&brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol), &place);
    let loop_ = ProfileLoop::polygon([(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)));
    let body = revolve(&validated(vec![loop_]), axis_y(), Revolution::Partial(3.5), tol).unwrap().body.into_body();
    let a = finished("sector", body, tol);
    let r = match topo::intersect(&a, &half, tol) { Ok(topo::BooleanResult::Body(r)) => r.body, e => panic!("{e:?}") };
    // A second tilted plane, so the wall holds two ellipse arcs meeting at a vertex.
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -20f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.0, 0.5, 0.0)) * turn;
    let other = moved(&brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol), &place);
    let r = match topo::intersect(&r, &other, tol) { Ok(topo::BooleanResult::Body(r)) => r.body, e => panic!("{e:?}") };
    let posed = match pose {
        0 => r,
        _ => moved(&r, &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)),
    };
    reads(&format!("two planes on a cone pose {pose}"), &posed);
}
#[test]
fn halves_as_built() { halves(0) }
#[test]
fn halves_turned() { halves(1) }
/// The cone less a small ball off its axis, astride nothing: a non-planar section on the wall.
#[test]
fn unmerged() {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 10f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.0, 0.5, 0.0)) * turn;
    let half = moved(&brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol), &place);
    let mk = |by: f64| {
        let loop_ = ProfileLoop::polygon([(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)));
        let b = revolve(&validated(vec![loop_]), axis_y(), Revolution::Partial(core::f64::consts::PI), tol).unwrap().body.into_body();
        let b = finished("half", b, tol);
        let b = match topo::intersect(&b, &half, tol) { Ok(topo::BooleanResult::Body(r)) => r.body, e => panic!("{e:?}") };
        moved(&b, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), by))
    };
    reads("half cut cone turned", &moved(&mk(0.0), &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)));
}

/// Two half frusta, each cut by one tilted plane, joined: a cone wall in two faces where the union keeps them.
fn joined(pose: usize) {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 10f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.0, 0.5, 0.0)) * turn;
    let low = moved(&brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol), &place);
    let loop_ = ProfileLoop::polygon([(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)));
    let body = revolve(&validated(vec![loop_]), axis_y(), Revolution::Full, tol).unwrap().body.into_body();
    let a = finished("unmerged frustum", body, tol);
    let r = match topo::intersect(&a, &low, tol) { Ok(topo::BooleanResult::Body(r)) => r.body, e => panic!("{e:?}") };
    let posed = match pose { 0 => r, _ => moved(&r, &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)) };
    reads(&format!("unmerged cone cut pose {pose}"), &posed);
}
#[test]
fn joined_as_built() { joined(0) }
#[test]
fn joined_turned() { joined(1) }
/// The frustum with a wedge of its wall taken between two tilted planes that meet on the wall:
/// two ellipse arcs on one cone meet at a vertex, over faces of the wedge.
fn wedge(pose: usize) {
    let tol = Tol::witness();
    let loop_ = ProfileLoop::polygon([(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)));
    let mut body = revolve(&validated(vec![loop_]), axis_y(), Revolution::Full, tol).unwrap().body.into_body();
    body.merge_coplanar_faces(tol).unwrap();
    let a = finished("frustum", body, tol);
    // A long box on its edge along z, whose lower corner line crosses the wall twice.
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 35f64.to_radians());
    let place = Affine3::translation(Vec3::new(0.1, 0.5, 0.0)) * turn;
    let cutter = moved(&brick((0.0, 3.0), (0.0, 3.0), (-3.0, 3.0), tol), &place);
    let r = match topo::subtract(&a, &cutter, tol) { Ok(topo::BooleanResult::Body(r)) => r.body, e => panic!("{e:?}") };
    let posed = match pose { 0 => r, _ => moved(&r, &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)) };
    reads(&format!("wedge pose {pose}"), &posed);
}
#[test]
fn wedge_as_built() { wedge(0) }
#[test]
fn wedge_turned() { wedge(1) }
