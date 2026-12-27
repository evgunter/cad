//! Review probe (v8): a conic against a spheroid (`curve_face::cross`) and a
//! conic's image (`PcurveCache::certify`), against an oracle that reads the
//! distance from the ellipse by bisection. `v8_conic <on|near|env> <seed> <n> [a,c]`
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    dead_code
)]
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::curve_face::{MeetingKind, Pose, cross};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Point3, Size, Tol, Vec3};
use std::collections::BTreeMap;
include!("../../sweep/examples/v8_oracle.inc");

/// Signed distance of a point from the spheroid, negative inside, by the
/// foot on the meridian ellipse (bisection in the multiplier).
fn dist((a, c): (f64, f64), f: &Frame<f64>, p: Point3<f64>) -> f64 {
    let d = p - f.origin();
    let z = d.dot(f.axis()).abs();
    let rho = d.dot(f.u_ref()).hypot(d.dot(f.v_ref()));
    let (e0, e1, y0, y1) = if a >= c {
        (a, c, rho, z)
    } else {
        (c, a, z, rho)
    };
    let inside = (y0 / e0).powi(2) + (y1 / e1).powi(2) < 1.0;
    let (x0, x1) = if y1 > 0.0 {
        if y0 > 0.0 {
            let (z0, z1) = (y0 / e0, y1 / e1);
            let r0 = (e0 / e1).powi(2);
            let g = |s: f64| (r0 * z0 / (s + r0)).powi(2) + (z1 / (s + 1.0)).powi(2) - 1.0;
            let (mut lo, mut hi) = (
                z1 - 1.0,
                if g(0.0) < 0.0 {
                    0.0
                } else {
                    (r0 * z0).hypot(z1) - 1.0
                },
            );
            for _ in 0..200 {
                let m = 0.5 * (lo + hi);
                if m == lo || m == hi {
                    break;
                }
                if g(m) > 0.0 { lo = m } else { hi = m }
            }
            let s = 0.5 * (lo + hi);
            (r0 * y0 / (s + r0), y1 / (s + 1.0))
        } else {
            (0.0, e1)
        }
    } else {
        let n = e0 * y0;
        let q = e0 * e0 - e1 * e1;
        if n < q {
            let u = n / q;
            (e0 * u, e1 * (1.0 - u * u).max(0.0).sqrt())
        } else {
            (e0, 0.0)
        }
    };
    let l = (x0 - y0).hypot(x1 - y1);
    if inside { -l } else { l }
}

fn radii(g: &mut Rng) -> (f64, f64) {
    if let Some(s) = std::env::args().nth(4) {
        let v: Vec<f64> = s.split(',').map(|x| x.parse().unwrap()).collect();
        return (v[0], v[1]);
    }
    let fixed = [
        (1.0, 100.0),
        (100.0, 1.0),
        (0.01, 1.0),
        (1.0, 0.01),
        (1.0, 1.5),
        (1.5, 1.0),
        (1.0, 10.0),
        (10.0, 1.0),
    ];
    if g.u() < 0.6 {
        fixed[g.pick(8)]
    } else {
        let l = |g: &mut Rng| 10f64.powf(g.r(-1.0, 1.0));
        (l(g), l(g))
    }
}

fn frame(g: &mut Rng) -> Frame<f64> {
    let o = if g.u() < 0.5 {
        Point3::origin()
    } else {
        Point3::origin() + g.dir() * g.r(0.0, 10.0)
    };
    let k = if g.u() < 0.3 { Vec3::unit_z() } else { g.dir() };
    let (u, _) = basis(k);
    Frame::new(o, k, u)
}

/// Centre and conjugate semi-diameters of the section by the sphere-plane
/// `n·x = h`, on the body.
fn section(
    (a, c): (f64, f64),
    f: &Frame<f64>,
    n: Vec3<f64>,
    h: f64,
) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let (u, v) = basis(n);
    let r = (1.0 - h * h).sqrt();
    let m = |w: Vec3<f64>| (f.u_ref() * w.x + f.v_ref() * w.y) * a + f.axis() * (w.z * c);
    let (p, q) = (m(u * r), m(v * r));
    // to principal axes
    let t = 0.5 * (2.0 * p.dot(q)).atan2(p.dot(p) - q.dot(q));
    let (s, k) = t.sin_cos();
    (f.origin() + m(n * h), p * k + q * s, q * k - p * s)
}

