//! **A spline cut at an end held in the scalar**: the one cut behind a
//! curve's two halves ([`NurbsCurve3::split_at`], on both sides of one
//! parameter) and its piece between two ends ([`NurbsCurve3::between`]).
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
//! curve's own, copied. The knot plans insert `u` and leave it inside the
//! net, at an `f64` ([`NurbsCurve3::insert_knot`]); a cut clamps at it.
//!
//! # An end at a knot
//!
//! **A knot at the end's place is left out**: the piece begins or ends at
//! the end, inserted over the span on the piece's own side of the knot,
//! so no span of no width, or of a rounding's width, is made. Where the
//! two are one parameter that is the curve's restriction. Where they are
//! not (the knot moves otherwise, or it is a box that holds the end) the
//! piece is that side's polynomial up to its end, which is the curve as
//! far as the curve is smooth at the knot: a loop is C² there, so the
//! piece has its point, tangent and motion.
//!
//! A knot of full multiplicity that is the end already parts the net
//! there, and its poles are copied: a blend of them at a ratio of zero is
//! the pole, but at an enclosure `(w·P)/w` is a wider box than `P`.

use geom_core::spline::{self, KnotAlgebraError, Knots, SpanLocate};
use geom_core::{Expression, Point2, Point3, Real, Vec2, Vec3};

use super::{NurbsCurve3, proved_below};

/// Which end of the piece a cut states.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::curves) enum End {
    /// The first: what lies above it is kept.
    Low,
    /// The last: what lies below it is kept.
    High,
}

/// A pole of a net, in the forms its cut combines it.
pub(super) trait Pole<T: Real>: Copy {
    /// `w·P`, the pole's part of the homogeneous net.
    type Weighted: Copy;
    /// `P + (Q − P)·t`.
    fn lerp(self, other: Self, t: T) -> Self;
    /// `w·P`.
    fn weighted(self, w: T) -> Self::Weighted;
    /// `v / w`.
    fn of_weighted(v: Self::Weighted, w: T) -> Self;
    /// `v + (u − v)·t` by the scalar's homogeneous step.
    fn step(v: Self::Weighted, u: Self::Weighted, t: T) -> Self::Weighted;
    /// Whether a coordinate `is` so.
    fn any(self, is: impl Fn(T) -> bool) -> bool;
}

macro_rules! pole {
    ($Point:ident, $Vector:ident, $($c:ident),+) => {
        impl<T: SpanLocate> Pole<T> for $Point<T> {
            type Weighted = $Vector<T>;

            fn lerp(self, other: Self, t: T) -> Self {
                $Point::lerp(self, other, t)
            }

            fn weighted(self, w: T) -> $Vector<T> {
                (self - $Point::origin()) * w
            }

            fn of_weighted(v: $Vector<T>, w: T) -> Self {
                $Point::origin() + v / w
            }

            fn step(v: $Vector<T>, u: $Vector<T>, t: T) -> $Vector<T> {
                $Vector::new($(T::homogeneous_step(v.$c, u.$c, t)),+)
            }

            fn any(self, is: impl Fn(T) -> bool) -> bool {
                $(is(self.$c))||+
            }
        }
    };
}

pole!(Point2, Vec2, x, y);
pole!(Point3, Vec3, x, y, z);

/// A clamped net between cuts: its knot runs, poles and weights.
pub(super) struct Net<T: Real, P> {
    pub(super) degree: usize,
    pub(super) runs: Vec<(T, usize)>,
    pub(super) control: Vec<P>,
    pub(super) weights: Vec<T>,
}

/// A net's knots, poles and weights, as a curve's door takes them.
pub(super) type Parts<T, P> = (Knots<T>, Vec<P>, Vec<T>);

/// Where an end lies in a net's knots.
struct Insertion<T> {
    end: End,
    /// The end itself.
    u: T,
    degree: usize,
    /// One value per knot.
    knots: Vec<T>,
    /// The span's knot index: `u` lies between `knots[k]` and
    /// `knots[k + 1]`, a knot at its place on the side cut away.
    k: usize,
    /// Whether the knot left out parts the net at `u` already.
    parted: bool,
}

