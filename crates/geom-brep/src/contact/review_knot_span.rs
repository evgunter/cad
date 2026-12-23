//! Review probes of the knot-span placing (never-merge): `f64` and boxed
//! searches of the branch's reader against main's and a sampled truth.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::pedantic,
    clippy::print_stdout,
    dead_code,
    clippy::expect_used
)]

use super::review_old::{old_net_cover, old_plane_cover};
use super::*;
use geom_core::{Interval, Point3, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.f()).exp()
    }
}

/// A row along x with knots `breaks`, degree `p`, and two walls stepping
/// off it.
#[derive(Clone, Debug)]
struct Case {
    p: usize,
    breaks: Vec<f64>,
    x: Vec<f64>,
    w: Vec<f64>,
    plus: Vec<[f64; 3]>,
    minus: Vec<[f64; 3]>,
    /// The edge's ends on the row's parameter, over the carrier's (0, 1).
    ends: (f64, f64),
}

type C3 = [f64; 3];

fn chart<T: Decide>(c: &Case, step: &[C3], wide: f64) -> geom::NurbsSurface<T> {
    let nz = |k| core::num::NonZeroUsize::new(k).unwrap();
    let f = |x: f64| T::from_f64(x);
    let box_of = |x: f64| f(x) + f(wide) * f(0.0);
    let n = c.breaks.len() - 1;
    let ku = geom_core::spline::Knots::new(
        c.breaks
            .iter()
            .enumerate()
            .map(|(i, &b)| (f(b), nz(if i == 0 || i == n { c.p + 1 } else { 1 })))
            .collect(),
        c.p,
    )
    .unwrap();
    let kv = geom_core::spline::Knots::new(vec![(f(0.0), nz(2)), (f(1.0), nz(2))], 1).unwrap();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for i in 0..c.x.len() {
        control.push(Point3::new(box_of(c.x[i]), f(0.0), f(0.0)));
        control.push(Point3::new(
            f(c.x[i] + step[i][0]),
            f(step[i][1]),
            f(step[i][2]),
        ));
        weights.push(f(c.w[i]));
        weights.push(f(c.w[i]));
    }
    geom::NurbsSurface::new(ku, kv, control, weights).unwrap()
}

fn arms<T: Decide>() -> ContactArms<'static, T> {
    let arm = geom_core::test_support::fixture_lever(T::one());
    ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    }
}

fn charts_read<T: Decide>(
    (a, b): (&geom::NurbsSurface<T>, &geom::NurbsSurface<T>),
    ends: (T, T),
    span: (T, T),
    old: bool,
) -> Result<Contact<T>, Indeterminate> {
    let image = crate::Pcurve::iso_row(T::zero(), ends, span);
    let sides = [(a, &image), (b, &image)];
    let cover = if old {
        old_net_cover(sides, span, band())
    } else {
        net_cover(sides, span, band())
    };
    decide_cover(cover.expect("one row")?, arms(), None, band())
}

fn read<T: Decide>(c: &Case, old: bool) -> Result<Contact<T>, Indeterminate> {
    let f = |x| T::from_f64(x);
    let (a, b) = (chart::<T>(c, &c.plus, 0.0), chart::<T>(c, &c.minus, 0.0));
    charts_read((&a, &b), (f(c.ends.0), f(c.ends.1)), (f(0.0), f(1.0)), old)
}

fn name<T: core::fmt::Debug>(r: &Result<Contact<T>, Indeterminate>) -> String {
    match r {
        Ok(Contact::Crossing(k)) => format!("cross{:?}", k.sign),
        Ok(Contact::Touching) => "touch".into(),
        Ok(Contact::Mixed { .. }) => "mixed".into(),
        Ok(Contact::Crossings { .. }) => "jumps".into(),
        Err(e) => format!("err {:?}", e.predicate),
    }
}

