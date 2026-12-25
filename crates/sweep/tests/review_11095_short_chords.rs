//! Review probe: a small face on a lofted wall, between chords of long
//! sections. Its boundary is `4 s` long whatever the sections run to.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, loft_body_construction};

/// `x ∈ [−1, 1]`, `|y| ≤ w(z)`, `w` a parabola through `1, 1.2, 1`: a
/// station of `x` and one of `z` are both iso lines of the `+y` wall.
fn slab(tol: Tol) -> topo::Body<f64> {
    let rect = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-1.0, -s), (1.0, -s), (1.0, s), (-1.0, s)].map(|(x, y)| Point2::new(x, y)),
        )]
    };
    let places = [-1.0, 0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    loft_body_construction::<f64>(
        &[1.0, 1.2, 1.0].map(rect),
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the loft builds")
    .body
}

#[test]
fn probe_a_small_peg_off_a_lofted_wall() {
    let tol = Tol::witness();
    let whole = finished("slab", slab(tol), tol);
    for s in [1e-1, 1e-2, 1e-3, 3e-4, 2e-4, 1e-4, 5e-5, 2e-5, 1e-5] {
        let peg = brick::<f64>((0.1, 0.1 + s), (1.0, 2.0), (0.3, 0.3 + s), tol);
        let peg = finished("peg", peg, tol);
        let got = match topo::intersect(&whole, &peg, tol) {
            Ok(got) => (*got.body().unwrap().body).clone(),
            Err(e) => {
                println!("s {s:e}: boolean REFUSED {:.400}", format!("{e:?}"));
                continue;
            }
        };
        let mut nets = Vec::new();
        for (_, e) in got.edges() {
            let c = got
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            if let geom::Curve3::Nurbs(n) = c.carrier() {
                nets.push((n.domain(), c.params()));
            }
        }
        let rest = format!("{:?}", topo::validate_geometric(&got, tol));
        let measured = if rest == "Ok(())" {
            let got = finished("the peg's end", got.clone(), tol);
            topo::mass_properties(&got, tol, topo::test_support::pinned_resolution(tol))
                .map(|m| {
                    (
                        m.enclosure.volume,
                        m.enclosure.volume_pad,
                        m.enclosure.area_pad,
                    )
                })
                .map_err(|e| format!("{e:?}"))
        } else {
            Err("not at rest".to_owned())
        };
        println!(
            "s {s:e}: f{} e{} nets {nets:?}\n    at rest {:.300}\n    measured {:.300}",
            got.faces().count(),
            got.edges().count(),
            rest,
            format!("{measured:?}"),
        );
    }
}

/// The `+y` wall's half-width at `z`, a bump at `z = −0.6` steep on its
/// left and shallow on its right, over a slab `x ∈ [−1, 1]`.
fn bumped(tol: Tol) -> topo::Body<f64> {
    let rect = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-1.0, -1.0), (1.0, -1.0), (1.0, s), (-1.0, s)].map(|(x, y)| Point2::new(x, y)),
        )]
    };
    let places = [-1.0, -0.8, -0.6, -0.3, 0.0, 0.5, 1.0]
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    loft_body_construction::<f64>(
        &[0.8, 1.1, 1.2, 1.17, 1.13, 1.07, 1.0].map(rect),
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the loft builds")
    .body
}

/// **A face beside a section chord moves along its own arm of the section**:
/// the bumped wall cut by `y ≤ 1.125 + 0.15 x`, whose section is one U
/// about the bump, kept right of the bump, so the body's chord is one arm.
/// The end face `x = 0.4` moves in; its plane meets the U on both arms.
#[test]
fn probe_an_end_face_moved_along_one_arm_of_a_section() {
    let tol = Tol::witness();
    let whole = finished("bumped", bumped(tol), tol);
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let top = |x: f64| 1.125 + 0.15 * x;
    for z0 in [-0.5, -0.45] {
        let c = 0.4;
        let keep = finished(
            "keep",
            sweep::test_support::prism_at(
                vec![p(-0.9, -0.5), p(c, -0.5), p(c, top(c)), p(-0.9, top(-0.9))],
                z0,
                0.9 - z0,
                tol,
            ),
            tol,
        );
        let got = match topo::intersect(&whole, &keep, tol) {
            Ok(got) => (*got.body().unwrap().body).clone(),
            Err(e) => {
                println!("z0 {z0}: boolean REFUSED {:.400}", format!("{e:?}"));
                continue;
            }
        };
        println!(
            "at rest {:.300}",
            format!("{:?}", topo::validate_geometric(&got, tol))
        );
        for (_, e) in got.edges() {
            let c = got
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            if let geom::Curve3::Nurbs(n) = c.carrier() {
                let (a, b) = c.params();
                println!(
                    "   net {:?} over {:?}: {:?} -> {:?}",
                    n.domain(),
                    (a, b),
                    n.eval(a),
                    n.eval(b)
                );
            }
        }
        let side = got
            .faces()
            .map(|(f, _)| f)
            .find(
                |&f| match got.get_surface(got.get_face(f).unwrap().surface) {
                    Ok(geom::Surface::Plane { frame }) => {
                        (frame.origin().x - c).abs() < 1e-9 && frame.axis().x.abs() > 0.99
                    }
                    _ => false,
                },
            )
            .expect("the end face");
        for d in [0.02, -0.02, -0.1, -0.2, -0.3, -0.4, -0.5, -0.6, -0.8] {
            let mut b = got.clone();
            match topo::replace_face_offset(&mut b, side, d, tol, geom_core::WorkAllowance::ONE) {
                Err(e) => println!("z0 {z0} d {d}: REFUSED {:.400}", format!("{e:?}")),
                Ok(_) => {
                    let at: Vec<[f64; 3]> = b
                        .vertices()
                        .map(|(_, v)| *b.get_point(v.point).unwrap())
                        .filter(|p| (p.x - c - d).abs() < 1e-7)
                        .map(|p| [p.x, p.y, p.z])
                        .collect();
                    println!(
                        "z0 {z0} d {d}: end face corners {at:?}, at rest {:.300}",
                        format!("{:?}", topo::validate_geometric(&b, tol))
                    );
                }
            }
        }
    }
}
