//! **A spline cut at two ends held in the scalar**
//! ([`NurbsCurve3::between`]).
//!
//! An end of a piece is data, so the piece is cut at the end itself:
//! each insertion's ratio is formed in `T` from the end and the held
//! knots, and where the end moves the piece's poles move with it, so
//! that the piece still reads the curve. Only the span the end lies on
//! is decided on the value channel.
//!
//! One insertion of the end `u` over the span `[K_k, K_{k+1}]` replaces
//! poles by blends at the ratios `(u − K_i)/(K_{i+p} − K_i)`, and `p` of
//! them put a pole at `u`. The levels below are those `p` insertions
//! written on the untouched knots (de Boor's triangle), and the poles of
//! the piece are the triangle's edge on its side of `u`, then the
//! curve's own.
//!
//! # An end at a knot
//!
//! A knot that is the end, value and motion and expression
//! (`one_quantity`), is already part of the insertion: its copies are
//! kept, and only what is missing is inserted. A knot at the end's place
//! that is another quantity (it moves otherwise, or it is a box that
//! holds the end) is **left out**: the piece begins or ends at the end,
//! inserted over the span on the piece's own side of the knot, so no
//! span of no width, or of a rounding's width, is made. What is read
//! between the two is that side's polynomial.

use geom_core::spline::{self, KnotAlgebraError, Knots, SpanLocate, SplineError};
use geom_core::{Expression, Point3, Real, Vec3};

use super::NurbsCurve3;

/// Which end of the piece a cut states.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    /// The first: what lies above it is kept.
    Low,
    /// The last: what lies below it is kept.
    High,
}

/// A clamped net between cuts: its knot runs, poles and weights.
struct Net<T: Real> {
    degree: usize,
    runs: Vec<(T, usize)>,
    control: Vec<Point3<T>>,
    weights: Vec<T>,
}

/// Where an end lies in a net's knots, and what is to be inserted there.
struct Insertion<T> {
    end: End,
    /// The end itself.
    u: T,
    degree: usize,
    /// One value per knot.
    knots: Vec<T>,
    /// The span's knot index: `u` lies between `knots[k]` and
    /// `knots[k + 1]`.
    k: usize,
    /// How many copies of `u` the net holds, `knots[k]` the last of them.
    have: usize,
}

/// A net and the insertion at one of its ends, run at either half of
/// [`spline::ProjectiveSplit`].
struct EndCut<'a, T: Real>(&'a Net<T>, &'a Insertion<T>);

/// The poles and the weights a cut leaves.
type Poles<T> = Result<(Vec<Point3<T>>, Vec<T>), KnotAlgebraError>;

/// **Whether two parameters are one quantity**: one value, and nothing
/// that could move one without the other. By value at a scalar that
/// carries a value only, and at one that keeps expressions where their
/// difference is proved zero as an expression. A dual states no such
/// thing, so there it is never read.
pub(in crate::curves) fn one_quantity<T: SpanLocate>(a: T, b: T) -> bool {
    if !touches(a, b) {
        return false;
    }
    // A scalar that knows a value for itself carries nothing beside it.
    if T::zero().same_value(T::zero()) {
        return match (a.point_value(), b.point_value()) {
            (Some(x), Some(y)) => x == y,
            _ => a.same_value(b),
        };
    }
    (a - b)
        .expression()
        .and_then(Expression::proves_zero)
        .is_some()
}

/// Whether some member of `a` is some member of `b`, on the value channel.
pub(in crate::curves) fn touches<T: SpanLocate>(a: T, b: T) -> bool {
    match (a.structure_ends(), b.structure_ends()) {
        (Some(a), Some(b)) => a.lo() <= b.hi() && b.lo() <= a.hi(),
        _ => false,
    }
}

/// Whether every member of `a` is below every member of `b`.
fn below<T: SpanLocate>(a: T, b: T) -> bool {
    match (a.structure_ends(), b.structure_ends()) {
        (Some(a), Some(b)) => a.hi() < b.lo(),
        _ => false,
    }
}