/// The edge sampled: arc length from its start and the sine, along it.
fn truth(c: &Case) -> (Vec<(f64, f64)>, f64) {
    let (a, b) = (
        chart::<f64>(c, &c.plus, 0.0),
        chart::<f64>(c, &c.minus, 0.0),
    );
    let (lo, hi) = (c.ends.0.min(c.ends.1), c.ends.0.max(c.ends.1));
    let mut cuts = vec![lo];
    cuts.extend(c.breaks.iter().copied().filter(|&k| k > lo && k < hi));
    cuts.push(hi);
    let turn = if c.ends.0 < c.ends.1 { 1.0 } else { -1.0 };
    let (mut out, mut s, mut last) = (Vec::new(), 0.0, None);
    for w in cuts.windows(2) {
        for k in 0..24 {
            let u = w[0] + (w[1] - w[0]) * (f64::from(k) + 0.5) / 24.0;
            if u < c.breaks[0] || u > *c.breaks.last().unwrap() {
                continue;
            }
            let (ja, jb) = (a.ders(u, 0.0), b.ders(u, 0.0));
            if let Some(q) = last {
                s += (ja.point - q as Point3<f64>).norm();
            } else {
                s += (ja.point - a.ders(lo.max(c.breaks[0]), 0.0).point).norm();
            }
            last = Some(ja.point);
            let sine = ja
                .du
                .cross(ja.dv)
                .normalize()
                .cross(jb.du.cross(jb.dv).normalize());
            out.push((s, sine.dot(ja.du.normalize()) * turn));
        }
    }
    let end = a.ders(hi.min(*c.breaks.last().unwrap()), 0.0).point;
    if let Some(q) = last {
        s += (end - q).norm();
    }
    (out, s)
}

/// Whether a decided class is wrong by the samples: a sine past the band
/// the other way, or of the other class, more than the band from both ends.
fn wrong(c: &Case, got: &str) -> bool {
    let (samples, length) = truth(c);
    let b = band();
    let far = |s: f64| s > 1.01 * b.zero() && length - s > 1.01 * b.zero();
    let any = |f: &dyn Fn(f64) -> bool| samples.iter().any(|&(s, x)| far(s) && f(x));
    match got {
        // A sine within the band at an end is conceded (`end_read`).
        "crossPositive" => any(&|x| x < -1.01 * b.zero()),
        "crossNegative" => any(&|x| x > 1.01 * b.zero()),
        "touch" => any(&|x| x.abs() > 1.01 * b.escalate()),
        _ => false,
    }
}

fn random(r: &mut Rng, varied: bool) -> Case {
    let e = band().zero();
    let p = 1 + r.n(3);
    let spans = 1 + r.n(5);
    let size = |r: &mut Rng| match r.n(4) {
        0 => r.log(0.05 * e, 20.0 * e),
        1 => r.log(0.3 * e, e),
        _ => r.log(1e-2, 2.0),
    };
    let mut breaks = vec![0.0];
    for _ in 0..spans {
        let d = size(r);
        breaks.push(breaks.last().unwrap() + d);
    }
    let n = spans + p;
    let mut x = vec![0.0];
    for _ in 1..n {
        let d = size(r);
        x.push(x.last().unwrap() + d);
    }
    let w = (0..n)
        .map(|_| if varied { r.log(0.3, 3.0) } else { 1.0 })
        .collect();
    let kind = r.n(3);
    let (base, odd) = (0.5, r.n(n));
    let minus = (0..n)
        .map(|i| match kind {
            0 => [0.0, -1.0, base],
            1 => [0.0, -1.0, if i == odd { -base } else { base }],
            _ => [0.0, -1.0, if i == odd { base } else { 0.0 }],
        })
        .collect();
    let end = |r: &mut Rng, low: bool| {
        let k = r.n(breaks.len());
        let k = if r.n(2) == 0 {
            if low { 0 } else { breaks.len() - 1 }
        } else {
            k
        };
        match r.n(3) {
            0 => breaks[k],
            1 => {
                let d = r.log(0.1 * e, 30.0 * e);
                breaks[k] + if r.n(2) == 0 { d } else { -d }
            }
            _ => breaks[0] + (breaks[breaks.len() - 1] - breaks[0]) * r.f(),
        }
    };
    let (a, b) = (end(r, true), end(r, false));
    let (lo, hi) = (a.min(b), a.max(b));
    Case {
        p,
        plus: vec![[0.0, 1.0, 0.0]; n],
        minus,
        x,
        w,
        ends: if r.n(2) == 0 { (lo, hi) } else { (hi, lo) },
        breaks,
    }
}

