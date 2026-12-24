//! PROBE: `cop_dbg <0..3>`.
#![allow(clippy::all, clippy::pedantic, missing_docs, unused_imports)]
use core::f64::consts::PI;
use sweep::ExtrudeSide;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, SolidContainment};
const DONUT_WINDOW: ((f64, f64), (f64, f64)) = ((-0.4, 0.4), (2.2, 3.0));

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(x.0, y.0),
        Point2::new(x.1, y.0),
        Point2::new(x.1, y.1),
        Point2::new(x.0, y.1),
    ]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the box profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: z.1 - z.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the box extrudes")
    .body
    .into_body()
}

fn revolved(lp: ProfileLoop<f64>) -> Body<f64> {
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the profile revolves")
    .body
    .into_body()
}

fn equator_donut() -> Body<f64> {
    revolved(bulge_loop(vec![
        (Point2::new(2.5, 0.0), 1.0),
        (Point2::new(1.5, 0.0), 1.0),
    ]))
}

fn main() {
    let tol = Tol::witness(); let k = std::env::args().nth(1).unwrap();
    let (x, y) = (&finished("a", equator_donut(), tol), &finished("b", boxed(DONUT_WINDOW.0, (-1.0, 0.0), DONUT_WINDOW.1), tol));
    let r = match k.as_str() { "0" => topo::union(x, y, tol), "1" => topo::intersect(x, y, tol), "2" => topo::subtract(x, y, tol), _ => topo::subtract(y, x, tol) };
    println!("{k} built {}", r.is_ok());
}
fn validated(loops: Vec<ProfileLoop<f64>>) -> profile::ValidatedProfile<f64> { profile::Profile::new(profile::SketchPlane::xy(), loops).validate(Tol::witness()).unwrap() }
fn axis_y() -> sweep::RevolveAxis<f64> { sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: geom_core::Vec2::new(0.0, 1.0) } }
