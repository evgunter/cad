//! Reviewer probes of a spline shared edge's locus (PR 8395's review).
//! Each row prints what it measured; a row asserts only what the unit
//! claims.

use super::*;
use geom_core::{Bounds, Interval};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize % n
    }
}

fn lift(c: &Curve3<f64>) -> Curve3<Interval> {
    c.map_scalar(geom_core::lift::Stated(Interval::from_f64))
}
fn ipt(p: Point3<f64>) -> Point3<Interval> {
    Point3::new(
        Interval::from_f64(p.x),
        Interval::from_f64(p.y),
        Interval::from_f64(p.z),
    )
}

/// The old reading: the pieces cut over the edge's own span.
fn old_reading<T: SpanLocate>(c: &Curve3<T>, span: (T, T), p: Point3<T>) -> T {
    Locus::Pieces { over: span, pieces: span_pieced(c, span).1, gauge: Gauge::of(c) }.distance_below(p)
}
fn new_reading<T: SpanLocate>(c: &Curve3<T>, span: (T, T), p: Point3<T>) -> T {
    Locus::of_m(c, span, 0).distance_below(p)
}
fn locus_span<T: SpanLocate>(c: &Curve3<T>, span: (T, T)) -> (T, T) {
    match Locus::of_m(c, span, 0) {
        Locus::Pieces { over, .. } => over,
        _ => span,
    }
}

/// Sampled distance from `p` to `c` over `(t0, t1)`: never under the true one.
fn sampled(c: &Curve3<f64>, (t0, t1): (f64, f64), p: Point3<f64>, n: u32) -> f64 {
    (0..=n)
        .map(|i| (p - c.eval(t0 + (t1 - t0) * f64::from(i) / f64::from(n))).norm())
        .fold(f64::INFINITY, f64::min)
}

/// A random clamped spline: degree 1..=5, a domain anywhere, interior
/// knots at random multiplicities, rational on half the draws.
fn random_spline(r: &mut Lcg) -> Option<(Curve3<f64>, (f64, f64), usize)> {
    let degree = 1 + r.below(5);
    let lo = [0.0, -3.7, 12.3, 0.1, 1e3][r.below(5)];
    let len = [1.0, 0.6, 7.25, 1e-2, 40.0][r.below(5)];
    let hi = lo + len;
    let mut knots = vec![lo; degree + 1];
    let breaks = r.below(6);
    let mut interior: Vec<f64> = (0..breaks).map(|_| r.range(lo, hi)).collect();
    interior.sort_by(f64::total_cmp);
    interior.dedup();
    for k in interior {
        if k <= lo || k >= hi {
            continue;
        }
        let m = 1 + r.below(degree);
        knots.extend(core::iter::repeat_n(k, m));
    }
    knots.extend(core::iter::repeat_n(hi, degree + 1));
    let count = knots.len() - degree - 1;
    let kv = geom_core::KnotVector::clamped(knots, degree).ok()?;
    let scale = [1e-2, 1.0, 30.0][r.below(3)];
    let control: Vec<Point3<f64>> = (0..count)
        .map(|i| {
            Point3::new(
                scale * (i as f64 + r.range(-0.4, 0.4)),
                scale * r.range(-1.0, 1.0),
                scale * r.range(-1.0, 1.0),
            )
        })
        .collect();
    let rational = r.next() < 0.5;
    let weights: Vec<f64> = (0..count)
        .map(|_| if rational { r.range(0.1, 8.0) } else { 1.0 })
        .collect();
    let s = geom::NurbsCurve3::new(kv, control, weights).ok()?;
    Some((Curve3::Nurbs(std::sync::Arc::new(s)), (lo, hi), degree))
}

