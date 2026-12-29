//! **The read's predicates**: each a polynomial in a file's coordinates,
//! generic over [`Ring`] so `sign!` decides it exactly, and the exact
//! constructions of the few points the read builds.

use geom_core::exact::{cross, det3, dot, negv, scale, sub};

use super::arith::{Dy, Held, Ring, V, ints, pt, ratio_bounds};

/// A corner, as the file holds it (an `f32` widened exactly).
pub(crate) type P = [f64; 3];

/// **A point of a line the read reasons along**: a corner, or where the
/// segment `pos`–`neg` crosses the plane of `plane`, `pos` strictly on
/// the side its normal points to and `neg` strictly on the other.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LinePt {
    At(P),
    Cross { pos: P, neg: P, plane: [P; 3] },
}

/// **A line**: through two corners, or where two triangles' planes meet.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Line {
    Edge(P, P),
    Meet([P; 3], [P; 3]),
}

/// **A half-plane at a line**: a triangle with the line as its edge
/// line, toward its third corner; or one side of a triangle the line
/// crosses, `±(n × d)` with `n` its normal and `d` the line's direction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Half {
    Edge { on: P, third: P },
    Across { plane: [P; 3], flip: bool },
}

/// **A direction about a line**: a half-plane's, or a ray's.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Arm {
    Half(Half),
    Ray([i64; 3]),
}

/// **A ray's direction**: integer constants, or a triangle's normal.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Dir {
    Ints([i64; 3]),
    Normal([P; 3]),
}

/// **A point the read builds**, homogeneous: `num / den` with `den > 0`.
#[derive(Clone, Debug)]
pub(crate) struct HPoint {
    pub(crate) num: [Held; 3],
    pub(crate) den: Held,
}

impl HPoint {
    /// **f64 bounds on each coordinate**, from the exact point at every
    /// magnitude ([`ratio_bounds`]): what a box query about the point is
    /// built from, so the candidates it hands on are a superset of the
    /// triangles that hold the point.
    pub(crate) fn bounds(&self) -> [(f64, f64); 3] {
        core::array::from_fn(|i| ratio_bounds(&self.num[i], &self.den))
    }

    /// **A float reading of the exact point**, to report where a failure
    /// is: the middle of [`Self::bounds`], within an ulp or two of it at
    /// every magnitude. Nothing is decided on it.
    pub(crate) fn estimate(&self) -> [f64; 3] {
        self.bounds().map(|(lo, hi)| {
            if lo.is_finite() && hi.is_finite() {
                geom_core::mid_param(lo, hi)
            } else if lo.is_finite() {
                lo
            } else {
                hi
            }
        })
    }
}

pub(crate) fn normal<R: Ring>(t: &[P; 3]) -> V<R> {
    let a = pt::<R>(&t[0]);
    cross(&sub(&pt(&t[1]), &a), &sub(&pt(&t[2]), &a))
}

/// `(q − t₀) · ((t₁ − t₀) × (t₂ − t₀))`: positive where `q` is on the
/// side `t`'s normal points to.
pub(crate) fn orient<R: Ring>(t: &[P; 3], q: &P) -> R {
    let a = pt::<R>(&t[0]);
    det3(&sub(&pt(q), &a), &sub(&pt(&t[1]), &a), &sub(&pt(&t[2]), &a))
}

/// One component of `(b − a) × (c − a)`: all three zero is three
/// corners on one line.
pub(crate) fn cross_component<R: Ring>(a: &P, b: &P, c: &P, i: usize) -> R {
    let a = pt::<R>(a);
    cross(&sub(&pt(b), &a), &sub(&pt(c), &a))[i].clone()
}

/// A component of `t`'s normal.
pub(crate) fn normal_component<R: Ring>(t: &[P; 3], i: usize) -> R {
    normal::<R>(t)[i].clone()
}

/// The two axes left when `k` is dropped.
const fn kept(k: usize) -> (usize, usize) {
    match k {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    }
}

/// The orientation of `a, b, c` seen along axis `k`.
pub(crate) fn orient2<R: Ring>(k: usize, a: &P, b: &P, c: &P) -> R {
    let (i, j) = kept(k);
    let (u, v) = (sub(&pt::<R>(b), &pt(a)), sub(&pt::<R>(c), &pt(a)));
    u[i].times(&v[j]).minus(&u[j].times(&v[i]))
}

