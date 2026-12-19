//! closed-loops lane measurement probe (local, not committed).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::splitting::{SplitPart, split};
use topo::{Body, BooleanResult, subtract, transform_rigid};

fn tol() -> Tol {
    Tol::witness()
}

fn keeled(s: f64, turn: f64) -> Body<f64> {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let ring = revolved_about_y(
        loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]),
        Revolution::Partial(1.5 * PI),
        tol(),
    );
    let tip = 1.0 + s * tol().eps();
    let v = revolved_about_y(
        loop_of(&[(1.7, 2.5), (2.0, tip), (2.3, 2.5)]),
        Revolution::Partial(150f64.to_radians()),
        tol(),
    );
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn.to_radians());
    let v = transform_rigid(&v, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    match subtract(
        &finished("the annulus", ring, tol()),
        &finished("the V", v, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the annulus less the V: {other:?}"),
    }
}

fn vol(what: &str, b: &Body<f64>) -> Result<f64, String> {
    let at = topo::test_support::finished(what, b.clone(), tol());
    vol_at(&at)
}

fn vol_at(at: &topo::AtRestBody<f64>) -> Result<f64, String> {
    match topo::mass_properties(at, tol(), topo::test_support::pinned_resolution(tol())) {
        Ok(m) => match m.met() {
            Ok(e) => Ok(e.volume),
            Err(e) => Err(format!("unmet {e:?}")),
        },
        Err(e) => Err(format!("{e}")),
    }
}

fn keel() {
    for turn in [-20.0, 160.0, -160.0] {
        for s in [0.0, 0.6, -0.6, 0.9, -0.9] {
            let body = keeled(s, turn);
            let whole = vol("whole", &body);
            for up in [1.0, -1.0] {
                let plane = topo::test_support::split_plane(
                    Point3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.0, up, 0.0),
                    tol(),
                );
                let r = split(&finished("op", body.clone(), tol()), &plane, tol());
                let line = match r {
                    Ok(res) => {
                        let h = |p: SplitPart<f64>| match p {
                            SplitPart::Body(b) => vol_at(&b),
                            _ => Err("not a body".into()),
                        };
                        let (a, b) = (h(res.below), h(res.above));
                        match (&whole, &a, &b) {
                            (Ok(w), Ok(a), Ok(b)) => format!(
                                "whole {w:.17e} below {a:.17e} above {b:.17e} halves-whole {:.3e}",
                                a + b - w
                            ),
                            _ => format!("whole {whole:?} below {a:?} above {b:?}"),
                        }
                    }
                    Err(e) => format!("split refused {e:?}"),
                };
                println!("KEEL turn {turn} s {s} up {up}: {line}");
            }
        }
    }
}

/// A unit cube whose (1,1,1) corner is moved `d` along (1,1,1)/√3.
fn standoff() {
    for d in [0.0, 0.25, 0.5, 0.9] {
        let delta = d * tol().eps();
        let b = topo::test_support::mapped_cube::<f64>(
            move |x, y, z| {
                let k = delta * x * y * z / 3f64.sqrt();
                Point3::new(x + k, y + k, z + k)
            },
            tol(),
        );
        // Exact-ish volume of the vertex polyhedron: the unit cube plus the
        // three corner pyramids over the moved corner (each face's quad
        // split along the diagonal away from the corner contributes
        // k/2·(1/3) per face to first order).
        println!(
            "STANDOFF d {d} eps: volume {:?}",
            vol("standoff", &b).map(|v| format!("{v:.17e} minus1 {:.3e}", v - 1.0))
        );
        let k = delta / 3f64.sqrt();
        println!(
            "STANDOFF d {d}: first-order polyhedron excess 3·k/2 = {:.3e} (k {k:.3e})",
            1.5 * k
        );
    }
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    if which.is_empty() || which == "keel" {
        keel();
    }
    if which.is_empty() || which == "standoff" {
        standoff();
    }
}