#[test]
#[ignore = "a search, about a minute"]
fn review_search_f64_plain() {
    search(false);
}

#[test]
#[ignore = "a search, about a minute"]
fn review_search_f64_weighted() {
    search(true);
}

fn search(varied: bool) {
    {
        let mut table = std::collections::BTreeMap::<String, (usize, Case)>::new();
        let (mut r, mut bad, mut old_bad) = (Rng(7 + u64::from(varied)), 0, 0);
        for _ in 0..12_000 {
            let c = random(&mut r, varied);
            if c.ends.0 == c.ends.1 {
                continue;
            }
            let (new, old) = (name(&read::<f64>(&c, false)), name(&read::<f64>(&c, true)));
            let (nw, ow) = (wrong(&c, &new), wrong(&c, &old));
            old_bad += usize::from(ow);
            if nw {
                bad += 1;
                if bad < 4 {
                    println!("WRONG new {new} old {old}: {c:?} len {:e}", truth(&c).1);
                }
            }
            if new != old {
                let key = format!("{old}{} -> {new}", if ow { " (wrong)" } else { "" });
                table.entry(key).or_insert((0, c)).0 += 1;
            }
        }
        println!("varied {varied}: new wrong {bad}, old wrong {old_bad}");
        for (k, (n, c)) in &table {
            println!("{n:6}  {k}\n          e.g. {c:?} len {:e}", truth(c).1);
        }
    }
}

fn plain(breaks: Vec<f64>, x: Vec<f64>, ends: (f64, f64)) -> Case {
    let n = x.len();
    Case {
        p: 1,
        breaks,
        w: vec![1.0; n],
        plus: vec![[0.0, 1.0, 0.0]; n],
        minus: vec![[0.0, -1.0, 0.5]; n],
        x,
        ends,
    }
}

/// The named cases: an edge's end just before a knot, a slow span before
/// it and a fast one past it.
#[test]
fn review_named_cases() {
    let e = band().zero();
    let mut weighted = plain(
        vec![0.0, 1.0, 2.0],
        vec![0.0, 1.0, 1.0 + 0.6 * e],
        (0.0, 2.0),
    );
    weighted.w = vec![1.0, 1.0, 3.0];
    for (what, c) in [
        (
            "end e/2 before a knot, next span 4x as fast",
            plain(
                vec![0.0, 1.0, 2.0],
                vec![0.0, 1.0, 5.0],
                (1.0 - 0.5 * e, 2.0),
            ),
        ),
        (
            "same, next 1x",
            plain(
                vec![0.0, 1.0, 2.0],
                vec![0.0, 1.0, 2.0],
                (1.0 - 0.5 * e, 2.0),
            ),
        ),
        (
            "same, at the edge's far end",
            plain(
                vec![0.0, 1.0, 2.0],
                vec![0.0, 4.0, 5.0],
                (0.0, 1.0 + 0.5 * e),
            ),
        ),
        (
            "sliver e/2 long both ways, next 4x",
            plain(vec![0.0, 0.5 * e, 1.0], vec![0.0, 0.5 * e, 4.0], (0.0, 1.0)),
        ),
        (
            "sliver e/2 in space, 2e in parameter",
            plain(vec![0.0, 2.0 * e, 1.0], vec![0.0, 0.5 * e, 1.0], (0.0, 1.0)),
        ),
        ("sliver 0.6e long, weights 1..3", weighted),
        (
            "edge on a slow span within the band",
            plain(vec![0.0, 1.0, 2.0], vec![0.0, 0.5 * e, 1.0], (0.0, 1.0)),
        ),
        (
            "edge a metre past the row's domain",
            plain(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 2.0], (0.0, 3.0)),
        ),
        (
            "edge inside one span",
            plain(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 2.0], (0.2, 0.7)),
        ),
        (
            "edge 5e long",
            plain(vec![0.0, 1.0], vec![0.0, 1.0], (0.2, 0.2 + 5.0 * e)),
        ),
    ] {
        println!(
            "{what}: f64 old {} new {} | box old {} new {}",
            name(&read::<f64>(&c, true)),
            name(&read::<f64>(&c, false)),
            name(&read::<Interval>(&c, true)),
            name(&read::<Interval>(&c, false)),
        );
    }
    // The carrier's span run backwards.
    let c = plain(vec![0.0, 1.0], vec![0.0, 1.0], (0.0, 1.0));
    let (a, b) = (
        chart::<f64>(&c, &c.plus, 0.0),
        chart::<f64>(&c, &c.minus, 0.0),
    );
    let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
    for span in [(0.0, 1.0), (1.0, 0.0)] {
        let sides = [(&a, &image), (&b, &image)];
        let go = |cover: Option<Result<Vec<Piece<f64>>, Indeterminate>>| {
            name(
                &cover
                    .unwrap()
                    .and_then(|c| decide_cover(c, arms(), None, band())),
            )
        };
        println!(
            "span {span:?}: old {} new {}",
            go(old_net_cover(sides, span, band())),
            go(net_cover(sides, span, band()))
        );
    }
}

