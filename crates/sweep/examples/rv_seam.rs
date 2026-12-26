#![allow(missing_docs, unused, clippy::all, clippy::pedantic)]
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Mat3, Point3, Tol, UnitVec3, Vec3};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use topo::{AtRestBody, BooleanResult};
fn tol() -> Tol {
    Tol::witness()
}
fn vol(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::resolution(1e-7))
        .map(|m| m.enclosure.volume)
        .unwrap_or(f64::NAN)
}
fn say(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Empty) => "empty".into(),
        Ok(BooleanResult::Body(b)) => format!("{:.8}f{}", vol(&b.body), b.body.faces().count()),
        Err(e) => format!("{:?}", e.kind()),
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let band = Band::linear(tol()).unwrap();
    let wall = topo::test_support::straight_barrel();

    {
        use geom_brep::curve_face::carrier_distance::{WallRead, chart_departure, probe_steps};
        let s = Surface::Nurbs(Arc::new(wall.clone()));
        for k in [0, 1, 2, 15] {
            let t = k as f64 * std::f64::consts::PI / 8.0;
            let (sn, cs) = t.sin_cos();
            let (o, e) = (Vec3::new(cs, sn, 0.0), Vec3::new(-sn, cs, 0.0));
            let p = Point3::new(cs, sn, 0.4);
            for d in [1.0, -1.0] {
                for tilt in [0.0, 1e-3, -0.05] {
                    let c = Curve3::line(p, UnitVec3::squared(e * d + o * tilt));
                    probe_steps().store(0, Relaxed);
                    let g = chart_departure(
                        WallRead::Kind,
                        &Span::new(&c, (0.0, 0.3)),
                        SpanEnd::Start,
                        &s,
                        o,
                        band,
                    );
                    println!(
                        "knot line {k:2} dir {d:+} tilt {tilt:+e}: {g:?} steps {}",
                        probe_steps().load(Relaxed)
                    );
                }
            }
        }
        // a chart closed at a creased seam: a ring in the plane z, corner of `turn` at (1,0)
        for turn in [0.2f64, 0.4, 0.6] {
            // cubic loop from (1,0) back to (1,0), tangents turned by +-turn/2 off +y
            let (sn, cs) = (0.5 * turn).sin_cos();
            // leaves along (-sn, cs), arrives along (sn, cs)  => outward corner to +x
            let ring = [
                (1.0, 0.0),
                (1.0 - sn, cs),
                (-1.5, 1.5),
                (-1.5, -1.5),
                (1.0 - sn, -cs),
                (1.0, 0.0),
            ];
            let ku =
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.33, 0.66, 1.0, 1.0, 1.0, 1.0], 3)
                    .unwrap();
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let ctl: Vec<_> = ring
                .iter()
                .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
                .collect();
            let s = Surface::Nurbs(Arc::new(
                NurbsSurface::new(ku, kv, ctl, vec![1.0; 12]).unwrap(),
            ));
            let (na, nb) = (Vec3::new(cs, sn, 0.0), Vec3::new(cs, -sn, 0.0));
            let p = Point3::new(1.0, 0.0, 0.5);
            for (name, n) in [("u=0 side", na), ("u=1 side", nb)] {
                for (what, dir) in [("+y", Vec3::unit_y()), ("-y", -Vec3::unit_y())] {
                    let c = Curve3::line(p, UnitVec3::squared(dir));
                    let g = chart_departure(
                        WallRead::Kind,
                        &Span::new(&c, (0.0, 0.2)),
                        SpanEnd::Start,
                        &s,
                        n,
                        band,
                    );
                    println!(
                        "crease {turn}: against the {name}, edge {what}: got {g:?}; its own tangent plane says {:+.2}",
                        dir.dot(n)
                    );
                }
            }
        }
    }
    let host = topo::finish(
        topo::Built::of(topo::test_support::barrel_solid(&wall, (0.2, 0.7), tol())),
        tol(),
    )
    .ok()
    .unwrap();
    println!("host {:.8}", vol(&host));
    for k in [0, 1, 15] {
        let t = k as f64 * std::f64::consts::PI / 8.0;
        let (sn, cs) = t.sin_cos();
        let (o, e) = (Vec3::new(cs, sn, 0.0), Vec3::new(-sn, cs, 0.0));
        for d in [1.0, -1.0] {
            for tilt in [0.0, 1e-4, -0.05] {
                for inward in [1.0, -1.0] {
                    for up in [0.0, 0.4] {
                        let x = (e * d + o * tilt).normalize();
                        let y0 = (o * inward + Vec3::unit_z() * up);
                        let y = (y0 - x * y0.dot(x)).normalize();
                        let place = Affine3 {
                            linear: Mat3::from_cols(x, y, x.cross(y)),
                            translation: Vec3::new(cs, sn, 0.4),
                        };
                        let b = sweep::test_support::prism_at(
                            sweep::test_support::corners(&[
                                (0.0, 0.0),
                                (0.3, 0.0),
                                (0.3, 0.2),
                                (0.0, 0.2),
                            ]),
                            0.0,
                            0.25,
                            tol(),
                        );
                        let b = topo::transform_rigid(
                            &b,
                            &geom_core::test_support::rigid(&place, tol()),
                        )
                        .unwrap();
                        let b = topo::finish(topo::Built::of(b), tol()).ok().unwrap();
                        let t0 = std::time::Instant::now();
                        let out = [
                            say(topo::union(&host, &b, tol())),
                            say(topo::intersect(&b, &host, tol())),
                            say(topo::subtract(&host, &b, tol())),
                        ]
                        .join(" ");
                        println!(
                            "k {k:2} d {d:+} tilt {tilt:+e} in {inward:+} up {up}: {out} [{:.1}s]",
                            t0.elapsed().as_secs_f64()
                        );
                    }
                }
            }
        }
    }
}
