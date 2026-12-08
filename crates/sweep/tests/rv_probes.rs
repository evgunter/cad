//! RV probes (local only).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{BooleanResult, SplitPart, subtract, union, transform_rigid, validate_pseudomanifold};

fn tol() -> Tol { Tol::witness() }

fn loop_of(pts: &[(f64, f64)]) -> Vec<(Point2<f64>, f64)> {
    pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect()
}

fn report(what: &str, body: &topo::AtRestBody<f64>, n: Vec3<f64>, at: Point3<f64>) {
    let plane = topo::test_support::split_plane(at, n, tol());
    match topo::split(body, &plane, tol()) {
        Ok(r) => {
            let mut s = format!("RVROW {what} rows={}", r.coincidences.len());
            for (name, side) in [("above", &r.above), ("below", &r.below)] {
                if let SplitPart::Body(b) = side {
                    let recs = topo::FinishedBody::records(b);
                    let v = validate_pseudomanifold(b, recs, tol());
                    s += &format!(" {name}: recs={} {:?} t3p={}", recs.len(), recs.rows().iter().map(|r| format!("{:?}", r.kind())).collect::<Vec<_>>(), match v { Ok(()) => "ok".to_string(), Err(e) => format!("{e:?}") });
                } else { s += &format!(" {name}: empty"); }
            }
            eprintln!("{s}");
        }
        Err(e) => eprintln!("RVROW {what} REFUSED {e:?}"),
    }
}

fn minus(a: topo::Body<f64>, b: topo::Body<f64>) -> Option<topo::AtRestBody<f64>> {
    match subtract(&finished("a", a, tol()), &finished("b", b, tol()), tol()) {
        Ok(BooleanResult::Body(b)) => Some(finished("r", b.body.into_body(), tol())),
        other => { eprintln!("RVROW subtract failed {other:?}"); None }
    }
}

#[test]
fn rv_probe_two_keels() {
    let ring = || revolved_about_y(loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]), Revolution::Full, tol());
    let v = |r: f64| revolved_about_y(loop_of(&[(r - 0.3, 2.5), (r, 1.0), (r + 0.3, 2.5)]), Revolution::Full, tol());
    let Some(one) = minus(ring(), v(1.25)) else { return };
    let Some(two) = minus(one.into_body(), v(2.25)) else { return };
    for up in [1.0, -1.0] {
        report(&format!("two-keels up={up}"), &two, Vec3::new(0.0, up, 0.0), Point3::new(0.0, 1.0, 0.0));
    }
}

#[test]
fn rv_probe_half_v_keel() {
    // V as two 180° halves unioned: the keel circle in two arcs on one segment key.
    let ring = revolved_about_y(loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]), Revolution::Full, tol());
    let half = || revolved_about_y(loop_of(&[(1.7, 2.5), (2.0, 1.0), (2.3, 2.5)]), Revolution::Partial(PI), tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI);
    let h2 = transform_rigid(&half(), &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let vv = match union(&finished("h1", half(), tol()), &finished("h2", h2, tol()), tol()) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => { eprintln!("RVROW half-v union failed {other:?}"); return; }
    };
    let Some(body) = minus(ring, vv) else { return };
    for up in [1.0, -1.0] {
        report(&format!("half-v-keel up={up}"), &body, Vec3::new(0.0, up, 0.0), Point3::new(0.0, 1.0, 0.0));
    }
}

#[test]
fn rv_probe_pit_near_tangent() {
    let (rim, depth) = (0.5, 0.5 / 30f64.to_radians().tan());
    let floor = 1.0 - depth;
    let profile = loop_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (rim, 1.0), (0.0, floor)]);
    let body = finished("pit", revolved_about_y(profile, Revolution::Full, tol()), tol());
    let apex = Point3::new(0.0, floor, 0.0);
    let g0 = PI / 3.0;
    for dg in [-0.2, -0.05, -1e-3, -1e-6, -1e-9, 0.0, 1e-9, 1e-6, 1e-3, 0.05, 0.2] {
        let gamma = g0 + dg;
        let n = Vec3::new(gamma.sin(), gamma.cos(), 0.0);
        report(&format!("pit γ=π/3{dg:+e}"), &body, n, apex);
    }
}

#[test]
fn rv_probe_w_keels() {
    let ring = revolved_about_y(loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]), Revolution::Full, tol());
    let w = revolved_about_y(loop_of(&[(0.95, 2.5), (1.25, 1.0), (1.75, 2.4), (2.25, 1.0), (2.55, 2.5)]), Revolution::Full, tol());
    let Some(body) = minus(ring, w) else { return };
    for up in [1.0, -1.0] {
        report(&format!("w-keels up={up}"), &body, Vec3::new(0.0, up, 0.0), Point3::new(0.0, 1.0, 0.0));
    }
    // open: 270° annulus
    let ring = revolved_about_y(loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]), Revolution::Partial(1.5 * PI), tol());
    let w = revolved_about_y(loop_of(&[(0.95, 2.5), (1.25, 1.0), (1.75, 2.4), (2.25, 1.0), (2.55, 2.5)]), Revolution::Full, tol());
    let Some(body) = minus(ring, w) else { return };
    for up in [1.0, -1.0] {
        report(&format!("w-keels-open up={up}"), &body, Vec3::new(0.0, up, 0.0), Point3::new(0.0, 1.0, 0.0));
    }
}
