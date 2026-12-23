//! Axis-aligned bounding boxes with a **containment contract**: a box
//! is a certified-conservative CACHE of "the entity's true locus lies
//! inside me", never a tolerance object (C10). Constructors here only
//! ever err outward:
//!
//! - brackets come from [`geom_core::Bounds`] (`lo()`/`hi()` enclose
//!   every real number the scalar stands for — exact at `f64`, the
//!   correctly-rounded enclosure at the interval scalar);
//! - padding rounds outward by construction ([`Aabb::padded`] widens
//!   its arithmetic by one ulp per side);
//! - poison (NaN anywhere) yields a poison box, and a poison box can
//!   never prove disjointness — [`Aabb::overlaps`] answers `true`, so
//!   poisoned geometry is never pruned (fail-safe direction of D4 ¶2).
//!   Poison is whole-box: a NaN in one lane says nothing trustworthy
//!   was computed, so the constructors spread it to every bound
//!   ([`Aabb::whole_poison`]) and the queries read a box with ANY NaN
//!   bound as poison ([`Aabb::is_poison`]), plain-data boxes included.
//!
//! Raw `f64` comparisons are deliberate and sound here: the boxes are
//! conservative by construction, and overlap tests only ever *prune* —
//! no Q1 predicate, nothing semantic, is decided in this crate (crate
//! docs; D9's "results a function of exact tests only").

use geom_core::{Bounds, Ends, Point3, Vec3};

/// A coordinate axis — named, total, no index arithmetic (the linalg
/// charter's no-indexing rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// The x axis.
    X,
    /// The y axis.
    Y,
    /// The z axis.
    Z,
}

/// An axis-aligned box `[min_x, max_x] × [min_y, max_y] × [min_z,
/// max_z]` (closed on every face — touching boxes overlap).
///
/// Plain public data (D2): the fields carry the convention. An
/// inverted box (`min > max` on some axis) is *empty* — it overlaps
/// nothing; a NaN bound — any one — makes the box *poison*: it
/// overlaps everything (module docs: poison never prunes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// Lower x bound.
    pub min_x: f64,
    /// Lower y bound.
    pub min_y: f64,
    /// Lower z bound.
    pub min_z: f64,
    /// Upper x bound.
    pub max_x: f64,
    /// Upper y bound.
    pub max_y: f64,
    /// Upper z bound.
    pub max_z: f64,
}

/// NaN-propagating minimum (`f64::min` *ignores* NaN, which would
/// silently drop poison — D4 ¶2 forbids exactly that).
fn pmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// NaN-propagating maximum ([`pmin`]'s dual).
fn pmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

impl Aabb {
    /// The tightest box containing every point's bracket — the
    /// vertex-extent constructor (planar faces and `Line` edges build
    /// their boxes from exactly this plus [`Aabb::padded`]).
    ///
    /// `None` for an empty iterator (there is no empty-set box). A
    /// coordinate that does not certify, poison among them, poisons the
    /// whole box (module docs), which is never pruned: a clamped enclosure
    /// does not say where the point is.
    ///
    /// Fold order is the iterator's order with a fixed left fold —
    /// min/max folds are order-insensitive in value, but the
    /// association order is fixed anyway (D9 discipline).
    // sole-bounds: payload — the vertex-extent box constructor: every `geom` box funnels into it
    // and the endpoints go into an f64 `Aabb` and stop
    pub fn from_points<T: Bounds>(points: impl IntoIterator<Item = Point3<T>>) -> Option<Self> {
        let ends = |x: T| x.ends().map_or((f64::NAN, f64::NAN), Ends::pair);
        points
            .into_iter()
            .map(|p| {
                let ((min_x, max_x), (min_y, max_y), (min_z, max_z)) =
                    (ends(p.x), ends(p.y), ends(p.z));
                Self {
                    min_x,
                    min_y,
                    min_z,
                    max_x,
                    max_y,
                    max_z,
                }
                .whole_poison()
            })
            .reduce(|b, p| b.hull(&p))
    }

