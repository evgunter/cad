//! One constraint vocabulary, with its equations written once over `Num`, and
//! the translation of each constraint to ezpz. Every residual is in length units.
use crate::num::*;
use ezpz::datatypes::inputs::*;
use ezpz::datatypes::{Angle, AngleKind};
use ezpz::{Constraint as E, ConstraintRequest, LineSide};

/// A point is the index of its x variable; its y is the next one.
pub type P = usize;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum C {
    Fix(usize, f64),
    EqS(usize, usize),
    Hor(P, P),
    Ver(P, P),
    HDist(P, P, f64),
    VDist(P, P, f64),
    Dist(P, P, f64),
    Arc(P, P, P),
    ArcR(P, P, P, f64),
    EqLen(P, P, P, P),
    Par(P, P, P, P),
    Perp(P, P, P, P),
    Ang(P, P, P, P, f64),
    /// signed distance of the point from the line a→b, left positive
    PLD(P, P, P, f64),
    /// line a→b tangent to the circle (centre, radius variable) on its left
    TanL(P, P, P, usize),
    /// |pq| equals the variable
    DistV(P, P, usize),
}
use C::*;

impl C {
    pub fn vars(&self) -> Vec<usize> {
        let p = |ps: &[usize]| ps.iter().flat_map(|&q| [q, q + 1]).collect::<Vec<_>>();
        let mut v = match *self {
            Fix(a, _) => vec![a],
            EqS(a, b) => vec![a, b],
            Hor(a, b) | VDist(a, b, _) => vec![a + 1, b + 1],
            Ver(a, b) | HDist(a, b, _) => vec![a, b],
            Dist(a, b, _) => p(&[a, b]),
            Arc(a, b, c) | ArcR(a, b, c, _) | PLD(a, b, c, _) => p(&[a, b, c]),
            EqLen(a, b, c, d) | Par(a, b, c, d) | Perp(a, b, c, d) | Ang(a, b, c, d, _) => {
                p(&[a, b, c, d])
            }
            TanL(a, b, c, r) => [p(&[a, b, c]), vec![r]].concat(),
            DistV(a, b, r) => [p(&[a, b]), vec![r]].concat(),
        };
        v.sort();
        v.dedup();
        v
    }
    pub fn dim(&self) -> usize {
        if matches!(self, ArcR(..)) { 2 } else { 1 }
    }
    /// The constraint's dimension, or 0.
    pub fn dim_value(&self) -> f64 {
        match *self {
            Fix(_, v)
            | HDist(_, _, v)
            | VDist(_, _, v)
            | Dist(_, _, v)
            | ArcR(_, _, _, v)
            | Ang(_, _, _, _, v)
            | PLD(_, _, _, v) => v,
            _ => 0.0,
        }
    }
    pub fn with_dim(self, v: f64) -> C {
        match self {
            Fix(a, _) => Fix(a, v),
            HDist(a, b, _) => HDist(a, b, v),
            VDist(a, b, _) => VDist(a, b, v),
            Dist(a, b, _) => Dist(a, b, v),
            ArcR(a, b, c, _) => ArcR(a, b, c, v),
            Ang(a, b, c, d, _) => Ang(a, b, c, d, v),
            PLD(a, b, c, _) => PLD(a, b, c, v),
            c => c,
        }
    }
    /// The equations at the assignment `x` with the dimension `v`.
    pub fn eval<S: Num>(&self, x: &impl Fn(usize) -> S, v: S, out: &mut [S]) {
        let d = |a: P, b: P| (x(b) - x(a), x(b + 1) - x(a + 1));
        let len = |(u, v): (S, S)| (u.sq() + v.sq()).sqrt();
        let half = S::c(0.5);
        // The rotation by the wanted angle is undone on the second line, as ezpz does.
        let ang = |a: P, b: P, c: P, e: P, co: S, si: S| {
            let (u, v) = (d(a, b), d(c, e));
            let w = (co * v.0 + si * v.1, co * v.1 - si * v.0);
            (u.0 * w.1 - u.1 * w.0) / ((len(u) + len(v)) * half)
        };
        out[0] = match *self {
            Fix(a, _) => x(a) - v,
            EqS(a, b) => x(a) - x(b),
            Hor(a, b) => x(a + 1) - x(b + 1),
            Ver(a, b) => x(a) - x(b),
            HDist(a, b, _) => x(b) - x(a) - v,
            VDist(a, b, _) => x(b + 1) - x(a + 1) - v,
            Dist(a, b, _) => len(d(a, b)) - v,
            Arc(c, s, e) => len(d(c, s)) - len(d(c, e)),
            ArcR(c, s, e, _) => {
                out[1] = len(d(c, e)) - v;
                len(d(c, s)) - v
            }
            EqLen(a, b, c, e) => len(d(a, b)) - len(d(c, e)),
            Par(a, b, c, e) => {
                let (u, v) = (d(a, b), d(c, e));
                (u.0 * v.1 - u.1 * v.0) / ((len(u) + len(v)) * half)
            }
            Perp(a, b, c, e) => {
                let (u, v) = (d(a, b), d(c, e));
                (u.0 * v.0 + u.1 * v.1) / ((len(u) + len(v)) * half)
            }
            Ang(a, b, c, e, _) => {
                let (co, si) = v.cos_sin();
                ang(a, b, c, e, co, si)
            }
            PLD(q, a, b, _) => {
                let (u, w) = (d(a, b), d(a, q));
                (u.0 * w.1 - u.1 * w.0) / len(u) - v
            }
            TanL(a, b, c, r) => {
                let (u, w) = (d(a, b), d(a, c));
                (u.0 * w.1 - u.1 * w.0) / len(u) - x(r)
            }
            DistV(a, b, r) => len(d(a, b)) - x(r),
        };
    }
    pub fn to_ezpz(&self) -> E {
        let p = |q: P| DatumPoint::new_xy(q as u32, q as u32 + 1);
        let l = |a: P, b: P| DatumLineSegment::new(p(a), p(b));
        let arc = |c: P, s: P, e: P| DatumCircularArc {
            center: p(c),
            start: p(s),
            end: p(e),
        };
        match *self {
            Fix(a, v) => E::Fixed(a as u32, v),
            EqS(a, b) => E::ScalarEqual(a as u32, b as u32),
            Hor(a, b) => E::Horizontal(l(a, b)),
            Ver(a, b) => E::Vertical(l(a, b)),
            HDist(a, b, v) => E::HorizontalDistance(p(b), p(a), v),
            VDist(a, b, v) => E::VerticalDistance(p(b), p(a), v),
            Dist(a, b, v) => E::Distance(p(a), p(b), v),
            Arc(c, s, e) => E::Arc(arc(c, s, e)),
            ArcR(c, s, e, r) => E::ArcRadius(arc(c, s, e), r),
            EqLen(a, b, c, d) => E::LinesEqualLength(l(a, b), l(c, d)),
            Par(a, b, c, d) => E::lines_parallel([l(a, b), l(c, d)]),
            Perp(a, b, c, d) => E::lines_perpendicular([l(a, b), l(c, d)]),
            Ang(a, b, c, d, t) => {
                E::LinesAtAngle(l(a, b), l(c, d), AngleKind::Other(Angle::from_radians(t)))
            }
            PLD(q, a, b, v) => E::PointLineDistance(p(q), l(a, b), v),
            TanL(a, b, c, r) => E::LineTangentToCircle(
                l(a, b),
                DatumCircle {
                    center: p(c),
                    radius: DatumDistance::new(r as u32),
                },
                LineSide::Left,
            ),
            DistV(a, b, r) => E::DistanceVar(p(a), p(b), DatumDistance::new(r as u32)),
        }
    }
    pub fn request(&self) -> ConstraintRequest {
        ConstraintRequest::highest_priority(self.to_ezpz())
    }
}

