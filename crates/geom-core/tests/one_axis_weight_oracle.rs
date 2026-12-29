//! **A cell's first partials hold the exact quotient, whatever axis its
//! weight varies on** (`spline::derivative`'s module docs, "A weight that
//! varies along one axis alone"), against exact rationals and none of the
//! module's own arithmetic.
//!
//! The other oracle for these readings
//! (`spline::derivative::tests::a_cut_quotient_holds_the_sampled_derivative_over_its_region`)
//! evaluates in `f64` within a tolerance, at degrees 1 to 3 on a Bézier
//! span with weights over a factor of 25. Here `S_u` and `S_v` are exact:
//! de Boor over the whole knot vector on value-and-derivative pairs of
//! rationals, and the quotient rule on them, so there is no tolerance.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cmp::Ordering;

use crate::exact_q::Q;
use geom_core::spline::{
    AxisCut, CellAxis, CellBlock, CellFirstQuotients, KnotVector, QuotientPiece,
    cell_first_quotients, cell_second_quotients_and_ruled,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Real};
use test_utils::fuzz::Rng;

/// A value and its derivative.
type D = (Q, Q);

fn q(x: f64) -> Q {
    Q::from_f64(x)
}

/// `Σ N_i(t)·c_i` and its derivative over span `s` of `knots` at degree
/// `p`, by de Boor's recurrence on pairs; `c` is the span's window.
fn de_boor(knots: &[f64], s: usize, p: usize, c: &[D], t: &Q) -> D {
    let mut d = c.to_vec();
    for r in 1..=p {
        for j in (r..=p).rev() {
            let (lo, hi) = (q(knots[j + s - p]), q(knots[j + 1 + s - r]));
            let width = hi.sub(&lo);
            let (a, da) = (t.sub(&lo).div(&width), q(1.0).div(&width));
            let (x, y) = (d[j - 1].clone(), d[j].clone());
            let step = y.0.sub(&x.0);
            d[j] = (
                x.0.add(&a.mul(&step)),
                x.1.add(&da.mul(&step)).add(&a.mul(&y.1.sub(&x.1))),
            );
        }
    }
    d[p].clone()
}

struct Cell {
    ku: KnotVector,
    kv: KnotVector,
    /// The span's index along each axis.
    at: (usize, usize),
    points: Vec<[f64; 3]>,
    weights: Vec<f64>,
}

impl Cell {
    fn span(k: &KnotVector, s: usize) -> (f64, f64) {
        (k.knots()[s], k.knots()[s + 1])
    }

    fn quotients(&self) -> CellFirstQuotients<Interval> {
        let held = |k: &KnotVector| -> Vec<Interval> {
            k.knots().iter().map(|&x| Interval::from_f64(x)).collect()
        };
        let (hu, hv) = (held(&self.ku), held(&self.kv));
        let points: Vec<[Interval; 3]> = self
            .points
            .iter()
            .map(|p| p.map(Interval::from_f64))
            .collect();
        let weights: Vec<Interval> = self
            .weights
            .iter()
            .map(|&w| Interval::from_f64(w))
            .collect();
        cell_first_quotients(
            (
                CellAxis::Span(self.ku.span(self.at.0).unwrap(), &hu),
                CellAxis::Span(self.kv.span(self.at.1).unwrap(), &hv),
            ),
            CellBlock::points_about(&points, &weights, self.points[0]),
        )
        .unwrap()
    }

    /// `S_u` and `S_v` over the whole of a ruled block, and the frame its
    /// vanishing rulings leave, each as one piece.
    fn ruled(&self) -> [[QuotientPiece<Interval, 3>; 2]; 2] {
        let held = |k: &KnotVector| -> Vec<Interval> {
            k.knots().iter().map(|&x| Interval::from_f64(x)).collect()
        };
        let (hu, hv) = (held(&self.ku), held(&self.kv));
        let points: Vec<[Interval; 3]> = self
            .points
            .iter()
            .map(|p| p.map(Interval::from_f64))
            .collect();
        let weights: Vec<Interval> = self
            .weights
            .iter()
            .map(|&w| Interval::from_f64(w))
            .collect();
        let (_, own, ruled) = cell_second_quotients_and_ruled(
            (
                CellAxis::Span(self.ku.span(self.at.0).unwrap(), &hu),
                CellAxis::Span(self.kv.span(self.at.1).unwrap(), &hv),
            ),
            (&points, &weights, self.points[0]),
            (1, 1),
        )
        .unwrap();
        let own = own[0].0.clone();
        [[own.u, own.v], ruled.unwrap()[0].frame.clone()]
    }