#[test]
fn probe_a_clamped_new_against_old_and_truth() {
    let mut r = Lcg(0x5eed_0001);
    let (mut n, mut over_old, mut over_truth, mut iover_truth, mut iover_old) = (0, 0, 0, 0, 0);
    let (mut worst_old, mut worst_truth, mut worst_on) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut tight: Vec<f64> = Vec::new();
    let mut itight: Vec<f64> = Vec::new();
    let mut inonpoint = 0usize;
    let mut built = 0;
    for trial in 0..400 {
        let Some((c, (lo, hi), degree)) = random_spline(&mut r) else {
            continue;
        };
        built += 1;
        let len = hi - lo;
        // spans: at the start, the middle, the end, whole, reversed.
        let span = match trial % 5 {
            0 => (lo, lo + len * r.range(0.05, 0.4)),
            1 => (lo + len * r.range(0.2, 0.4), lo + len * r.range(0.5, 0.8)),
            2 => (lo + len * r.range(0.6, 0.95), hi),
            3 => (lo, hi),
            _ => (lo + len * r.range(0.5, 0.9), lo + len * r.range(0.1, 0.4)),
        };
        let size = (c.eval(hi) - c.eval(lo)).norm().max(1e-3);
        let mut stations: Vec<(Point3<f64>, &str)> = Vec::new();
        for _ in 0..4 {
            let t = r.range(lo, hi);
            let q = c.eval(t);
            stations.push((q, "on"));
            let off = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            stations.push((q + off * (size * 0.02), "beside"));
            stations.push((q + off * (size * 3.0), "far"));
        }
        let lc = lift(&c);
        let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
        // are the Interval pieces' ends points?
        if span_cuts(locus_span(&lc, ispan))
            .iter()
            .any(|(a, b)| a.point_value().is_none() || b.point_value().is_none())
        {
            inonpoint += 1;
        }
        for (s, kind) in stations {
            n += 1;
            let new = new_reading(&c, span, s);
            let old = old_reading(&c, span, s);
            let truth = sampled(&c, (lo, hi), s, 4000);
            if kind == "on" {
                worst_on = worst_on.max(new / size);
            }
            if new > old {
                over_old += 1;
                worst_old = worst_old.max((new - old) / size);
                if (new - old) / size > 1e-6 {
                    println!(
                        "NEW>OLD trial {trial} deg {degree} span {span:?} of ({lo},{hi}) {kind}: new {new:e} old {old:e} truth<= {truth:e}"
                    );
                }
            }
            if new > truth * (1.0 + 1e-9) + 1e-12 * size {
                over_truth += 1;
                worst_truth = worst_truth.max((new - truth) / size);
                println!(
                    "NEW>TRUTH trial {trial} deg {degree} span {span:?} of ({lo},{hi}) {kind}: new {new:e} sampled {truth:e}"
                );
            }
            if kind != "on" && truth > 0.0 {
                tight.push(new / truth);
            }
            let inew = new_reading(&lc, ispan, ipt(s));
            let iold = old_reading(&lc, ispan, ipt(s));
            if inew.lo() > truth * (1.0 + 1e-9) + 1e-12 * size {
                iover_truth += 1;
                println!(
                    "INTERVAL NEW>TRUTH trial {trial} deg {degree}: lo {:e} sampled {truth:e}",
                    inew.lo()
                );
            }
            if inew.lo() > iold.lo() {
                iover_old += 1;
            }
            if kind != "on" && truth > 0.0 {
                itight.push(inew.lo() / truth);
            }
        }
    }
    tight.sort_by(f64::total_cmp);
    itight.sort_by(f64::total_cmp);
    let q = |v: &[f64], f: f64| v[((v.len() - 1) as f64 * f) as usize];
    println!(
        "[probe A] splines {built}, readings {n}; new>old {over_old} (worst {worst_old:e} of size); \
         new>sampled truth {over_truth} (worst {worst_truth:e}); on-curve worst {worst_on:e}; \
         Interval: lo>truth {iover_truth}, lo>old lo {iover_old}, carriers with a non-point piece end {inonpoint}"
    );
    println!(
        "[probe A] f64 new/truth quantiles min {:.4} p10 {:.4} p50 {:.4} p90 {:.4}; Interval lo/truth min {:.4} p10 {:.4} p50 {:.4} p90 {:.4}",
        q(&tight, 0.0),
        q(&tight, 0.1),
        q(&tight, 0.5),
        q(&tight, 0.9),
        q(&itight, 0.0),
        q(&itight, 0.1),
        q(&itight, 0.5),
        q(&itight, 0.9)
    );
    assert_eq!(over_truth, 0, "a reading past the sampled distance");
    assert_eq!(iover_truth, 0, "an Interval reading past the sampled distance");
}

/// A planar wave over `(lo, hi)`, the same shape whatever the domain.
fn wave_on(lo: f64, hi: f64) -> Curve3<f64> {
    let knots = geom_core::KnotVector::clamped(vec![lo, lo, lo, lo, hi, hi, hi, hi], 3).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.5, 0.4, 0.0),
        Point3::new(2.5, -0.4, 0.0),
        Point3::new(4.0, 0.0, 0.0),
    ];
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
    ))
}

