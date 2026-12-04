REVIEWER — probe source 1 of 2 (claim 1's soundness search), PR 8033.

CORRECTION to my final report first: I wrote that this probe "alone reds all 8 mutants". It reds SEVEN (2–8). Under mutant 1 (the whole net's box) its soundness test PASSED: that mutant only refuses more, and a refusal is accepted. What went red beside the PR's ring row under mutant 1 was my separate cost test unwrapping a refusal, which I misread as this probe. The header below says so.

As run: a `#[cfg(test)]` module of `geom-brep` at `crates/geom-brep/src/pcurve_cache/<name>.rs`, mounted beside `speed_net_rows` (it builds `ProjectedImage` by its private fields, as that file does), under `#[allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used)]`. Not yet house style: it carries its own xorshift with a fixed seed instead of `test_utils::fuzz`, casts freely, has no `gated_to!`, and its lines are not rustfmt-wrapped. Two edits since the measured runs, neither executed: the test's name, and the final `assert_eq!(other, 0, …)` (measured 0 on the head at 120 and 300 trials; it is what makes mutant 4's empty-overlap refusals red on their own). Measured on the head at 120 trials: ok 20,614, singular 3,866, other 0, violations 0, 40–55 s in release.

```rust
//! **A projected net's speed bound dominates its image**, searched over
//! degree, knots, weights, charts and asked spans, the truth read off the
//! chart map's own derivative at the framed net's `eval`/`deriv`.
//!
//! Reds each of these seven mutants (measured on head ffec9dcd47, 120
//! trials, about 40 s in release, so it belongs in the slow set, or cut
//! to 10 trials for the fast one):
//! 2. one overlapped span only (`.take(1)` after the overlap filter).
//! 3. the control window one off, down (`start + 1 ..= end`).
//! 4. an open overlap (`b.hi() > t0 && a.lo() < t1`): zero-width asks
//!    then read no stretch (`NetUnbounded`, the `other` count) and
//!    knot-ended asks at a kink fall under.
//! 5. the last stretch's quotient in place of the largest.
//! 6. the control window one off, up (`start + 1 ..= end + 1`).
//! 7. `nurbs.rs` `span_speed_upper_bounds`: chunks paired in reverse
//!    (`pieces.rchunks(per)`); caught by the per-span assertions.
//! 8. a cylinder's or cone's `v` read off the first stretch's speed.
//!
//! It does NOT red mutant 1, the whole net's box
//! (`net_levers(net.control())`): that mutant only refuses more (11,696
//! answered against 20,614), and a refusal is accepted here. The row
//! that reds it is the static ring row; a floor on `ok` would too.
use std::sync::Arc;

use geom::Quarter;
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Point3};

use super::projected::{FramedCarrier, ProjectedChart, ProjectedImage};
use super::*;
use crate::offset::Nappe;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.range(a.ln(), b.ln())).exp()
    }
}

fn image(chart: ProjectedChart<f64>, net: Arc<geom::NurbsCurve3<f64>>) -> Pcurve<f64> {
    let (lo, hi) = net.domain();
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier: FramedCarrier::Net(net),
        breaks: KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap(),
        azimuth: vec![Quarter(0)],
        tube: vec![Quarter(0)],
        u_off: 0.0,
        v_off: 0.0,
        v_sign: 1.0,
        pole: None,
    }))
}

fn charts(major: f64) -> Vec<(&'static str, ProjectedChart<f64>)> {
    let (sin, cos) = 0.4f64.sin_cos();
    vec![
        ("cylinder", ProjectedChart::Cylinder),
        ("cone", ProjectedChart::Cone { sin, cos, nappe: Nappe::Opening }),
        ("coneM", ProjectedChart::Cone { sin, cos, nappe: Nappe::Mirror }),
        ("sphere", ProjectedChart::Sphere),
        ("torus", ProjectedChart::Torus { major }),
        ("plane", ProjectedChart::Plane),
    ]
}

/// True (|u'|, |v'|) at t from the framed net. A cone's `v` is read under
/// both nappe signs and the larger taken: either is bounded by `|C'|`.
fn true_speed(chart: &ProjectedChart<f64>, net: &geom::NurbsCurve3<f64>, t: f64) -> (f64, f64) {
    let p = net.eval(t);
    let d = net.deriv(t);
    let rho2 = p.x * p.x + p.y * p.y;
    let rho = rho2.sqrt();
    let du = (p.x * d.y - p.y * d.x) / rho2;
    let drho = (p.x * d.x + p.y * d.y) / rho;
    let dv = match *chart {
        ProjectedChart::Plane => return (d.x.abs(), d.y.abs()),
        ProjectedChart::Cylinder => d.z,
        ProjectedChart::Cone { sin, cos, .. } => {
            (d.z * cos + drho * sin).abs().max((d.z * cos - drho * sin).abs())
        }
        ProjectedChart::Sphere => (rho * d.z - p.z * drho) / (rho2 + p.z * p.z),
        ProjectedChart::Torus { major } => {
            let a = rho - major;
            (a * d.z - p.z * drho) / (a * a + p.z * p.z)
        }
    };
    (du.abs(), dv.abs())
}

/// A drawn net and its breakpoints: degree 1 to 5, up to 65 controls,
/// interior knots of multiplicity up to the degree on a drawn domain, half
/// of them rational (weights 0.1 to 10), at scale 1e-3, 1 or 1e3; two in
/// three wind round the axis (0.3 to 2.2 turns, 1e-3 to 0.6 from it,
/// jittered), one in three is a random walk.
fn make_net(g: &mut Rng) -> (Arc<geom::NurbsCurve3<f64>>, Vec<f64>) {
    let p = 1 + g.below(5);
    let n = p + 1 + g.below(60);
    // interior knots: n - p - 1 values with multiplicities <= p
    let mut interior: Vec<f64> = Vec::new();
    let need = n - p - 1;
    let d0 = g.range(-3.0, 3.0);
    let w = g.log(1e-2, 1e2);
    while interior.len() < need {
        let v = d0 + w * g.range(0.02, 0.98);
        let m = (1 + g.below(p)).min(need - interior.len());
        // avoid collisions pushing multiplicity above p
        if interior.iter().any(|x: &f64| (x - v).abs() < 1e-9 * w) {
            continue;
        }
        for _ in 0..m {
            interior.push(v);
        }
    }
    interior.sort_by(f64::total_cmp);
    let mut knots = vec![d0; p + 1];
    knots.extend(interior.iter().copied());
    knots.extend(vec![d0 + w; p + 1]);
    let mut breaks = vec![d0];
    breaks.extend(interior.iter().copied());
    breaks.push(d0 + w);
    breaks.dedup();
    let scale = [1e-3, 1.0, 1e3][g.below(3)];
    let mode = g.below(3);
    let turn = g.range(0.0, core::f64::consts::TAU);
    let tilt = g.range(0.0, 1.3);
    let r = g.range(0.3, 1.5);
    let near = g.log(1e-3, 0.6);
    let turns = g.range(0.3, 2.2);
    let jitter = g.range(0.0, 0.05);
    let zc = g.range(-0.8, 0.8);
    let (e1, e2) = (
        [turn.cos(), turn.sin(), 0.0],
        [-turn.sin() * tilt.cos(), turn.cos() * tilt.cos(), tilt.sin()],
    );
    let mut walk = [g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)];
    let controls: Vec<Point3<f64>> = (0..n)
        .map(|i| {
            let j = [g.range(-1.0, 1.0) * jitter, g.range(-1.0, 1.0) * jitter, g.range(-1.0, 1.0) * jitter];
            let q = if mode < 2 {
                let a = core::f64::consts::TAU * turns * i as f64 / (n - 1) as f64;
                let c = [e1[0] * (r - near), e1[1] * (r - near), zc];
                [
                    c[0] + r * (e1[0] * a.cos() + e2[0] * a.sin()) + j[0],
                    c[1] + r * (e1[1] * a.cos() + e2[1] * a.sin()) + j[1],
                    c[2] + r * (e1[2] * a.cos() + e2[2] * a.sin()) + j[2],
                ]
            } else {
                for k in 0..3 {
                    walk[k] += g.range(-0.3, 0.3);
                }
                walk
            };
            Point3::new(q[0] * scale, q[1] * scale, q[2] * scale)
        })
        .collect();
    let weights: Vec<f64> = if g.below(2) == 0 {
        vec![1.0; n]
    } else {
        (0..n).map(|_| g.log(0.1, 10.0)).collect()
    };
    let kv = KnotVector::clamped(knots, p).unwrap();
    (Arc::new(geom::NurbsCurve3::new(kv, controls, weights).unwrap()), breaks)
}

