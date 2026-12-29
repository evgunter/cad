//! Review draws of PR 12218: boxes of a cone against members, under this
//! branch's rule (0), `main`'s (1), and one ray's refusal ranked in a wedge (2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use super::{Cone, Dir, Fan, Material, Picture, RULE};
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
                rays: if MID.get() { vec![row(far[b]), row((far[a] + far[b]) * c(0.5)), row(far[a])] } else { vec![row(far[b]), row(far[a])] },
            });
        }
    }
    Cone::gathered(o, fans, Vec::new()).unwrap()
}

fn reads<T: Decide>(corners: &[[P; 3]], by: Moves, t: T, [x, y, z]: P) -> Option<Material> {
    let c = fixture::<T>;
    let q = row(Vec3::new(c(x), c(y), c(z)));
    { let c = cone(corners, by, t); c.reads_with(q, &[], (&[], &[]), super::ConeReading::ByApexes(band()), Cone::end_on_sheets).ok() }
}

type Read = (Option<Material>, geom_core::k_stats::Recorded);

fn pose<T: Decide>(rule: u8, t: T, corners: &[[P; 3]], by: Moves, q: P) -> Read {
    let env = RULE.get();
    RULE.set(rule);
    let bracket = Bracket::open();
    let got = reads(corners, by, t, q);
    let log = bracket.finish();
    RULE.set(env);
    (got, log)
}

/// Its verdicts and its marks.
fn said(r: &Read) -> String {
    let v: Vec<_> = r.1.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
    let m: Vec<_> = r.1.marks.iter().map(|m| (m.site, m.item)).collect();
    format!("{v:?} {m:?}")
}

