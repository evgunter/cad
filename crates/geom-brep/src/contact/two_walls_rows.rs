//! Two walls on knots, degrees, weights and directions of their own, posed
//! every way a chart can hold the row, their copies of the edge rippling
//! within the band: each class held against the angle about the edge at
//! dense points, each wall free to slide by the band along it. The edge lies
//! off every axis and the origin, so a weight or a pose lost anywhere in the
//! reading shows.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::needless_range_loop,
    clippy::type_complexity
)]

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

/// Where the edge lies: `y` and `z` of all of it.
const OFF: [f64; 2] = [3.0, 2.0];

/// A wall over `x ∈ [0, len]`, its row `y = z = 0` up to a ripple.
#[derive(Clone, Debug)]
struct W {
    p: usize,
    /// Breakpoints on x, first 0, last len.
    joins: Vec<f64>,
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
        let mut full = vec![self.joins[0]; self.p];
        full.extend(&self.joins);
        full.extend(vec![self.joins[self.joins.len() - 1]; self.p]);
        (0..Self::count(self.p, self.joins.len()))
            .map(|i| full[i + 1..=i + self.p].iter().sum::<f64>() / self.p as f64)
            .collect()
    }
    fn chart<T: Decide>(&self) -> geom::NurbsSurface<T> {
        let g = self.greville();
        let n = g.len();
        let mut ks: Vec<f64> = self.joins.iter().map(|k| k * self.scale).collect();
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
        let across = geom_core::spline::Knots::new(vec![(c(0.0), two), (c(1.0), two)], 1).unwrap();
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for &i in &order {
            let q = [g[i] + self.stray[i][0], self.stray[i][1], self.stray[i][2]];
            let far = core::array::from_fn::<f64, 3, _>(|k| q[k] + self.step[i][k]);
            let pt = |q: [f64; 3]| Point3::new(c(q[0]), c(OFF[0] + q[1]), c(OFF[1] + q[2]));
            let (mut a, mut b) = ((pt(q), self.w0), (pt(far), self.w1[i]));
            if self.high {
                core::mem::swap(&mut a, &mut b);
            }
            control.extend([a.0, b.0]);
            weights.extend([c::<T>(a.1), c(b.1)]);
        }
        let chart = geom::NurbsSurface::new(along, across, control, weights).unwrap();
        if self.transposed {
            chart.transposed()
        } else {
            chart
        }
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
        let (lo, hi) = (self.joins[0], self.joins[self.joins.len() - 1]);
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
    let shared: Vec<f64> = (0..rng.below(3))
        .map(|_| rng.range(0.1, 0.9) * len)
        .collect();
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
            joins: knots,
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
            let odd = if rng.below(12) == 0 {
                rng.range(-1.0, 1.0)
            } else {
                0.0
            };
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

/// Two walls on one set of breakpoints that the band tells apart, one level
/// and the other's lean going evenly from the first of `leans` to the second:
/// what they read is by construction, whatever is drawn.
fn plain(rng: &mut Rng, leans: [f64; 2]) -> ([W; 2], f64, f64) {
    let e = band().zero();
    let len = rng.log_uniform(1e3 * e, 1.0);
    let reach = rng.log_uniform(0.01, 1.0);
    let mut knots = vec![
        0.0,
        rng.range(0.1, 0.4) * len,
        rng.range(0.6, 0.9) * len,
        len,
    ];
    knots.truncate(2 + rng.below(3));
    let last = knots.len() - 1;
    knots[last] = len;
    let p = 1 + rng.below(3);
    let lean = |x: f64| leans[0] + (leans[1] - leans[0]) * x / len;
    let pair = [flat(p, &knots, 1.0, &|_| 0.0), flat(p, &knots, -1.0, &lean)];
    (pair, len, reach)
}

/// The class the pair reads at a scalar: a crossing's sign, `Touching`, or
/// what refuses. `None` where a wall's copy is not certified on the edge.
fn class<T: Decide>(pair: &[W; 2], len: f64, reach: f64) -> Option<String> {
    class_on(pair, pair.each_ref().map(W::chart::<T>), len, reach)
}

/// [`class`] of the pair on `charts`, its own or a box about them.
fn class_on<T: Decide>(
    pair: &[W; 2],
    charts: [geom::NurbsSurface<T>; 2],
    len: f64,
    reach: f64,
) -> Option<String> {
    let span = (0.0, len);
    let ends = (c(0.0), c(len));
    let edge: Curve3<T> = Curve3::line(
        Point3::new(c(0.0), c(OFF[0]), c(OFF[1])),
        geom_core::UnitVec3::exact_x(),
    );
    let faces = charts.map(|chart| Surface::Nurbs(std::sync::Arc::new(chart)));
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
        Ok(Contact::Crossings) => "Crossings".into(),
        Err(e) => format!("Err {:?}", e.predicate),
    })
}