pub fn rows(cs: &[C]) -> usize {
    cs.iter().map(|c| c.dim()).sum()
}
pub fn residual<S: Num>(cs: &[C], x: &[S]) -> Vec<S> {
    let mut out = vec![S::c(0.0); rows(cs)];
    let mut k = 0;
    for c in cs {
        c.eval(&|i| x[i], S::c(c.dim_value()), &mut out[k..k + c.dim()]);
        k += c.dim();
    }
    out
}
/// Residuals and the dense Jacobian, row by row.
pub fn jacobian<S: Num>(cs: &[C], x: &[S]) -> (Vec<S>, Vec<Vec<S>>) {
    let (mut r, mut j) = (Vec::new(), Vec::new());
    for c in cs {
        let vs = c.vars();
        let get = |i: usize| {
            let mut g = [S::c(0.0); N];
            g[vs.iter().position(|&v| v == i).unwrap()] = S::c(1.0);
            Du { v: x[i], g }
        };
        let mut out = [Du::<S>::c(0.0); 2];
        c.eval(&get, Du::c(c.dim_value()), &mut out);
        for o in &out[..c.dim()] {
            let mut row = vec![S::c(0.0); x.len()];
            for (k, &v) in vs.iter().enumerate() {
                row[v] = o.g[k];
            }
            r.push(o.v);
            j.push(row);
        }
    }
    (r, j)
}
pub fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |m, x| {
        if x.is_nan() {
            f64::INFINITY
        } else {
            m.max(x.abs())
        }
    })
}
