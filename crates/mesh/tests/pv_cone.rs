//! Scratch: the oblique-plane cone run of PR 8930's fork.
#![allow(clippy::unwrap_used, clippy::panic)]
use crate::common::{axis_y, validated};
use crate::reach_probes::{op_of, posed};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::ProfileLoop;
use profile::RawLoop as _;
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};
use topo::Body;
use topo::construction::Construct;

fn tol() -> Tol {
    Tol::witness()
}
fn cut(turn: Revolution<f64>, alpha: f64) {
    let t = alpha.to_radians().tan();
    let pts = [(1.0, 0.0), (2.0 + t, 0.0), (2.0, 1.0), (1.0, 1.0)];
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let wall: Body<f64> = revolve(&validated(vec![lp]), axis_y(), turn, tol()).unwrap().body.into_body();
    let tilt = Affine3::translation(Vec3::new(0.0, 0.5, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.6, 0.0, 0.8), 0.1);
    let cone = finished("the wall", wall, tol());
    let slab = posed("the slab", finished("the slab", brick::<f64>((-6.0, 6.0), (-6.0, 0.0), (-6.0, 6.0), tol()), tol()), tilt);
    let _ = op_of(&cone, &slab, "A ∩ B");
}
#[test]
fn half_turn() { cut(Revolution::Partial(core::f64::consts::PI), 1.0); }
#[test]
fn full_turn() { cut(Revolution::Full, 1.0); }
#[test]
fn half_turn_wide() { cut(Revolution::Partial(core::f64::consts::PI), 30.0); }
#[test]
fn full_turn_wide() { cut(Revolution::Full, 30.0); }