/// The least and greatest margin at `x`, each wall slid by up to the band.
fn margins(pair: &[W; 2], charts: &[geom::NurbsSurface<f64>; 2], x: f64, reach: f64) -> (f64, f64) {
    let e = band().zero();
    let slides = [-1.0, -0.6, -0.3, 0.0, 0.3, 0.6, 1.0];
    let ns: Vec<Vec<Vec3<f64>>> = (0..2)
        .map(|k| {
            slides
                .iter()
                .map(|s| pair[k].normal(&charts[k], x + s * e))
                .collect()
        })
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

fn flat(p: usize, knots: &[f64], side: f64, z: &dyn Fn(f64) -> f64) -> W {
    let n = W::count(p, knots.len());
    let mut w = W {
        p,
        joins: knots.to_vec(),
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

fn definite(class: &str) -> bool {
    matches!(class, "Positive" | "Negative" | "Touching")
}

/// What the pair turned round is to read where the pair reads `class`.
fn turned(class: &str) -> &str {
    match class {
        "Positive" => "Negative",
        "Negative" => "Positive",
        other => other,
    }
}

/// **A class read over the whole edge holds about the edge at its every
/// point**, and is the pair's: turned round, the two walls read the opposite
/// sign, the same touch, or the same refusal.
#[test]
fn a_class_of_two_walls_on_their_own_knots_holds_about_the_edge() {
    let mut rng = test_utils::fuzz::start("contact_two_walls");
    let (zero, escalate) = (band().zero(), band().escalate());
    let mut read = [0; 2];
    for draw in 0..test_utils::fuzz::scaled(400) {
        // Two in ten are plain, a crossing and a touch.
        let known = match draw % 10 {
            0 => Some(("Positive", 0.7)),
            1 => Some(("Touching", 0.0)),
            _ => None,
        };
        let (pair, len, reach) = match known {
            Some((_, lean)) => plain(&mut rng, [lean; 2]),
            None => drawn(&mut rng),
        };
        let got = class::<f64>(&pair, len, reach);
        if let Some((want, _)) = known {
            assert_eq!(
                got.as_deref(),
                Some(want),
                "{pair:?} ({})",
                test_utils::fuzz::replay()
            );
        }
        let Some(got) = got else {
            continue;
        };
        let round = [pair[1].clone(), pair[0].clone()];
        let other = class::<f64>(&round, len, reach).unwrap();
        assert_eq!(
            got,
            turned(&other),
            "turned round: {pair:?} ({})",
            test_utils::fuzz::replay()
        );
        if !definite(&got) {
            continue;
        }
        read[usize::from(got == "Touching")] += 1;
        let charts = [pair[0].chart::<f64>(), pair[1].chart::<f64>()];
        let mut cuts: Vec<f64> = pair.iter().flat_map(|w| w.joins.clone()).collect();
        cuts.sort_by(f64::total_cmp);
        for part in cuts.windows(2) {
            for k in 0..5 {
                let x = part[0] + (part[1] - part[0]) * (f64::from(k) + 0.5) / 5.0;
                if x < 1.01 * zero || x > len - 1.01 * zero {
                    continue;
                }
                let (lo, hi) = margins(&pair, &charts, x, reach);
                let wrong = match got.as_str() {
                    "Positive" => hi < -1.01 * zero,
                    "Negative" => lo > 1.01 * zero,
                    _ => lo > 1.01 * escalate || hi < -1.01 * escalate,
                };
                assert!(
                    !wrong,
                    "{got} at {x:e} of {len:e}, reach {reach}: margins {lo:e} {hi:e}, {pair:?} ({})",
                    test_utils::fuzz::replay()
                );
            }
        }
    }
    assert!(read.iter().all(|&n| n > 0), "crossings, touches: {read:?}");
}

/// **A change of sign is found where a pair's sine changes its sign, and
/// nowhere else**: between two dense points that part the band on opposite
/// sides there is one, and each stands where the sine, each wall slid by
/// the band, is within the band of zero. A pair whose sign jumps has no place,
/// and one whose sign is not told somewhere may hide a change: each is
/// refused, and none is passed over.
#[test]
fn the_changes_of_two_walls_are_where_their_sine_changes_sign() {
    let mut rng = test_utils::fuzz::start("contact_two_walls_changes");
    let zero = band().zero();
    let (mut found, mut made, mut refused) = (0, 0, 0);
    for draw in 0..test_utils::fuzz::scaled(200) {
        // One in ten is plain, with one change.
        let known = draw % 10 == 0;
        let (pair, len, reach) = if known {
            plain(&mut rng, [-0.5, 0.5])
        } else {
            drawn(&mut rng)
        };
        let charts = pair.each_ref().map(W::chart::<f64>);
        let faces = charts
            .each_ref()
            .map(|chart| Surface::Nurbs(std::sync::Arc::new(chart.clone())));
        let edge: Curve3<f64> = Curve3::line(
            Point3::new(0.0, OFF[0], OFF[1]),
            geom_core::UnitVec3::exact_x(),
        );
        let held = [0, 1].map(|k| {
            let image = pair[k].image((0.0, len));
            crate::PcurveCache::certify(image, 0.0, len, &edge, &faces[k], band()).ok()
        });
        let [Some(a), Some(b)] = &held else {
            continue;
        };
        let walls = [
            (&faces[0], Some(HeldImage::of(a))),
            (&faces[1], Some(HeldImage::of(b))),
        ];
        let arm = geom_core::test_support::fixture_lever(reach);
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let span = (0.0, len);
        let read = changes_over(walls, &edge, span, arms, band()).expect("a row of both walls");
        let read = read.and_then(|each| each.into_iter().collect::<Result<Vec<_>, _>>());
        if known {
            assert!(
                matches!(read.as_deref(), Ok([_])),
                "{read:?} of one change: {pair:?} ({})",
                test_utils::fuzz::replay()
            );
            made += 1;
        }
        let Ok(changes) = read else {
            refused += 1;
            continue;
        };
        let at: Vec<f64> = changes
            .iter()
            .map(|change| {
                place_at(walls, &edge, span, change.place, band())
                    .expect("a cut of the cover")
                    .expect("the cover reads")
            })
            .collect();
        let what = || {
            format!(
                "{at:?} of {len:e}, reach {reach}: {pair:?} ({})",
                test_utils::fuzz::replay()
            )
        };
        found += at.len();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "in order: {}", what());
        for (&t, change) in at.iter().zip(&changes) {
            let (lo, hi) = margins(&pair, &charts, t, reach);
            assert!(
                lo < 1.01 * zero && hi > -1.01 * zero,
                "margins {lo:e} {hi:e} at {t:e}: {}",
                what()
            );
            // A wall's normal is its own somewhere within the band of the
            // place, where a knot span shorter than that turns it, and what
            // is read of it is whether the two agree or oppose.
            for (k, face) in change.faces.iter().enumerate() {
                let near = |x: &f64| (x - t).abs() < 2.0 * zero;
                let beside = pair.iter().flat_map(|w| &w.joins).copied().filter(near);
                let slid = (-20..=20).map(|s| t + 0.1 * f64::from(s) * zero);
                let agrees = beside
                    .flat_map(|x| [x - 1e-3 * zero, x + 1e-3 * zero])
                    .chain(slid)
                    .map(|x| face.normal.dot(pair[k].normal(&charts[k], x)))
                    .fold(-1.0, f64::max);
                assert!(
                    agrees > 0.9,
                    "wall {k} at {t:e}, {:?}, {agrees}: {}",
                    face.normal,
                    what()
                );
            }
        }
        // The signs dense points decide well past the band, in order.
        let mut last: Option<(f64, bool)> = None;
        for k in 0..60 {
            let x = len * (f64::from(k) + 0.5) / 60.0;
            let (lo, hi) = margins(&pair, &charts, x, reach);
            let positive = match (lo > 30.0 * zero, hi < -30.0 * zero) {
                (true, _) => true,
                (_, true) => false,
                _ => continue,
            };
            if let Some((before, was)) = last {
                let between = at.iter().filter(|&&t| before < t && t < x).count();
                assert!(
                    (between % 2 == 1) == (was != positive),
                    "{between} between {before:e} and {x:e}: {}",
                    what()
                );
            }
            last = Some((x, positive));
        }
    }
    println!("[two walls] {found} changes, {refused} pairs refused");
    assert!(made > 0 && found >= made, "{found} changes, {made} made");
}

/// **A box never reads another class than its witness does.**
#[test]
fn a_class_at_a_box_is_the_f64_one_or_none() {
    let mut rng = test_utils::fuzz::start("contact_two_walls_boxed");
    let mut alike = 0;
    for draw in 0..test_utils::fuzz::scaled(150) {
        // One in ten is plain, a crossing.
        let (pair, len, reach) = if draw % 10 == 0 {
            plain(&mut rng, [0.7; 2])
        } else {
            drawn(&mut rng)
        };
        let (Some(a), Some(b)) = (
            class::<f64>(&pair, len, reach),
            class::<Interval>(&pair, len, reach),
        ) else {
            continue;
        };
        assert!(
            !(definite(&a) && definite(&b) && a != b),
            "{a} against {b}: {pair:?} ({})",
            test_utils::fuzz::replay()
        );
        alike += usize::from(definite(&a) && a == b);
    }
    assert!(alike > 0);
}

/// **The class belongs to the pair, and not to which wall is read first**:
/// two walls that climb together, each over a span of its own near the band
/// long, their climbs within the band of each other. Red where a wall's
/// breakpoint is matched to the other's nearest, and not to the one of its
/// own place in the climb.
#[test]
fn a_class_does_not_depend_on_which_wall_is_read_first() {
    let mut rng = test_utils::fuzz::start("contact_walls_turned_round");
    let e = band().zero();
    for _ in 0..test_utils::fuzz::scaled(200) {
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
        let round = [pair[1].clone(), pair[0].clone()];
        let read = |pair| class::<f64>(pair, 1.0, 1.0).unwrap();
        let (a, b) = (read(&pair), read(&round));
        assert_eq!(
            a,
            turned(&b),
            "a climb over {:.3} bands, {:.3} apart ({})",
            over / e,
            shift / e,
            test_utils::fuzz::replay()
        );
    }
}

/// **A true lean just past the band beside a ripple within it is a
/// crossing**, and one within the band a touch: the ripple's own tilt, 900
/// bands, is read in neither.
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
        let in_band = format!("Err {:?}", ContactRead::Touch.erased());
        let reads = match lean {
            x if x < 1.0 => "Touching",
            x if x < 10.0 => &*in_band,
            _ => "Positive",
        };
        assert_eq!(
            class::<f64>(&pair, 8e3 * e, 1.0).as_deref(),
            Some(reads),
            "lean {lean}"
        );
        assert_eq!(
            class::<Interval>(&pair, 8e3 * e, 1.0).as_deref(),
            Some(reads),
            "lean {lean}, boxed"
        );
    }
}

