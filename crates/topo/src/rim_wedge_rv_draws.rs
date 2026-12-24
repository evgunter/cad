//! Reviewer's draws for PR 10733: `crossings` of an edge in the rim's plane
//! against a dense sampling of the edge. A MISS is a clear change of side
//! with no cut there. `RV_SEED`, `RV_N` steer it.
use super::*;
use geom::Curve3;
use geom_core::{Size, Vec3};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        #[allow(clippy::cast_precision_loss)]
        let v = ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
        v
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
    fn sign(&mut self) -> f64 {
        if self.u() < 0.5 { -1.0 } else { 1.0 }
    }
}

struct Draw {
    carrier: Curve3<f64>,
    span: (f64, f64),
    at: f64,
}

/// An edge of `kind` near the rim of radius `r` at the origin of the plane
/// `(x, y)`, normal `z`.
fn edge(g: &mut Rng, kind: usize, r: f64, eps: f64) -> Draw {
    let tau = core::f64::consts::TAU;
    let th = g.r(0.0, tau);
    // The offset of the edge's near point from the rim, outward.
    let off = match (g.u() * 5.0) as usize {
        0 => g.r(-1.0, 1.0) * r,
        1 => g.sign() * g.log(1e-2, 1e3) * eps,
        2 => g.sign() * g.log(1e2, 1e5) * eps,
        3 => 0.0,
        _ => -g.log(1e-6, 1.0) * r,
    };
    // The way the edge runs there against the rim's tangent.
    let turn = match (g.u() * 3.0) as usize {
        0 => 0.0,
        1 => g.sign() * g.log(1e-6, 1.0),
        _ => g.r(0.0, tau),
    };
    let n = Vec3::new(th.cos(), th.sin(), 0.0);
    let q = Point3::origin() + n * (r + off);
    let ph = th + core::f64::consts::FRAC_PI_2 + turn;
    let d = Vec3::new(ph.cos(), ph.sin(), 0.0);
    let left = Vec3::new(-ph.sin(), ph.cos(), 0.0);
    match kind {
        0 => {
            let (a, b) = (g.log(1e-2 * r, 1.0), g.log(1e-2 * r, 1.0));
            Draw {
                carrier: crate::test_support_fixtures::line(q - d * a, q + d * b).carrier,
                span: (0.0, a + b),
                at: a,
            }
        }
        1 => {
            let big = match (g.u() * 3.0) as usize {
                0 => r * (1.0 + g.sign() * g.log(1e-6, 0.5)),
                1 => g.log(0.05 * r, 1.0),
                _ => g.log(r, 1e3),
            };
            let s = g.sign();
            let c = q + left * (s * big);
            let u = (q - c).normalize();
            let k = Curve3::circle(c, Vec3::new(0.0, 0.0, g.sign()), Size::fixture(big), u);
            let top = (1.0_f64.max(4.0 * r) / big).min(3.1);
            let lo = (1e-2 * r / big).min(top * 0.5);
            Draw {
                carrier: k,
                span: (-g.log(lo, top), g.log(lo, top)),
                at: 0.0,
            }
        }
        2 => {
            let big = g.log(0.3 * r, 1.0_f64.max(2.0 * r));
            let small = big * g.r(0.1, 1.0);
            let t = g.r(0.0, tau);
            let axis = Vec3::unit_z();
            // An ellipse turned so that it runs along `d` at its angle `t`.
            let slope = (small * t.cos()).atan2(-big * t.sin());
            let w = ph - slope;
            let u = Vec3::new(w.cos(), w.sin(), 0.0);
            let v = Vec3::new(-w.sin(), w.cos(), 0.0);
            let c = q - u * (big * t.cos()) - v * (small * t.sin());
            let half = g.r(0.05, 3.1);
            let half2 = g.r(0.05, 3.1);
            Draw {
                carrier: Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(c, axis, u),
                    Size::fixture(big),
                    Size::fixture(small),
                )),
                span: (t - half, t + half2),
                at: t,
            }
        }
        _ => {
            let l = g.log(0.3 * r, 30.0 * r);
            let mut pts: Vec<_> = (0..4)
                .map(|i| q + d * (l * (f64::from(i) - 1.5)) + left * (l * g.r(-0.8, 0.8)))
                .collect();
            let w: Vec<f64> = (0..4).map(|_| g.r(0.7, 1.4)).collect();
            let at = 0.5;
            let b = [0.125, 0.375, 0.375, 0.125];
            let sw: f64 = (0..4).map(|i| b[i] * w[i]).sum();
            let mut m = Vec3::zero();
            for i in 0..4 {
                m = m + (pts[i] - Point3::origin()) * (b[i] * w[i] / sw);
            }
            let shift = (q - Point3::origin()) - m;
            for x in &mut pts {
                *x = *x + shift;
            }
            let knots =
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                    .unwrap();
            Draw {
                carrier: Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(knots, pts, w).unwrap(),
                )),
                span: (0.0, 1.0),
                at,
            }
        }
    }
}