/// What a cut writes joined to what it keeps, in the piece's order.
fn join<V: Copy>(end: End, written: Vec<V>, kept: &[V]) -> Vec<V> {
    match end {
        End::Low => [written.as_slice(), kept].concat(),
        End::High => [kept, written.as_slice()].concat(),
    }
}

/// A net and the insertion at one of its ends, run at either half of
/// [`spline::ProjectiveSplit`].
struct EndCut<'a, T: Real, P>(&'a Net<T, P>, &'a Insertion<T>);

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

impl<T: SpanLocate> Insertion<T> {
    /// Where `u` lies in `net`'s knots as its `end`; `None` where the
    /// net ends there already. A `u` past the domain by a rounding is
    /// read on the domain's own span at that side, at a ratio a rounding
    /// outside `[0, 1]`.
    fn of<P>(net: &Net<T, P>, end: End, u: T) -> Option<Self> {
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
        let apart = |a, b| proved_below(a, b) && !touches(a, b);
        let before = match end {
            End::Low => knots.iter().filter(|&&k| !apart(u, k)).count(),
            End::High => knots.iter().filter(|&&k| apart(k, u)).count(),
        };
        // The knots a cut may stand after: the domain's spans.
        let k = before
            .saturating_sub(1)
            .clamp(degree, net.control.len() - 1);
        let left_out = match end {
            End::Low => k,
            End::High => k + 1,
        };
        let mut upto = 0;
        let parted = net
            .runs
            .iter()
            .find(|(_, m)| {
                upto += m;
                left_out < upto
            })
            .is_some_and(|&(k, m)| m >= degree && one_quantity(k, u));
        Some(Self {
            end,
            u,
            degree,
            knots,
            k,
            parted,
        })
    }

    /// The poles the cut writes, `window` the span's own `p + 1`,
    /// `blend(x, y, t)` being `x + (y − x)·t` on them and `weight` a
    /// pole's weight. In the piece's order.
    ///
    /// The ratio is taken from the knot below the end, `u − K_i`; and
    /// where the knot above it is at the end's place, from that one, so
    /// that the pole it stands for is met exactly and not to a rounding
    /// of `1`.
    fn edge<V: Copy>(
        &self,
        window: impl Iterator<Item = V>,
        weight: impl Fn(V) -> T,
        blend: impl Fn(V, V, T) -> V,
    ) -> Result<Vec<V>, KnotAlgebraError> {
        let (p, u) = (self.degree, self.u);
        let first = self.k - p;
        let mut level: Vec<V> = window.collect();
        let mut edge = Vec::with_capacity(p);
        for r in 1..=p {
            for j in (r..=p).rev() {
                let index = first + j;
                let (lo, hi) = (self.knots[index], self.knots[index + p + 1 - r]);
                let (x, y) = (level[j - 1], level[j]);
                level[j] = if touches(u, hi) {
                    blend(y, x, (hi - u) / (hi - lo))
                } else {
                    blend(x, y, (u - lo) / (hi - lo))
                };
                if !weight(level[j]).structure_positive() {
                    return Err(KnotAlgebraError::WeightCollapse { index });
                }
            }
            edge.push(match self.end {
                End::Low => level[p],
                End::High => level[r],
            });
        }
        if self.end == End::Low {
            edge.reverse();
        }
        Ok(edge)
    }

    /// The curve's own poles in the piece.
    fn kept(&self, poles: usize) -> core::ops::Range<usize> {
        match (self.end, self.parted) {
            (End::Low, false) => self.k..poles,
            (End::Low, true) => self.k - self.degree..poles,
            (End::High, false) => 0..self.k - self.degree + 1,
            (End::High, true) => 0..self.k + 1,
        }
    }