impl<T: SpanLocate> Insertion<T> {
    /// Where `u` lies in `net`'s knots as its `end`; `None` where the
    /// net ends there already. A `u` past the domain by a rounding is
    /// read on the domain's own span at that side.
    fn of(net: &Net<T>, end: End, u: T) -> Option<Self> {
        let degree = net.degree;
        let own = match end {
            End::Low => net.runs.first(),
            End::High => net.runs.last(),
        };
        if own.is_none_or(|&(k, _)| one_quantity(k, u)) {
            return None;
        }
        let knots: Vec<T> = net
            .runs
            .iter()
            .flat_map(|&(k, m)| core::iter::repeat_n(k, m))
            .collect();
        let copies = |of: usize| {
            let mut at = 0;
            net.runs
                .iter()
                .find(|(_, m)| {
                    at += m;
                    of < at
                })
                .filter(|(k, _)| one_quantity(*k, u))
                .map_or(0, |&(_, m)| m.min(degree))
        };
        // The knots a cut may stand after: the domain's spans.
        let (first, last) = (degree, net.control.len() - 1);
        let (k, have) = match end {
            // The last knot not above `u`: one at `u`'s place is left out.
            End::Low => {
                let after = knots.iter().filter(|&&k| !below(u, k)).count();
                let k = after.saturating_sub(1).clamp(first, last);
                (k, copies(k))
            }
            // The last knot below `u`, and any copy of `u` itself.
            End::High => {
                let before = knots.iter().filter(|&&k| below(k, u)).count();
                let k = before.saturating_sub(1).clamp(first, last);
                let have = copies(k + 1);
                (k + have, have)
            }
        };
        Some(Self {
            end,
            u,
            degree,
            knots,
            k,
            have,
        })
    }

    /// The poles the cut leaves of `poles`, `blend(x, y, t)` being
    /// `x + (y − x)·t` on them.
    ///
    /// The ratio is taken from the knot below the end, `u − K_i`; and
    /// where the knot above it is at the end's place, from that one, so
    /// that the pole it stands for is met exactly and not to a rounding
    /// of `1`.
    fn poles<V: Copy>(&self, poles: &[V], blend: impl Fn(V, V, T) -> V) -> Vec<V> {
        let Self {
            end,
            u,
            degree: p,
            ref knots,
            k,
            have,
        } = *self;
        let mut level = poles.to_vec();
        let mut edge = Vec::with_capacity(p - have);
        for r in 1..=p - have {
            for i in (k - p + r..=k - have).rev() {
                let (lo, hi) = (knots[i], knots[i + p + 1 - r]);
                let (x, y) = (level[i - 1], level[i]);
                level[i] = if touches(u, hi) {
                    blend(y, x, (hi - u) / (hi - lo))
                } else {
                    blend(x, y, (u - lo) / (hi - lo))
                };
            }
            edge.push(match end {
                End::Low => level[k - have],
                End::High => level[k - p + r],
            });
        }
        match end {
            End::Low => {
                edge.reverse();
                edge.extend_from_slice(&poles[k - have..]);
                edge
            }
            End::High => {
                let mut kept = poles[..=k - p].to_vec();
                kept.append(&mut edge);
                kept
            }
        }
    }

    /// The knot runs the cut leaves of `runs`, `u` clamped at its end.
    fn runs(&self, runs: &[(T, usize)]) -> Vec<(T, usize)> {
        // The knots on the far side of the end, the end's own copies and
        // the knot left out at its place among them.
        let kept = match self.end {
            End::Low => self.k + 1,
            End::High => self.k + 1 - self.have,
        };
        let mut at = 0;
        let split = runs
            .iter()
            .take_while(|(_, m)| {
                at += m;
                at <= kept
            })
            .count();
        let clamp = (self.u, self.degree + 1);
        match self.end {
            End::Low => core::iter::once(clamp)
                .chain(runs[split..].iter().copied())
                .collect(),
            End::High => runs[..split]
                .iter()
                .copied()
                .chain(core::iter::once(clamp))
                .collect(),
        }
    }
}

