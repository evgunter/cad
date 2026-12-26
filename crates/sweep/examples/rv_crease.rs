#![allow(missing_docs, unused, clippy::all, clippy::pedantic)]
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Mat3, Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};
fn tol() -> Tol {
    Tol::witness()
}
fn vol(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::resolution(1e-7))
        .map(|m| m.enclosure.volume)
        .unwrap_or(f64::NAN)
}
fn say(r: Result<BooleanResult<f64>, topo::BooleanError>) -> (String, Option<f64>) {
    match r {
        Ok(BooleanResult::Empty) => ("empty".into(), Some(0.0)),
        Ok(BooleanResult::Body(b)) => {
            let v = vol(&b.body);
            (format!("{v:.8}f{}", b.body.faces().count()), Some(v))
        }
        Err(e) => (format!("{:?}", e.kind()), None),
    }
}
/// A teardrop: 16 spans of a closed quadratic, its corner at (1, 0), whose two sides stand `turn` apart.
fn teardrop(turn: f64) -> (NurbsSurface<f64>, Vec<(f64, f64)>) {
    let half = std::f64::consts::PI / 16.0;
    let mut ring = vec![(1.0, 0.0)];
    let squash = |x: f64, y: f64| (x, y);
    for k in 0..16 {
        let (y, x) = (f64::from(2 * k + 1) * half).sin_cos();
        ring.push(squash(x / half.cos(), y / half.cos()));
    }
    ring.push((1.0, 0.0));
    let s = (0.5 * turn).tan();
    ring[1] = (1.0 - s * ring[1].1, ring[1].1);
    ring[16] = (1.0 - s * -ring[16].1, ring[16].1);
    let mut knots = vec![0.0; 2];
    knots.extend((0..=16).map(|k| f64::from(k) / 16.0));
    knots.extend([1.0; 2]);
    let w = NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| [0.0, 0.5, 1.0].map(|z| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 54],
    )
    .unwrap();
    let poly = (0..4000)
        .map(|i| {
            let p = w.eval(f64::from(i) / 4000.0, 0.0);
            (p.x, p.y)
        })
        .collect();
    (w, poly)
}
fn inside(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for turn in [0.2, 0.5] {
        let (wall, poly) = teardrop(turn);
        let area: f64 = 0.5
            * (0..poly.len())
                .map(|i| {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    a.0 * b.1 - a.1 * b.0
                })
                .sum::<f64>();
        let host = match std::panic::catch_unwind(|| {
            topo::finish(
                topo::Built::of(topo::test_support::barrel_solid(&wall, (0.0, 0.5), tol())),
                tol(),
            )
        }) {
            Ok(Ok(h)) => h,
            Ok(Err(e)) => {
                println!("host not finished {e:?}");
                continue;
            }
            Err(_) => {
                println!("host panics");
                continue;
            }
        };
        let own = vol(&host);
        println!(
            "turn {turn}: host {own:.8} polygon {area:.8} faces {}",
            host.faces().count()
        );
        for z0 in [0.4, 0.0] {
            for d in [1.0, -1.0] {
                for lean in [0.0, 0.5, 0.05, -0.05] {
                    for spin in [0.3f64, 0.9, 1.8, 2.7, 3.6, 4.5, 5.4] {
                        let x = Vec3::new(lean * turn, d, 0.02).normalize();
                        let (s, c) = spin.sin_cos();
                        let y0 = Vec3::new(c, 0.0, s);
                        let y = (y0 - x * y0.dot(x)).normalize();
                        let place = Affine3 {
                            linear: Mat3::from_cols(x, y, x.cross(y)),
                            translation: Vec3::new(1.0, 0.0, z0),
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
                        let theirs = vol(&b);
                        const M: i32 = 40;
                        let mut both = 0.0;
                        for i in 0..M {
                            for j in 0..M {
                                for k in 0..M {
                                    let f = |i: i32, l: f64| l * (i as f64 + 0.5) / M as f64;
                                    let p = place.transform_point(Point3::new(
                                        f(i, 0.3),
                                        f(j, 0.2),
                                        f(k, 0.25),
                                    ));
                                    if p.z >= 0.0 && p.z <= 1.0 && inside(&poly, p.x, p.y) {
                                        both += 1.0;
                                    }
                                }
                            }
                        }
                        both *= 0.015 / (M as f64).powi(3);
                        let r = [
                            say(topo::union(&host, &b, tol())),
                            say(topo::union(&b, &host, tol())),
                            say(topo::intersect(&host, &b, tol())),
                            say(topo::intersect(&b, &host, tol())),
                            say(topo::subtract(&host, &b, tol())),
                            say(topo::subtract(&b, &host, tol())),
                        ];
                        let want = [
                            own + theirs - both,
                            own + theirs - both,
                            both,
                            both,
                            own - both,
                            theirs - both,
                        ];
                        let bad = r
                            .iter()
                            .zip(want)
                            .any(|((_, g), w)| g.is_some_and(|g| (g - w).abs() > 4e-4));
                        println!(
                            "{}z {z0} d {d:+} lean {lean} spin {spin}: want& {both:.5} | {}",
                            if bad { "WRONG " } else { "" },
                            r.iter().map(|r| r.0.clone()).collect::<Vec<_>>().join(" ")
                        );
                    }
                }
            }
        }
    }
}
