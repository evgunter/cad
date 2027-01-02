//! **A conic's bisected root is a bracket the store reads again**
//! (`crate::conic_distance::walk`, `certify::admit_stored`). The walk
//! bisects a root on the surface's residual at the conic's point
//! (`crate::implicit_residual`), not on the distance it steps, because
//! the store reads the bracket's two ends again with that residual and
//! refuses one that does not show the sign change as a kernel fault. The
//! two share their zero set, but at two adjacent scalars a steep crossing
//! can read one sign under one and the other under the other. Each row
//! reads every bisected meeting's two ends with `implicit_residual` and
//! asserts they show the change (opposite signs, or one end on it). On
//! these poses every crossing but a circle's on a sphere is searched, so
//! each is proposed, and its candidate lies in its own bracket.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::cross::Place;
use super::{Held, cross};
use crate::curve_pair::Span;

/// The circles and ellipses of the conic walk's batteries against tori,
/// spheres and walls: each crossing the surface steeply or shallowly, at
/// three bands.
fn poses() -> Vec<(String, Curve3<f64>, Surface<f64>)> {
    let frame = |o: Point3<f64>| geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
    let circle = |c: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, r: f64| {
        let n = n.normalize();
        let u = (u - n * u.dot(n)).normalize();
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(c, n, u),
            geom_core::Size::fixture(r),
        ))
    };
    let mut out = Vec::new();
    for (big, r) in [(1.0, 0.25), (1.0, 0.9), (100.0, 0.01), (10.0, 9.9999)] {
        let torus = Surface::Torus {
            frame: frame(Point3::origin()),
            ring: geom::RingTorus::fixture(big, r, Tol::witness()),
        };
        for (k, tilt) in [0.0, 0.2, 0.7, 1.3].into_iter().enumerate() {
            for s in [-0.3, -1e-3, 1e-3] {
                out.push((
                    format!("R {big} / r {r}, winding {k}, s {s:e}"),
                    circle(
                        Point3::new(big, 0.0, 0.0),
                        Vec3::new(tilt, 1.0, 0.1),
                        Vec3::new(1.0, 0.2, 0.3),
                        r * (1.0 + s),
                    ),
                    torus.clone(),
                ));
                out.push((
                    format!("R {big} / r {r}, across {k}, s {s:e}"),
                    circle(
                        Point3::new(0.3 * big, 0.1 * r, 0.2 * r),
                        Vec3::new(0.1, tilt, 1.0),
                        Vec3::new(0.3, 1.0, 0.0),
                        big * (1.0 + s),
                    ),
                    torus.clone(),
                ));
            }
        }
    }
    for r in [0.5, 30.0] {
        let sphere = Surface::Sphere {
            frame: frame(Point3::new(0.1, -0.2, 0.3)),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let wall = Surface::Cylinder {
            frame: frame(Point3::new(0.1, -0.2, 0.3)),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        for (k, tilt) in [0.05, 0.4, 1.1].into_iter().enumerate() {
            let c = circle(
                Point3::new(0.1 + 0.4 * r, -0.2, 0.3 + 0.2 * r),
                Vec3::new(tilt, 0.3, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                0.9 * r,
            );
            out.push((format!("sphere {r}, {k}"), c.clone(), sphere.clone()));
            out.push((format!("wall {r}, {k}"), c, wall.clone()));
        }
    }
    out
}

/// Every bisected meeting of `carrier` against `surface` on the turn and
/// on two arcs, at `band`, that is not proposed within its own bracket, or
/// whose bracket's two ends the residual reads one side. A circle's on a
/// sphere, in closed form, is solved.
fn unheld(carrier: &Curve3<f64>, surface: &Surface<f64>, band: Band) -> Vec<String> {
    let solved = carrier.as_circle().is_some() && matches!(surface, Surface::Sphere { .. });
    let mut bad = Vec::new();
    for span in [(-PI, PI), (0.3, 0.3 + 2.5), (2.0, 2.0 + TAU - 0.4)] {
        let meetings = match cross(&Span::new(carrier, span), surface, band) {
            Ok(got) => got.meetings,
            Err(refused) => refused.found,
        };
        for m in meetings {
            let p = match m.place {
                Place::Proposed(p) if !solved => p,
                Place::Solved { .. } if solved => continue,
                Place::Proposed(_) | Place::Solved { .. } => {
                    bad.push(format!(
                        "{span:?}: a crossing in closed form, {solved}, reads the other"
                    ));
                    continue;
                }
            };
            let Held::Bisected(bracket) = p.held() else {
                bad.push(format!("{span:?}: a crossing with no bracket"));
                continue;
            };
            let (lo, hi) = bracket.ends();
            let at = p.candidate();
            if !(lo.min(hi) <= at && at <= lo.max(hi)) {
                bad.push(format!("{span:?}: {at:e} outside its [{lo:e}, {hi:e}]"));
            }
            let read = |t: f64| crate::implicit_residual(surface, carrier.eval(t));
            let (a, b) = (read(lo), read(hi));
            if a * b > 0.0 {
                bad.push(format!("{span:?}: [{lo:e}, {hi:e}] reads {a:e} and {b:e}"));
            }
        }
    }
    bad
}

/// **Every bisected root's bracket shows the residual's sign change**
/// (module docs), at ε 1e-6, 1e-9 and 1e-12.
#[test]
fn a_bisected_roots_bracket_shows_the_residuals_sign_change() {
    let mut bad = Vec::new();
    for (label, carrier, surface) in poses() {
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for why in unheld(&carrier, &surface, band) {
                bad.push(format!("{label}, ε {eps:e}: {why}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} brackets the store would refuse:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// **An arc clear of every crossing is answered at `Interval` as at
/// `f64`**, at the least admitted ε, on exact inputs and on inputs 4e-13
/// wide, where a crossing's own residual can read in the band's gap. A
/// crossing elsewhere on the turn is read at an end of its bracket, and
/// where it does not read on the surface its window is that bracket, so it
/// takes no more of the turn than its enclosures leave open.
///
/// Mutant: an unread root's window over its whole stretch, red.
#[test]
fn an_arc_clear_of_every_crossing_is_answered_over_an_enclosure() {
    use geom_core::Interval;
    let band = Band::new(1.37e-12, 1.37e-11).unwrap();
    for wide in [0.0, 2e-13] {
        let point = |x: f64| Interval::from_bounds(x - wide, x + wide);
        let (mut bad, mut read) = (Vec::new(), 0);
        for (label, carrier, surface) in poses() {
            let truth = super::conic_oracle::exact::truth(&carrier, &surface);
            let lifted = carrier.fixture_at(geom_core::lift::Stated(&point));
            let against = surface.fixture_at(geom_core::lift::Stated(&point));
            for k in 0..8 {
                let from = TAU * f64::from(k) / 8.0;
                let arc = (from, from + TAU / 8.0);
                let near = |t: f64| super::conic_oracle::on_arc((arc.0 - 0.05, arc.1 + 0.05), t);
                if truth.roots.iter().any(|&t| near(t))
                    || cross(&Span::new(&carrier, arc), &surface, band).is_err()
                {
                    continue;
                }
                read += 1;
                let ends = (
                    Interval::from_bounds(arc.0, arc.0),
                    Interval::from_bounds(arc.1, arc.1),
                );
                if let Err(why) = cross(&Span::new(&lifted, ends), &against, band) {
                    bad.push(format!("{label}, {arc:?}: {:?}", why.leading().why));
                }
            }
        }
        println!("±{wide:e}: {read} arcs, {} refused", bad.len());
        assert!(
            read > 100 && bad.is_empty(),
            "±{wide:e}, {read} arcs:\n{}",
            bad.join("\n")
        );
    }
}

/// **A crossing on the arc is placed at `Interval` where it is at `f64`**,
/// at the least admitted ε: circles and ellipses that pass a wall's side by a
/// tenth to a thousandth of their radius, each arc about one crossing, on
/// inputs 2e-14 wide against walls of 5 and 20 m and on exact inputs against
/// walls of 20 and 60 m. An enclosure tells neither end of a closed bracket
/// the nearer, so its root holds both, and the residual over it is as wide as
/// the carrier's way between them. On a wall this large that way passes the
/// band, so the residual is read at an end.
///
/// Mutant: the residual read over the root and not at its bracket's end,
/// red on either set of inputs.
#[test]
fn a_crossing_on_the_arc_is_placed_over_an_enclosure() {
    use geom_core::Interval;
    let band = Band::new(1.37e-12, 1.37e-11).unwrap();
    for (wide, walls) in [
        (1e-14, [(5.0, 1e-1), (5.0, 1e-2), (5.0, 1e-3), (20.0, 1e-3)]),
        (
            0.0,
            [(20.0, 1e-2), (20.0, 1e-3), (60.0, 1e-2), (60.0, 1e-3)],
        ),
    ] {
        let point = |x: f64| Interval::from_bounds(x - wide, x + wide);
        let (mut bad, mut read) = (Vec::new(), 0);
        for (r, depth) in walls {
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.1, -0.2, 0.3),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(r, Tol::witness()),
            };
            let against = wall.fixture_at(geom_core::lift::Stated(&point));
            for carrier in passing(r, depth) {
                let truth = super::conic_oracle::exact::truth(&carrier, &wall);
                let lifted = carrier.fixture_at(geom_core::lift::Stated(&point));
                for &root in &truth.roots {
                    let arc = (root - 0.02, root + 0.03);
                    let at_f64 = cross(&Span::new(&carrier, arc), &wall, band);
                    if !at_f64.is_ok_and(|got| got.meetings.len() == 1) {
                        continue;
                    }
                    read += 1;
                    let ends = (
                        Interval::from_bounds(arc.0, arc.0),
                        Interval::from_bounds(arc.1, arc.1),
                    );
                    match cross(&Span::new(&lifted, ends), &against, band) {
                        Ok(got) if got.meetings.len() == 1 => {}
                        Ok(got) => bad.push(format!("{arc:?}: {} meetings", got.meetings.len())),
                        Err(why) => bad.push(format!("{arc:?}: {:?}", why.leading().why)),
                    }
                }
            }
        }
        println!("±{wide:e}: {read} arcs, {} not placed", bad.len());
        assert!(
            read > 100 && bad.is_empty(),
            "±{wide:e}, {read} arcs, {} not placed:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }
}

/// Circles and ellipses of `0.3` and `0.9` of the radius `r` of a wall about
/// `(0.1, −0.2)`, tilted five ways, their far side past the wall's by `depth`
/// of their own radius.
fn passing(r: f64, depth: f64) -> Vec<Curve3<f64>> {
    let mut out = Vec::new();
    for tilt in [0.1, 0.4, 0.8, 1.2, 1.5] {
        for ratio in [0.3, 0.9] {
            let rho = ratio * r;
            let frame = geom::Frame::new(
                Point3::new(0.1, -0.2 + r - rho * (1.0 - depth), 0.3),
                Vec3::new(f64::sin(tilt), 0.0, f64::cos(tilt)),
                Vec3::unit_y(),
            );
            let [big, small] = [rho, 0.6 * rho].map(geom_core::Size::fixture);
            out.push(Curve3::Circle(geom::Circle::new(frame, big)));
            out.push(Curve3::Ellipse(geom::Ellipse::new(frame, big, small)));
        }
    }
    out
}