const RULES: [u8; 5] = [0, 1, 2, 3, 4];
std::thread_local! { static MID: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

#[derive(Debug, Default)]
struct Count {
    answered: usize,
    /// By rule: clean; a member of another class; one that refuses; either, and
    /// the witness has the box's answer and record with nothing open; clean, and
    /// the witness has its answer on another record; clean, and a member has.
    by: [[usize; 6]; 5],
    new: usize,
    lost: usize,
    /// Answers moved from `First`'s, over the box; at a point; verdicts at a point.
    moved: [usize; 3],
    /// Clean at the point and open at the leaf of no width: here, under `First`.
    zero: [usize; 2],
    shown: Vec<String>,
}

fn trial(n: &mut Count, corners: &[[P; 3]], by: Moves, half: f64, q: P) {
    let boxes = RULES.map(|rule| over(half, |t| pose(rule, t, corners, by, q)));
    let at = RULES.map(|rule| pose(rule, 0.0_f64, corners, by, q));
    n.moved[0] += usize::from(boxes[0].0 != boxes[1].0);
    n.moved[1] += usize::from(at[0].0 != at[1].0);
    n.moved[2] += usize::from(said(&at[0]) != said(&at[1]));
    for k in 0..2 {
        let zero = over(0.0, |t| pose(RULES[k], t, corners, by, q));
        n.zero[k] += usize::from(at[k].0.is_some() && !at[k].1.left_open().any() && zero.1.left_open().any());
    }
    n.answered += usize::from(boxes[0].0.is_some());
    let clean = |r: &Read| r.0.is_some() && !r.1.left_open().any();
    n.lost += usize::from(clean(&boxes[1]) && !clean(&boxes[0]));
    let mut bad = [false; 5];
    for (k, got) in boxes.iter().enumerate() {
        if !clean(got) {
            continue;
        }
        let all: Vec<Read> = (-12..=12)
            .map(|m| pose(RULES[k], half * f64::from(m) / 12.0, corners, by, q))
            .collect();
        let wrong = all.iter().any(|m| m.0.is_some() && m.0 != got.0);
        let refused = all.iter().any(|m| m.0.is_none());
        let own = said(got);
        let agrees = at[k].0 == got.0 && said(&at[k]) == own && !at[k].1.left_open().any();
        let parted = at[k].0 == got.0 && said(&at[k]) != own;
        let member = all.iter().any(|m| m.0 == got.0 && said(m) != own);
        bad[k] = wrong || refused;
        for (c, is) in [true, wrong, refused, bad[k] && agrees, parted, member].into_iter().enumerate() {
            n.by[k][c] += usize::from(is);
        }
        if k == 0 && ((bad[0] && agrees) || (parted && std::env::var("SHOW").is_ok())) && n.shown.len() < 4 {
            let of: Vec<_> = all.iter().map(|m| m.0).collect();
            n.shown.push(format!("{corners:?} {by:?} ± {half:e} q {q:?}: {:?} / {of:?} agrees {agrees} parted {parted} member {member}\n  box {own}\n  wit {}", got.0, said(&at[k])));
        }
    }
    n.new += usize::from(bad[0] && !bad[1]);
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
    for family in 0..10 {
        if of.is_some_and(|of| of != family) { continue; }
        let mut count = Count::default();
        for _ in 0..n {
            if family >= 7 {
                MID.set(family == 8);
                let (corners, q, by, half) = if family == 7 { on_a_plane(&mut rng) } else { past_a_ray(&mut rng) };
                trial(&mut count, &corners, by, half, q);
                MID.set(false);
                continue;
            }
            if family >= 5 {
                let (corners, q, by, half) = beside_an_edge(&mut rng, family == 6);
                trial(&mut count, &corners, by, half, q);
                continue;
            }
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

/// A first corner whose first face's reference `w` runs along the first ray of a
/// short face of a second, off its plane by `up` and off the ray by `aside`. The
/// box turns that ray in its plane (`length`: so that some members have `w` on
/// the face and read its side over the face's run, and the rest off it and read
/// it out at the probe), or moves another ray.
fn beside_an_edge(rng: &mut Rng, length: bool) -> (Vec<[P; 3]>, P, Moves, f64) {
    let e = Tol::witness().eps();
    let short = [0.05, 0.1, 0.3, 1.0][rng.below(4)];
    let (up, aside) = if length {
        (rng.range(-1.0, 1.0) * 12.0 * e / short, 0.0)
    } else {
        ([0.0, 0.5, 5.0][rng.below(3)] * e, rng.range(-12.0, 12.0) * e / short)
    };
    let w = normal([1.0, aside, up]);
    let u = normal(cross(w, unit(rng)));
    let long = 3.0;
    let ends = [1.0, -1.0].map(|s| sum(&[(long, normal(sum(&[(1.0, w), (0.5 * s, u)])))]));
    let first = convex([ends[0], ends[1], sum(&[(2.0, unit(rng))])]);
    let edge = [short, 0.0, 0.0];
    let side = [1.0, -1.0][rng.below(2)];
    let mut second = convex([edge, [short * rng.range(-0.5, 0.8), side * short * rng.range(0.4, 1.2), 0.0], unit(rng)]);
    if rng.below(4) == 0 {
        second.rotate_left(rng.below(3));
    }
    let q = unit(rng);
    let half = [1e-3, 1.0, 5.0, 1e3, 1e5, 1e6][rng.below(6)] * rng.range(0.5, 1.5) * e;
    let half = half.min(0.05);
    let j = (0..3).find(|&j| second[j] == edge).unwrap();
    let by = if length || rng.below(2) == 0 {
        (1, j, [0.0, 1.0, 0.0])
    } else {
        (rng.below(2), rng.below(3), unit(rng))
    };
    (vec![first, second], q, by, half)
}

pub fn needles() {
    let e = Tol::witness().eps();
    let mut n = Count::default();
    for side in [1.0, -1.0] {
        for (wide, aside) in [(33.0, -10.0), (38.0, -15.0), (37.5, -15.0), (38.5, -15.0), (28.0, -5.0), (28.0, -2.0), (24.0, 0.0)] {
            for half in [1e-3, 0.3, 1.0, 2.0, 4.0, 8.0, 20.0] {
                let (corners, q, by) = behind_a_needle(wide, side, aside);
                trial(&mut n, &corners, by, half * e, q);
            }
        }
    }
    println!("needles: {n:?}");
}

/// The clean and wrong pose of family 5, at 1e-6.
pub fn found() {
    let corners = [[[2.6826752751784104, -1.0596346561183763, -0.8248804540655161], [2.6838878337921646, 1.0572408468854417, 0.8240072132355131], [-0.458638664414073, -0.7490980554121272, 1.7968034613953316]], [[-0.05884839662175889, 0.9578018717113095, 0.28134043570265566], [0.0027583996483808663, -0.03171798324262352, 0.0], [0.05, 0.0, 0.0]]];
    let by = (1, 2, [0.0, 1.0, 0.0]);
    let half = 1.0931958991545047e-3;
    let q = [-0.5572673497474993, 0.8273278667804089, -0.07058117138427508];
    fn show(name: &str, r: &Read) {
        println!("{name}: {:?} {}", r.0, said(r));
        for e in &r.1.escalations { println!("    esc {} terminal {:?}", e.predicate(), e.source); }
    }
    fn closes<T: Decide>(t: T, corners: &[[P; 3]], by: Moves) -> (Option<bool>, bool) {
        let b = Bracket::open();
        let ok = cone(corners, by, t).closes(super::ConeReading::ByApexes(band()));
        (ok, b.finish().left_open().any())
    }
    for rule in [0, 1] {
        show(&format!("rule {rule} box"), &over(half, |t| pose(rule, t, &corners, by, q)));
        for k in [-12.0, -6.0, -1.0, -0.1, 0.0, 0.1, 1.0, 12.0] {
            show(&format!("rule {rule} at {k}"), &pose(rule, half * k / 12.0, &corners, by, q));
        }
    }
    println!("closes box {:?}", over(half, |t| closes(t, &corners, by)));
    for k in [-12.0, 0.0, 12.0] { println!("closes {k} {:?}", closes(half * k / 12.0, &corners, by)); }
}

/// Two corners with a face each about one plane, `q` about it outside both.
fn on_a_plane(rng: &mut Rng) -> (Vec<[P; 3]>, P, Moves, f64) {
    let e = Tol::witness().eps();
    let mut off = |rng: &mut Rng| rng.range(-1.0, 1.0) * [0.0, 0.9, 5.0, 14.0][rng.below(4)] * e;
    let mut corner = |rng: &mut Rng, at: f64| {
        let (a, b) = (at, at + rng.range(0.4, 1.5));
        let up = [1.0, -1.0][rng.below(2)];
        convex([[a.cos(), a.sin(), off(rng)], [b.cos(), b.sin(), off(rng)], [rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), up]])
    };
    let mut corners = vec![corner(rng, 0.0), corner(rng, 2.0)];
    shuffled(rng, &mut corners);
    let at = rng.range(0.0, 6.283);
    let h = rng.range(-1.0, 1.0) * [0.9, 5.0, 14.0, 1e8][rng.below(4)] * e;
    let q = normal([at.cos(), at.sin(), h.clamp(-0.5, 0.5)]);
    let by = moved(rng, &corners);
    (corners, q, by, half(rng))
}

/// Two corners, the arc from the first reference passing within some ε of a
/// ray of a face of the other: a bound, or the one between its two wedges.
fn past_a_ray(rng: &mut Rng) -> (Vec<[P; 3]>, P, Moves, f64) {
    let e = Tol::witness().eps();
    let family = 1 + rng.below(2);
    let (corners, _) = drawn(rng, family);
    let c = cone(&corners, (0, 0, [0.0; 3]), 0.0_f64);
    let (a, b) = c.sectors[0].wedges[0];
    let any = row(Vec3::new(0.3, 0.4, 0.5));
    let first = a.references(b, Point3::origin(), any, super::ArcReach::Near).into_iter().flatten().next();
    let w = first.expect("a reference").unit().get();
    let s = &corners[1];
    let j = rng.below(3);
    let r = if MID.get() && rng.below(3) > 0 { sum(&[(0.5, s[j]), (0.5, s[(j + 1) % 3])]) } else { s[j] };
    let aside = rng.range(-25.0, 25.0) * e;
    let q = normal(sum(&[(1.0, normal(r)), (aside, unit(rng)), (-rng.range(0.1, 1.5), [w.x, w.y, w.z])]));
    let by = if rng.below(2) == 0 { moved(rng, &corners) } else { (1, (j + 2) % 3, unit(rng)) };
    let half = if rng.below(4) == 0 { rng.range(0.001, 0.4) } else { half(rng) };
    (corners, q, by, half)
}

/// The aimed poses, over the turn of the first reading.
pub fn aimed() {
    let e = Tol::witness().eps();
    for (short, up, half) in [(0.05, 5.0, 1e-3), (0.05, 5.0, 1e-4), (0.1, 3.0, 1e-3), (0.3, 5.0, 1e-3), (0.3, 5.0, 1e-5)] {
        for flip in [1.0, -1.0] {
            let s = up * e / short * flip;
            for rest in [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
                let mut n = Count::default();
                let first = convex([[2.0, 1.0, 1.0 + 2.0 * s], [2.0, -1.0, -1.0 + 2.0 * s], [0.5, 2.0 * rest[0], -1.0 * rest[0]]]);
                let second = convex([[short, 0.0, 0.0], [0.0, short * rest[1], 0.0], [0.3, 0.2, 1.0]]);
                let j = (0..3).find(|&j| second[j] == [short, 0.0, 0.0]).unwrap();
                let mut rng = start_quiet();
                for _ in 0..200 {
                    let q = unit(&mut rng);
                    trial(&mut n, &[first, second], (1, j, [0.0, 1.0, 0.0]), half, q);
                }
                println!("aimed {short} {up} {half} {flip} {rest:?}: {:?} {:?}", n.by[0], n.by[1]);
                for s in n.shown.iter().take(1) { println!("   {s}"); }
            }
        }
    }
}
fn start_quiet() -> Rng { Rng(5) }
