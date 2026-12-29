//! Review draws of PR 12218: boxes of a cone against members, under this
//! branch's rule (0), `main`'s (1), and one ray's refusal ranked in a wedge (2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use super::{Cone, Dir, Fan, Material, RULE};
use geom_core::k_stats::Bracket;

use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};


fn fixture<T: Decide>(x: f64) -> T { T::from_f64(x) }
fn row<T: Decide>(v: Vec3<T>) -> Dir<T> {
    Dir::at(geom_core::UnitVec3::along(v), geom_brep::LeverBounds::Exact(geom_core::Lever::of_consumed_extent(v.norm())))
}
struct Rng(u64);
impl Rng {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 { (self.word() >> 11) as f64 / (1u64 << 53) as f64 }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.unit() }
    fn below(&mut self, n: usize) -> usize { (self.word() % n as u64) as usize }
}
fn start(name: &str) -> Rng {
    let seed = std::env::var("REVIEW_SEED").ok().and_then(|n| n.parse().ok()).unwrap_or(12218);
    println!("{name}: seed {seed}");
    Rng(seed)
}
/// `read` over the box `± half`, in the scalar of a leaf.
fn over<R>(half: f64, read: impl FnOnce(geom_core::Sym<Interval>) -> R) -> R {
    let budget = geom_core::SymBudget { max_terms: 64, max_degree: 8 };
    let x = Interval::from_bounds(-half, half);
    let symbol = geom_core::ParamSymbol::new(7);
    let read = || read(geom_core::Sym::param_over(symbol, x, -half, half));
    geom_core::sym::with_session(budget, read).0
}

type P = [f64; 3];
type Moves = (usize, usize, P);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn convex([a, b, c]: [P; 3]) -> [P; 3] {
    let [u, v, w] = [a, b, c].map(|p| Vec3::new(p[0], p[1], p[2]));
    if u.cross(v).dot(w) > 0.0 { [a, b, c] } else { [b, a, c] }
}

fn cone<T: Decide>(corners: &[[P; 3]], (i, j, by): Moves, t: T) -> Cone<T, Dir<T>> {
    let (c, o) = (fixture::<T>, Point3::origin());
    let mut fans = Vec::new();
    for (k, corner) in corners.iter().enumerate() {
        let mut far = corner.map(|p| Vec3::new(c(p[0]), c(p[1]), c(p[2])));
        if k == i {
            far[j] = far[j] + Vec3::new(c(by[0]), c(by[1]), c(by[2])) * t;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            fans.push(Fan {
                outward: far[b].cross(far[a]).normalize(),
                apex: o,
                rays: vec![row(far[b]), row(far[a])],
            });
        }
    }
    Cone::gathered(o, fans, Vec::new()).unwrap()
}

fn reads<T: Decide>(corners: &[[P; 3]], by: Moves, t: T, [x, y, z]: P) -> Option<Material> {
    let c = fixture::<T>;
    let q = row(Vec3::new(c(x), c(y), c(z)));
    cone(corners, by, t).reads_tied(q, &[], band()).ok()
}

/// The box's answer and whether it is clean, under `rule`.
fn boxed(rule: u8, corners: &[[P; 3]], by: Moves, half: f64, q: P) -> (Option<Material>, bool) {
    let env = RULE.get();
    RULE.set(rule);
    let bracket = Bracket::open();
    let got = over(half, |t| reads(corners, by, t, q));
    let log = bracket.finish();
    RULE.set(env);
    (got, !log.left_open().any())
}

/// The pose at `t`: its answer, its verdicts and what it leaves open.
fn pose<T: Decide>(rule: u8, t: T, corners: &[[P; 3]], by: Moves, q: P) -> (Option<Material>, String, Vec<String>) {
    let env = RULE.get();
    RULE.set(rule);
    let bracket = Bracket::open();
    let got = reads(corners, by, t, q);
    let log = bracket.finish();
    RULE.set(env);
    let open = log.escalations.iter().map(|e| e.predicate().to_string()).collect();
    (got, format!("{:?}", log.verdicts), open)
}

fn members(corners: &[[P; 3]], by: Moves, half: f64, q: P) -> Vec<Option<Material>> {
    (-12..=12)
        .map(|k| reads(corners, by, half * f64::from(k) / 12.0, q))
        .collect()
}