/// **The wall that holds the edge exactly is one rule, at a station and
/// along the edge**: the jet a station reads ([`EdgeOnRow::held`]) and the
/// direction the whole-edge reader takes ([`PosedRow`]) give one normal
/// about the edge at every point, whichever way the chart holds the row;
/// and that wall runs along the edge as the edge does, to second order.
#[test]
fn a_stations_wall_is_the_whole_edges() {
    let mut rng = test_utils::fuzz::start("contact_one_rule");
    let edge = Curve3::line(
        Point3::new(0.0, OFF[0], OFF[1]),
        geom_core::UnitVec3::exact_x(),
    );
    for _ in 0..test_utils::fuzz::scaled(100) {
        let (pair, len, _) = drawn(&mut rng);
        for wall in &pair {
            let (chart, image) = (wall.chart::<f64>(), wall.image((0.0, len)));
            let row = PosedRow::of(&chart, &image, (0.0, len), band())
                .unwrap()
                .unwrap();
            for (part, leaves) in wall.joins.windows(2).zip(&row.leaves) {
                // A place in a shorter span is rounded by too much of it.
                if part[1] - part[0] < 1e-10 {
                    continue;
                }
                let s = rng.range(0.1, 0.9);
                let t = part[0] + (part[1] - part[0]) * s;
                let d = leaves.each_ref().map(|b| b.over(s, s).0[0]);
                let along = Vec3::new(1.0, 0.0, 0.0);
                let whole = along.cross(Vec3::new(d[0], d[1], d[2])).normalize();
                let whole = if row.row.flips { -whole } else { whole };
                let uv = image.eval(t);
                let jet = chart.ders(uv.x, uv.y);
                let held = EdgeOnRow::at(&image, &edge, t).unwrap().held(&jet);
                let station = held.du.cross(held.dv).normalize();
                let what = format!("{wall:?} at {t} ({})", test_utils::fuzz::replay());
                assert!(
                    (station - whole).norm() < 1e-6,
                    "{station:?}, {whole:?}: {what}"
                );
                let bends = if wall.transposed { held.dvv } else { held.duu };
                assert!(bends.norm() == 0.0, "a line's {bends:?}: {what}");
            }
        }
    }
}