/// `span_length` against the sampled length of random stretches.
#[test]
fn review_the_length_bounds() {
    let mut r = Rng(3);
    let (mut worst, mut loosest) = (f64::INFINITY, 0.0_f64);
    for _ in 0..20_000 {
        let n = 2 + r.n(4);
        let w: Vec<f64> = (0..n).map(|_| r.log(1e-2, 1e2)).collect();
        let pts: Vec<[f64; 3]> = (0..n).map(|_| [r.f(), r.f(), r.f()]).collect();
        let a: BVec<f64> =
            core::array::from_fn(|k| Bern((0..n).map(|i| pts[i][k] * w[i]).collect()));
        let wb = Bern(w);
        let bound = span_length(&(a.clone(), wb.clone())).unwrap();
        let at = |t: f64| {
            let q = |b: &Bern<f64>| b.split_at(t).0.0[n - 1];
            let d = q(&wb);
            Vec3::new(q(&a[0]) / d, q(&a[1]) / d, q(&a[2]) / d)
        };
        let (s, e) = (r.f(), r.f());
        let (s, e) = (s.min(e), s.max(e));
        if e - s < 1e-3 {
            continue;
        }
        let len: f64 = (0..40)
            .map(|k| {
                let u = |k: i32| s + (e - s) * f64::from(k) / 40.0;
                (at(u(k + 1)) - at(u(k))).norm()
            })
            .sum();
        worst = worst.min(bound * (e - s) / len);
        loosest = loosest.max(bound * (e - s) / len);
    }
    println!("bound over length: least {worst}, most {loosest:e}");
    assert!(worst >= 1.0 - 1e-9);
}

