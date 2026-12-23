//! REVIEW PROBE, never merge: two walls of their own knots, degrees,
//! weights, directions and ripples along one edge, each class held against
//! the angle about the edge at dense points, each wall free to slide by the
//! band along the edge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]

use super::*;
use core::num::NonZeroUsize;
use geom_core::{Interval, Point3, Tol};
use test_utils::fuzz::Rng;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn c<T: Real>(x: f64) -> T {
    T::from_f64(x)
}

/// A wall over `x ∈ [0, len]`, its row `y = z = 0` up to a ripple.
#[derive(Clone, Debug)]
struct W {
    p: usize,
    /// Breakpoints on x, first 0, last len.
    knots: Vec<f64>,
    /// The row's stray at each control point.
    stray: Vec<[f64; 3]>,
    /// The step across at each control point.
    step: Vec<[f64; 3]>,
    w0: f64,
    w1: Vec<f64>,
    /// Row parameter = scale·x + shift, reversed when negative.
    scale: f64,
    transposed: bool,
    high: bool,
}

impl W {
    fn count(p: usize, knots: usize) -> usize {
        knots - 1 + p
    }
    fn greville(&self) -> Vec<f64> {
        let mut full = vec![self.knots[0]; self.p];
        full.extend(&self.knots);
        full.extend(vec![self.knots[self.knots.len() - 1]; self.p]);
        (0..Self::count(self.p, self.knots.len()))
            .map(|i| full[i + 1..=i + self.p].iter().sum::<f64>() / self.p as f64)
            .collect()
    }
    fn chart<T: Decide>(&self) -> geom::NurbsSurface<T> {
        let g = self.greville();
        let n = g.len();
        let mut ks: Vec<f64> = self.knots.iter().map(|k| k * self.scale).collect();
        let mut order: Vec<usize> = (0..n).collect();
        if self.scale < 0.0 {
            ks.reverse();
            order.reverse();
        }
        let last = ks.len() - 1;
        let along = geom_core::spline::Knots::new(
            ks.iter()
                .enumerate()
                .map(|(i, &k)| {
                    let m = if i == 0 || i == last { self.p + 1 } else { 1 };
                    (c(k), NonZeroUsize::new(m).unwrap())
                })
                .collect(),
            self.p,
        )
        .unwrap();
        let two = NonZeroUsize::new(2).unwrap();
        let across =
            geom_core::spline::Knots::new(vec![(c(0.0), two), (c(1.0), two)], 1).unwrap();
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for &i in &order {
            let q = [g[i] + self.stray[i][0], self.stray[i][1], self.stray[i][2]];
            let far = core::array::from_fn::<f64, 3, _>(|k| q[k] + self.step[i][k]);
            let pt = |q: [f64; 3]| Point3::new(c(q[0]), c(q[1]), c(q[2]));
            let (mut a, mut b) = ((pt(q), self.w0), (pt(far), self.w1[i]));
            if self.high {
                core::mem::swap(&mut a, &mut b);
            }
            control.extend([a.0, b.0]);
            weights.extend([c::<T>(a.1), c(b.1)]);
        }
        let chart = geom::NurbsSurface::new(along, across, control, weights).unwrap();
        if self.transposed { chart.transposed() } else { chart }
    }
    fn image<T: Real>(&self, (a, b): (f64, f64)) -> crate::Pcurve<T> {
        let v = c(if self.high { 1.0 } else { 0.0 });
        let ends = (c(a * self.scale), c(b * self.scale));
        let span = (c(a), c(b));
        if self.transposed {
            crate::Pcurve::iso_column(v, ends, span)
        } else {
            crate::Pcurve::iso_row(v, ends, span)
        }
    }
    /// The chart normal about the edge at `x`, `C′ = x̂`.
    fn normal(&self, chart: &geom::NurbsSurface<f64>, x: f64) -> Vec3<f64> {
        let (lo, hi) = (self.knots[0], self.knots[self.knots.len() - 1]);
        let u = x.clamp(lo, hi) * self.scale;
        let v = if self.high { 1.0 } else { 0.0 };
        let along = Vec3::new(1.0 / self.scale, 0.0, 0.0);
        if self.transposed {
            let j = chart.ders(v, u);
            j.du.cross(along).normalize()
        } else {
            let j = chart.ders(u, v);
            along.cross(j.dv).normalize()
        }
    }
}