    /// The knot runs the cut leaves of `runs`, `u` clamped at its end.
    fn runs(&self, runs: &[(T, usize)]) -> Vec<(T, usize)> {
        let mut at = 0;
        let split = runs
            .iter()
            .take_while(|(_, m)| {
                at += m;
                at <= self.k + 1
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

/// The poles a cut writes, projective at an evaluation scalar and
/// homogeneous at an enclosure scalar, as the curve's knot plans are
/// applied. A weight takes the kernel's one blend step at both, so equal
/// weights stay equal at every ratio.
impl<T: SpanLocate, P: Pole<T>> spline::ProjectiveSplit<T> for EndCut<'_, T, P> {
    type Out = Result<Vec<(P, T)>, KnotAlgebraError>;

    fn projective(self) -> Self::Out
    where
        T: spline::ProjectiveScalar,
    {
        let Self(net, at) = self;
        at.edge(
            net.window(at),
            |(_, w)| w,
            |(px, wx), (py, wy), a| {
                let w = T::homogeneous_step(wx, wy, a);
                (px.lerp(py, a * wy / w), w)
            },
        )
    }

    fn enclosure(self) -> Self::Out {
        let Self(net, at) = self;
        let written: Vec<(P, T)> = at
            .edge(
                net.window(at).map(|(p, w)| (p.weighted(w), w)),
                |(_, w)| w,
                |(x, wx), (y, wy), t| (P::step(x, y, t), T::homogeneous_step(wx, wy, t)),
            )?
            .into_iter()
            .map(|(v, w)| (P::of_weighted(v, w), w))
            .collect();
        // `w·P` can overflow where `P` does not, and the curve's door does
        // not read a pole's bounds.
        let unbounded = |v: T| !v.is_poison() && !v.is_bounded();
        match written
            .iter()
            .position(|(p, w)| unbounded(*w) || p.any(unbounded))
        {
            Some(index) => Err(KnotAlgebraError::UnboundedAtEnclosure { index }),
            None => Ok(written),
        }
    }
}

impl<T: SpanLocate, P: Pole<T>> Net<T, P> {
    /// The poles, with their weights, of the span `at` cuts.
    fn window(&self, at: &Insertion<T>) -> impl Iterator<Item = (P, T)> {
        let span = at.k - at.degree..=at.k;
        let poles = self.control[span.clone()].iter().copied();
        poles.zip(self.weights[span].iter().copied())
    }

    /// This net on `u`'s side, `u` clamped at its `end`: itself where it
    /// ends there already.
    pub(super) fn cut(self, end: End, u: T) -> Result<Self, KnotAlgebraError> {
        let Some(at) = Insertion::of(&self, end, u) else {
            return Ok(self);
        };
        let written = if at.parted {
            Vec::new()
        } else {
            T::split_projective(EndCut(&self, &at))?
        };
        let (control, weights): (Vec<P>, Vec<T>) = written.into_iter().unzip();
        let kept = at.kept(self.control.len());
        Ok(Self {
            degree: self.degree,
            runs: at.runs(&self.runs),
            control: join(end, control, &self.control[kept.clone()]),
            weights: join(end, weights, &self.weights[kept]),
        })
    }

    /// This net's knots, poles and weights, the knots validated.
    pub(super) fn parts(self) -> Result<Parts<T, P>, KnotAlgebraError> {
        let runs = self
            .runs
            .into_iter()
            .filter_map(|(k, m)| Some((k, core::num::NonZeroUsize::new(m)?)))
            .collect();
        let knots = Knots::new(runs, self.degree).map_err(KnotAlgebraError::Structure)?;
        Ok((knots, self.control, self.weights))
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
    /// [`KnotAlgebraError`], with the end that refused, the first where the
    /// piece as a whole did: an insertion's own refusals, moved knots
    /// inside the piece that do not ascend, or a net that the curve's door
    /// refuses.
    pub(in crate::curves) fn between(
        &self,
        shift: Option<T>,
        (lo, hi): (T, T),
    ) -> Result<Self, (End, KnotAlgebraError)> {
        let moved = |k: T| shift.map_or(k, |by| k + by);
        let mut net = self.net();
        for (k, _) in &mut net.runs {
            *k = moved(*k);
        }
        for (end, u) in [(End::Low, lo), (End::High, hi)] {
            net = net.cut(end, u).map_err(|e| (end, e))?;
        }
        let whole = |e| (End::Low, e);
        let (knots, control, weights) = net.parts().map_err(whole)?;
        Self::new(knots, control, weights).map_err(|e| whole(KnotAlgebraError::Structure(e)))
    }
}
