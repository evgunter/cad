//! Probe: pockets with lofted (spline) walls whose corner touches the block they are cut in.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{brick, finished, stacked_at};
fn tol() -> Tol {
    Tol::witness()
}
fn loft(corner: (f64, f64), z: [f64; 3], sway: f64) -> topo::AtRestBody<f64> {
    let sections: Vec<Vec<ProfileLoop<f64>>> = [0.0, sway, 0.0]
        .into_iter()
        .map(|dx| {
            vec![ProfileLoop::polygon(
                [(0.0, 0.0), (0.7, 0.0), (0.7, 0.7), (0.0, 0.7)]
                    .into_iter()
                    .map(|(x, y)| Point2::new(corner.0 + dx + x, corner.1 + dx * 0.5 + y)),
            )]
        })
        .collect();
    let b = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&z),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    finished("loft", b, tol())
}
fn say(
    what: &str,
    got: Result<topo::BooleanResult<f64>, topo::BooleanError>,
) -> Option<topo::BooleanBody<f64>> {
    match got {
        Ok(topo::BooleanResult::Body(b)) => {
            let nurbs = b
                .body
                .edges()
                .filter(|(e, _)| {
                    b.body
                        .edge(*e)
                        .unwrap()
                        .certified()
                        .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)))
                })
                .count();
            let t = topo::validate_pseudomanifold(&b.body, b.contacts(), tol());
            println!(
                "[review-a] {what}: solids {} spline edges {nurbs} contacts empty {} tier 3' {:?}",
                b.body.solids().count(),
                b.contacts().is_empty(),
                t.map(|_| "PASS")
            );
            Some(b)
        }
        Ok(_) => {
            println!("[review-a] {what}: empty");
            None
        }
        Err(e) => {
            let s = format!("{e:?}");
            println!("[review-a] {what}: refused {}", &s[..s.len().min(300)]);
            None
        }
    }
}
#[test]
fn two_pockets_meet_at_a_corner() {
    let block = finished(
        "block",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    for sway in [0.1, 0.0] {
        let a = loft((0.0, 0.0), [0.5, 1.0, 1.5], sway);
        if let Some(one) = say(
            &format!("block less a lofted pocket, sway {sway}"),
            topo::subtract(&block, &a, tol()),
        ) {
            for (what, x, top) in [("corner to corner", (-1.0, 0.0), 0.5)] {
                let b = finished("b", brick::<f64>(x, x, (-0.5, top), tol()), tol());
                say(
                    &format!("less a brick, {what}, sway {sway}"),
                    topo::subtract(&one.body, &b, tol()),
                );
            }
        }
        // the two tools joined, then cut at once
        let b = finished(
            "b",
            brick::<f64>((-1.0, 0.0), (-1.0, 0.0), (-0.5, 0.5), tol()),
            tol(),
        );
        if let Some(t) = say(
            &format!("the tools' union, sway {sway}"),
            topo::union(&a, &b, tol()),
        ) {
            say(
                &format!("block less both, sway {sway}"),
                topo::subtract(&block, &t.body, tol()),
            );
        }
    }
}
#[test]
fn a_tipped_loft_pocket_touches_the_bottom() {
    let block = finished(
        "block",
        brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 1.0), tol()),
        tol(),
    );
    for sway in [0.1, 0.0] {
        let a = loft((0.0, 0.0), [0.0, 1.0, 2.0], sway);
        let m = Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(1.0, -1.0, 0.0).normalize(),
            -0.5,
        );
        for sgn in [1.0, -1.0] {
            let m = if sgn > 0.0 {
                m
            } else {
                Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, -1.0, 0.0).normalize(),
                    0.5,
                )
            };
            let rm = geom_core::test_support::rigid(&m, tol());
            let t = topo::transform_rigid(&a, &rm).unwrap();
            let t = finished("tipped", t, tol());
            let low = t
                .vertices()
                .map(|(_, v)| t.get_point(v.point).unwrap().z)
                .fold(9.0, f64::min);
            if low < -1e-9 {
                continue;
            }
            say(
                &format!("block less a tipped loft, sway {sway}"),
                topo::subtract(&block, &t, tol()),
            );
        }
    }
}