/// [`class`] over a part of the walls, `x ∈ (a, b)`.
fn class_over<T: Decide>(pair: &[W; 2], (a, b): (f64, f64), reach: f64) -> Option<String> {
    let edge: Curve3<T> = Curve3::line(
        Point3::new(c(0.0), c(OFF[0]), c(OFF[1])),
        geom_core::UnitVec3::exact_x(),
    );
    let faces = pair
        .each_ref()
        .map(|w| Surface::Nurbs(std::sync::Arc::new(w.chart::<T>())));
    let mut held = Vec::new();
    for (w, f) in pair.iter().zip(&faces) {
        held.push(crate::PcurveCache::certify(w.image((a, b)), c(a), c(b), &edge, f, band()).ok()?);
    }
    let arm = geom_core::test_support::fixture_lever(c(reach));
    let got = contact_over(
        [(&faces[0], Some(&held[0])), (&faces[1], Some(&held[1]))],
        &edge,
        (c(a), c(b)),
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band(),
    )?;
    Some(match got {
        Ok(Contact::Crossing(k)) => format!("{:?}", k.sign),
        Ok(Contact::Touching) => "Touching".into(),
        Ok(Contact::Mixed { .. }) => "Mixed".into(),
        Ok(Contact::Crossings) => "Crossings".into(),
        Err(e) => format!("Err {:?}", e.predicate),
    })
}