fn conic(c: Point3<f64>, p: Vec3<f64>, q: Vec3<f64>) -> Option<Curve3<f64>> {
    let n = p.cross(q).normalize();
    let (a, b) = (p.norm(), q.norm());
    let (a, b, u) = if a >= b { (a, b, p) } else { (b, a, q) };
    let n = if a >= b { n } else { n };
    if (a - b).abs() < 1e-15 * a {
        return Some(Curve3::circle(c, n, Size::fixture(a), u.normalize()));
    }
    Curve3::ellipse(c, n, Size::fixture(a), Size::fixture(b), u.normalize()).ok()
}

fn spread(
    r: (f64, f64),
    f: &Frame<f64>,
    k: &Curve3<f64>,
    (t0, t1): (f64, f64),
    n: u32,
) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / f64::from(n);
            (t, dist(r, f, k.eval(t)))
        })
        .collect()
}

struct T {
    n: BTreeMap<String, (usize, String)>,
}
impl T {
    fn add(&mut self, k: &str, eg: impl FnOnce() -> String) {
        let e = self.n.entry(k.into()).or_insert_with(|| (0, eg()));
        e.0 += 1;
    }
}

fn judge(
    t: &mut T,
    tag: &str,
    r: (f64, f64),
    f: &Frame<f64>,
    k: &Curve3<f64>,
    span: (f64, f64),
    band: Band,
    at: &str,
) {
    let s = Surface::Spheroid {
        frame: *f,
        radii: SpheroidRadii::fixture(r.0, r.1, Tol::witness()),
    };
    let (z, kz) = (band.zero(), band.escalate());
    let ds = spread(r, f, k, span, 2000);
    let hi = ds.iter().map(|d| d.1).fold(f64::NEG_INFINITY, f64::max);
    let lo = ds.iter().map(|d| d.1).fold(f64::INFINITY, f64::min);
    let far = hi.abs().max(lo.abs());
    let near = if lo <= 0.0 && hi >= 0.0 {
        0.0
    } else {
        lo.abs().min(hi.abs())
    };
    let round = 1e-13 * (1.0 + r.0.max(r.1));
    let show = || format!("{at}: lo {lo:e} hi {hi:e} span {span:?}");
    let sp = Span::new(k, span);
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cross(&sp, &s, band)));
    let Ok(got) = got else {
        t.add(&format!("{tag} !!PANIC"), show);
        return;
    };
    match got {
        Err(e) => {
            let class = if far <= 0.1 * z {
                "refused, ON within ε/10"
            } else if near > 1.2 * kz * r.0.max(r.1) / r.0.min(r.1) {
                "refused, clear by over Kε·ratio"
            } else if near > 1.2 * kz {
                "refused, clear"
            } else {
                "refused"
            };
            t.add(&format!("{tag} {class}"), || {
                format!(
                    "{} {}",
                    show(),
                    format!("{e:?}").chars().take(200).collect::<String>()
                )
            });
        }
        Ok(x) => match x.pose {
            Pose::Lies(_) => {
                let bad = far > z + round;
                let bad2 = far > kz + round;
                t.add(
                    &format!(
                        "{tag} lies{}",
                        if bad2 {
                            " !!FAR past Kε"
                        } else if bad {
                            " !!past ε"
                        } else {
                            ""
                        }
                    ),
                    show,
                );
            }
            Pose::Tangent(_) => {
                let bad = near > z + round || (lo < -kz && hi > kz);
                t.add(
                    &format!("{tag} touch{}", if bad { " !!BAD" } else { "" }),
                    show,
                );
            }
            Pose::Apart => {
                let bad = near <= z - round;
                t.add(
                    &format!("{tag} apart{}", if bad { " !!BAD" } else { "" }),
                    show,
                );
            }
            _ => {
                // crossings: sign changes that are definite on both sides
                let mut want = Vec::new();
                let mut last: Option<(f64, f64)> = None;
                for &(tt, d) in &ds {
                    if d.abs() > kz {
                        if let Some((lt, ld)) = last {
                            if (ld > 0.0) != (d > 0.0) {
                                want.push((lt, tt));
                            }
                        }
                        last = Some((tt, d));
                    }
                }
                let ms: Vec<(f64, bool)> = x
                    .meetings
                    .iter()
                    .map(|m| (m.place.value(), matches!(m.kind, MeetingKind::Cross)))
                    .collect();
                let missed = want.iter().any(|&(a, b)| {
                    !ms.iter().any(|m| {
                        [-TAU, 0.0, TAU]
                            .iter()
                            .any(|w| m.0 + w >= a - 1e-9 && m.0 + w <= b + 1e-9)
                    })
                });
                let off = ms
                    .iter()
                    .map(|m| dist(r, f, k.eval(m.0)).abs())
                    .fold(0.0, f64::max);
                // an end in the zero owes a meeting
                let ends = [ds[0], ds[2000]];
                let endless = ends.iter().any(|e| {
                    e.1.abs() < 0.9 * z
                        && !ms
                            .iter()
                            .any(|m| k.eval(m.0).distance(k.eval(e.0)) < 1e-3 * r.0.min(r.1))
                });
                let extra = ms.len() > want.len() && near > kz;
                let mut tagx = String::new();
                if missed {
                    tagx += " !!MISSED"
                }
                if off > z + round {
                    tagx += " !!OFFROOT"
                }
                if endless {
                    tagx += " !!END WITHOUT MEETING"
                }
                if extra {
                    tagx += " !!EXTRA"
                }
                t.add(&format!("{tag} isolated{tagx}"), || {
                    format!(
                        "{} meet {ms:?} want {want:?} off {off:e} refused {:?}",
                        show(),
                        format!("{:?}", x.meetings.len())
                    )
                });
            }
        },
    }
}

