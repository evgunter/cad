//! Review probe (v8): a half-space's height or lean as a box or a dual.
//! `v8_boxes <iv|dual> <seed> <n>`
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    dead_code
)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Decide, Dual, Interval, Point3, Real, TangentSlot, Tol, Vec3};
use std::collections::BTreeMap;
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, AtRestPolicy};
include!("v8_oracle.inc");

fn tol() -> Tol {
    Tol::witness()
}

fn egg<T: Decide + AtRestPolicy>((a, c): (f64, f64)) -> T::Finished {
    finished(
        "egg",
        spheroid_zone::<T>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()),
        tol(),
    )
}

/// The half-space whose plane passes `level + rise` up the axis and leans
/// `tilt + lean` about the horizontal at azimuth `az`.
fn half<T: Decide + AtRestPolicy>(
    (a, c): (f64, f64),
    az: f64,
    (tilt, lean): (f64, T),
    (level, rise): (f64, T),
) -> T::Finished {
    let far = 3.0 * a.max(c);
    let k = T::from_f64;
    let about = Vec3::new(k(az.cos()), T::zero(), k(az.sin()));
    let turn = Affine3::translation(Vec3::new(T::zero(), k(level) + rise, T::zero()))
        * Affine3::rotation_about_axis(Point3::origin(), about, k(tilt) + lean);
    let b = finished(
        "b",
        brick::<T>((-far, far), (0.0, far), (-far, far), tol()),
        tol(),
    );
    let rigid = geom_core::test_support::rigid(&turn, tol());
    finished("half", topo::transform_rigid(&b, &rigid).unwrap(), tol())
}

fn cap((a, c): (f64, f64), tilt: f64, level: f64) -> f64 {
    let (s, k) = tilt.sin_cos();
    let h = level * k / (a * s).hypot(c * k);
    PI * (2.0 - 3.0 * h + h.powi(3)) / 3.0 * a * a * c
}

