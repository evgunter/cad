//! Reviewer probe for PR 9167 (not part of the PR): the carrier net of a
//! conic against the exact curve of the stored numbers. Compiles on the
//! base and on the head.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use crate::review_dy::{Dy, sin_cos};
use geom_core::{Bounds, Interval, Point3, Real, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                return v.normalize();
            }
        }
    }
}

fn d3(v: Vec3<f64>) -> [Dy; 3] {
    [Dy::of(v.x), Dy::of(v.y), Dy::of(v.z)]
}

#[test]
fn review_9167_carrier_net_encloses_the_stored_curve() {
    let seed = std::env::var("PROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9167_0003_0bad_cafe_u64);
    let mut rng = Rng(seed);
    let fi = Interval::from_f64;
    let mut fails = 0usize;
    for held in ["circle", "centre", "arc"] {
        for a in [1.0, 1e3, 1e6, 1e8] {
            for w in [1e-6, 1e-2, 1.0] {
                let (mut worst_out, mut widest, mut n, mut refused) = (0.0f64, 0.0f64, 0usize, 0usize);
                for _ in 0..6 {
                    let far = 1e3;
                    let at = Point3::new(rng.range(-far, far), rng.range(-far, far), rng.range(-far, far));
                    let (nrm, toward) = (rng.unit(), rng.unit());
                    let b = if held == "circle" { a } else { a * rng.range(0.1, 1.0) };
                    let size = geom_core::Size::fixture;
                    let curve = match held {
                        "circle" => geom::Curve3::circle(at, nrm, size(a), toward),
                        "centre" => geom::Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(at, nrm, toward), size(a), size(b))),
                        _ => geom::Curve3::Ellipse(geom::Ellipse::anchored(at, nrm, toward, size(a), size(b))),
                    };
                    let conic: &dyn geom::Conic<f64> = match &curve {
                        geom::Curve3::Circle(c) => c,
                        geom::Curve3::Ellipse(e) => e,
                        _ => unreachable!(),
                    };
                    let (u, v) = (d3(conic.u_ref()), d3(conic.v_ref()));
                    let (sa, sb) = conic.semi_axes();
                    let phase = if held == "arc" { (1.0, 0.0) } else { (0.0, 0.0) };
                    let s3 = d3(at - Point3::origin());
                    let truth = |t: f64| -> [Dy; 3] {
                        let (s, c) = sin_cos(t);
                        let (k, g) = (c.sub(&Dy::of(phase.0)), s.sub(&Dy::of(phase.1)));
                        core::array::from_fn(|i| {
                            s3[i].add(&u[i].mul(&Dy::of(sa)).mul(&k)).add(&v[i].mul(&Dy::of(sb)).mul(&g))
                        })
                    };
                    let t_mid = if held == "arc" { 0.0 } else { rng.range(0.0, 5.0) };
                    let breaks: Vec<f64> = (0..=4).map(|i| t_mid - w + 2.0 * w * f64::from(i) / 4.0).collect();
                    // World and framed (a turned frame beside the arc).
                    let o = curve.eval(t_mid) + rng.unit() * rng.range(0.0, 2.0);
                    let e0 = rng.unit();
                    let e1 = { let x = rng.unit(); (x - e0 * x.dot(e0)).normalize() };
                    let e2 = e0.cross(e1).normalize();
                    let frame = crate::carrier_net::Frame::of(o, [e0, e1, e2]);
                    let od = d3(o - Point3::origin());
                    let axes = [d3(e0), d3(e1), d3(e2)];
                    for framed in [false, true] {
                        let domain = (breaks[0], breaks[4]);
                        let net = if framed {
                            crate::carrier_net::framed_carrier_net(&curve, domain, &breaks, &frame)
                        } else {
                            crate::carrier_net::carrier_net(&curve, domain, &breaks)
                        };
                        let Ok(net) = net else { refused += 1; continue };
                        let (knots, _, coords) = net.operand();
                        let p = knots.degree();
                        for (k, pair) in breaks.windows(2).enumerate() {
                            for j in 0..=16 {
                                let t = pair[0] + (pair[1] - pair[0]) * f64::from(j) / 16.0;
                                let t = t.clamp(pair[0], pair[1]);
                                let c = truth(t);
                                let si = (fi(t) - fi(pair[0])) / (fi(pair[1]) - fi(pair[0]));
                                let one = Interval::one();
                                for d in 0..3 {
                                    let want = if framed {
                                        (0..3).fold(Dy::int(0), |acc, i| acc.add(&c[i].sub(&od[i]).mul(&axes[d][i])))
                                    } else {
                                        c[d].clone()
                                    };
                                    let ctl = &coords[d][k * p..=k * p + p];
                                    let val = ctl.iter().enumerate().fold(Interval::zero(), |acc, (i, bz)| {
                                        acc + *bz
                                            * fi(geom_core::spline::pieces::binomial(p, i))
                                            * si.powi(i as i32)
                                            * (one - si).powi((p - i) as i32)
                                    });
                                    n += 1;
                                    let below = Dy::of(val.lo()).sub(&want).to_f64();
                                    let above = want.sub(&Dy::of(val.hi())).to_f64();
                                    let out = below.max(above);
                                    widest = widest.max(val.hi() - val.lo());
                                    if !(out <= 0.0) {
                                        fails += 1;
                                        worst_out = worst_out.max(out);
                                        if fails <= 12 {
                                            println!("FAIL {held} a={a:e} w={w:e} framed={framed} span {k} t={t} ch {d}: [{:e}, {:e}] misses by {out:e}", val.lo(), val.hi());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                println!("N {held} a={a:e} w={w:e}: {n} checks, refused {refused}, widest box {widest:.3e}, worst miss {worst_out:.3e}");
            }
        }
    }
    println!("{fails} failures");
    assert_eq!(fails, 0);
}