fn main() {
    let fam = std::env::args().nth(1).unwrap();
    let seed: u64 = std::env::args().nth(2).unwrap().parse().unwrap();
    let n: u64 = std::env::args().nth(3).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut t = T { n: BTreeMap::new() };
    let mut worst = (0.0_f64, String::new());
    let mut tight = f64::INFINITY;
    for i in seed..seed + n {
        let mut g = Rng(i.wrapping_mul(0x1234_5678_9ABC_DEF1));
        let r = radii(&mut g);
        let f = frame(&mut g);
        let (nn, h) = (g.dir(), g.r(-0.97, 0.97));
        let (mut c, mut p, mut q) = section(r, &f, nn, h);
        let ratio = r.0.max(r.1) / r.0.min(r.1);
        let span = |g: &mut Rng| {
            let t0 = g.r(0.0, TAU);
            if g.u() < 0.4 {
                (t0, t0 + TAU)
            } else {
                (t0, t0 + 10f64.powf(g.r(-3.0, 0.7)))
            }
        };
        match fam.as_str() {
            "on" => {
                // moved by a shift, a scale, a lean of size d
                let k = if g.u() < 0.1 {
                    0.0
                } else {
                    10f64.powf(g.r(-1.0, 2.3))
                };
                let d = k * eps * if g.u() < 0.3 { ratio } else { 1.0 };
                let how = g.pick(4);
                match how {
                    0 => c = c + g.dir() * d,
                    1 => {
                        let s = 1.0 + d / p.norm().min(q.norm());
                        p = p * s;
                        q = q * s
                    }
                    2 => {
                        let e = p.cross(q).normalize() * d;
                        if g.u() < 0.5 {
                            let l = p.norm();
                            p = (p + e).normalize() * l
                        } else {
                            let l = q.norm();
                            q = (q + e).normalize() * l
                        }
                    }
                    _ => {
                        let e = q.normalize() * d;
                        if g.u() < 0.5 {
                            q = q + e
                        } else {
                            let e = p.normalize() * d;
                            p = p + e
                        }
                    }
                }
                let Some(k3) = conic(c, p, q) else { continue };
                let sp = span(&mut g);
                judge(
                    &mut t,
                    if k == 0.0 { "exact" } else { "on" },
                    r,
                    &f,
                    &k3,
                    sp,
                    band,
                    &format!("#{i} {r:?} how {how} k {k:.3} n {nn:?} h {h}"),
                );
            }
            "near" => {
                // A conic through, or a few ε off, a point of the wall there,
                // at a shallow angle, the span ending there or near.
                let s = g.dir();
                let on =
                    f.origin() + (f.u_ref() * s.x + f.v_ref() * s.y) * r.0 + f.axis() * (s.z * r.1);
                let nrm = ((f.u_ref() * s.x + f.v_ref() * s.y) / r.0 + f.axis() * (s.z / r.1))
                    .normalize();
                let (u, v) = basis(nrm);
                let b = g.r(0.0, TAU);
                let way = u * b.cos() + v * b.sin();
                let ang = if g.u() < 0.3 {
                    0.0
                } else {
                    10f64.powf(g.r(-7.0, -0.5))
                } * if g.u() < 0.5 { 1.0 } else { -1.0 };
                let tan = way * ang.cos() + nrm * ang.sin();
                let off = [0.0, 0.3, 0.8, 3.0, 9.0, 12.0, 40.0, 200.0][g.pick(8)]
                    * eps
                    * if g.u() < 0.5 { 1.0 } else { -1.0 };
                let through = on + nrm * off;
                let side = {
                    let w = g.dir();
                    (w - tan * w.dot(tan)).normalize()
                };
                let rad = r.0.min(r.1) * 10f64.powf(g.r(-1.0, 1.0));
                let e2 = if g.u() < 0.5 {
                    rad
                } else {
                    rad * g.r(0.2, 1.0)
                };
                // C(t) = centre − side·rad·cos t + tan·e2·sin t, at t = 0 the point
                let centre = through + side * rad;
                let Some(k3) = conic(centre, side * -rad, tan * e2) else {
                    continue;
                };
                // the parameter of the point
                let co = k3.conic().unwrap();
                let (x, y) = co.unit_in_plane(through);
                let t0 = y.atan2(x);
                let len = 10f64.powf(g.r(-4.0, 0.7));
                let slip = if g.u() < 0.5 {
                    0.0
                } else {
                    g.r(-1.0, 1.0) * 10f64.powf(g.r(-7.0, -2.0))
                };
                let sp = if g.u() < 0.5 {
                    (t0 + slip, t0 + slip + len)
                } else {
                    (t0 + slip - len, t0 + slip)
                };
                judge(
                    &mut t,
                    "near",
                    r,
                    &f,
                    &k3,
                    sp,
                    band,
                    &format!("#{i} {r:?} s {s:?} off {off:e} ang {ang:e} rad {rad:.3} {e2:.3}"),
                );
            }
            // Near-full arcs of a rim passing a pole at image distance `near`:
            // the period gate against the azimuth truly swept.
            "turn" => {
                let near = 10f64.powf(g.r(-2.8, -0.3));
                let h = g.r(-0.8, 0.8);
                // the pole inside the rim or outside it
                let polar = h.acos() + if g.u() < 0.5 { near } else { -near };
                let az = g.r(0.0, TAU);
                let nn = Vec3::new(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos());
                let (c, p, q) = section(r, &f, nn, h);
                let Some(k3) = conic(c, p, q) else { continue };
                let t0 = g.r(0.0, TAU);
                let gap = 10f64.powf(g.r(-5.0, 0.5));
                let sp = (t0, t0 + TAU - gap);
                let surf = Surface::Spheroid {
                    frame: f,
                    radii: SpheroidRadii::fixture(r.0, r.1, Tol::witness()),
                };
                let img = match geom_brep::chart_pcurve_over(&k3, sp.0, sp.1, &surf, band) {
                    Ok(i) => i,
                    Err(e) => {
                        t.add(
                            &format!(
                                "turn no image {}",
                                format!("{e:?}").chars().take(50).collect::<String>()
                            ),
                            || format!("#{i} {r:?}"),
                        );
                        continue;
                    }
                };
                let (mut lo, mut hi, mut at, mut last) = (0.0_f64, 0.0_f64, 0.0_f64, None::<f64>);
                for j in 0..=40_000u32 {
                    let w = k3.eval(sp.0 + (sp.1 - sp.0) * f64::from(j) / 40_000.0) - f.origin();
                    let u = w.dot(f.v_ref()).atan2(w.dot(f.u_ref()));
                    if let Some(l) = last {
                        at += (u - l + PI).rem_euclid(TAU) - PI;
                    }
                    last = Some(u);
                    lo = lo.min(at);
                    hi = hi.max(at);
                }
                let short = TAU - (hi - lo);
                let what = match geom_brep::PcurveCache::certify(img, sp.0, sp.1, &k3, &surf, band)
                {
                    Ok(_) => "held".to_string(),
                    Err(e) => format!("{e:?}").chars().take(44).collect(),
                };
                let bin = if short < 1e-4 {
                    "<1e-4"
                } else if short < 1e-2 {
                    "<1e-2"
                } else if short < 0.1 {
                    "<0.1"
                } else if short < 1.0 {
                    "<1"
                } else {
                    ">=1"
                };
                t.add(&format!("turn short of a period by {bin}: {what}"), || {
                    format!("#{i} {r:?} n {nn:?} h {h} near {near:e} gap {gap:e} short {short:e}")
                });
            }
            "env" => {
                // wide band: a carrier off the spheroid by much
                let wide = Band::new(1e-3 * r.0.min(r.1), 1e-2 * r.0.min(r.1)).unwrap();
                let d = 10f64.powf(g.r(-7.0, -2.5)) * r.0.min(r.1);
                match g.pick(3) {
                    0 => c = c + g.dir() * d,
                    1 => {
                        let s = 1.0 + d / p.norm().max(q.norm());
                        p = p * s;
                        q = q * s
                    }
                    _ => {
                        let e = p.cross(q).normalize() * d;
                        let l = p.norm();
                        p = (p + e).normalize() * l
                    }
                }
                let Some(k3) = conic(c, p, q) else { continue };
                let sp = span(&mut g);
                let surf = Surface::Spheroid {
                    frame: f,
                    radii: SpheroidRadii::fixture(r.0, r.1, Tol::witness()),
                };
                let img = match geom_brep::chart_pcurve_over(&k3, sp.0, sp.1, &surf, wide) {
                    Ok(i) => i,
                    Err(e) => {
                        t.add(
                            &format!(
                                "env no image {}",
                                format!("{e:?}").chars().take(50).collect::<String>()
                            ),
                            || format!("#{i} {r:?}"),
                        );
                        continue;
                    }
                };
                match geom_brep::PcurveCache::certify(img.clone(), sp.0, sp.1, &k3, &surf, wide) {
                    Err(e) => t.add(
                        &format!(
                            "env refused {}",
                            format!("{e:?}").chars().take(60).collect::<String>()
                        ),
                        || format!("#{i} {r:?} d {d:e}"),
                    ),
                    Ok(cache) => {
                        let env = cache.certificate().envelope;
                        let mut sup = 0.0_f64;
                        for j in 0..=4000u32 {
                            let u = sp.0 + (sp.1 - sp.0) * f64::from(j) / 4000.0;
                            let x = img.eval(u);
                            sup = sup.max(surf.eval(x.x, x.y).distance(k3.eval(u)));
                        }
                        let round = 1e-14 * (10.0 + r.0.max(r.1)) * ratio.min(10.0);
                        if sup > env + round {
                            t.add("env !!SHORT", || format!("#{i} {r:?} n {nn:?} h {h} d {d:e}: env {env:e} sup {sup:e} span {sp:?}"));
                        } else {
                            t.add("env held", || String::new());
                        }
                        if sup > 1e3 * round {
                            let q = sup / env;
                            tight = tight.min(env / sup);
                            if q > worst.0 {
                                worst = (q, format!("#{i} {r:?} env {env:e} sup {sup:e}"));
                            }
                        }
                    }
                }
            }
            _ => panic!(),
        }
    }
    let _ = PI;
    println!("== {fam} {seed}..{} ε {eps:e}", seed + n);
    for (k, (n, eg)) in &t.n {
        println!("{n:7} {k}\n          e.g. {eg}");
    }
    if fam == "env" {
        println!("largest miss/envelope {:?}", worst);
    }
}