/// Claim 2: the same curve on a dyadic and on a non-dyadic domain, read
/// from a station IN the curve's plane and inside its net's hull, where
/// the whole net alone reads zero.
#[test]
fn probe_b_a_domain_whose_middles_round_at_interval() {
    for (lo, hi) in [(0.0, 1.0), (0.1, 0.7), (1.0 / 3.0, 5.0 / 7.0), (-3.7, 3.55)] {
        let c = wave_on(lo, hi);
        let at = |f: f64| lo + (hi - lo) * f;
        // In the plane, 0.12 off the curve's point at 0.2, toward the chord.
        let q = c.eval(at(0.2));
        let s = Point3::new(q.x, q.y - 0.12, 0.0);
        let truth = sampled(&c, (lo, hi), s, 20000);
        let span = (at(0.5), at(0.75));
        let new = new_reading(&c, span, s);
        let lc = lift(&c);
        let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
        let inew = new_reading(&lc, ispan, ipt(s));
        let cuts = span_cuts(locus_span(&lc, ispan));
        let nonpoint = cuts
            .iter()
            .filter(|(a, b)| a.point_value().is_none() || b.point_value().is_none())
            .count();
        println!(
            "[probe B] domain ({lo}, {hi}): sampled {truth:.6}; f64 new {new:.6}; Interval [{:.6}, {:.6}]; pieces with a non-point end {nonpoint} of {}",
            inew.lo(),
            inew.hi(),
            cuts.len()
        );
    }
}

fn loop_points(n: usize) -> Vec<Point3<f64>> {
    (0..n)
        .map(|i| {
            let s = i as f64 / n as f64;
            let a = core::f64::consts::TAU
                * (s + 0.07 * (3.0 * s * core::f64::consts::TAU).sin() / 3.0);
            Point3::new(
                2.0 * a.cos(),
                a.sin() + 0.3 * (2.0 * a).cos(),
                0.5 * (3.0 * a).sin(),
            )
        })
        .collect()
}

/// Claim 3: a periodic loop, as built and run back, from spans that
/// start in and out of the base turn.
#[test]
fn probe_c_the_periodic_arm_across_turns() {
    let forward = geom::PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
    let period = forward.period();
    let mut r = Lcg(0x5eed_0003);
    let mut worst = 0.0_f64;
    let mut bad = 0;
    for (name, spline) in [("as built", forward.clone()), ("run back", forward.reversed())] {
        let base = spline.base_span();
        let window = spline.view_window();
        let c = Curve3::Periodic(std::sync::Arc::new(spline));
        let lc = lift(&c);
        for start in [0.0, 0.37, 0.999, 1.0, 1.6, 2.3, 5.25, -0.4, -0.63, -1.0, -2.75] {
            let s0 = start * period;
            let span = (s0, s0 + period / 16.0);
            let whole = locus_span(&c, span);
            let none = span_pieces(&c, whole)
                .iter()
                .filter(|(_, cover)| cover.is_none())
                .count();
            // which pieces have a clamped view at all
            let Curve3::Periodic(p) = &c else { unreachable!() };
            let viewless = span_cuts(whole)
                .iter()
                .filter(|&&w| p.clamped_view(w).is_err())
                .count();
            let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
            let icuts = span_cuts(locus_span(&lc, ispan));
            let inonpoint = icuts
                .iter()
                .filter(|(a, b)| a.point_value().is_none() || b.point_value().is_none())
                .count();
            let (mut tight_new, mut tight_zero, mut tight_i) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
            let mut differ = 0.0_f64;
            for k in 0..40 {
                // Near the loop's middle (inside its net's hull), beside it, and far.
                let s = match k % 3 {
                    0 => Point3::new(r.range(-0.8, 0.8), r.range(-0.3, 0.3), r.range(-0.1, 0.1)),
                    1 => {
                        let q = c.eval(r.range(0.0, period));
                        Point3::new(q.x * 0.93, q.y * 0.93, q.z)
                    }
                    _ => Point3::new(r.range(-9.0, 9.0), r.range(-9.0, 9.0), r.range(-9.0, 9.0)),
                };
                let truth = sampled(&c, (0.0, period), s, 8000);
                let new = new_reading(&c, span, s);
                let from_zero = Locus::Pieces { over: (0.0, period), pieces: span_pieced(&c, (0.0, period)).1, gauge: None }.distance_below(s);
                let inew = new_reading(&lc, ispan, ipt(s));
                if new > truth * (1.0 + 1e-9) + 1e-12 || inew.lo() > truth * (1.0 + 1e-9) + 1e-12 {
                    bad += 1;
                    worst = worst.max(new - truth);
                    println!("PERIODIC NEW>TRUTH {name} start {start}: new {new:e} ilo {:e} sampled {truth:e}", inew.lo());
                }
                if from_zero > truth * (1.0 + 1e-9) + 1e-12 {
                    bad += 1;
                    println!("PERIODIC FROM-0>TRUTH {name} start {start}: {from_zero:e} sampled {truth:e}");
                }
                tight_new = tight_new.min(new / truth);
                tight_zero = tight_zero.min(from_zero / truth);
                tight_i = tight_i.min(inew.lo() / truth);
                differ = differ.max((new - from_zero).abs() / truth);
            }
            println!(
                "[probe C] {name} (base {base:?}, window {window:?}) start {start:>6}·T: pieces with no cover {none}, with no view {viewless}; \
                 least new/truth {tight_new:.4}, from-0/truth {tight_zero:.4}, Interval lo/truth {tight_i:.4} ({inonpoint} of {} Interval pieces end off a point); |new − from-0|/truth up to {differ:.2e}",
                icuts.len()
            );
        }
    }
    assert_eq!(bad, 0, "a periodic reading past the sampled distance (worst {worst:e})");
}

