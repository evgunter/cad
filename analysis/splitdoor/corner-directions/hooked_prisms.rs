//! Cuts through the corner of a prism whose edges a metre long leave it at a slope
//! off their faces (`README.md` beside this file). `run.sh` puts it into a tree as
//! a test module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::test_support_fixtures::{brick, describe_as_intersections, prism_z, split_plane};
use crate::{AtRestBody, Body, BooleanResult};
use geom::{Curve3, NurbsCurve3};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Point3, Tol, Vec3};

fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    let read = crate::mass_properties(body, tol, crate::test_support::pinned_resolution(tol));
    read.unwrap().enclosure.volume
}

fn prism(
    hooks: &[(Vec3<f64>, Vec3<f64>)],
    (h, k): (f64, f64),
    tol: Tol,
) -> Result<AtRestBody<f64>, String> {
    let (c, sn) = (0.7_f64.cos(), 0.7_f64.sin());
    let mut body: Body<f64> = prism_z(&[(0.0, 0.0), (1.0, 0.0), (c, sn)], 0.0, 1.0, tol).body;
    describe_as_intersections(&mut body, tol);
    let o = Point3::origin();
    for &(axis, way) in hooks {
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (e, forward) = body
            .edges()
            .find_map(|(e, _)| {
                let (a, b) = body.edge_vertices(e)?;
                let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
                if near(at(a), o) && near(at(b), o + axis) {
                    Some((e, true))
                } else if near(at(b), o) && near(at(a), o + axis) {
                    Some((e, false))
                } else {
                    None
                }
            })
            .unwrap();
        let h = h * tol.eps();
        let mut points = vec![
            o,
            o + way * h,
            o + axis * (2.0 * k / 3.0),
            o + axis * (k + (1.0 - k) / 3.0),
            o + axis * (k + 2.0 * (1.0 - k) / 3.0),
            o + axis,
        ];
        let mut inner = k;
        if !forward {
            points.reverse();
            inner = 1.0 - k;
        }
        let knots = vec![0.0, 0.0, 0.0, 0.0, inner, inner, 1.0, 1.0, 1.0, 1.0];
        let knots = KnotVector::clamped(knots, 3).unwrap();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots, points, vec![1.0; 6]).unwrap(),
        ));
        let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
        let surface = |f| body.get_face(f).unwrap().surface;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(surface(f), surface(g)),
                selector: CurveSelector::Witness(carrier.eval(0.5)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(e, spec, tol)
            .map_err(|e| format!("edge {e:?}"))?;
    }
    crate::pcurves::mint_pcurves(&mut body, tol).map_err(|e| format!("pcurves {e:?}"))?;
    crate::finish::finish(crate::Built::of(body), tol).map_err(|e| format!("finish {e:?}"))
}

/// The brick four wide whose top's middle is at the origin, its top's normal `m`.
fn under(m: Vec3<f64>, tol: Tol) -> AtRestBody<f64> {
    let body: Body<f64> = brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0), tol);
    let m = m.normalize();
    let axis = Vec3::unit_z().cross(m);
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), m.z.acos());
    let turn = geom_core::test_support::rigid(&turn, tol);
    let body = crate::transform_rigid(&body, &turn).unwrap();
    crate::finish::finish(crate::Built::of(body), tol).unwrap()
}

#[test]
fn battery() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    let v = Vec3::new;
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let y = v(0.7_f64.cos(), 0.7_f64.sin(), 0.0);
    let past = v(1.0_f64.cos(), 1.0_f64.sin(), 0.0);
    let before = v(0.3_f64.cos(), -0.3_f64.sin(), 0.0);
    let cases: Vec<(&str, Vec<(Vec3<f64>, Vec3<f64>)>)> = vec![
        ("plain", vec![]),
        ("past", vec![(x, past)]),
        ("up", vec![(x, v(0.1, 0.0, 1.0))]),
        ("down", vec![(x, v(0.1, 0.0, -1.0))]),
        ("downin", vec![(x, v(0.4, 0.3, -1.0))]),
        ("y before", vec![(y, before)]),
        ("cross", vec![(x, past), (y, before)]),
        ("z over", vec![(z, v(0.5, 0.2, 0.3))]),
        ("z out", vec![(z, v(-0.5, -0.2, 0.3))]),
        ("back", vec![(x, v(-1.0, 0.0, 0.0))]),
    ];
    let normals = [
        v(1.0, 1.0, 1.0),
        v(1.0, 0.4, -1.0),
        v(-1.0, 1.0, 1.0),
        v(-1.0, 1.4, 0.3),
        v(-1.0, 1.4, -0.3),
        v(-0.3, 1.0, 1.0),
        v(-1.0, -0.5, 1.0),
        v(1.0, -1.4, 0.3),
        v(1.0, -1.4, -0.3),
    ];
    for (h, k) in [
        (0.5, 1e-4),
        (0.1, 1e-4),
        (0.1, 1e-2),
        (0.5, 1e-7),
        (0.1, 1e-8),
        (0.01, 1e-4),
    ] {
        for (name, hooks) in &cases {
            let name = format!("{name}/{h}/{k:e}");
            let body = match prism(hooks, (h, k), tol) {
                Ok(body) => body,
                Err(why) => {
                    println!(
                        "@{name} NOBODY {}",
                        why.chars().take(250).collect::<String>()
                    );
                    continue;
                }
            };
            for m in normals {
                let plane = split_plane(Point3::origin(), m, tol);
                let m1 = format!("({},{},{})", m.x, m.y, m.z);
                let got = std::panic::catch_unwind(|| match crate::split(&body, &plane, tol) {
                    Ok(r) => format!(
                        "{:.6?} {:.6?}",
                        r.below.body().map(|b| volume(b, tol)),
                        r.above.body().map(|b| volume(b, tol))
                    ),
                    Err(e) => format!("REFUSED {e:?}").chars().take(180).collect(),
                });
                println!("@{name} {m1} split {got:?}");
                let lower = under(m, tol);
                let say = |r: Result<BooleanResult<f64>, crate::BooleanError>| match r {
                    Ok(BooleanResult::Body(b)) => format!("{:.6?}", volume(&b.body, tol)),
                    Ok(BooleanResult::Empty) => "empty".into(),
                    Err(e) => format!("REFUSED {e:?}").chars().take(180).collect(),
                };
                println!(
                    "@{name} {m1} inter {:?}",
                    std::panic::catch_unwind(|| say(crate::intersect(&body, &lower, tol)))
                );
                println!(
                    "@{name} {m1} minus {:?}",
                    std::panic::catch_unwind(|| say(crate::subtract(&body, &lower, tol)))
                );
                println!(
                    "@{name} {m1} from {:?}",
                    std::panic::catch_unwind(|| say(crate::subtract(&lower, &body, tol)))
                );
                println!(
                    "@{name} {m1} union {:?}",
                    std::panic::catch_unwind(|| say(crate::union(&body, &lower, tol)))
                );
            }
        }
    }
}