#[derive(Debug, Default)]
struct Count {
    answered: usize,
    /// By rule: clean, wrong class, a member refuses, wrong with an agreeing witness.
    by: [[usize; 4]; 3],
    /// Wrong, the witness clean with the leaf's answer and verdicts; and the leaf of no width.
    certified: [usize; 3],
    certified_zero: [usize; 3],
    /// Wrong here and not clean, or not wrong, on `main`.
    new: usize,
    /// Clean on `main` and not here.
    lost: usize,
    answers_moved: usize,
    /// At the pose alone: `f64` reads or verdicts moved from `main`'s.
    point_moved: usize,
    /// At the pose alone, answered: open at `f64` on `main`, here; open at an
    /// interval of no width on `main`, here; open there and clean at `f64` here.
    point: [usize; 5],
    /// The refusals that kept the last open.
    kept: std::collections::BTreeMap<String, usize>,
    shown: Vec<String>,
}

fn trial(n: &mut Count, corners: &[[P; 3]], by: Moves, half: f64, q: P) {
    let reads = [0, 1, 2].map(|rule| boxed(rule, corners, by, half, q));
    n.answers_moved += usize::from(reads[0].0 != reads[1].0);
    n.answered += usize::from(reads[0].0.is_some());
    let main = pose(1, 0.0_f64, corners, by, q);
    let here = pose(0, 0.0_f64, corners, by, q);
    let wide = [1, 0].map(|rule| pose(rule, Interval::from_bounds(0.0, 0.0), corners, by, q));
    n.point_moved += usize::from((main.0, &main.1) != (here.0, &here.1));
    if here.0.is_some() && wide[1].0 == here.0 {
        let parted = !wide[1].2.is_empty() && here.2.is_empty();
        let open = [&main, &here, &wide[0], &wide[1]].map(|r| !r.2.is_empty());
        for (c, is) in open.into_iter().chain([parted]).enumerate() {
            n.point[c] += usize::from(is);
        }
        if parted {
            for name in &wide[1].2 {
                *n.kept.entry(name.clone()).or_default() += 1;
            }
        }
    }
    n.lost += usize::from(reads[1].0.is_some() && reads[1].1 && !reads[0].1);
    if !reads.iter().any(|r| r.0.is_some() && r.1) {
        return;
    }
    let all = members(corners, by, half, q);
    let mut bad = [false; 3];
    for (k, (got, clean)) in reads.into_iter().enumerate() {
        if got.is_none() || !clean {
            continue;
        }
        let wrong = all.iter().any(|m| m.is_some() && *m != got);
        let refused = all.iter().any(Option::is_none);
        bad[k] = wrong || refused;
        for (c, is) in [true, wrong, refused, bad[k] && all[12] == got].into_iter().enumerate() {
            n.by[k][c] += usize::from(is);
        }
        if bad[k] {
            let rule = [0, 1, 2][k];
            let leaf = over(half, |t| pose(rule, t, corners, by, q));
            let witness = pose(rule, 0.0_f64, corners, by, q);
            let zero = over(0.0, |t| pose(rule, t, corners, by, q));
            n.certified[k] += usize::from((leaf.0, &leaf.1) == (witness.0, &witness.1) && witness.2.is_empty());
            n.certified_zero[k] += usize::from((leaf.0, &leaf.1) == (zero.0, &zero.1) && zero.2.is_empty());
        }
    }
    if bad[0] && !bad[1] {
        n.new += 1;
        if n.shown.len() < 3 {
            n.shown.push(format!("{corners:?} {by:?} ± {half:e} q {q:?}: {:?} / {all:?}", reads[0].0));
        }
    }
}

fn unit(rng: &mut Rng) -> P {
    loop {
        let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if n > 0.1 && n < 1.0 {
            return v.map(|x| x / n);
        }
    }
}

fn sum(of: &[(f64, P)]) -> P {
    [0, 1, 2].map(|i| of.iter().map(|(w, p)| w * p[i]).sum())
}

fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normal(a: P) -> P {
    let n = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    a.map(|x| x / n)
}

fn half(rng: &mut Rng) -> f64 {
    [0.1, 1.0, 2.5, 5.0, 1e2, 1e5][rng.below(6)] * rng.range(0.6, 1.4) * band().zero()
}

fn moved(rng: &mut Rng, corners: &[[P; 3]]) -> Moves {
    let (i, j) = (rng.below(corners.len()), rng.below(3));
    let by = if rng.below(2) == 0 { corners[i][j] } else { unit(rng) };
    (i, j, by)
}

