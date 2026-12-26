//! Prisms whose edge starts in band of a brick's face, beside its side.
use crate::test_support_fixtures as fx;
use geom_core::{Band, Tol, Vec3};
fn clip(p: &[(f64, f64)], x: (f64, f64), y: (f64, f64)) -> f64 {
    let mut p = p.to_vec();
    let cuts: [&dyn Fn((f64, f64)) -> f64; 4] =
        [&|q| q.0 - x.0, &|q| x.1 - q.0, &|q| q.1 - y.0, &|q| {
            y.1 - q.1
        }];
    for by in cuts {
        let mut kept = vec![];
        for k in 0..p.len() {
            let (q, r) = (p[k], p[(k + 1) % p.len()]);
            let (a, b) = (by(q), by(r));
            if a >= 0.0 {
                kept.push(q);
            }
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                let s = a / (a - b);
                kept.push((q.0 + s * (r.0 - q.0), q.1 + s * (r.1 - q.1)));
            }
        }
        p = kept;
    }
    area(&p)
}
fn area(p: &[(f64, f64)]) -> f64 {
    (0..p.len())
        .map(|k| {
            let (q, r) = (p[k], p[(k + 1) % p.len()]);
            q.0 * r.1 - q.1 * r.0
        })
        .sum::<f64>()
        .abs()
        / 2.0
}
#[test]
fn prisms() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let mut poses = vec![];
    for sine in [1e-1, 1e-2, 1e-3] {
        for frac in [0.3, 0.5, 0.8, 1.2, 1.5] {
            for over in [0.5, 0.25, 0.9] {
                for down in [false, true] {
                    for below in [false, true] {
                        for left in [false, true] {
                            poses.push((sine, frac, over, down, below, left));
                        }
                    }
                }
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some(&(sine, frac, over, down, below, left)) =
                    poses.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let run = over * zero / sine;
                    let e = Vec3::new(1.0, if down { -sine } else { sine }, 0.0).normalize();
                    let at = |a: f64, o: f64| (e.x * a - e.y * o, e.y * a + e.x * o);
                    let third = if below { -0.2 } else { 0.2 };
                    let mut c = vec![at(-run, 0.0), at(0.27, 0.0), at(0.0, third)];
                    if below {
                        c.swap(1, 2);
                    }
                    let x = if left {
                        (-1.0, -frac * run)
                    } else {
                        (-frac * run, 1.0)
                    };
                    let vb = (x.1 - x.0) * 2.0;
                    let (va, both) = (area(&c) * 0.6, clip(&c, x, (0.0, 1.0)) * 0.6);
                    let f = |b| crate::finish(crate::Built::of(b), tol).unwrap();
                    let a = f(fx::prism_z::<f64>(&c, -0.3, 0.3, tol).body);
                    let b = f(fx::brick::<f64>(x, (0.0, 1.0), (-1.0, 1.0), tol));
                    for (op, owed) in [
                        ("A+B", va + vb - both),
                        ("A-B", va - both),
                        ("B-A", vb - both),
                        ("A.B", both),
                    ] {
                        let got =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                                "A+B" => crate::union(&a, &b, tol),
                                "A-B" => crate::subtract(&a, &b, tol),
                                "B-A" => crate::subtract(&b, &a, tol),
                                _ => crate::intersect(&a, &b, tol),
                            }));
                        let said = match got {
                            Err(_) => "PANIC".to_owned(),
                            Ok(Ok(got)) => {
                                let v = got.body().map_or(0.0, |g| {
                                    crate::mass_properties(
                                        &g.body,
                                        tol,
                                        crate::test_support::resolution(1e-6),
                                    )
                                    .ok()
                                    .and_then(|m| m.met().ok().map(|m| m.volume))
                                    .unwrap_or(f64::NAN)
                                });
                                if (v - owed).abs() < 4.0 * zero + 1e-12 {
                                    "right".into()
                                } else {
                                    format!("WRONG {v}, owed {owed}")
                                }
                            }
                            Ok(Err(e)) => format!(
                                "refused {}",
                                format!("{e:?}").chars().take(400).collect::<String>()
                            ),
                        };
                        println!(
                            "BAT s{sine} f{frac} o{over} down{} below{} left{} {op}: {said}",
                            down as u8, below as u8, left as u8
                        );
                    }
                }
            });
        }
    });
}