/// Over a box of the wall's points, weights and the edge's ends against a
/// plane: a decided box is each member's answer.
#[test]
#[ignore = "a search, about a minute"]
fn review_search_boxed_plane() {
    let mut r = Rng(11);
    let (mut decided, mut old_decided, mut contrary, mut lost) = (0, 0, 0, Vec::new());
    let mut lost_n = 0;
    let mut gained = 0;
    for _ in 0..6_000 {
        let c = random(&mut r, true);
        if c.ends.0 == c.ends.1 {
            continue;
        }
        let e = band().zero();
        let width = if r.n(3) == 0 {
            0.0
        } else {
            r.log(1e-3 * e, 1e5 * e)
        };
        let knot_width = if r.n(2) == 0 { 0.0 } else { width * 0.1 };
        let mut jitter: Vec<[f64; 8]> = Vec::new();
        for _ in 0..3 {
            jitter.push(core::array::from_fn(
                |_| if r.n(2) == 0 { 0.0 } else { 1.0 },
            ));
        }
        // Each quantity is `q + width·s`, `s ∈ [0, 1]` one parameter per
        // kind: the points and the edge's two ends (a chart's knots and
        // weights are points by its constructor).
        fn build<T: Decide>(
            c: &Case,
            width: f64,
            kw: f64,
            s: &[T; 8],
        ) -> (geom::NurbsSurface<T>, (T, T)) {
            let f = |x: f64| T::from_f64(x);
            let nz = |k| core::num::NonZeroUsize::new(k).unwrap();
            let n = c.breaks.len() - 1;
            let ku = geom_core::spline::Knots::new(
                c.breaks
                    .iter()
                    .enumerate()
                    .map(|(i, &b)| (f(b), nz(if i == 0 || i == n { c.p + 1 } else { 1 })))
                    .collect(),
                c.p,
            )
            .unwrap();
            let kv =
                geom_core::spline::Knots::new(vec![(f(0.0), nz(2)), (f(1.0), nz(2))], 1).unwrap();
            let (mut control, mut weights) = (Vec::new(), Vec::new());
            for i in 0..c.x.len() {
                let x = f(c.x[i]) + f(width) * s[i % 2];
                let w = f(c.w[i]);
                control.push(Point3::new(x, f(0.0), f(0.0)));
                control.push(Point3::new(
                    x,
                    f(c.minus[i][1]),
                    f(c.minus[i][2]) + f(width) * s[5],
                ));
                weights.push(w);
                weights.push(w);
            }
            let ends = (f(c.ends.0) + f(kw) * s[6], f(c.ends.1) + f(kw) * s[7]);
            (
                geom::NurbsSurface::new(ku, kv, control, weights).unwrap(),
                ends,
            )
        }
        fn go<T: Decide>((wall, ends): (geom::NurbsSurface<T>, (T, T)), old: bool) -> String {
            let span = (T::zero(), T::one());
            let image = crate::Pcurve::iso_row(T::zero(), ends, span);
            let n = Vec3::new(T::zero(), T::zero(), T::one());
            let o = Point3::new(T::zero(), T::zero(), T::zero());
            let cover = if old {
                old_plane_cover((&wall, &image), (n, o), true, span, band())
            } else {
                plane_cover((&wall, &image), (n, o), true, span, band())
            };
            name(
                &cover
                    .unwrap()
                    .and_then(|c| decide_cover(c, arms(), None, band())),
            )
        }
        let whole = [Interval::from_bounds(0.0, 1.0); 8];
        let (new, old) = (
            go(build::<Interval>(&c, width, knot_width, &whole), false),
            go(build::<Interval>(&c, width, knot_width, &whole), true),
        );
        decided += usize::from(!new.starts_with("err"));
        old_decided += usize::from(!old.starts_with("err"));
        if !new.starts_with("err") {
            for s in &jitter {
                let member = go(build::<f64>(&c, width, knot_width, s), false);
                if member != new {
                    contrary += 1;
                    if contrary < 5 {
                        println!("BOX {new} member {member}: {c:?} width {width:e} at {s:?}");
                    }
                }
            }
        }
        let truly = jitter.iter().all(|s| {
            let m = go(build::<f64>(&c, width, knot_width, s), true);
            m == old
        });
        if new.starts_with("err") && !old.starts_with("err") && truly {
            lost_n += 1;
            if lost.len() < 3 {
                lost.push(format!("{old} -> {new}: {c:?} width {width:e}"));
            }
        }
        gained += usize::from(!new.starts_with("err") && old.starts_with("err"));
    }
    println!(
        "boxes decided new {decided} old {old_decided}; gained {gained}; members contrary {contrary}; lost {lost_n} {lost:#?}"
    );
}