/// `(b − a) · (c − a)`: where `c` falls along `a → b`.
pub(crate) fn along_pair<R: Ring>(a: &P, b: &P, c: &P) -> R {
    let a = pt::<R>(a);
    dot(&sub(&pt(b), &a), &sub(&pt(c), &a))
}

fn line_dir<R: Ring>(l: &Line) -> V<R> {
    match l {
        Line::Edge(a, b) => sub(&pt(b), &pt(a)),
        Line::Meet(s, t) => cross(&normal::<R>(s), &normal::<R>(t)),
    }
}

/// `d · x` as `num / den`, `den > 0`.
fn line_pt<R: Ring>(l: &Line, x: &LinePt) -> (R, R) {
    let d = line_dir::<R>(l);
    match x {
        LinePt::At(p) => (dot(&d, &pt(p)), R::int(1)),
        LinePt::Cross { pos, neg, plane } => {
            let (op, on) = (orient::<R>(plane, pos), orient::<R>(plane, neg));
            let num = op
                .times(&dot(&d, &pt(neg)))
                .minus(&on.times(&dot(&d, &pt(pos))));
            (num, op.minus(&on))
        }
    }
}

/// Where `x` falls against `y` along the line's direction.
pub(crate) fn cmp_along<R: Ring>(l: &Line, x: &LinePt, y: &LinePt) -> R {
    let (nx, dx) = line_pt::<R>(l, x);
    let (ny, dy) = line_pt::<R>(l, y);
    nx.times(&dy).minus(&ny.times(&dx))
}

/// `x` against the plane of `t`, times a positive factor.
pub(crate) fn on_plane<R: Ring>(t: &[P; 3], x: &LinePt) -> R {
    match x {
        LinePt::At(p) => orient(t, p),
        LinePt::Cross { pos, neg, plane } => {
            let (op, on) = (orient::<R>(plane, pos), orient::<R>(plane, neg));
            op.times(&orient(t, neg)).minus(&on.times(&orient(t, pos)))
        }
    }
}

fn arm<R: Ring>(l: &Line, a: &Arm) -> V<R> {
    match a {
        Arm::Half(Half::Edge { on, third }) => sub(&pt(third), &pt(on)),
        Arm::Half(Half::Across { plane, flip }) => {
            let u = cross(&normal::<R>(plane), &line_dir(l));
            if *flip { negv(&u) } else { u }
        }
        Arm::Ray(r) => ints(r),
    }
}

/// `d · (a × b)`: positive where `b` is counterclockwise of `a` about
/// the line's direction, within a half turn.
pub(crate) fn turn<R: Ring>(l: &Line, a: &Arm, b: &Arm) -> R {
    det3(&line_dir::<R>(l), &arm(l, a), &arm(l, b))
}

/// The dot of `a` and `b` square to the line: positive where they point
/// the same way about it.
pub(crate) fn across_dot<R: Ring>(l: &Line, a: &Arm, b: &Arm) -> R {
    let d = line_dir::<R>(l);
    let (u, v) = (arm::<R>(l, a), arm::<R>(l, b));
    dot(&u, &v)
        .times(&dot(&d, &d))
        .minus(&dot(&u, &d).times(&dot(&v, &d)))
}

/// `n · (d × u)`: positive where turning counterclockwise across the
/// half-plane moves from behind the triangle `t` to in front of it.
pub(crate) fn jump<R: Ring>(l: &Line, h: &Half, t: &[P; 3]) -> R {
    det3(&normal::<R>(t), &line_dir(l), &arm(l, &Arm::Half(*h)))
}

fn hp<R: Ring>(o: &HPoint) -> (V<R>, R) {
    (
        [R::held(&o.num[0]), R::held(&o.num[1]), R::held(&o.num[2])],
        R::held(&o.den),
    )
}

fn dir<R: Ring>(r: &Dir) -> V<R> {
    match r {
        Dir::Ints(v) => ints(v),
        Dir::Normal(t) => normal(t),
    }
}

/// `o` against the plane of `t`, times `den > 0`.
pub(crate) fn plane_side<R: Ring>(t: &[P; 3], o: &HPoint) -> R {
    let (num, den) = hp::<R>(o);
    dot(&normal::<R>(t), &sub(&num, &scale(&pt(&t[0]), &den)))
}

/// `n · r`.
pub(crate) fn facing<R: Ring>(t: &[P; 3], r: &Dir) -> R {
    dot(&normal::<R>(t), &dir(r))
}