#[test]
#[ignore = "a reviewer's draw"]
fn rv_draws_lose_no_cut() {
    let get = |k: &str, d: u64| std::env::var(k).map_or(d, |v| v.parse().unwrap());
    let kind = usize::try_from(get("RV_KIND", 0)).unwrap();
    let secs = get("RV_SECS", 45);
    let mut g = Rng(get("RV_SEED", 1).wrapping_mul(0x1234_5678_9ABC_DEF1) ^ kind as u64);
    let from = std::time::Instant::now();
    let mut tally = [[0usize; 8]; 3];
    let mut shown = 0;
    let mut n = 0u64;
    while from.elapsed().as_secs() < secs {
        n += 1;
        let which = (n % 3) as usize;
        let eps = [1e-9, 1e-6, 1.37e-12][which];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let r = g.log(5e-6_f64.max(100.0 * eps), 1.0);
        let e = edge(&mut g, kind, r, eps);
        let lean = match (g.u() * 3.0) as usize {
            0 => 0.0,
            1 => 0.9 * (eps / r).min(0.2),
            _ => g.u() * (eps / r).min(0.2),
        };
        let lw = g.r(0.0, core::f64::consts::TAU);
        let (la, lb) = (
            Vec3::new(lw.cos(), lw.sin(), 0.0),
            Vec3::new(-lw.sin(), lw.cos(), 0.0),
        );
        let axis = Vec3::unit_z() * lean.cos() + lb * lean.sin();
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), axis, la),
            Size::fixture(r),
        ));
        // The truth: the edge's side of the rim, sampled finely about its
        // near point and over the whole span.
        let f = |t: f64| {
            let p = e.carrier.eval(t);
            (p.x * p.x + p.y * p.y).sqrt() - r
        };
        let (t0, t1) = e.span;
        let mut ts: Vec<f64> = (0..=4000).map(|i| t0 + (t1 - t0) * f64::from(i) / 4000.0).collect();
        let speed = e.carrier.deriv(e.at).norm();
        let near = 4.0 * r / speed;
        for i in -2000..=2000 {
            let x = f64::from(i) / 2000.0;
            for y in [x, x * x * x, x.powi(7)] {
                ts.push(e.at + y * near);
            }
        }
        ts.retain(|t| (t0..=t1).contains(t));
        ts.sort_by(f64::total_cmp);
        let fs: Vec<f64> = ts.iter().map(|&t| f(t)).collect();
        let clear = 2.0 * band.escalate();
        // Runs of one clear side, each with the samples between.
        let mut last: Option<(usize, bool)> = None;
        let mut changes = Vec::new();
        for (i, v) in fs.iter().enumerate() {
            if v.abs() > clear {
                let side = *v > 0.0;
                if let Some((j, s)) = last
                    && s != side
                {
                    changes.push((j, i));
                }
                last = Some((i, side));
            }
        }
        let row = &mut tally[which];
        let ends = [t0, t1].map(|t| e.carrier.eval(t));
        let end_cut = ends.map(|p| on_rim(rim, p, band));
        if end_cut.iter().any(Result::is_err) {
            row[0] += 1;
            continue;
        }
        let got = crossings_on(&e.carrier, e.span, rim, band);
        let cuts: Vec<_> = match &got {
            Ok(Some(c)) => c
                .iter()
                .copied()
                .chain(ends.iter().zip(&end_cut).filter(|(_, c)| **c == Ok(true)).map(|(p, _)| *p))
                .collect(),
            other => {
                match other {
                    Err(RimUnread::ReaderInBand(_)) => row[1] += 1,
                    Ok(None) => row[2] += 1,
                    _ => row[3] += 1,
                }
                // Is the pair clear? Every sample's local extremum of f past
                // 20 escalations, and no end within them.
                let ext = (1..fs.len() - 1)
                    .filter(|&i| (fs[i] - fs[i - 1]) * (fs[i + 1] - fs[i]) <= 0.0)
                    .map(|i| fs[i].abs())
                    .chain([fs[0].abs(), fs[fs.len() - 1].abs()])
                    .fold(f64::INFINITY, f64::min);
                if ext > 20.0 * band.escalate() {
                    row[4] += 1;
                    if shown < 12 {
                        shown += 1;
                        let whole = rim.circle();
                        let why = geom_brep::curve_pair::meet(
                            &geom_brep::curve_pair::Span::new(&e.carrier, e.span),
                            &geom_brep::curve_pair::Span::new(&whole, Locus::<f64>::period()),
                            band,
                        )
                        .map(|_| ())
                        .map_err(|e| (e.fault, e.found.len()));
                        println!("   WHY {why:?}");
                        println!(
                            "CLEAR REFUSED kind {kind} eps {eps:e} r {r:e} lean {lean:e} ext/eps {:e} changes {} {other:?}\n   {:?} {:?}",
                            ext / eps, changes.len(), e.carrier.kind(), e.span
                        );
                    }
                }
                continue;
            }
        };
        row[5] += 1;
        row[6] += changes.len();
        for (j, i) in changes {
            // A cut lies between the two clear samples.
            let (p, q) = (e.carrier.eval(ts[j]), e.carrier.eval(ts[i]));
            let reach = (q - p).norm() + 2.0 * clear;
            let hit = cuts.iter().any(|c| (*c - p).norm() <= reach && (*c - q).norm() <= reach);
            if !hit {
                row[7] += 1;
                if shown < 12 {
                    shown += 1;
                    println!(
                        "MISS kind {kind} eps {eps:e} r {r:e} lean {lean:e} at {p:?} {q:?} f {:e} {:e} cuts {cuts:?}\n  carrier {:?} span {:?}",
                        fs[j], fs[i], e.carrier, e.span
                    );
                }
            }
        }
    }
    println!("kind {kind}: {n} draws [end-in-band, reader-in-band, unread, other-err, CLEAR-REFUSED, answered, changes, MISSES] at 1e-9, 1e-6, 1.37e-12: {tally:?}");
}