    /// `(S_u, S_v)` at `(u, v)`, exactly.
    fn partials(&self, u: f64, v: f64) -> [[Q; 3]; 2] {
        let (p, r) = (self.ku.degree(), self.kv.degree());
        let (tu, tv) = (q(u), q(v));
        // Channel `c` of `(wP, w)`: its value, `∂_u` and `∂_v`.
        let channel = |c: usize| {
            let at = |i: usize, j: usize| {
                let k = i * (r + 1) + j;
                let w = q(self.weights[k]);
                if c < 3 {
                    w.mul(&q(self.points[k][c]))
                } else {
                    w
                }
            };
            let rows: Vec<D> = (0..=p)
                .map(|i| {
                    let row: Vec<D> = (0..=r).map(|j| (at(i, j), q(0.0))).collect();
                    de_boor(self.kv.knots(), self.at.1, r, &row, &tv)
                })
                .collect();
            let of = |k: fn(&D) -> Q| {
                let col: Vec<D> = rows.iter().map(|x| (k(x), q(0.0))).collect();
                de_boor(self.ku.knots(), self.at.0, p, &col, &tu)
            };
            let (value, du) = of(|x| x.0.clone());
            [value, du, of(|x| x.1.clone()).0]
        };
        let [w, wu, wv] = channel(3);
        let a: [[Q; 3]; 3] = core::array::from_fn(channel);
        let w2 = w.mul(&w);
        let side = |d: usize, dw: &Q| {
            core::array::from_fn(|c| a[c][d].mul(&w).sub(&a[c][0].mul(dw)).div(&w2))
        };
        [side(1, &wu), side(2, &wv)]
    }
}

/// `x` lies in the hull of `piece`'s ratios, coordinate by coordinate,
/// and its norm is at most the piece's greatest; or the piece refuses,
/// which holds anything, counted in `refused`.
fn holds(
    piece: &QuotientPiece<Interval, 3>,
    x: &[Q; 3],
    refused: &mut usize,
) -> Result<(), String> {
    let range = piece.coordinate_range();
    if !(range
        .iter()
        .all(|(lo, hi)| lo.is_certified() && hi.is_certified())
        && piece.sup_norm().is_certified())
    {
        *refused += 1;
        return Ok(());
    }
    for (c, (lo, hi)) in range.iter().enumerate() {
        if lo.lo().is_finite() && x[c].cmp_f64(lo.lo()) == Ordering::Less {
            return Err(format!("{c}: {} below {}", x[c].to_f64_report(), lo.lo()));
        }
        if hi.hi().is_finite() && x[c].cmp_f64(hi.hi()) == Ordering::Greater {
            return Err(format!("{c}: {} above {}", x[c].to_f64_report(), hi.hi()));
        }
    }
    let sup = piece.sup_norm().hi();
    if sup.is_finite() {
        let square = |x: &Q| x.mul(x);
        let n = square(&x[0]).add(&square(&x[1])).add(&square(&x[2]));
        if n.sub(&square(&q(sup))).cmp_f64(0.0) == Ordering::Greater {
            return Err(format!("the norm {} above {sup}", n.to_f64_report().sqrt()));
        }
    }
    Ok(())
}

/// A clamped vector of degree `d` over up to three spans, a thin one
/// among them on some draws, and one of its spans.
fn knots(rng: &mut Rng, d: usize) -> (KnotVector, usize) {
    let start = rng.range(-3.0, 3.0);
    let mut at = start;
    let mut breaks = vec![at];
    for _ in 0..=rng.below(3) {
        at += if rng.below(4) == 0 {
            rng.log_uniform(1e-9, 1e-3)
        } else {
            rng.range(0.1, 2.0)
        };
        breaks.push(at);
    }
    let last = breaks.len() - 1;
    let mut knots = Vec::new();
    for (k, &b) in breaks.iter().enumerate() {
        let times = if k == 0 || k == last {
            d + 1
        } else {
            1 + rng.below(d)
        };
        knots.extend(core::iter::repeat_n(b, times));
    }
    let kv = KnotVector::clamped(knots, d).unwrap();
    let spans: Vec<usize> = (kv.first_span()..=kv.last_span())
        .filter(|&s| kv.span(s).is_some())
        .collect();
    let span = spans[rng.below(spans.len())];
    (kv, span)
}

/// `x` to 12 bits, so that exact products stay short.
fn short(x: f64) -> f64 {
    f64::from_bits(x.to_bits() >> 41 << 41)
}

/// How many shapes of weight [`cell`] draws.
const SHAPES: usize = 8;