fn drawn(rng: &mut Rng) -> ([W; 2], f64, f64) {
    let e = band().zero();
    let len = rng.log_uniform(1e3 * e, 1.0);
    let reach = rng.log_uniform(0.01, 1.0);
    // Breakpoints both walls may have, each its own copy near by.
    let shared: Vec<f64> = (0..rng.below(3)).map(|_| rng.range(0.1, 0.9) * len).collect();
    // One lean law for both, leans the walls add.
    let law = rng.below(4);
    let bend = rng.range(-1.0, 1.0);
    let tilt = [0.0, 0.0, rng.log_uniform(0.3 * e, 100.0 * e) / reach, 0.7][rng.below(4)];
    let both_rippled = rng.below(2) == 0;
    let mk = |rng: &mut Rng, side: f64| {
        let p = 1 + rng.below(3);
        let mut knots = vec![0.0, len];
        for &k in &shared {
            if rng.below(5) == 0 {
                continue;
            }
            let near = [0.0, rng.log_uniform(0.05 * e, 50.0 * e)][rng.below(2)];
            knots.push((k + near).min(0.95 * len));
            if rng.below(3) == 0 {
                knots.push((k + near + rng.log_uniform(0.05 * e, 50.0 * e)).min(0.96 * len));
            }
        }
        for _ in 0..rng.below(3) {
            knots.push(rng.range(0.05, 0.95) * len);
        }
        knots.sort_by(f64::total_cmp);
        knots.dedup_by(|a, b| (*a - *b).abs() < 1e-3 * e);
        let n = W::count(p, knots.len());
        let mut w = W {
            p,
            knots,
            stray: vec![[0.0; 3]; n],
            step: vec![[0.0; 3]; n],
            w0: rng.log_uniform(0.2, 5.0),
            w1: (0..n).map(|_| rng.log_uniform(0.3, 3.0)).collect(),
            scale: rng.log_uniform(0.1, 10.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
            transposed: rng.below(2) == 0,
            high: rng.below(2) == 0,
        };
        let g = w.greville();
        let skew = rng.range(-1.5, 1.5);
        let ripple = both_rippled || rng.below(3) == 0;
        for i in 0..n {
            if ripple {
                w.stray[i] = core::array::from_fn(|_| rng.range(-0.5, 0.5) * e);
            }
            let x = g[i] / len;
            // Heights per unit of `y`: linear in x (exact at any knots), or
            // steep past the first shared breakpoint.
            let h = match law {
                0 => 0.0,
                1 => bend * x,
                2 => bend,
                _ => {
                    let k = shared.first().copied().unwrap_or(0.5 * len);
                    if g[i] > k { bend } else { 0.0 }
                }
            };
            let odd = if rng.below(12) == 0 { rng.range(-1.0, 1.0) } else { 0.0 };
            let lean = if side < 0.0 { tilt } else { 0.0 };
            let r = rng.log_uniform(0.3, 3.0);
            w.step[i] = [skew * r, side * r, side * h * r + (lean + odd) * r];
        }
        w
    };
    let a = mk(rng, 1.0);
    let b = mk(rng, -1.0);
    ([a, b], len, reach)
}

pub(super) fn class<T: Decide>(pair: &[W; 2], len: f64, reach: f64) -> Option<String> {
    let span = (0.0, len);
    let ends = (c(0.0), c(len));
    let edge: Curve3<T> = Curve3::line(
        Point3::new(c(0.0), c(0.0), c(0.0)),
        geom_core::UnitVec3::exact_x(),
    );
    let faces: Vec<Surface<T>> = pair
        .iter()
        .map(|w| Surface::Nurbs(std::sync::Arc::new(w.chart::<T>())))
        .collect();
    let mut held = Vec::new();
    for (w, f) in pair.iter().zip(&faces) {
        held.push(
            crate::PcurveCache::certify(w.image(span), ends.0, ends.1, &edge, f, band()).ok()?,
        );
    }
    let arm = geom_core::test_support::fixture_lever(c(reach));
    let got = contact_over(
        [(&faces[0], Some(&held[0])), (&faces[1], Some(&held[1]))],
        &edge,
        ends,
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band(),
    )
    .expect("a row of both walls");
    Some(match got {
        Ok(Contact::Crossing(k)) => format!("{:?}", k.sign),
        Ok(Contact::Touching) => "Touching".into(),
        Ok(Contact::Mixed { .. }) => "Mixed".into(),
        Ok(Contact::Crossings { .. }) => "Crossings".into(),
        Err(e) => format!("Err {:?}", e.predicate),
    })
}

/// The least and greatest margin at `x`, each wall slid by up to the band.
fn margins(pair: &[W; 2], charts: &[geom::NurbsSurface<f64>; 2], x: f64, reach: f64) -> (f64, f64) {
    let e = band().zero();
    let slides = [-1.0, -0.6, -0.3, 0.0, 0.3, 0.6, 1.0];
    let ns: Vec<Vec<Vec3<f64>>> = (0..2)
        .map(|k| slides.iter().map(|s| pair[k].normal(&charts[k], x + s * e)).collect())
        .collect();
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for a in &ns[0] {
        for b in &ns[1] {
            let m = a.cross(*b).x * reach;
            lo = lo.min(m);
            hi = hi.max(m);
        }
    }
    (lo, hi)
}

#[test]
fn a_class_of_two_walls_on_their_own_knots_holds_about_the_edge() {
    let mut rng = test_utils::fuzz::start("review_two_walls");
    let n: usize = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(4000);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    let (zero, esc) = (band().zero(), band().escalate());
    for at in 0..n {
        let (pair, len, reach) = drawn(&mut rng);
        let Some(got) = class::<f64>(&pair, len, reach) else {
            *tally.entry("uncertified".into()).or_default() += 1;
            continue;
        };
        *tally.entry(got.clone()).or_default() += 1;
        if let Ok(path) = std::env::var("RDUMP") {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(f, "{at} {got}").unwrap();
        }
        if !matches!(got.as_str(), "Positive" | "Negative" | "Touching") {
            continue;
        }
        let charts = [pair[0].chart::<f64>(), pair[1].chart::<f64>()];
        let mut cuts: Vec<f64> = pair.iter().flat_map(|w| w.knots.clone()).collect();
        cuts.sort_by(f64::total_cmp);
        'cuts: for w in cuts.windows(2) {
            for k in 0..9 {
                let x = w[0] + (w[1] - w[0]) * (f64::from(k) + 0.5) / 9.0;
                if x < 1.01 * zero || x > len - 1.01 * zero {
                    continue;
                }
                let (lo, hi) = margins(&pair, &charts, x, reach);
                let wrong = match got.as_str() {
                    "Positive" => hi < -1.01 * zero,
                    "Negative" => lo > 1.01 * zero,
                    _ => lo > 1.01 * esc || hi < -1.01 * esc,
                };
                if wrong {
                    bad += 1;
                    if bad < 6 {
                        println!("WRONG #{at} {got} at {x:e} of {len:e}, reach {reach}: margins {:e} {:e}\n{pair:?}", lo / zero, hi / zero);
                    }
                    break 'cuts;
                }
            }
        }
    }
    println!("{tally:?}, wrong {bad}");
    assert_eq!(bad, 0);
}