/// The two halves of a cut, on the terms of the curve's knot operations
/// (`PlanChain`): the projective one at an evaluation scalar, the
/// homogeneous one at an enclosure scalar.
impl<T: SpanLocate> spline::ProjectiveSplit<T> for EndCut<'_, T> {
    type Out = Poles<T>;

    fn projective(self) -> Self::Out
    where
        T: spline::ProjectiveScalar,
    {
        let Self(net, at) = self;
        let one = T::one();
        let poles: Vec<(Point3<T>, T)> = net
            .control
            .iter()
            .copied()
            .zip(net.weights.iter().copied())
            .collect();
        Ok(at
            .poles(&poles, |(px, wx), (py, wy), a| {
                let w = a * wy + (one - a) * wx;
                (px.lerp(py, a * wy / w), w)
            })
            .into_iter()
            .unzip())
    }

    fn enclosure(self) -> Self::Out {
        let Self(net, at) = self;
        let origin = Point3::<T>::origin();
        let poles: Vec<(Vec3<T>, T)> = net
            .control
            .iter()
            .zip(&net.weights)
            .map(|(p, w)| ((*p - origin) * *w, *w))
            .collect();
        let step = T::homogeneous_step;
        let (control, weights): (Vec<Point3<T>>, Vec<T>) = at
            .poles(&poles, |(x, wx), (y, wy), t| {
                let v = Vec3::new(step(x.x, y.x, t), step(x.y, y.y, t), step(x.z, y.z, t));
                (v, step(wx, wy, t))
            })
            .into_iter()
            .map(|(v, w)| (origin + v / w, w))
            .unzip();
        // Knots within rounding of each other can bracket a gap that
        // reaches zero, and the ratio over it is unbounded.
        let unbounded = |v: &T| !v.is_poison() && !v.is_bounded();
        let at = control
            .iter()
            .zip(&weights)
            .position(|(p, w)| [w, &p.x, &p.y, &p.z].into_iter().any(unbounded));
        match at {
            Some(index) => Err(KnotAlgebraError::UnboundedAtEnclosure { index }),
            None => Ok((control, weights)),
        }
    }
}

impl<T: SpanLocate> NurbsCurve3<T> {
    /// **This curve, its parameter moved on by `shift`, between the
    /// parameters `lo` and `hi`** (module docs): the clamped curve whose
    /// first and last knots are `lo` and `hi` themselves, its interior
    /// knots this curve's own, each plus `shift`. The knots are moved and
    /// the ends are not, so nothing is subtracted from an end.
    ///
    /// The caller has the two ascend, inside the moved domain up to
    /// rounding, and keeps an end off a knot this curve holds as a box:
    /// which span it lies on is not one there for every member.
    ///
    /// # Errors
    ///
    /// [`KnotAlgebraError`]: moved knots inside the piece that do not
    /// ascend, or poles the curve's own door refuses.
    pub(in crate::curves) fn between(
        &self,
        shift: Option<T>,
        (lo, hi): (T, T),
    ) -> Result<Self, KnotAlgebraError> {
        let moved = |k: T| shift.map_or(k, |by| k + by);
        let mut net = Net {
            degree: self.knots.degree(),
            runs: self.knots.runs().map(|(k, m)| (moved(k), m)).collect(),
            control: self.control.clone(),
            weights: self.weights.values().to_vec(),
        };
        for (end, u) in [(End::Low, lo), (End::High, hi)] {
            let Some(at) = Insertion::of(&net, end, u) else {
                continue;
            };
            let (control, weights) = T::split_projective(EndCut(&net, &at))?;
            net = Net {
                degree: net.degree,
                runs: at.runs(&net.runs),
                control,
                weights,
            };
        }
        let runs = net
            .runs
            .into_iter()
            .filter_map(|(k, m)| Some((k, core::num::NonZeroUsize::new(m)?)))
            .collect();
        Knots::new(runs, net.degree)
            .and_then(|knots| Self::new(knots, net.control, net.weights))
            .map_err(|e: SplineError| KnotAlgebraError::Structure(e))
    }
}