    /// The hull of two boxes (used for internal-node boxes; poison
    /// propagates).
    pub fn hull(&self, other: &Self) -> Self {
        Self {
            min_x: pmin(self.min_x, other.min_x),
            min_y: pmin(self.min_y, other.min_y),
            min_z: pmin(self.min_z, other.min_z),
            max_x: pmax(self.max_x, other.max_x),
            max_y: pmax(self.max_y, other.max_y),
            max_z: pmax(self.max_z, other.max_z),
        }
        .whole_poison()
    }

    /// Outward padding by `pad` meters on every face, then one ulp
    /// further outward per bound ([`f64::next_down`]/[`f64::next_up`])
    /// so the padding arithmetic's own rounding can never shave the
    /// pad. Conservative-only: a negative or NaN `pad` yields the
    /// poison box (which never prunes) rather than ever shrinking.
    /// **A zero pad is not the identity**: every bound still steps one
    /// ulp out, so a box that must keep its own bounds is not passed
    /// through here.
    pub fn padded(&self, pad: f64) -> Self {
        if pad.is_nan() || pad < 0.0 {
            return Self::poison();
        }
        Self {
            min_x: (self.min_x - pad).next_down(),
            min_y: (self.min_y - pad).next_down(),
            min_z: (self.min_z - pad).next_down(),
            max_x: (self.max_x + pad).next_up(),
            max_y: (self.max_y + pad).next_up(),
            max_z: (self.max_z + pad).next_up(),
        }
        .whole_poison()
    }

    /// Whether any bound is NaN — the box is poison (module docs).
    pub fn is_poison(&self) -> bool {
        [
            self.min_x, self.min_y, self.min_z, self.max_x, self.max_y, self.max_z,
        ]
        .iter()
        .any(|v| v.is_nan())
    }

    /// The box, or [`Aabb::poison`] where [`Aabb::is_poison`]: poison in
    /// one lane made poison in all, so a reader of the bounds cannot
    /// take a finite lane of a poisoned box for a certified one.
    pub fn whole_poison(self) -> Self {
        if self.is_poison() {
            Self::poison()
        } else {
            self
        }
    }

    /// The all-NaN poison box: overlaps everything, prunes nothing.
    pub fn poison() -> Self {
        Self {
            min_x: f64::NAN,
            min_y: f64::NAN,
            min_z: f64::NAN,
            max_x: f64::NAN,
            max_y: f64::NAN,
            max_z: f64::NAN,
        }
    }

    /// Whether two boxes are the same bits, bound for bound — the
    /// identity a cache asks for, not the geometric one: a poison box
    /// (NaN bounds) equals itself here, where `PartialEq` says it does
    /// not, and `-0.0` differs from `0.0`. A tree is a function of its
    /// boxes' bits (the arena-order build compares them under
    /// `total_cmp`), so same bits ⇒ same tree.
    pub fn same_bits(&self, other: &Self) -> bool {
        let bits = |b: &Self| {
            [
                b.min_x.to_bits(),
                b.min_y.to_bits(),
                b.min_z.to_bits(),
                b.max_x.to_bits(),
                b.max_y.to_bits(),
                b.max_z.to_bits(),
            ]
        };
        bits(self) == bits(other)
    }