#[test]
fn a_class_at_a_box_is_the_f64_one_or_none() {
    let mut rng = test_utils::fuzz::start("review_two_walls_boxed");
    let n: usize = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..n {
        let (pair, len, reach) = drawn(&mut rng);
        let run = |boxed: bool| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = if boxed {
                class::<Interval>(&pair, len, reach)
            } else {
                class::<f64>(&pair, len, reach)
            };
            (got, bracket.finish())
        };
        let ((a, ra), (b, rb)) = (run(false), run(true));
        let (Some(a), Some(b)) = (a, b) else { continue };
        let definite = |s: &str| matches!(s, "Positive" | "Negative" | "Touching");
        let alike = ra.verdicts.len() == rb.verdicts.len()
            && ra.verdicts.iter().zip(&rb.verdicts).all(|(x, y)| x == y);
        *tally
            .entry(format!("same class {} same record {alike} definite {}", a == b, definite(&a)))
            .or_default() += 1;
        assert!(!(definite(&a) && definite(&b) && a != b), "{a} against {b}: {pair:?}");
    }
    println!("{tally:?}");
}

fn flat(p: usize, knots: &[f64], side: f64, z: &dyn Fn(f64) -> f64) -> W {
    let n = W::count(p, knots.len());
    let mut w = W {
        p,
        knots: knots.to_vec(),
        stray: vec![[0.0; 3]; n],
        step: vec![[0.0; 3]; n],
        w0: 1.0,
        w1: vec![1.0; n],
        scale: 1.0,
        transposed: false,
        high: false,
    };
    for (i, g) in w.greville().into_iter().enumerate() {
        w.step[i] = [0.0, side, z(g)];
    }
    w
}

