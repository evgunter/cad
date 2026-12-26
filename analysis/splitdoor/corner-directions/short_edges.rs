//! Cuts through an end of a short spline edge (`README.md` beside this file).
//! It is no part of the crate: `run.sh` puts it into a tree as a test module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::test_support_fixtures::{
    FaceGeometry, brick, describe_as_intersections, prism_ops, split_plane,
};
use crate::{AtRestBody, Body, BooleanError, BooleanResult};
use geom::{Curve3, NurbsCurve3};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Point3, Tol, Vec3};
type V = Vec3<f64>;
type P = Point3<f64>;

fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    crate::mass_properties(body, tol, crate::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}
/// How a spline leaves its line: aside by `hook`, in units of ε, at a third of
/// `back`, the share of its length at which it is on it again; at its first end,
/// or at both.
#[derive(Clone, Copy)]
struct Fit {
    hook: V,
    back: f64,
    both: bool,
}
/// Puts a spline on the edge between `p` and `q`.
fn spline(body: &mut Body<f64>, p: P, q: P, fit: Fit, tol: Tol) -> Result<(), String> {
    let hook = fit.hook * tol.eps();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let near = 0.3 * (q - p).norm();
    let (e, a, b) = body
        .edges()
        .find_map(|(e, _)| {
            let (a, b) = body.edge_vertices(e)?;
            let (a, b) = (at(a), at(b));
            let hit = |x: P, y: P| (a - x).norm() < near && (b - y).norm() < near;
            (hit(p, q) || hit(q, p)).then_some((e, a, b))
        })
        .ok_or("edge")?;
    let (d, back) = (b - a, fit.back);
    let on = |s: f64| a + d * s;
    let (points, knots) = if fit.both {
        let points = vec![
            a,
            on(back / 3.0) + hook,
            on(back * 2.0 / 3.0),
            on(back + (1.0 - 2.0 * back) / 3.0),
            on(back + (1.0 - 2.0 * back) * 2.0 / 3.0),
            on(1.0 - back * 2.0 / 3.0),
            on(1.0 - back / 3.0) + hook,
            b,
        ];
        let end = 1.0 - back;
        let knots = vec![0.0, 0.0, 0.0, 0.0, back, back, end, end, 1.0, 1.0, 1.0, 1.0];
        (points, knots)
    } else {
        let points = vec![
            a,
            on(back / 3.0) + hook,
            on(back * 2.0 / 3.0),
            on(back + (1.0 - back) / 3.0),
            on(back + (1.0 - back) * 2.0 / 3.0),
            b,
        ];
        let knots = vec![0.0, 0.0, 0.0, 0.0, back, back, 1.0, 1.0, 1.0, 1.0];
        (points, knots)
    };
    let weights = vec![1.0; points.len()];
    let knots = KnotVector::clamped(knots, 3).unwrap();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, points, weights).unwrap(),
    ));
    let (f, g) = crate::readback::edge_sides(body, e).unwrap().faces();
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
        .map(|_| ())
        .map_err(|e| format!("curve {e:?}"))
}
fn done(mut body: Body<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    crate::pcurves::mint_pcurves(&mut body, tol).map_err(|e| format!("pcurves {e:?}"))?;
    crate::finish::finish(crate::Built::of(body), tol).map_err(|e| format!("finish {e:?}"))
}
/// A roof of slope `s` hipped at both ends, its ridge `l` long, one end at the origin.
fn roof(s: f64, l: f64, fit: Option<Fit>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(-1.0, -s), (1.0, -s), (0.0, 0.0)],
        (-1.0, 1.0),
        |y, z, t| {
            P::new(
                if z == 0.0 {
                    (t - 1.0) * l / 2.0
                } else {
                    t * (1.0 + l / 2.0) - l / 2.0
                },
                y,
                z,
            )
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    if let Some(fit) = fit {
        spline(&mut body, P::origin(), P::new(-l, 0.0, 0.0), fit, tol)?;
    }
    done(body, tol)
}
/// A prism a metre high over a quadrilateral whose side at the origin is `l` long.
fn prism(l: f64, fit: Option<Fit>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &[(-l, 0.0), (0.0, 0.0), (0.7, 1.0), (-0.7, 1.0)],
        (0.0, 1.0),
        |x, y, z| P::new(x, y, z),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    if let Some(fit) = fit {
        spline(&mut body, P::origin(), P::new(-l, 0.0, 0.0), fit, tol)?;
    }
    done(body, tol)
}
fn under(m: V, tol: Tol) -> AtRestBody<f64> {
    let body: Body<f64> = brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0), tol);
    let m = m.normalize();
    let turn =
        Affine3::rotation_about_axis(P::origin(), V::unit_z().cross(m).normalize(), m.z.acos());
    let body = crate::transform_rigid(&body, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    crate::finish::finish(crate::Built::of(body), tol).unwrap()
}
fn said(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
        .map_or("PANIC".into(), |s| format!("PANIC {s}"))
        .replace('\n', " ")
}
#[test]
fn battery() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    let guard = |f: &dyn Fn() -> String| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| said(e))
    };
    let short = |e: String| e.replace('\n', " ").chars().take(170).collect::<String>();
    let planes = [
        V::new(1.0, 0.0, 0.0),
        V::new(1.0, 0.5, 0.2),
        V::new(0.3, 1.0, 0.0),
        V::new(-1.0, 0.4, 0.5),
    ];
    let cuts = |what: &str, body: &AtRestBody<f64>| {
        for (i, &m) in planes.iter().enumerate() {
            println!(
                "@{what}|{i}|split|{}",
                guard(
                    &|| match crate::split(body, &split_plane(P::origin(), m, tol), tol) {
                        Ok(r) => format!(
                            "{:.9?} {:.9?}",
                            r.below.body().map(|b| volume(b, tol)),
                            r.above.body().map(|b| volume(b, tol))
                        ),
                        Err(e) => short(format!("REFUSED {e:?}")),
                    }
                )
            );
            let tool = under(m, tol);
            let say = |r: Result<BooleanResult<f64>, BooleanError>| match r {
                Ok(BooleanResult::Body(b)) => format!("{:.9?}", volume(&b.body, tol)),
                Ok(BooleanResult::Empty) => "empty".into(),
                Err(e) => short(format!("REFUSED {e:?}")),
            };
            println!(
                "@{what}|{i}|inter|{}",
                guard(&|| say(crate::intersect(body, &tool, tol)))
            );
            println!(
                "@{what}|{i}|minus|{}",
                guard(&|| say(crate::subtract(body, &tool, tol)))
            );
            println!(
                "@{what}|{i}|union|{}",
                guard(&|| say(crate::union(body, &tool, tol)))
            );
        }
    };
    for (fam, s) in [
        ("roof", 0.005),
        ("roof", 0.05),
        ("roof", 0.3),
        ("roof", 1.0),
        ("prism", 1.0),
    ] {
        for k in [
            2.0, 5.0, 8.0, 12.0, 15.0, 20.0, 30.0, 50.0, 100.0, 200.0, 400.0, 1000.0, 1e4,
        ] {
            let one = |y: f64| Fit {
                hook: V::new(0.0, y, 0.0),
                back: 0.1,
                both: false,
            };
            let steep = |y: f64, z: f64| Fit {
                hook: V::new(0.0, y, z),
                back: 0.01,
                both: true,
            };
            for (fit, name) in [
                (None, "line"),
                (Some(one(0.0)), "straight"),
                (Some(one(0.3)), "hook"),
                (Some(steep(0.3, 0.0)), "steep+y"),
                (Some(steep(-0.3, 0.0)), "steep-y"),
                (Some(steep(0.0, 0.3)), "steep+z"),
                (Some(steep(0.0, -0.3)), "steep-z"),
            ] {
                let l = k * tol.eps();
                let what = format!("{fam}|{s}|{k}|{name}");
                let made = std::panic::catch_unwind(|| {
                    if fam == "roof" {
                        roof(s, l, fit, tol)
                    } else {
                        prism(l, fit, tol)
                    }
                });
                let body = match made {
                    Ok(Ok(b)) => b,
                    Ok(Err(e)) => {
                        println!("@{what}|body|-|NOBODY {}", short(e));
                        continue;
                    }
                    Err(e) => {
                        println!("@{what}|body|-|NOBODY {}", short(said(e)));
                        continue;
                    }
                };
                cuts(&what, &body);
            }
        }
    }
    // The short edge is what a first cut leaves of a long one.
    let kept = |body: &AtRestBody<f64>, n: V, d: f64| -> Result<AtRestBody<f64>, String> {
        let r = crate::split(body, &split_plane(P::origin() - n * d, n, tol), tol)
            .map_err(|e| format!("cut {e:?}"))?;
        r.above.body().cloned().ok_or("empty".into())
    };
    for s in [0.005, 0.05, 0.3, 1.0] {
        let straight = Fit {
            hook: V::zero(),
            back: 0.1,
            both: false,
        };
        for (fit, name) in [(None, "line"), (Some(straight), "straight")] {
            let long = roof(s, 1.0, fit, tol).unwrap();
            for k in [5.0, 12.0, 20.0, 50.0, 100.0, 200.0, 400.0, 1000.0, 3e3, 1e4] {
                let what = format!("cut|{s}|{k}|{name}");
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    kept(&long, V::new(1.0, 0.0, 0.0), k * tol.eps())
                })) {
                    Ok(Ok(body)) => cuts(&what, &body),
                    Ok(Err(e)) => println!("@{what}|body|-|NOBODY {}", short(e)),
                    Err(e) => println!("@{what}|body|-|NOBODY {}", short(said(e))),
                }
            }
        }
    }
}