/// A drawn cell. Its weights spread over up to `10^±6` and vary, by
/// `shape`: along `u` alone, along `v` alone, along both, along either
/// with one weight apart, along either with one weight an ulp off, or not
/// at all. The one apart is never in the first row or column, so those
/// alone say the weights vary along one axis.
fn cell(rng: &mut Rng, shape: usize, most: usize) -> Cell {
    let (p, r) = (1 + rng.below(most), 1 + rng.below(most));
    let ((ku, su), (kv, sv)) = (knots(rng, p), knots(rng, r));
    let n = (p + 1) * (r + 1);
    let spread = 10f64.powi(i32::try_from(rng.below(7)).unwrap());
    let drawn: Vec<f64> = (0..n)
        .map(|_| short(rng.log_uniform(1.0 / spread, spread * 1.5)))
        .collect();
    let apart = (1 + rng.below(p)) * (r + 1) + 1 + rng.below(r);
    let off = rng.below(n);
    let weights = (0..n)
        .map(|k| {
            let (i, j) = (k / (r + 1), k % (r + 1));
            match shape {
                0 => drawn[i],
                1 => drawn[j],
                2 => drawn[k],
                3 if k == apart => drawn[k],
                3 => drawn[i],
                4 if k == apart => drawn[k],
                4 => drawn[j],
                5 if k == off => drawn[i].next_up(),
                5 => drawn[i],
                6 if k == off => drawn[j].next_up(),
                6 => drawn[j],
                _ => drawn[0],
            }
        })
        .collect();
    Cell {
        ku,
        kv,
        at: (su, sv),
        points: (0..n)
            .map(|_| core::array::from_fn(|_| short(rng.range(-2.0, 2.0))))
            .collect(),
        weights,
    }
}

/// A part of `span` to keep: all of it, a drawn part at a drawn depth, or
/// one point.
fn part(rng: &mut Rng, span: (f64, f64)) -> (Option<AxisCut>, (f64, f64)) {
    let width = span.1 - span.0;
    let inside = |x: f64| x.clamp(span.0, span.1);
    let a = inside(span.0 + rng.unit() * width);
    let kept = match rng.below(4) {
        0 => return (None, span),
        1 => (a, inside(a + rng.log_uniform(1e-12, 1.0) * width)),
        2 => (a, a),
        _ => {
            let b = inside(span.0 + rng.unit() * width);
            (a.min(b), a.max(b))
        }
    };
    (Some((span, kept)), kept)
}

/// **The exact `S_u` and `S_v` lie in what each piece reads**, at every
/// shape of weight ([`cell`]), at degrees 1 to 11 along each axis, on one
/// span of a vector of several, whole, cut at any depth and cut to a
/// point, halved and not. Red where a weight that varies along one axis is
/// read at the wrong row, at the wrong degree or without a term of the
/// quotient rule, and where one weight apart in a row or a column is not seen.
#[test]
fn a_cells_first_partials_hold_the_exact_quotient_at_each_shape_of_weight() {
    let mut rng = test_utils::fuzz::start("one-axis-weight-oracle");
    let (mut read, mut refused) = (0usize, 0usize);
    for round in 0..test_utils::fuzz::scaled(16) {
        let shape = round % SHAPES;
        // Mostly low degrees, where exact arithmetic is cheap: the high
        // ones walk the shapes from one draw of eight to the next.
        let most = if round % 9 == 8 { 11 } else { 3 };
        let cell = cell(&mut rng, shape, most);
        let whole = cell.quotients();
        for _ in 0..2 {
            let (cu, u) = part(&mut rng, Cell::span(&cell.ku, cell.at.0));
            let (cv, v) = part(&mut rng, Cell::span(&cell.kv, cell.at.1));
            let halved = rng.below(3) == 0;
            let splits = if halved { (2, 2) } else { (1, 1) };
            let (pu, pv) = whole.cut_pieces((cu, cv), (true, true), splits);
            let (pu, pv) = (pu.unwrap(), pv.unwrap());
            for _ in 0..2 {
                let mut inside = |(a, b): (f64, f64)| match rng.below(4) {
                    0 => a,
                    1 => b,
                    _ => (a + rng.unit() * (b - a)).clamp(a, b),
                };
                let (x, y) = (inside(u), inside(v));
                let exact = cell.partials(x, y);
                for (pieces, exact) in [&pu, &pv].into_iter().zip(&exact) {
                    // Of a halved reading some piece holds it: the pieces'
                    // borders are rounded and the point's piece is not asked.
                    let mut why = Vec::new();
                    for piece in pieces {
                        match holds(piece, exact, &mut refused) {
                            Ok(()) => {
                                why.clear();
                                break;
                            }
                            Err(e) => why.push(e),
                        }
                    }
                    assert!(
                        why.is_empty(),
                        "shape {shape}, degrees ({}, {}), weights {:?}, at ({x}, {y}) of {u:?} × \
                         {v:?}: {why:?}\n{}",
                        cell.ku.degree(),
                        cell.kv.degree(),
                        cell.weights,
                        test_utils::fuzz::replay()
                    );
                    read += 1;
                }
            }
        }
    }
    assert!(refused * 10 < read, "{refused} of {read} readings refused");
}