/// The wall turned end for end, `x → len − x`.
fn mirrored(w: &W) -> W {
    let len = w.joins[w.joins.len() - 1];
    let flip = |v: &Vec<[f64; 3]>| v.iter().rev().map(|q| [-q[0], q[1], q[2]]).collect();
    W {
        joins: w.joins.iter().rev().map(|k| len - k).collect(),
        stray: flip(&w.stray),
        step: flip(&w.step),
        w1: w.w1.iter().rev().copied().collect(),
        ..w.clone()
    }
}

/// **Runs of breakpoints near the band long read alike every way**: at the
/// edge's ends and inside it, each wall's heights drawn at each, the pair
/// reads one class turned round and end for end, no other at a box, and one
/// that holds about the edge at its points. Lengths are whole multiples of a
/// power of two, so that turning end for end moves no knot by rounding.
#[test]
fn runs_of_breakpoints_read_alike_every_way() {
    let mut rng = test_utils::fuzz::start("contact_breakpoint_runs");
    let (zero, escalate) = (band().zero(), band().escalate());
    let unit = 2_f64.powi((zero / 32.0).log2().floor() as i32);
    // Which refusal is named first is no class.
    let kind = |s: String| {
        if s.starts_with("Err") {
            "Err".to_owned()
        } else {
            s
        }
    };
    let mut read = [0; 2];
    for draw in 0..test_utils::fuzz::scaled(120) {
        // One in four runs on over the edge, on one set of breakpoints that
        // the band tells apart: a touch, whatever is drawn.
        let smooth = draw % 4 == 0;
        let scale = [16.0, 40.0, 400.0][rng.below(3)];
        let len = 1_048_576.0 * unit;
        let inset = 64.0 * scale * unit;
        let near = |rng: &mut Rng, site: f64, way: f64| {
            let off = [0.0, inset + rng.below(40) as f64 * unit][rng.below(2)];
            site + way * off
        };
        let ends = (near(&mut rng, 0.0, 1.0), near(&mut rng, len, -1.0));
        let steep = rng.range(0.2, 1.0);
        let both = smooth || rng.below(4) != 0;
        let lean = if smooth {
            0.0
        } else {
            [0.0, 1.5, -1.5][rng.below(3)]
        };
        let levels: Vec<f64> = (0..4).map(|_| [0.0, steep][rng.below(2)]).collect();
        let mut shared: Option<Vec<f64>> = None;
        let mut wall = |side: f64| {
            let mut knots = vec![0.0, len];
            for base in [inset, 0.5 * len, len - inset, ends.0, ends.1] {
                for _ in 0..rng.below(4) {
                    let k = base + (rng.below(2 * scale as usize) as f64 - scale) * unit;
                    if k > 0.0 && k < len {
                        knots.push(k);
                    }
                }
            }
            knots.sort_by(f64::total_cmp);
            knots.dedup();
            if smooth {
                // Each decided past the band of the last and of both ends.
                let mut kept = vec![0.0, ends.0, ends.1, len];
                for &k in &knots {
                    if kept.iter().all(|at| (k - at).abs() > 2.0 * escalate) {
                        kept.push(k);
                    }
                }
                kept.retain(|k| knots.contains(k));
                kept.sort_by(f64::total_cmp);
                kept.dedup();
                knots = shared.get_or_insert(kept).clone();
            }
            let mut w = flat(1, &knots, side, &|_| 0.0);
            for (i, &k) in knots.iter().enumerate() {
                let part = (4.0 * k / len).min(3.0) as usize;
                let own = [0.0, steep][usize::from(rng.below(6) == 0)];
                let z = if both { levels[part] } else { own };
                w.step[i][2] = side * z + if side < 0.0 { lean } else { 0.0 };
            }
            w
        };
        let pair = [wall(1.0), wall(-1.0)];
        let Some(got) = class_over::<f64>(&pair, ends, 1.0).map(kind) else {
            continue;
        };
        let what = format!("{pair:?} over {ends:?} ({})", test_utils::fuzz::replay());
        assert!(!smooth || got == "Touching", "{got} of one wall: {what}");
        let round = [pair[1].clone(), pair[0].clone()];
        let round = kind(class_over::<f64>(&round, ends, 1.0).unwrap());
        assert_eq!(got, turned(&round), "turned round: {what}");
        let back = pair.each_ref().map(mirrored);
        let back = class_over::<f64>(&back, (len - ends.1, len - ends.0), 1.0).map(kind);
        assert_eq!(Some(&got), back.as_ref(), "end for end: {what}");
        if !definite(&got) {
            continue;
        }
        read[usize::from(got == "Touching")] += 1;
        if let Some(boxed) = class_over::<Interval>(&pair, ends, 1.0) {
            assert!(!definite(&boxed) || boxed == got, "boxed {boxed}: {what}");
        }
        let charts = [pair[0].chart::<f64>(), pair[1].chart::<f64>()];
        let mut cuts: Vec<f64> = pair.iter().flat_map(|w| w.joins.clone()).collect();
        cuts.sort_by(f64::total_cmp);
        for part in cuts.windows(2) {
            for k in 0..5 {
                let x = part[0] + (part[1] - part[0]) * (f64::from(k) + 0.5) / 5.0;
                if x < ends.0 + 1.01 * zero || x > ends.1 - 1.01 * zero {
                    continue;
                }
                let (lo, hi) = margins(&pair, &charts, x, 1.0);
                let wrong = match got.as_str() {
                    "Positive" => hi < -1.01 * zero,
                    "Negative" => lo > 1.01 * zero,
                    _ => lo > 1.01 * escalate || hi < -1.01 * escalate,
                };
                assert!(!wrong, "{got} at {x:e}, margins {lo:e} {hi:e}: {what}");
            }
        }
    }
    assert!(read.iter().all(|&n| n > 0), "crossings, touches: {read:?}");
}