/// Does the unit's own periodic row reach a second turn, and are its
/// Interval pieces' ends points?
#[test]
fn probe_d_what_the_units_periodic_row_reads() {
    let points: Vec<Point3<f64>> = (0..40)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 40.0;
            Point3::new(a.cos(), a.sin(), 0.0)
        })
        .collect();
    let spline = geom::PeriodicNurbs3::interpolate(&points).unwrap();
    let period = spline.period();
    let window = spline.view_window();
    let c = Curve3::Periodic(std::sync::Arc::new(spline));
    let start = 0.37 * period;
    let span = (start, start + period / 16.0);
    let whole = locus_span(&c, span);
    let cuts = span_cuts(whole);
    let past_base = cuts.iter().filter(|(_, b)| *b > period).count();
    let past_window = cuts.iter().filter(|(_, b)| *b > window.1).count();
    let lc = lift(&c);
    let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
    let icuts = span_cuts(locus_span(&lc, ispan));
    let inonpoint = icuts
        .iter()
        .filter(|(a, b)| a.point_value().is_none() || b.point_value().is_none())
        .count();
    println!(
        "[probe D] the row's hoop: period {period}, window {window:?}, locus span {whole:?}; pieces ending past the base turn {past_base}, past the two-turn window {past_window}; Interval pieces with a non-point end {inonpoint} of {}",
        icuts.len()
    );
    // A station in the hoop's plane, inside it: the whole net alone reads zero.
    let s = Point3::new(0.9, 0.0, 0.0);
    let new = new_reading(&c, span, s);
    let inew = new_reading(&lc, ispan, ipt(s));
    println!(
        "[probe D] a station 0.1 inside the hoop in its plane: f64 {new:.6}, Interval [{:.6}, {:.6}]",
        inew.lo(),
        inew.hi()
    );
}

/// Delta probe: a periodic cubic whose base knot is not 0 and whose
/// period is not 1 (`PeriodicNurbs3::new`), as built and run back.
#[test]
fn probe_e_a_periodic_loop_off_the_unit_turn() {
    for (u0, period) in [(0.0, 1.0), (0.1, 0.7), (-3.7, 7.25), (5.0, 1.0 / 3.0)] {
        let n = 24;
        let knots: Vec<f64> = (0..n).map(|i| u0 + period * (i as f64) / (n as f64)).collect();
        let control: Vec<Point3<f64>> = (0..n)
            .map(|i| {
                let a = core::f64::consts::TAU * (i as f64) / (n as f64);
                Point3::new(a.cos(), a.sin(), 0.0)
            })
            .collect();
        let Ok(built) = geom::PeriodicNurbs3::new(knots, control, period) else {
            println!("[probe E] ({u0}, {period}) refused");
            continue;
        };
        for (how, spline) in [("as built", built.clone()), ("run back", built.reversed())] {
            let c = Curve3::Periodic(std::sync::Arc::new(spline));
            let lc = lift(&c);
            let s = Point3::new(0.85, 0.0, 0.0);
            let truth = sampled(&c, (u0, u0 + period), s, 20000);
            let truth_back = sampled(&c, (-u0 - period, -u0), s, 20000);
            let span = (u0 + 0.37 * period, u0 + 0.45 * period);
            let over = locus_span(&c, span);
            let new = new_reading(&c, span, s);
            let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
            let inew = new_reading(&lc, ispan, ipt(s));
            let cuts = span_cuts(locus_span(&lc, ispan));
            let nonpoint = cuts
                .iter()
                .filter(|(a, b)| a.point_value().is_none() || b.point_value().is_none())
                .count();
            println!(
                "[probe E] base {u0}, period {period}, {how}: over {over:?}; sampled {truth:.6} (other sense {truth_back:.6}); f64 {new:.6}; Interval [{:.6}, {:.6}]; pieces off a point {nonpoint} of {}",
                inew.lo(), inew.hi(), cuts.len()
            );
        }
    }
}