#[test]
fn a_drawn_nets_bound_dominates_the_chart_maps_derivative_on_every_asked_span() {
    let mut g = Rng(0x9E37_79B9_7F4A_7C15);
    let trials: usize = std::env::var("RV_TRIALS").ok().and_then(|s| s.parse().ok()).unwrap_or(120);
    let (mut ok, mut sing, mut other, mut viol) = (0usize, 0usize, 0usize, 0usize);
    let mut worst_ratio = f64::INFINITY;
    let mut tight: Vec<f64> = Vec::new();
    for trial in 0..trials {
        let (net, breaks) = make_net(&mut g);
        let (d0, d1) = net.domain();
        let scale = net.control().iter().map(|p| p.x.abs().max(p.y.abs())).fold(0.0, f64::max);
        let major = scale * g.range(0.3, 1.2);
        let mut spans = vec![(d0, d1), (d0, d0), (d1, d1)];
        for _ in 0..3 {
            let (a, b) = (g.range(d0, d1), g.range(d0, d1));
            spans.push((a.min(b), a.max(b)));
        }
        // knot-ended, zero-width at knot, tiny spans
        for _ in 0..4 {
            let i = g.below(breaks.len());
            let j = g.below(breaks.len());
            let (a, b) = (breaks[i.min(j)], breaks[i.max(j)]);
            spans.push((a, b));
            spans.push((a, a));
            let t = g.range(d0, d1);
            spans.push((t, t));
            spans.push((a, (a + 1e-9 * (d1 - d0)).min(d1)));
            spans.push(((b - 1e-9 * (d1 - d0)).max(d0), b));
            spans.push((a, g.range(a, d1)));
            spans.push((g.range(d0, b), b));
        }
        // The per-span statement: spans tile the domain in order, each
        // window is p + 1 controls, each sup is at most the whole's and at
        // least the sampled |C'|, and the curve lies in its window's box.
        let inet = net.map_scalar(Interval::point);
        let whole = inet.speed_upper_bound().get();
        match inet.span_speed_upper_bounds() {
            None => assert!(!whole.is_certified(), "trial {trial}: spans None, whole certified"),
            Some(sp) => {
                let p = net.degree();
                let mut prev_end = d0;
                for ((a, b), window, sup) in &sp {
                    assert!(a.lo() == prev_end, "trial {trial}: span order/cover {} vs {}", a.lo(), prev_end);
                    prev_end = b.hi();
                    assert!(window.end() - window.start() == p);
                    assert!(sup.hi() <= whole.hi(), "trial {trial}: span sup above whole");
                    for k in 0..=40 {
                        let t = a.lo() + (b.hi() - a.lo()) * (k as f64 + 0.5) / 41.0;
                        let d = net.deriv(t);
                        let s = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
                        assert!(s <= sup.hi() * (1.0 + 1e-12), "trial {trial}: |C'|={s} above span sup {} at t={t} span ({},{})", sup.hi(), a.lo(), b.hi());
                        let q = net.eval(t);
                        let ctl = &net.control()[window.clone()];
                        let lo = ctl.iter().fold(f64::INFINITY, |m, c| m.min(c.x));
                        let hi = ctl.iter().fold(f64::NEG_INFINITY, |m, c| m.max(c.x));
                        let tol = 1e-9 * (hi - lo).abs().max(lo.abs()).max(1e-300);
                        assert!(q.x >= lo - tol && q.x <= hi + tol, "trial {trial}: point off its window's box");
                    }
                }
                assert!(prev_end == d1);
            }
        }
        for (name, chart) in charts(major) {
            let im = image(chart.clone(), Arc::clone(&net));
            for &(t0, t1) in &spans {
                match im.speed_bound(t0, t1) {
                    Ok(bound) => {
                        ok += 1;
                        let m = 600;
                        let (mut su, mut sv) = (0.0f64, 0.0f64);
                        let mut at = (t0, t0);
                        for k in 0..=m {
                            let t = if t1 > t0 { t0 + (t1 - t0) * k as f64 / m as f64 } else { t0 };
                            let (a, b) = true_speed(&chart, &net, t.min(t1));
                            if a > su { su = a; at.0 = t; }
                            if b > sv { sv = b; at.1 = t; }
                            if t1 == t0 { break; }
                        }
                        let bad = su > bound.0 * (1.0 + 1e-9) || sv > bound.1 * (1.0 + 1e-9);
                        if bad {
                            viol += 1;
                            if viol < 30 {
                                eprintln!("VIOLATION trial {trial} {name} deg {} n {} rational {} span [{t0}, {t1}] of [{d0}, {d1}]: true ({su}, {sv}) at {at:?} bound {bound:?}", net.degree(), net.control().len(), net.constant_weight().is_none());
                            }
                        }
                        if su > 0.0 { worst_ratio = worst_ratio.min(bound.0 / su); }
                        if t0 == d0 && t1 == d1 && su > 0.0 && name != "plane" { tight.push(bound.0 / su); }
                    }
                    Err(NoSpeedBound::ThroughSingularSet) => sing += 1,
                    Err(e) => {
                        other += 1;
                        if other < 10 { eprintln!("OTHER trial {trial} {name} [{t0},{t1}] {e:?} deg {} rational {}", net.degree(), net.constant_weight().is_none()); }
                    }
                }
            }
        }
    }
    tight.sort_by(f64::total_cmp);
    eprintln!("ok {ok} singular {sing} other {other} violations {viol} least bound/true(u) {worst_ratio}; whole-domain u tightness median {:?} p90 {:?}", tight.get(tight.len()/2), tight.get(tight.len()*9/10));
    assert_eq!(viol, 0);
    // Added after the measured runs (0 on the head): a span inside the
    // domain is refused only at a singular set.
    assert_eq!(other, 0, "a refusal other than ThroughSingularSet");
}
```

Notes for whoever lands it: the truth is a derivative at sample points, so it is never above the true sup; at a full-multiplicity knot `deriv` reads one side, which is why mutant 4 shows on knot-ended asks only at kinks and on zero-width asks through `other`. The drawn nets are coarse (median whole-domain azimuth bound/true is 4.3), so this row holds dominance, not tightness.