fn main() {
    let fam = std::env::args().nth(1).unwrap();
    let seed: u64 = std::env::args().nth(2).unwrap().parse().unwrap();
    let n: u64 = std::env::args().nth(3).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut t: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut add = |k: String, eg: String| t.entry(k).or_insert((0, eg)).0 += 1;
    for i in seed..seed + n {
        let mut g = Rng(i.wrapping_mul(0x1234_5678_9ABC_DEF1));
        let r = [
            (1.0, 1.5),
            (1.5, 1.0),
            (1.0, 10.0),
            (10.0, 1.0),
            (0.01, 1.0),
            (1.0, 0.01),
            (1.0, 100.0),
            (100.0, 1.0),
        ][g.pick(8)];
        let r = std::env::args().nth(4).map_or(r, |x| {
            let (a, c) = x.split_once(',').unwrap();
            (a.parse().unwrap(), c.parse().unwrap())
        });
        let (az, tilt, level) = (g.r(0.0, TAU), g.r(0.05, 1.4), g.r(-0.6, 0.6) * r.1);
        let by_lean = g.u() < 0.5;
        let w = 10f64.powf(if by_lean {
            g.r(-13.0, -10.0)
        } else {
            g.r(-12.0, -2.0)
        }) * if by_lean { 1.0 } else { r.0.min(r.1) };
        let w = std::env::var("V8_W").map_or(w, |x| x.parse().unwrap());
        let at = format!(
            "#{i} {r:?} az {az} tilt {tilt} level {level} {} w {w:e}",
            if by_lean { "lean" } else { "rise" }
        );
        let solid = 4.0 / 3.0 * PI * r.0 * r.0 * r.1;
        if fam == "iv" {
            let box_ = Interval::from_bounds(-w, w);
            let zero = Interval::zero();
            let (l, h) = if by_lean { (box_, zero) } else { (zero, box_) };
            let made = std::panic::catch_unwind(|| {
                let e = egg::<Interval>(r);
                let b = half::<Interval>(r, az, (tilt, l), (level, h));
                let mut out = Vec::new();
                for op in 0..2 {
                    let m = if op == 0 {
                        topo::subtract(&e, &b, tol())
                    } else {
                        topo::intersect(&e, &b, tol())
                    };
                    let m = m.map_err(|e| format!("{e:?}").chars().take(90).collect::<String>())?;
                    let m = m.body().ok_or("empty")?;
                    let m =
                        topo::finish(topo::Built::of((*m.body).clone()), tol()).map_err(|e| {
                            format!("UNRESTED {e:?}")
                                .chars()
                                .take(300)
                                .collect::<String>()
                        })?;
                    let v = topo::mass_properties(
                        &m,
                        tol(),
                        topo::test_support::pinned_resolution(tol()),
                    )
                    .map_err(|e| format!("mass {e:?}").chars().take(200).collect::<String>())?
                    .enclosure;
                    out.push((
                        v.volume.lo() - v.volume_pad,
                        v.volume.hi() + v.volume_pad,
                        v.volume_pad,
                    ));
                }
                Ok::<_, String>(out)
            });
            match made {
                Err(p) => add(
                    "!!PANIC".into(),
                    format!("{at} {:?}", p.downcast_ref::<String>()),
                ),
                Ok(Err(e)) => add(
                    format!(
                        "refused 1e{} {}",
                        w.log10().floor(),
                        e.chars().take(60).collect::<String>()
                    ),
                    format!("{at} {e}"),
                ),
                Ok(Ok(v)) => {
                    let mut bad = false;
                    for k in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                        let c = if by_lean {
                            cap(r, tilt + k * w, level)
                        } else {
                            cap(r, tilt, level + k * w)
                        };
                        for (want, got) in [(solid - c, v[0]), (c, v[1])] {
                            let s = 1e-14 * solid;
                            if want < got.0 - s || want > got.1 + s {
                                bad = true
                            }
                        }
                    }
                    add(
                        if bad {
                            "!!MEMBER OUT".into()
                        } else {
                            format!("held 1e{}", w.log10().floor())
                        },
                        format!("{at} {v:?}"),
                    );
                }
            }
        } else {
            let points = |p: f64| {
                let (l, h) = if by_lean {
                    (p, 0.0)
                } else {
                    (0.0, p * r.0.min(r.1))
                };
                let e = egg::<f64>(r);
                let b = half::<f64>(r, az, (tilt, l), (level, h));
                let m = topo::subtract(&e, &b, tol()).map_err(|e| format!("{e:?}"))?;
                Ok::<_, String>({
                    let b = &m.body().unwrap().body;
                    b.vertices()
                        .map(|(k, _)| topo::readback::vertex_point(b, k).unwrap())
                        .collect::<Vec<_>>()
                })
            };
            let run = std::panic::catch_unwind(|| {
                let d = 1e-5;
                let (up, dn) = (points(d)?, points(-d)?);
                let v = Dual::<f64>::variable(0.0);
                let zero = Dual::<f64>::zero();
                let (l, h) = if by_lean {
                    (v, zero)
                } else {
                    (zero, v * Dual::from_f64(r.0.min(r.1)))
                };
                let e = egg::<Dual<f64>>(r);
                let b = half::<Dual<f64>>(r, az, (tilt, l), (level, h));
                let m = topo::subtract(&e, &b, tol()).map_err(|e| format!("dual {e:?}"))?;
                let m = m.body().unwrap();
                let mut worst = 0.0_f64;
                for ((k, _), (u, w)) in m.body.vertices().zip(up.iter().zip(&dn)) {
                    let q = topo::readback::vertex_point(&m.body, k).unwrap();
                    let s = |x: Dual<f64>| x.slot(TangentSlot(0)).unwrap_or(f64::NAN);
                    let got = Vec3::new(s(q.x), s(q.y), s(q.z));
                    let want = (*u - *w) / (2.0 * d);
                    let off = (got - want).norm();
                    worst = if off.is_nan() {
                        f64::INFINITY
                    } else {
                        worst.max(off / (1.0 + want.norm()))
                    };
                }
                Ok::<_, String>((worst, up.len()))
            });
            match run {
                Err(p) => add(
                    "!!PANIC".into(),
                    format!("{at} {:?}", p.downcast_ref::<String>()),
                ),
                Ok(Err(e)) => add(
                    format!("refused {}", e.chars().take(80).collect::<String>()),
                    at,
                ),
                Ok(Ok((x, k))) => add(
                    if x > 1e-5 {
                        "!!TANGENT OFF".into()
                    } else {
                        format!("tangent held, {k} vertices")
                    },
                    format!("{at} worst {x:e}"),
                ),
            }
        }
    }
    println!("== {fam}");
    for (k, (n, eg)) in &t {
        println!("{n:6} {k}\n         e.g. {eg}");
    }
}