/// The tracker's bar: a true lean just past the band beside a ripple
/// within it, which the ripple's own tilt (900 bands) dwarfs.
#[test]
fn a_lean_just_past_the_band_beside_a_ripple_is_a_crossing() {
    let e = band().zero();
    let knots: Vec<f64> = (0..=8).map(|i| f64::from(i) * 1e3 * e).collect();
    for lean in [0.0, 0.5, 0.9, 3.0, 11.0, 20.0, 100.0] {
        let plus = flat(1, &knots, 1.0, &|_| 0.0);
        let mut minus = flat(1, &knots, -1.0, &|_| lean * e);
        for i in 0..knots.len() {
            minus.stray[i][2] = if i % 2 == 0 { 0.9 * e } else { -0.9 * e };
            minus.step[i][0] = 1.0;
        }
        let pair = [plus, minus];
        let reads = match lean {
            x if x < 1.0 => "Touching",
            x if x < 10.0 => "Err Some(\"contact_touch\")",
            _ => "Positive",
        };
        assert_eq!(class::<f64>(&pair, 8e3 * e, 1.0).as_deref(), Some(reads), "lean {lean}");
        assert_eq!(class::<Interval>(&pair, 8e3 * e, 1.0).as_deref(), Some(reads), "lean {lean}, boxed");
    }
}

/// One wall rounds its kink over half the band, the other takes it at once.
#[test]
fn a_kink_rounded_within_the_band_beside_a_sharp_one() {
    let e = band().zero();
    for over in [0.0, 0.1, 0.5, 0.9] {
        for shift in [-0.4, 0.0, 0.4] {
            // Both flat to 0.5, both at slope 0.5 after.
            let climb = |a: f64, y: f64| move |x: f64| if x > a { 0.5 * y } else { 0.0 };
            let a = flat(1, &[0.0, 0.5, 0.5 + 0.01 * e, 1.0], 1.0, &climb(0.5, 1.0));
            let at = 0.5 + shift * e;
            let mut b = flat(1, &[0.0, at, at + (over + 0.01) * e, 1.0], -1.0, &climb(at, -1.0));
            b.step[2][2] = -0.5;
            println!("over {over} shift {shift}: {:?}", class::<f64>(&[a, b], 1.0, 1.0));
        }
    }
}

/// A run of knots a few bands apart on both walls, flat everywhere.
#[test]
fn a_run_of_fine_knots_on_flat_walls() {
    let e = band().zero();
    for (m, gap, off) in [(3, 5.0, 2.0), (7, 5.0, 2.0), (8, 5.0, 2.0), (20, 5.0, 2.0), (20, 5.0, 0.0), (20, 20.0, 2.0), (20, 20.0, 0.0), (20, 20.0, 10.0)] {
        let ks = |o: f64| {
            let mut k = vec![0.0];
            k.extend((0..m).map(|i| 0.5 + (f64::from(i) * gap + o) * e));
            k.push(1.0);
            k
        };
        let pair = [flat(1, &ks(0.0), 1.0, &|_| 0.0), flat(1, &ks(off), -1.0, &|_| 0.0)];
        println!("{m} knots {gap} apart, off by {off}: {:?}", class::<f64>(&pair, 1.0, 1.0));
    }
}

/// REVIEW, red at 000d9b5ae3: **two choices of the nearer breakpoint leave two
/// records**, as `nearer`'s doc says; here they leave one.
#[test]
fn two_choices_of_the_nearer_breakpoint_leave_two_records() {
    let e = band().zero();
    let line = |t1: f64| EdgeSpans::of(&Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x()), (0.0, t1)).unwrap();
    let edge = line(1.0);
    let read = |nudge: f64| {
        let curves = [
            vec![0.0, 1.0 - 0.4 * e, 1.0],
            vec![0.0, 1.0 - 0.8 * e + nudge * e, 1.0],
        ];
        let bracket = geom_core::k_stats::Bracket::open();
        let cuts: Vec<_> = cuts_along(&edge, &curves, band()).into_iter().map(|c| c.of).collect();
        let signs: Vec<_> = bracket.finish().verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        (cuts, signs)
    };
    let (a, b) = (read(0.02), read(-0.02));
    assert!(a.0 == b.0 || a.1 != b.1, "cuts {:?} and {:?} on one record {:?}", a.0, b.0, a.1);
}