/// Which side of the segment `a → b` the line through `o` along `r`
/// passes, times `den² > 0`.
pub(crate) fn line_side<R: Ring>(o: &HPoint, r: &Dir, a: &P, b: &P) -> R {
    let (num, den) = hp::<R>(o);
    let a = sub(&scale(&pt(a), &den), &num);
    let b = sub(&scale(&pt(b), &den), &num);
    det3(&dir(r), &a, &b)
}

/// The orientation of three built points seen along axis `k`, times a
/// positive factor.
pub(crate) fn orient2_built<R: Ring>(k: usize, a: &HPoint, b: &HPoint, c: &HPoint) -> R {
    let (i, j) = kept(k);
    let (na, da) = hp::<R>(a);
    let (nb, db) = hp::<R>(b);
    let (nc, dc) = hp::<R>(c);
    let u = sub(&scale(&nb, &da), &scale(&na, &db));
    let v = sub(&scale(&nc, &da), &scale(&na, &dc));
    u[i].times(&v[j]).minus(&u[j].times(&v[i]))
}

fn held3(v: V<Dy>) -> [Held; 3] {
    let [a, b, c] = v;
    [Held::new(a), Held::new(b), Held::new(c)]
}

/// A corner as a built point.
pub(crate) fn corner(p: &P) -> HPoint {
    HPoint {
        num: held3(pt::<Dy>(p)),
        den: Held::new(Dy::int(1)),
    }
}

/// A point of a line, built.
pub(crate) fn built(x: &LinePt) -> HPoint {
    match x {
        LinePt::At(p) => corner(p),
        LinePt::Cross { pos, neg, plane } => {
            let (op, on) = (orient::<Dy>(plane, pos), orient::<Dy>(plane, neg));
            let num = sub(&scale(&pt::<Dy>(neg), &op), &scale(&pt(pos), &on));
            HPoint {
                num: held3(num),
                den: Held::new(op.minus(&on)),
            }
        }
    }
}

/// Where the segment `a`–`b` crosses the line `c`–`d`, seen along axis
/// `k`; `a` and `b` strictly on opposite sides of it.
pub(crate) fn crossing2(k: usize, a: &P, b: &P, c: &P, d: &P) -> HPoint {
    let (oa, ob) = (orient2::<Dy>(k, c, d, a), orient2::<Dy>(k, c, d, b));
    let (num, den) = (
        sub(&scale(&pt::<Dy>(b), &oa), &scale(&pt(a), &ob)),
        oa.minus(&ob),
    );
    let (num, den) = if den.sign().is_lt() {
        (negv(&num), den.negated())
    } else {
        (num, den)
    };
    HPoint {
        num: held3(num),
        den: Held::new(den),
    }
}

/// `Σ wᵢ pᵢ / Σ wᵢ`, `wᵢ > 0`.
pub(crate) fn weighted(points: &[&HPoint], w: &[i64]) -> HPoint {
    let exact = |h: &HPoint| -> (V<Dy>, Dy) {
        (
            [
                Dy::held(&h.num[0]),
                Dy::held(&h.num[1]),
                Dy::held(&h.num[2]),
            ],
            Dy::held(&h.den),
        )
    };
    let parts: Vec<(V<Dy>, Dy)> = points.iter().map(|h| exact(h)).collect();
    let all = parts.iter().fold(Dy::int(1), |acc, (_, d)| acc.times(d));
    let mut num = [Dy::int(0), Dy::int(0), Dy::int(0)];
    let mut total = Dy::int(0);
    for (i, (n, _)) in parts.iter().enumerate() {
        let others = parts
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .fold(Dy::int(w[i]), |acc, (_, (_, d))| acc.times(d));
        num = [
            num[0].plus(&n[0].times(&others)),
            num[1].plus(&n[1].times(&others)),
            num[2].plus(&n[2].times(&others)),
        ];
        total = total.plus(&Dy::int(w[i]));
    }
    HPoint {
        num: held3(num),
        den: Held::new(total.times(&all)),
    }
}

/// `(q − p) · (x − y)`: where `x` falls against `y` along `p → q`.
pub(crate) fn along_diff<R: Ring>(p: &P, q: &P, x: &P, y: &P) -> R {
    along_pair::<R>(p, q, x).minus(&along_pair::<R>(p, q, y))
}

/// A component of `a − b`, times `den_a · den_b`.
pub(crate) fn apart_component<R: Ring>(a: &HPoint, b: &HPoint, i: usize) -> R {
    R::held(&a.num[i])
        .times(&R::held(&b.den))
        .minus(&R::held(&b.num[i]).times(&R::held(&a.den)))
}