/// **A ruled block's frame holds the exact one beside it**, as the block's
/// own partials do: a block ruled along `u` or `v`, whose weight is then
/// one number along each ruling and varies across them or is equal, with
/// one to all but one of its rulings a point at either end or at both.
/// There `S_y = f·Y`, `f` the product of the distances from those ends, so
/// `Y` is the exact partial over the exact `f` wherever `f > 0`. At degree
/// 1 to 4 across, and at 30, whose `W²` is past the degree at which the
/// binomials are exact (57). Red where the ruled block is read as a weight
/// that varies along the ruling alone.
#[test]
fn a_ruled_blocks_frame_holds_the_exact_quotient_at_each_shape_of_weight() {
    let mut rng = test_utils::fuzz::start("ruled-frame-oracle");
    let (mut read, mut refused) = (0usize, 0usize);
    for round in 0..test_utils::fuzz::scaled(24) {
        let p = if round % 8 == 7 { 30 } else { 1 + rng.below(4) };
        let across_u = round % 2 == 0;
        let equal = round % 6 == 5;
        let bezier = |rng: &mut Rng, d: usize| {
            let a = short(rng.range(-3.0, 3.0));
            let b = a + short(rng.log_uniform(1e-3, 4.0));
            let knots = [vec![a; d + 1], vec![b; d + 1]].concat();
            (KnotVector::clamped(knots, d).unwrap(), (a, b))
        };
        let ((kx, x_span), (ky, y_span)) = (bezier(&mut rng, p), bezier(&mut rng, 1));
        // The rulings that are a point: `low` at one end, `high` at the other.
        let points_in_all = 1 + rng.below(p);
        let low = rng.below(points_in_all + 1);
        let high = points_in_all - low;
        let point = |rng: &mut Rng| core::array::from_fn(|_| short(rng.range(-2.0, 2.0)));
        let rulings: Vec<([[f64; 3]; 2], f64)> = (0..=p)
            .map(|k| {
                let a = point(&mut rng);
                let b = if k < low || k > p - high {
                    a
                } else {
                    point(&mut rng)
                };
                ([a, b], short(rng.log_uniform(0.05, 20.0)))
            })
            .collect();
        let weight = |k: usize| rulings[if equal { 0 } else { k }].1;
        // Row-major in `(u, v)`.
        let order: Vec<(usize, usize)> = if across_u {
            (0..=p).flat_map(|k| [(k, 0), (k, 1)]).collect()
        } else {
            (0..2).flat_map(|e| (0..=p).map(move |k| (k, e))).collect()
        };
        let ((ku, kv), at) = if across_u {
            ((kx, ky), (p, 1))
        } else {
            ((ky, kx), (1, p))
        };
        let cell = Cell {
            ku,
            kv,
            at,
            points: order.iter().map(|&(k, e)| rulings[k].0[e]).collect(),
            weights: order.iter().map(|&(k, _)| weight(k)).collect(),
        };
        let [own, ruled] = cell.ruled();
        for _ in 0..if p > 4 { 1 } else { 3 } {
            let inside = |rng: &mut Rng, (a, b): (f64, f64)| match rng.below(5) {
                0 => a,
                1 => b,
                _ => short(a + rng.unit() * (b - a)).clamp(a, b),
            };
            let (x, y) = (inside(&mut rng, x_span), inside(&mut rng, y_span));
            let (u, v) = if across_u { (x, y) } else { (y, x) };
            let exact = cell.partials(u, v);
            // `f` at `x`, from the distances to the span's two ends.
            let width = q(x_span.1).sub(&q(x_span.0));
            let (from, to) = (
                q(x).sub(&q(x_span.0)).div(&width),
                q(x_span.1).sub(&q(x)).div(&width),
            );
            let f = core::iter::repeat_n(&from, low)
                .chain(core::iter::repeat_n(&to, high))
                .fold(q(1.0), |f, s| f.mul(s));
            let along = usize::from(across_u);
            for axis in 0..2 {
                let mut asked = vec![("the chart's", &own[axis], exact[axis].clone())];
                if axis != along {
                    asked.push(("the frame's", &ruled[axis], exact[axis].clone()));
                } else if f.cmp_f64(0.0) == Ordering::Greater {
                    let y = exact[axis].each_ref().map(|c| c.div(&f));
                    asked.push(("the frame's", &ruled[axis], y));
                }
                for (what, piece, exact) in asked {
                    let held = holds(piece, &exact, &mut refused);
                    assert!(
                        held.is_ok(),
                        "{what} axis {axis}, across_u {across_u}, degree {p}, point rulings \
                         ({low}, {high}), equal {equal}, at ({u}, {v}): {held:?}\n{}",
                        test_utils::fuzz::replay()
                    );
                    read += 1;
                }
            }
        }
    }
    assert!(refused * 10 < read, "{refused} of {read} readings refused");
}