    /// Closed-box overlap, outward-safe: `true` unless the boxes are
    /// **definitely** disjoint on some axis. A box with any NaN bound
    /// is poison and overlaps everything, whatever its other lanes say.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.is_poison()
            || other.is_poison()
            || !(self.max_x < other.min_x
                || other.max_x < self.min_x
                || self.max_y < other.min_y
                || other.max_y < self.min_y
                || self.max_z < other.min_z
                || other.max_z < self.min_z)
    }

    /// The lower bound on `axis`.
    pub fn min(&self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.min_x,
            Axis::Y => self.min_y,
            Axis::Z => self.min_z,
        }
    }

    /// The upper bound on `axis`.
    pub fn max(&self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.max_x,
            Axis::Y => self.max_y,
            Axis::Z => self.max_z,
        }
    }

    /// The box's centroid coordinate on `axis` (`(min + max) · 0.5`,
    /// exactly as written). NaN for poison bounds — the build's
    /// `total_cmp` ordering stays total regardless.
    pub fn centroid(&self, axis: Axis) -> f64 {
        (self.min(axis) + self.max(axis)) * 0.5
    }

    /// A certified **lower bound** on the Euclidean distance between the
    /// two boxes' point sets — a VALUE, never a decision.
    ///
    /// A caller that must classify a separation needs a number it can
    /// put through its own funnel, and a box test's boolean is not one.
    /// Both boxes contain their entities' loci (the containment
    /// contract), so a lower bound on the boxes' separation is a lower
    /// bound on the entities' distance.
    ///
    /// Per axis the gap is `max(0, other.min - self.max, self.min -
    /// other.max)`, spelled so a NaN difference (`∞ − ∞` between two
    /// infinite bounds) cannot be laundered by
    /// `f64::max` (which IGNORES NaN and would hand back the other
    /// operand as a separation).
    ///
    /// **The norm is taken on a POWER-OF-TWO rescaling of the gaps.**
    /// Squaring a gap past `sqrt(f64::MAX)` overflows to `+inf`, and an
    /// infinite sum comes back out of the root as `+inf` — which the
    /// ulp shave below then turns into a number just under `f64::MAX`,
    /// an ENORMOUS over-claim on a pair that is merely far away. Scaling
    /// by `2^-512` first is exact (a power of two moves the exponent and
    /// touches no mantissa bit), the scaled squares cannot overflow, and
    /// scaling back by `2^512` cannot overflow either because the true
    /// distance is at most `sqrt(3)` times the largest gap. Below the
    /// threshold nothing is scaled and the arithmetic is bit-identical
    /// to the unscaled form.
    ///
    /// The answer is rounded **down four ulps**. Four covers the
    /// arithmetic: the three subtractions, the three squares and the two
    /// sums each round by at most half an ulp, so the summand carries at
    /// most ~4 * 2^-53 of relative error, the square root halves that
    /// and adds its own half ulp — under 3.5 ulps of the answer in
    /// whichever binade it lands, and the scaling itself is exact.
    ///
    /// Overlapping, inverted and poison boxes all answer `0.0`: zero is
    /// a true lower bound for every configuration this cannot separate,
    /// and it is the direction that never prunes and never over-claims.
    /// NaN is therefore mapped to zero rather than propagated — a poison
    /// box may not be shown far from anything (module docs), whatever
    /// its finite lanes say.
    pub fn separation_lo(&self, other: &Self) -> f64 {
        if self.is_poison() || other.is_poison() {
            return 0.0;
        }
        let gap = |a_min: f64, a_max: f64, b_min: f64, b_max: f64| -> f64 {
            let lo = b_min - a_max;
            let hi = a_min - b_max;
            // `∞ − ∞` first, on BOTH operands: `f64::max` would drop it.
            if lo.is_nan() || hi.is_nan() {
                return 0.0;
            }
            let g = lo.max(hi);
            if g < 0.0 { 0.0 } else { g }
        };
        let gx = gap(self.min_x, self.max_x, other.min_x, other.max_x);
        let gy = gap(self.min_y, self.max_y, other.min_y, other.max_y);
        let gz = gap(self.min_z, self.max_z, other.min_z, other.max_z);
        // The rescaling threshold and its inverse, both exact powers of
        // two. `2^-512` takes any finite gap under `sqrt(f64::MAX)`.
        const DOWN: f64 = 7.458340731200207e-155; // 2^-512
        const UP: f64 = 1.3407807929942597e154; // 2^512
        let widest = gx.max(gy).max(gz);
        let scaled = widest > UP;
        let (sx, sy, sz) = if scaled {
            (gx * DOWN, gy * DOWN, gz * DOWN)
        } else {
            (gx, gy, gz)
        };
        // `geom_core`'s own norm — one home for the fold's association
        // order (D9) — rather than a product written here.
        let d = Vec3::new(sx, sy, sz).norm();
        if d.is_nan() {
            return 0.0;
        }
        let d = if scaled { d * UP } else { d };
        // The one configuration the rescaling cannot carry: gaps within
        // a factor of `sqrt(3)` of `f64::MAX` on every axis, whose true
        // distance is not representable. The widest single gap is itself
        // a lower bound on the distance (a Euclidean norm dominates each
        // of its components), so that is what is reported, shaved by the
        // one ulp its own subtraction could have gained.
        if !d.is_finite() {
            let w = widest.next_down();
            return if w < 0.0 { 0.0 } else { w };
        }
        let d = d.next_down().next_down().next_down().next_down();
        if d < 0.0 { 0.0 } else { d }
    }
}
