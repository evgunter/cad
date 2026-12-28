//! Review of PR 11968: a disc extruded at a slight lean, or tilted, and cut
//! by a box, each volume against a closed form of the slices.
//! `review_11968_cuts <seed> <count>`, or `named` for the PR's turned poses.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Extrusion, extrude};
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
/// The unit disc's area with `x ≤ s`, `y ≤ t`.
fn quarter(s: f64, t: f64) -> f64 {
    let (s, t) = (s.clamp(-1.0, 1.0), t.clamp(-1.0, 1.0));
    // ∫_{-1}^{s} (clamp(t, ±√(1−x²)) + √(1−x²)) dx
    let g = |x: f64| 0.5 * (x * (1.0 - x * x).max(0.0).sqrt() + x.asin());
    let w = (1.0 - t * t).max(0.0).sqrt();
    let part = |lo: f64, hi: f64, mid: bool| {
        if hi <= lo {
            return 0.0;
        }
        if mid {
            t * (hi - lo) + g(hi) - g(lo)
        } else if t > 0.0 {
            2.0 * (g(hi) - g(lo))
        } else {
            0.0
        }
    };
    part(-1.0, s.min(-w), false) + part(-w, s.min(w), true) + part(w, s, false)
}
fn slice((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> f64 {
    quarter(x1, y1) - quarter(x0, y1) - quarter(x1, y0) + quarter(x0, y0)
}
/// What the leaned disc and the box share.
fn shared(slope: (f64, f64), b: [(f64, f64); 3]) -> f64 {
    let n = 4000;
    let (z0, z1) = b[2];
    let h = (z1 - z0) / f64::from(n);
    let q = 0.6f64.sqrt();
    (0..n)
        .flat_map(|i| {
            [(-q, 5.0 / 18.0), (0.0, 8.0 / 18.0), (q, 5.0 / 18.0)]
                .map(|(p, w)| (z0 + h * (f64::from(i) + 0.5 + 0.5 * p), w * h))
        })
        .map(|(z, w)| {
            let (dx, dy) = (slope.0 * z, slope.1 * z);
            w * slice((b[0].0 - dx, b[0].1 - dx), (b[1].0 - dy, b[1].1 - dy))
        })
        .sum()
}
type Tally = BTreeMap<String, (usize, String)>;
fn one(
    slope: (f64, f64),
    b: [(f64, f64); 3],
    m: RigidMotion<f64>,
    what: &str,
    tally: &mut Tally,
    worst: &mut f64,
    loud: bool,
) {
    let tol = Tol::witness();
    let disc = || {
        bulge_loop(vec![
            (Point2::new(1.0, 0.0), 1.0),
            (Point2::new(-1.0, 0.0), 1.0),
        ])
    };
    let fin = |b| topo::test_support::finished("t", b, tol);
    let bx = fin(topo::transform_rigid(
        &fin(sweep::test_support::brick::<f64>(b[0], b[1], b[2], tol)),
        &m,
    )
    .unwrap());
    let p = Profile::new(SketchPlane::from_frame(m), vec![disc()])
        .validate(tol)
        .unwrap();
    let post = topo::test_support::finished(
        "post",
        extrude(
            &p,
            Extrusion::Vector(m.transform_vec(Vec3::new(2.0 * slope.0, 2.0 * slope.1, 2.0))),
            tol,
        )
        .unwrap()
        .body,
        tol,
    );
    let (whole, block, meet) = (
        2.0 * core::f64::consts::PI,
        b.iter().map(|(l, h)| h - l).product::<f64>(),
        shared(slope, b),
    );
    let size = slope.0.hypot(slope.1).log10().floor();
    for (op, want) in [whole + block - meet, meet, whole - meet, block - meet]
        .into_iter()
        .enumerate()
    {
        let got = catch_unwind(AssertUnwindSafe(|| match op {
            0 => topo::union(&post, &bx, tol),
            1 => topo::intersect(&post, &bx, tol),
            2 => topo::subtract(&post, &bx, tol),
            _ => topo::subtract(&bx, &post, tol),
        }));
        let key = match got {
            Err(_) => "PANIC".to_string(),
            Ok(Err(e)) => {
                if loud {
                    println!("{what} op {op}: {e}");
                }
                format!(
                    "refuses {}",
                    format!("{e:?}").chars().take(230).collect::<String>()
                )
            }
            Ok(Ok(topo::BooleanResult::Empty)) => format!("empty, right {}", want.abs() < 1e-9),
            Ok(Ok(topo::BooleanResult::Body(b))) => match topo::mass_properties(
                &b.body,
                tol,
                topo::test_support::pinned_resolution(tol),
            ) {
                Err(e) => format!("NO MASS {e:?}").chars().take(120).collect(),
                Ok(v) => {
                    let off = (v.enclosure.volume - want).abs();
                    *worst = worst.max(off);
                    if loud {
                        println!(
                            "{what} op {op}: {:.15} for {want:.15}, off {off:.1e}",
                            v.enclosure.volume
                        );
                    }
                    if off > 2e-11 {
                        "WRONG VOLUME".into()
                    } else {
                        "right".into()
                    }
                }
            },
        };
        let e = tally
            .entry(format!("1e{size} {key}"))
            .or_insert((0, format!("{what} op {op}")));
        e.0 += 1;
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|_| {}));
    let (mut tally, mut worst) = (Tally::new(), 0.0);
    println!("eps {:e}", Tol::witness().eps());
    if a[1] == "named" {
        let m = RigidMotion::rotation_then_translation(
            UnitVec3::along(Vec3::new(0.3, -0.7, 0.5)),
            1.1,
            Vec3::new(0.2, 0.3, 0.1),
        )
        .unwrap();
        for s in [1e-3, 2e-3, 3e-3, 4e-3] {
            let slope = (s * 0.4f64.cos(), s * 0.4f64.sin());
            one(
                slope,
                [(-0.3, 1.0), (-0.4, 0.7), (0.6, 1.5)],
                m,
                &format!("slope {s}"),
                &mut tally,
                &mut worst,
                true,
            );
        }
    } else {
        let mut r = Rng(a[1]
            .parse::<u64>()
            .unwrap()
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            | 1);
        for i in 0..a[2].parse::<usize>().unwrap() {
            let s = 10f64.powf(r.r(-5.0, -1.0));
            let az = [0.0, 1.5707963267948966, r.r(0.0, 6.28)][(r.u() * 3.0) as usize];
            let (cx, cy, z) = (r.r(-0.7, 0.7), r.r(-0.7, 0.7), r.r(0.2, 0.8));
            let b = [(cx, cx + 1.3), (cy, cy + 1.1), (z, z + r.r(0.2, 1.0))];
            let m = if r.u() < 0.3 {
                RigidMotion::identity()
            } else {
                RigidMotion::rotation_then_translation(
                    UnitVec3::along(Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(0.1, 1.0))),
                    r.r(-3.0, 3.0),
                    Vec3::new(r.r(-2.0, 2.0), r.r(-2.0, 2.0), r.r(-2.0, 2.0)),
                )
                .unwrap()
            };
            one(
                (s * az.cos(), s * az.sin()),
                b,
                m,
                &format!("#{i} slope {s:e} az {az} box {b:?}"),
                &mut tally,
                &mut worst,
                false,
            );
        }
    }
    println!("worst volume miss of a built body {worst:e}");
    for (k, (n, w)) in tally {
        println!("{n:5} {k}\n        {w}");
    }
}
