//! Review probe: outcomes of pair operations on sphere and spindle bodies,
//! one line each, to diff between two trees.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom_core::{Band, Point2, RigidMotion, Tol, UnitVec3, Vec3};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use topo::Body;
type R = test_utils::fuzz::Rng;
fn tol() -> Tol {
    Tol::witness()
}
fn rot(axis: Vec3<f64>, a: f64) -> RigidMotion<f64> {
    RigidMotion::rotation(
        UnitVec3::new(
            axis * (1.0 / axis.norm()),
            "probe",
            Band::linear(tol()).unwrap(),
        )
        .unwrap(),
        a,
    )
    .unwrap()
}
fn rev(p: Vec<((f64, f64), f64)>, t: Option<f64>) -> Option<Body<f64>> {
    let v = p
        .into_iter()
        .map(|((x, y), b)| (Point2::new(x, y), b))
        .collect();
    catch_unwind(AssertUnwindSafe(|| {
        sweep::test_support::try_revolved_about_y_at(
            v,
            t.map_or(Revolution::Full, Revolution::Partial),
            tol(),
        )
        .ok()
    }))
    .ok()
    .flatten()
}
static SG: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
type M = Box<dyn Fn(geom_core::Point3<f64>) -> bool>;
fn member(p: &[((f64, f64), f64)], turn: Option<f64>) -> M {
    let sg = *SG.get_or_init(sg);
    let mut poly: Vec<(f64, f64)> = vec![];
    for i in 0..p.len() {
        let ((a, b), q) = (p[i], p[(i + 1) % p.len()].0);
        let n: usize = if b == 0.0 { 1 } else { 400 };
        for k in 0..n {
            if b == 0.0 {
                poly.push(a);
                continue;
            }
            let (dx, dy) = (q.0 - a.0, q.1 - a.1);
            let c = (
                (a.0 + q.0) / 2.0 - dy * (1.0 - b * b) / (4.0 * b),
                (a.1 + q.1) / 2.0 + dx * (1.0 - b * b) / (4.0 * b),
            );
            let th = (a.1 - c.1).atan2(a.0 - c.0) + 4.0 * b.atan() * k as f64 / n as f64;
            let r = (a.0 - c.0).hypot(a.1 - c.1);
            poly.push((c.0 + r * th.cos(), c.1 + r * th.sin()));
        }
    }
    Box::new(move |p| {
        if let Some(t) = turn {
            if (sg * p.z).atan2(p.x).rem_euclid(TAU) > t {
                return false;
            }
        }
        let (x, y) = (p.x.hypot(p.z), p.y);
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
        odd
    })
}
fn shape(rng: &mut R) -> Option<(Body<f64>, String, M)> {
    let turn = if rng.below(2) == 0 {
        Some(rng.range(0.3, 6.0))
    } else {
        None
    };
    let near = |rng: &mut R| FRAC_PI_2 - rng.log_uniform(1e-3, 0.5);
    let (p, n): (Vec<((f64, f64), f64)>, &str) = match rng.below(6) {
        0 => (vec![((0.0, -1.0), 1.0), ((0.0, 1.0), 0.0)], "ball"),
        1 => {
            let lo = rng.range(-1.2, 1.0);
            (
                vec![
                    ((0.0, lo.sin()), 0.0),
                    ((lo.cos(), lo.sin()), ((FRAC_PI_2 - lo) / 4.0).tan()),
                    ((0.0, 1.0), 0.0),
                ],
                "cap",
            )
        }
        2 => {
            let (lo, hi) = (rng.range(-1.2, 0.0), near(rng));
            (
                vec![
                    ((0.0, lo.sin()), 0.0),
                    ((lo.cos(), lo.sin()), ((hi - lo) / 4.0).tan()),
                    ((hi.cos(), hi.sin()), 0.0),
                    ((0.0, hi.sin()), 0.0),
                ],
                "zone",
            )
        }
        3 => (
            vec![((0.0, -1.0), rng.range(0.2, 0.9)), ((0.0, 1.0), 0.0)],
            "lemon",
        ),
        4 => (
            vec![((0.0, -1.0), rng.range(1.1, 1.8)), ((0.0, 1.0), 0.0)],
            "apple",
        ),
        _ => (
            vec![
                ((0.0, -1.0), 0.0),
                ((1.2, -1.0), 0.0),
                ((1.2, 1.0), 0.0),
                (
                    (0.8, 1.0),
                    -[(std::f64::consts::PI / 8.0).tan(), 0.25, 0.7][rng.below(3)],
                ),
                ((0.0, 0.2), 0.0),
            ],
            "dish",
        ),
    };
    {
        let m = member(&p, turn);
        Some((rev(p, turn)?, format!("{n} {turn:.3?}"), m))
    }
}
fn sg() -> f64 {
    let w = rev(
        vec![
            ((0.5, 0.0), 0.0),
            ((1.0, 0.0), 0.0),
            ((1.0, 1.0), 0.0),
            ((0.5, 1.0), 0.0),
        ],
        Some(1.0),
    )
    .unwrap();
    if w.vertices()
        .any(|(_, v)| w.get_point(v.point).unwrap().z > 0.1)
    {
        1.0
    } else {
        -1.0
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, n): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    for case in from..from + n {
        let mut rng = R::from_seed(case.wrapping_mul(7_919) + 3);
        let Some((x, nx, ma)) = shape(&mut rng) else {
            continue;
        };
        let y = if rng.below(3) == 0 {
            Some((
                sweep::test_support::brick::<f64>((-0.4, 0.5), (-0.3, 0.7), (-0.6, 0.2), tol()),
                "brick".to_string(),
                Box::new(|p: geom_core::Point3<f64>| {
                    p.x > -0.4 && p.x < 0.5 && p.y > -0.3 && p.y < 0.7 && p.z > -0.6 && p.z < 0.2
                }) as M,
            ))
        } else {
            shape(&mut rng)
        };
        let Some((y, ny, mb)) = y else { continue };
        let ax = Vec3::new(rng.range(-1., 1.), rng.range(-1., 1.), 0.2);
        let coax = rng.below(3) == 0;
        let r = if coax {
            rot(Vec3::unit_y(), rng.range(0.0, TAU))
        } else {
            rot(ax, rng.range(0.0, TAU))
        };
        let d = Vec3::new(
            rng.range(-1., 1.),
            rng.range(-1., 1.),
            rng.range(-1., 1.) + 0.01,
        );
        let d = d * (1.0 / d.norm());
        // along d, bisect to the touch of sampled supports? take fixed offsets instead
        let off = match rng.below(4) {
            0 => 0.0,
            1 => rng.range(0.0, 1.0),
            2 => 2.0 + rng.log_uniform(1e-10, 1e-2) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
            _ => rng.range(1.0, 2.2),
        };
        let d = if coax {
            Vec3::unit_y() * d.y.signum()
        } else {
            d
        };
        let y = topo::transform_rigid(
            &y,
            &RigidMotion::translation(d * off)
                .unwrap()
                .compose(r)
                .unwrap(),
        )
        .unwrap();
        let mut both = 0;
        let mut inb = 0;
        let inv = RigidMotion::translation(d * off)
            .unwrap()
            .compose(r)
            .unwrap()
            .inverse()
            .unwrap();
        for _ in 0..6000 {
            let p = geom_core::Point3::new(
                rng.range(-2.0, 2.0),
                rng.range(-1.3, 1.3),
                rng.range(-2.0, 2.0),
            );
            if ma(p) {
                inb += 1;
                if mb(inv.transform_point(p)) {
                    both += 1;
                }
            }
        }
        for op in 0..3 {
            let out = catch_unwind(AssertUnwindSafe(|| {
                let a = topo::finish(topo::Built::of(x.clone()), tol())
                    .map_err(|e| format!("A {e:?}"))?;
                let b = topo::finish(topo::Built::of(y.clone()), tol())
                    .map_err(|e| format!("B {e:?}"))?;
                let r = match op {
                    0 => topo::union(&a, &b, tol()),
                    1 => topo::subtract(&a, &b, tol()),
                    _ => topo::intersect(&a, &b, tol()),
                }
                .map_err(|e| format!("{e:?}"))?;
                Ok::<_, String>(r.body().map_or("empty".into(), |b| {
                    let b = &b.body;
                    format!(
                        "faces {} edges {} verts {}",
                        b.faces().count(),
                        b.edges().count(),
                        b.vertices().count()
                    )
                }))
            }));
            let s = match out {
                Ok(Ok(s)) => format!("ok {s}"),
                Ok(Err(e)) => format!("ref {}", e.chars().take(400).collect::<String>()),
                Err(_) => "PANIC".into(),
            };
            println!(
                "{case} op{op} {nx} | {ny} off 2{:+.6e} d ({:.4},{:.4},{:.4}) coax {coax} both {both}/{inb}: {s}",
                off - 2.0,
                d.x,
                d.y,
                d.z
            );
        }
    }
}