/// **A box's cuts are its every member's where the two records
/// agree**: clusters of breakpoints of three curves, each in a bracket of
/// its own, read over the box and at members drawn from it.
#[test]
fn a_boxs_cuts_are_its_members_on_one_record() {
    let mut rng = test_utils::fuzz::start("contact_box_cuts");
    let e = band().zero();
    let mut alike = 0;
    for _ in 0..test_utils::fuzz::scaled(300) {
        let width = rng.log_uniform(1e-3, 3.0) * e;
        let mut curves: Vec<Vec<(f64, f64)>> = Vec::new();
        for _ in 0..2 {
            let mut at = vec![0.0];
            for site in [0.0, 0.5, 1.0] {
                for _ in 0..rng.below(4) {
                    at.push(site + rng.range(-1.2, 1.2) * e);
                }
            }
            at.push(1.0);
            at.retain(|x| (0.0..=1.0).contains(x));
            at.sort_by(f64::total_cmp);
            at.dedup();
            // Brackets of any width, the lower and upper ends each increasing.
            let (mut lo, mut hi) = (f64::MIN, f64::MIN);
            curves.push(
                at.iter()
                    .map(|&x| {
                        lo = (x - rng.range(0.0, width)).max(lo);
                        hi = (x + rng.range(0.0, width)).max(hi);
                        (lo, hi)
                    })
                    .collect(),
            );
        }
        fn read<T: Decide>(
            curves: Vec<Vec<T>>,
        ) -> (
            Vec<(bool, Vec<Option<(usize, usize)>>)>,
            Vec<Option<Sign>>,
            usize,
        ) {
            let line = Curve3::line(
                Point3::new(c(0.0), c(0.0), c(0.0)),
                geom_core::UnitVec3::exact_x(),
            );
            let edge = EdgeSpans::of(&line, (c(0.0), c(1.0))).unwrap();
            let curves: Vec<Vec<T>> = core::iter::once(edge.breaks.clone())
                .chain(curves)
                .chain([vec![c(0.0), c(1.0)]])
                .collect();
            let bracket = geom_core::k_stats::Bracket::open();
            let cuts = cuts_along(&edge, &curves, band())
                .into_iter()
                .map(|cut| (cut.open, cut.of))
                .collect();
            let log = bracket.finish();
            (
                cuts,
                log.verdicts.iter().map(|v| Some(v.sign)).collect(),
                log.escalations.len(),
            )
        }
        let boxed = read::<Interval>(
            curves
                .iter()
                .map(|k| {
                    k.iter()
                        .map(|&(a, b)| Interval::from_bounds(a, b))
                        .collect()
                })
                .collect(),
        );
        for _ in 0..4 {
            let f = rng.range(0.0, 1.0);
            let member = read::<f64>(
                curves
                    .iter()
                    .map(|k| k.iter().map(|&(a, b)| a + (b - a) * f).collect())
                    .collect(),
            );
            let (record, cuts) = (
                boxed.1 == member.1 && boxed.2 == member.2,
                boxed.0 == member.0,
            );
            alike += usize::from(record);
            assert!(
                !record || cuts,
                "one record, two cuts: {curves:?} at {f}\n{boxed:?}\n{member:?} ({})",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(alike > 0, "no member keeps its box's record");
}

/// What a flat wall reads against one that climbs by `z`, on knots `ka` and
/// `kb` of degree `p`: at `f64`, at a point box, and over a box of the
/// climb a tenth of it wide.
fn climb(p: usize, [ka, kb]: [&[f64]; 2], z: &dyn Fn(f64) -> f64) -> [String; 3] {
    let pair = [flat(p, ka, 1.0, &|_| 0.0), flat(p, kb, -1.0, z)];
    let wide = pair.each_ref().map(|w| {
        let chart = w.chart::<Interval>();
        let climbs = |(q, at): (&Point3<Interval>, &Point3<f64>)| {
            let up = at.z - OFF[1];
            let (a, b) = (OFF[1] + 0.95 * up, OFF[1] + 1.05 * up);
            Point3::new(q.x, q.y, Interval::from_bounds(a.min(b), a.max(b)))
        };
        let at = w.chart::<f64>();
        let control = chart.control().iter().zip(at.control());
        geom::NurbsSurface::new(
            chart.knot_values_u().clone(),
            chart.knot_values_v().clone(),
            control.map(climbs).collect(),
            chart.held_weights().to_vec(),
        )
        .unwrap()
    });
    let held = "the images are certified";
    [
        class::<f64>(&pair, 1.0, 1.0).expect(held),
        class::<Interval>(&pair, 1.0, 1.0).expect(held),
        class_on(&pair, wide, 1.0, 1.0).expect(held),
    ]
}

/// `knots` read from the edge's other end.
fn from_the_end(knots: &[f64]) -> Vec<f64> {
    knots.iter().rev().map(|x| 1.0 - x).collect()
}

/// **What lies within the band of an edge's end is its vertex's** (C7): a
/// crease that closes at the end reads its sign with one or two breakpoints
/// within the band of it, on one wall or on both, at either end, at degree
/// one to three. A lean the other way that lasts no farther counts for
/// nothing. Red where the stretch before the breakpoint is read as the
/// edge's: a touch beside a crossing, a turn.
#[test]
fn a_breakpoint_within_the_band_of_an_end_is_the_vertexs() {
    let e = band().zero();
    let whole: &[f64] = &[0.0, 1.0];
    for p in 1..=3 {
        for near in [&[0.3][..], &[0.9], &[0.3, 0.6]] {
            let mut knots = vec![0.0];
            knots.extend(near.iter().map(|n| n * e));
            knots.push(1.0);
            let back = from_the_end(&knots);
            for slope in [0.3, 1.0] {
                for (first, second) in [(&knots[..], &back[..]), (whole, whole)] {
                    let got = climb(p, [first, &knots], &|x| slope * x);
                    assert_eq!(got, ["Positive"; 3], "{p}, {near:?}, {slope}");
                    // A box of the climb reads no zero at a span's far end
                    // (`work/embedsmooth/a-boxed-spans-bernstein-form-is-wide-at-its-far-end.md`).
                    let [at, point, _] = climb(p, [second, &back], &|x| slope * (1.0 - x));
                    assert_eq!([at, point], ["Positive"; 2], "{p}, {near:?}, {slope}");
                }
            }
        }
        for at in [0.5, 0.9] {
            let knots = [0.0, at * e, 1.0];
            let [f, point, _] = climb(p, [whole, &knots], &|x| if x == 0.0 { -0.7 } else { 0.7 });
            assert_eq!([f, point], ["Positive"; 2], "{p}, {at}");
        }
    }
}

/// **Where a breakpoint lies past the band of an end, the stretch before it
/// is read**: a crease is one whether that breakpoint is decided apart from
/// the end or not, and with a run of them each within the band of the next, as
/// no pairing of their pieces leans against it; and a sign that changes past
/// the band is a turn.
#[test]
fn a_breakpoint_past_the_band_of_an_end_is_read() {
    let e = band().zero();
    let whole: &[f64] = &[0.0, 1.0];
    for p in 1..=3 {
        for near in [&[1.5][..], &[5.0], &[0.6, 1.2], &[0.6, 1.2, 1.8]] {
            let mut knots = vec![0.0];
            knots.extend(near.iter().map(|n| n * e));
            knots.push(1.0);
            let got = climb(p, [whole, &knots], &|x| x);
            let [at, point, boxed] = got.each_ref().map(String::as_str);
            assert_eq!([at, point], ["Positive"; 2], "{p}, {near:?}");
            // Over a box the pairings of a run may be too wide to hold the
            // lean, and the order is what is left open.
            let open = format!("Err {:?}", ContactRead::RowOrder.erased());
            assert!(
                boxed == "Positive" || (near.len() > 1 && boxed == open),
                "{p}, {near:?}: {boxed}"
            );
        }
        for at in [11.0, 20.0] {
            let knots = [0.0, at * e, 1.0];
            assert_eq!(
                climb(p, [whole, &knots], &|x| x)[0],
                "Positive",
                "{p}, {at}"
            );
            let turn = |x: f64| if x < 0.4 * at * e { -0.7 } else { 0.7 };
            for pair in [[whole, &knots], [&knots, &knots]] {
                let [f, point, _] = climb(p, pair, &turn);
                assert_eq!([f, point], ["Mixed"; 2], "{p}, {at}");
            }
        }
    }
}
