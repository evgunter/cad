//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common::operands::bar;
use crate::germ_plane_torus_frame::{above, donut, half_space, one_face_torus, seamed_torus, six};
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point3, Tol, Vec3};
use topo::AtRestBody;

fn turned_y(b: AtRestBody<f64>, a: f64) -> AtRestBody<f64> {
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), a);
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, Tol::witness())).unwrap();
    sweep::test_support::finished("t", b, Tol::witness())
}

#[test]
fn probe_poses() {
    let s = (0.25_f64).asin();
    let planes: Vec<(&str, AtRestBody<f64>)> = vec![
        ("slab", above(0.5)),
        ("table", bar((-6., 6.), (-3., -0.5), (-6., 6.))),
        ("holds", bar((-6., 6.), (-3., 0.5), (-6., 6.))),
        ("holds2", bar((-6., 6.), (-0.5, 0.5), (-6., 6.))),
        ("S4", half_space(Point3::new(2.5, 0., 0.), Vec3::unit_x())),
        ("S4in", half_space(Point3::new(2.5, 0., 0.), -Vec3::unit_x())),
        ("S2", half_space(Point3::new(1.5, 0., 0.), Vec3::unit_x())),
        ("V1", half_space(Point3::origin(), Vec3::new(s.sin(), s.cos(), 0.))),
    ];
    let tori = vec![
        ("donut", donut()),
        ("donut90", turned_y(donut(), 1.0)),
        ("seamed", seamed_torus(2., 0.5)),
        ("seamed90", turned_y(seamed_torus(2., 0.5), 1.0)),
        ("oneTop", one_face_torus(2., 0.5, FRAC_PI_2)),
        ("oneBot", one_face_torus(2., 0.5, -FRAC_PI_2)),
        ("one1", one_face_torus(2., 0.5, 1.0)),
        ("one1t", turned_y(one_face_torus(2., 0.5, 1.0), 1.0)),
        ("oneIn", one_face_torus(2., 0.5, PI)),
    ];
    probe(&tori, &planes);
}

fn probe(tori: &[(&str, AtRestBody<f64>)], planes: &[(&str, AtRestBody<f64>)]) {
    let only = std::env::var("POSE").unwrap_or_default();
    for (tn, t) in tori {
        for (pn, p) in planes {
            if !format!("{tn}/{pn}").contains(&only) { continue; }
            for (op, r) in six(t, p) {
                let s = match r {
                    Ok(topo::BooleanResult::Empty) => "EMPTY".into(),
                    Ok(topo::BooleanResult::Body(b)) => {
                        let v = topo::test_support::pinned_volume("r", &b.body, Tol::witness()).volume;
                        format!("{:?} v={v:.9} solids={} t3={:?} 3'={:?} rec={:?}", b.kind, b.body.solids().count(),
                            topo::validate_geometric(&b.body, Tol::witness()).is_ok(),
                            topo::validate_pseudomanifold(&b.body, b.contacts(), Tol::witness()).err().map(|e| format!("{e:?}").chars().take(300).collect::<String>()),
                            b.contacts().kinds().collect::<Vec<_>>())
                    }
                    Err(e) => format!("ERR {}", format!("{e:?}").chars().take(260).collect::<String>()),
                };
                println!("{tn}/{pn} {op}: {s}");
            }
        }
    }
}

#[test]
fn probe_beside() {
    use crate::a_coaxial_kiss_along_a_circle::*;
    use profile::test_support::bulge_loop;
    use geom_core::Point2;
    let e = Tol::witness().eps();
    let d = |a: (f64, f64), b: (f64, f64)| {
        revolved(bulge_loop(vec![(Point2::new(a.0, a.1), 1.0), (Point2::new(b.0, b.1), 0.0)]), 0.0)
    };
    let edged = |z: f64| revolved(bulge_loop(vec![
        (Point2::new(2.0, -0.5), 1.0),
        (Point2::new(2.0, 0.5), 1.0),
    ]), z);
    let r = |n: &'static str, b, t| (n, at_rest(n, b, t));
    let plate = |x: f64| extruded(vec![rectangle((-3., x), (-3., 3.))], -2.0, -0.5);
    for t in [false, true] {
        println!("== turned {t}");
        let tori = vec![
            r("edged", edged(0.0), t),
            r("seamed", torus(2.0, 0.5, 0.0), t),
            r("outer", d((2.0, -0.5), (2.0, 0.5)), t),
            r("inner", d((2.0, 0.5), (2.0, -0.5)), t),
            r("up.1", edged(0.1 * e), t),
            r("up3", edged(3.0 * e), t),
            r("up30", edged(30.0 * e), t),
            r("up1000", edged(1000.0 * e), t),
            r("dn3", edged(-3.0 * e), t),
            r("dn1000", edged(-1000.0 * e), t),
        ];
        let planes = vec![
            r("drum", extruded(vec![circle(4.0)], -2.0, -0.5), t),
            r("washer", extruded(vec![circle(4.0), circle(1.0)], -2.0, -0.5), t),
            r("hole", extruded(vec![square(4.0), circle(2.5)], -2.0, -0.5), t),
            r("holeon", extruded(vec![square(4.0), circle(2.0)], -2.0, -0.5), t),
            r("disc", extruded(vec![circle(2.0)], -2.0, -0.5), t),
            r("small", extruded(vec![circle(1.0)], -2.0, -0.5), t),
            r("over", plate(1.0), t),
            r("edgetan", plate(2.0), t),
            r("edge+", plate(2.0 + 5.0 * e), t),
            r("edge++", plate(2.0 + 1e4 * e), t),
            r("edge-", plate(2.0 - 1e4 * e), t),
            r("pocket", extruded(vec![square(4.0)], -0.5, 0.5), t),
        ];
        probe(&tori, &planes);
    }
}