fn shuffled(rng: &mut Rng, corners: &mut [[P; 3]]) {
    for corner in corners.iter_mut() {
        corner.rotate_left(rng.below(3));
    }
    for k in (1..corners.len()).rev() {
        corners.swap(k, rng.below(k + 1));
    }
}

/// `family`: 0 one thin corner, 1 a wide pair (mostly apart), 2 two that share
/// material, 3 two that touch at an edge, 4 a needle face behind the arc from
/// `q` to a reference of a pair that shares material.
fn drawn(rng: &mut Rng, family: usize) -> (Vec<[P; 3]>, P) {
    let zero = band().zero();
    let q = unit(rng);
    let wide = |rng: &mut Rng| {
        let c = unit(rng);
        let s = rng.range(0.3, 1.5);
        convex([0; 3].map(|_| sum(&[(1.0, c), (s, unit(rng))])))
    };
    let mut corners = match family {
        0 => {
            let (a, b) = (unit(rng), unit(rng));
            let n = normal(cross(a, b));
            let h = rng.range(0.5, 25.0) * zero;
            let (u, v) = (rng.range(-0.2, 1.2), rng.range(-0.2, 1.2));
            vec![convex([a, b, sum(&[(u, a), (v, b), (h, n)])])]
        }
        1 => vec![wide(rng), wide(rng)],
        2 => {
            let a = wide(rng);
            let mid = sum(&[(0.4, a[0]), (0.4, a[1]), (0.4, a[2])]);
            vec![a, convex([0; 3].map(|_| sum(&[(1.0, mid), (0.8, unit(rng))])))]
        }
        3 => {
            let a = wide(rng);
            let gap = rng.range(-1.0, 1.0) * zero * [0.0, 0.9, 5.0, 20.0][rng.below(4)];
            let edge = sum(&[(1.0, a[0]), (gap, unit(rng))]);
            let away = sum(&[(-1.0, a[1]), (-1.0, a[2])]);
            vec![a, convex([edge, sum(&[(1.0, away), (0.5, unit(rng))]), sum(&[(1.0, away), (0.5, unit(rng))])])]
        }
        _ => {
            let a = wide(rng);
            let mid = sum(&[(0.4, a[0]), (0.4, a[1]), (0.4, a[2])]);
            let b = convex([0; 3].map(|_| sum(&[(1.0, mid), (0.8, unit(rng))])));
            let e = unit(rng);
            let r = normal(cross(e, unit(rng)));
            let d = rng.range(10.5, 45.0) * zero;
            let needle = convex([r, sum(&[(1.0, r), (d, e)]), sum(&[(0.8, r), (0.7, cross(e, r))])]);
            let f = [a, b][rng.below(2)];
            let k = rng.below(3);
            let w = normal(sum(&[(1.0, f[k]), (1.0, f[(k + 1) % 3])]));
            let aside = rng.range(-20.0, 20.0) * zero;
            let q = sum(&[(-1.0, r), (aside, e), (-rng.range(0.2, 1.5), w)]);
            let mut corners = vec![a, b, needle];
            shuffled(rng, &mut corners);
            return (corners, normal(q));
        }
    };
    if family == 0 && rng.below(2) == 0 {
        let c = corners[0];
        let mid = sum(&[(-1.0, c[0]), (-1.0, c[1])]);
        corners.push(convex([0; 3].map(|_| sum(&[(1.0, mid), (0.3, unit(rng))]))));
    }
    shuffled(rng, &mut corners);
    // A quarter of the probes stand in the needle's or the sheet's way.
    let q = if rng.below(4) == 0 {
        let c = corners[0];
        normal(sum(&[(-1.0, c[0]), (rng.range(-20.0, 20.0) * zero, unit(rng)), (-rng.range(0.2, 1.5), sum(&[(0.5, c[1]), (0.5, c[2])]))]))
    } else {
        q
    };
    (corners, q)
}

pub fn review_draw() {
    let of = std::env::var("REVIEW_FAMILY").ok().and_then(|n| n.parse::<usize>().ok());
    let n: usize = std::env::var("REVIEW_DRAWS").ok().and_then(|n| n.parse().ok()).unwrap_or(20_000);
    let mut rng = start("review draw");
    for family in 0..5 {
        if of.is_some_and(|of| of != family) { continue; }
        let mut count = Count::default();
        for _ in 0..n {
            let (corners, q) = drawn(&mut rng, family);
            let by = moved(&mut rng, &corners);
            trial(&mut count, &corners, by, half(&mut rng), q);
        }
        println!("family {family}: {count:?}");
    }
}