/// The whole-edge reader alone, as a shared row's certificate asks it, on a
/// wall whose first row strays by 0.9 of the band.
#[test]
fn the_certificates_reader_on_a_stray_first_row() {
    let e = band().zero();
    for h in [1e-3, 1e-2] {
        // Degree 2 across: the first control row strays.
        let k = |v: Vec<f64>, p: usize| geom_core::spline::KnotVector::clamped(v, p).unwrap();
        let across = k(vec![0.0, 0.0, 0.0, h, 1.0, 1.0, 1.0], 2);
        let ys = [0.0, h / 2.0, (h + 1.0) / 2.0, 1.0];
        let mk = |side: f64, stray: f64| {
            let control = [0.0, 1.0]
                .iter()
                .flat_map(|&x| {
                    ys.iter().enumerate().map(move |(j, &y)| {
                        Point3::new(x, side * y, if j == 0 { stray } else { 0.0 })
                    })
                })
                .collect();
            Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(k(vec![0.0, 0.0, 1.0, 1.0], 1), across.clone(), control, vec![1.0; 8]).unwrap(),
            ))
        };
        let (a, b) = (mk(1.0, 0.0), mk(-1.0, 0.9 * e));
        let edge = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let held = |f: &Surface<f64>| crate::PcurveCache::certify(image.clone(), 0.0, 1.0, &edge, f, band()).unwrap();
        let got = crate::row_contact::row_contact(
            [(&a, &held(&a)), (&b, &held(&b))],
            &edge,
            (0.0, 1.0),
            geom_core::test_support::fixture_lever(0.1),
            band(),
        );
        println!("first span {h}: a shared row's certificate reads {got:?}");
    }
}

/// **The class belongs to the pair, not to which wall is read first or which
/// way the edge runs**: the two faces swapped read the opposite sign, and a
/// touch a touch. Red at 000d9b5ae3: two walls that climb together, each over
/// a span shorter than twice their offset, touch one way round and are mixed
/// the other (`cuts_along` takes the nearer breakpoint of the second wall and
/// not the one in its order).
#[test]
fn a_class_does_not_depend_on_which_wall_is_read_first() {
    let mut rng = test_utils::fuzz::start("review_swap");
    let n: usize = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let e = band().zero();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for at in 0..n {
        // Two walls that climb together, each over a span of its own near the
        // band, their climbs within the band of each other.
        let over = rng.log_uniform(0.01 * e, 5.0 * e);
        let shift = rng.range(-0.9, 0.9) * e;
        let height = rng.range(0.2, 1.0);
        let wall = |from: f64, y: f64| {
            let mut w = flat(1, &[0.0, from, from + over, 1.0], y, &|_| 0.0);
            w.step[2][2] = y * height;
            w.step[3][2] = y * height;
            w
        };
        let pair = [wall(0.5, 1.0), wall(0.5 + shift, -1.0)];
        let swapped = [pair[1].clone(), pair[0].clone()];
        let (a, b) = (class::<f64>(&pair, 1.0, 1.0).unwrap(), class::<f64>(&swapped, 1.0, 1.0).unwrap());
        let turned = match b.as_str() {
            "Positive" => "Negative".to_string(),
            "Negative" => "Positive".to_string(),
            _ => b.clone(),
        };
        let kind = if a == turned { "alike" } else { "differ" };
        *tally.entry(format!("{kind}: {a} / {b}")).or_default() += 1;
        if a != turned && shown < 4 {
            shown += 1;
            println!("#{at} climb over {:.3} eps, shift {:.3} eps: {a} one way, {b} the other", over / e, shift / e);
        }
    }
    println!("{tally:?}");
    assert!(tally.keys().all(|k| k.starts_with("alike")), "{tally:?}");
}

/// The same over the random pairs, of which none reads two classes.
#[test]
fn random_pairs_read_alike_swapped() {
    let mut rng = test_utils::fuzz::start("review_swap_random");
    let n: usize = std::env::var("RN").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..n {
        let (pair, len, reach) = drawn(&mut rng);
        let swapped = [pair[1].clone(), pair[0].clone()];
        let (Some(a), Some(b)) = (class::<f64>(&pair, len, reach), class::<f64>(&swapped, len, reach)) else { continue };
        let turned = match b.as_str() {
            "Positive" => "Negative".to_string(),
            "Negative" => "Positive".to_string(),
            _ => b.clone(),
        };
        let definite = |s: &str| matches!(s, "Positive" | "Negative" | "Touching");
        assert!(!(definite(&a) && definite(&turned) && a != turned), "{pair:?}");
        if a != turned && (definite(&a) || definite(&turned)) {
            *tally.entry(format!("{a} / {b}")).or_default() += 1;
        } else {
            *tally.entry("alike or both refused".into()).or_default() += 1;
        }
    }
    println!("{tally:?}");
}