/// The record of a decided box is its member's, name for name and sign
/// for sign, the edge's ends boxed.
#[test]
#[ignore = "a search, about a minute"]
fn review_a_boxed_record_is_its_members() {
    let mut r = Rng(23);
    let (mut both, mut differ, mut no_row) = (0, 0, [0, 0]);
    for _ in 0..4_000 {
        let varied = r.n(2) == 0;
        let c = random(&mut r, varied);
        if c.ends.0 == c.ends.1 {
            continue;
        }
        fn go<T: Decide>(c: &Case, pad: T) -> (String, Vec<String>) {
            let f = |x| T::from_f64(x);
            let (a, b) = (chart::<T>(c, &c.plus, 0.0), chart::<T>(c, &c.minus, 0.0));
            let log = geom_core::k_stats::Bracket::open();
            let got = charts_read(
                (&a, &b),
                (f(c.ends.0) + pad, f(c.ends.1) + pad),
                (f(0.0), f(1.0)),
                false,
            );
            let log = log.finish();
            (
                name(&got),
                log.verdicts
                    .iter()
                    .map(|v| format!("{} {:?}", v.predicate, v.sign))
                    .collect(),
            )
        }
        let wide = r.log(1e-4, 0.5) * band().zero();
        let (a, b) = (
            chart::<Interval>(&c, &c.plus, 0.0),
            chart::<Interval>(&c, &c.minus, 0.0),
        );
        let image = crate::Pcurve::iso_row(
            Interval::zero(),
            (Interval::zero(), Interval::one()),
            (Interval::zero(), Interval::one()),
        );
        if net_cover(
            [(&a, &image), (&b, &image)],
            (Interval::zero(), Interval::one()),
            band(),
        )
        .is_none()
        {
            no_row[usize::from(varied)] += 1;
            continue;
        }
        let boxed = go::<Interval>(&c, Interval::from_bounds(-wide, wide));
        if boxed.0.starts_with("err") {
            continue;
        }
        let member = go::<f64>(&c, 0.0);
        both += 1;
        if member != boxed {
            differ += 1;
            if differ < 4 {
                println!("BOX {boxed:?}\nMEMBER {member:?}\n{c:?}");
            }
        }
    }
    println!(
        "records compared {both}, differing {differ}; no shared row at `Interval`: unweighted {}, weighted {}",
        no_row[0], no_row[1]
    );
}

fn both_read(c: &Case, want: &str) {
    assert_eq!(name(&read::<f64>(c, false)), want, "{c:?}");
    assert_eq!(name(&read::<Interval>(c, false)), want, "{c:?}");
}

/// RED on the branch, a crossing on main: an edge that ends within the
/// band of a knot, on its far side, beside a span four times as fast. The
/// stretch before the knot is decided out, and the cut into the span past
/// it is then negative and in band at that span's length.
#[test]
fn review_an_end_just_before_a_fast_span_is_read() {
    let e = band().zero();
    let at = |x, ends| plain(vec![0.0, 1.0, 2.0], x, ends);
    both_read(
        &at(vec![0.0, 1.0, 5.0], (1.0 - 0.5 * e, 2.0)),
        "crossPositive",
    );
    both_read(
        &at(vec![0.0, 4.0, 5.0], (0.0, 1.0 + 0.5 * e)),
        "crossPositive",
    );
}

/// RED on the branch: an end span within the band in space is left out,
/// whatever its parameter length reads at its neighbour's speed (the first
/// a crossing on main, the second undecided there too).
#[test]
fn review_a_sliver_beside_a_fast_span_is_left_out() {
    let e = band().zero();
    for (knot, far) in [(0.5 * e, 4.0), (2.0 * e, 1.0)] {
        let c = plain(vec![0.0, knot, 1.0], vec![0.0, 0.5 * e, far], (0.0, 1.0));
        both_read(&c, "crossPositive");
    }
}

/// An edge that runs against the row reads the sine the other way.
#[test]
fn review_an_edge_against_the_row_reads_the_other_sign() {
    both_read(
        &plain(vec![0.0, 1.0], vec![0.0, 1.0], (1.0, 0.0)),
        "crossNegative",
    );
}

/// The way along the row is read at its fastest span: a slow span at the
/// edge's start leaves it decided.
#[test]
fn review_the_way_is_read_past_a_slow_span() {
    let c = plain(
        vec![0.0, 1.0, 2.0],
        vec![0.0, 0.5 * band().zero(), 1.0],
        (0.0, 2.0),
    );
    both_read(&c, "crossPositive");
}

/// The last piece stops at its own knot, as the first starts at its own.
#[test]
fn review_the_last_piece_stops_at_its_knot() {
    let got = spans_within(
        &[0.0, 1.0, 2.0],
        &[1.0, 1.0],
        (0.0, 1.0 + 0.5 * band().zero()),
        band(),
    );
    assert_eq!(got.unwrap().unwrap(), [(0, 0.0), (0, 1.0)]);
}