/// The two corners about `+x` that share material, and a needle face up `z`,
/// `wide` ε across, its third ray to `side`; `q` is where the arc to the first
/// reference passes `aside` ε beside the needle's first ray run back.
fn behind_a_needle(wide: f64, side: f64, aside: f64) -> ([[P; 3]; 3], P, Moves) {
    let e = Tol::witness().eps();
    let a = convex([[1.0, 0.5, 0.1], [1.0, -0.2, 0.8], [1.0, 0.1, -0.7]].map(normal));
    let b = convex([[1.0, 0.6, 0.5], [1.0, -0.2, 0.3], [1.0, 0.2, 1.1]].map(normal));
    let needle = [[0.0, 0.0, 1.0], [0.0, wide * e, 1.0], [side * 0.7, 0.0, 0.8]];
    let turned = convex(needle);
    // The first face of the first corner runs between its rays 0 and 1.
    let w = normal(sum(&[(1.0, a[0]), (1.0, a[1])]));
    let q = normal(sum(&[(1.0, [0.0, aside * e, -1.0]), (-0.8, w)]));
    ([a, b, turned], q, (0, 0, [0.0, 1.0, 0.0]))
}

/// **A reference that a member answers by goes off the record**, where one ray
/// of a wedge is in band throughout and is the one named, and the other, that
/// only straddles, decides a member's point out of the wedge.
pub fn a_member_answers_by_a_reference_that_went() {
    let e = Tol::witness().eps();
    for side in [1.0, -1.0] {
        for (wide, aside) in [(33.0, -10.0), (38.0, -15.0), (37.5, -15.0), (38.5, -15.0), (28.0, -5.0)] {
            for half in [1.0, 4.0, 8.0] {
                let (corners, q, by) = behind_a_needle(wide, side, aside);
                let rules = [0, 1, 2, 12].map(|rule| boxed(rule, &corners, by, half * e, q));
                let all = members(&corners, by, half * e, q);
                let mut n = Count::default();
                trial(&mut n, &corners, by, half * e, q);
                println!("side {side} wide {wide} aside {aside} ± {half}: here {:?} main {:?} ranked {:?} whole run {:?} / {:?}, new {} by {:?} certified {:?} {:?}", rules[0], rules[1], rules[2], rules[3], all, n.new, n.by, n.certified, n.certified_zero);
                if half == 0.0 {
                    println!("  f64 main {:?}", open(1, 0.0_f64, &corners, by, q));
                    println!("  f64 here {:?}", open(0, 0.0_f64, &corners, by, q));
                    println!("  iv main {:?}", open(1, Interval::from_bounds(0.0, 0.0), &corners, by, q));
                }
                println!("  iv here {:?}", over(half * e, |t| open(0, t, &corners, by, q)));
            }
        }
    }
}

fn open<T: Decide>(rule: u8, t: T, corners: &[[P; 3]], by: Moves, q: P) -> Vec<String> {
    let env = RULE.get();
    RULE.set(rule);
    let bracket = Bracket::open();
    let _ = reads(corners, by, t, q);
    let log = bracket.finish();
    RULE.set(env);
    log.escalations.iter().map(|e| format!("{} {:?} {}", e.predicate(), e.source.margin, e.source.terminal_sliver)).collect()
}

/// What the needle family leaves open at a point.
pub fn what_is_left_at_a_point() {
    let mut rng = start("left at a point");
    let mut shown = 0;
    for _ in 0..200 {
        let (corners, q) = drawn(&mut rng, 4);
        let by = (0, 0, [0.0; 3]);
        let zero = Interval::from_bounds(0.0, 0.0);
        let (f, i) = (open(0, 0.0_f64, &corners, by, q), open(0, zero, &corners, by, q));
        if f.is_empty() && !i.is_empty() && shown < 6 {
            shown += 1;
            println!("{corners:?} {q:?} {:?}\n  main f64 {:?}\n  iv {i:?}", reads(&corners, by, 0.0_f64, q), open(1, 0.0_f64, &corners, by, q));
        }
    }
}
