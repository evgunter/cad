//! **The ruling sweep** (C3, C5): a pair with a ruled side read along that
//! side's rulings. Each ruling is a line, and it meets the partner where a
//! quadratic in the line's parameter vanishes, in closed form: nowhere
//! where the discriminant `Δ` is negative, twice where it is positive (two
//! sheets of meetings), once where it vanishes. A simple zero of `Δ` is a
//! branch point, where the two sheets join; a double one is a tangency,
//! which a cylinder's pose decides before any sweep and a cone's sweep
//! decides itself ([`Touch`]).
//!
//! The ruling angle `φ` is cut into cells, each read on enclosures of `Δ`,
//! of the two meetings and of their velocity over the cell ([`Ruled`]).
//! The sweep then:
//!
//! - **counts the components**: an arc of `φ` where `Δ > 0`, bounded by
//!   two branch points, is one loop (its two sheets joined at both), and
//!   `Δ > 0` over the whole turn is two loops, one per sheet; a crossing
//!   tangency is a node every walk through it passes, the loops cut into
//!   arcs that end there;
//! - **cuts them by the domain**: a cut end stands where a sheet crosses
//!   the boundary of the ball the march ends at, a point of the sheet in
//!   the cell that isolates that crossing, one where the sheet is
//!   monotone against the ball and its two ends lie on opposite sides,
//!   placed within the band's escalation edge of the boundary plus its
//!   reading's own width ([`Sweeper::settle`]); the stretches between cut ends that lie inside
//!   the ball are the open components, and a loop no root cuts is one
//!   component inside the ball or none;
//! - **witnesses** each component it lists at a point decided inside the
//!   ball, the march's seed. A loop the ball holds whole is witnessed
//!   at its middle, halfway along its arc from either branch point, and
//!   a loop of the whole turn at the first cut, `φ = 0`, where the
//!   cylinder × sphere frame points at the centre and `Δ` peaks. The
//!   march starts and ends its trace at the witness, so the fit's two
//!   ends stand clear of the branch points and the far ruling, where a
//!   loop near a node turns sharpest.
//!
//! A branch point is read sheet-wise: its cell encloses both meetings
//! through the discriminant's root over `[0, √Δ_max]`, which decides the
//! ball's side for both sheets at once. Where it cannot, the cell is
//! halved toward the branch point, the half clear of it joining the arc;
//! a branch cell at the floor escalates, a boundary within band of a
//! branch point.
//!
//! # The partner's winding
//!
//! A sweep handed the partner's frame ([`sweep_about`], [`sweep_divided`])
//! also reads whether each loop the ball holds whole winds about the
//! partner's axis: a cylinder's, or a cone's through its apex. The loop is
//! walked as pieces in its own order (one sheet's cells over the turn;
//! or an arc's rise, the plus sheet to its fall and the minus sheet back,
//! a branch cell read on both sheets at once), each piece's meetings in
//! one box ([`Ruled::meeting`]). Neighbouring pieces' boxes both hold the
//! loop's point where they meet, so a joint point is read in their meet;
//! a branch cell's box holds both sheets either side of the branch point.
//!
//! The lever is `winds.rs`'s (its module docs, "The lever"), read here
//! on the sweep's own cells rather than a march's tube boxes: each
//! piece's box, with its two joints, is decided clear of the axis in the
//! frame's plane. Its rectangle there is convex and misses the axis, so
//! the stretch of the loop it holds and the chord between its joints
//! turn about the axis alike, by less than half a turn: the chord's turn
//! is the principal difference of its ends' azimuths, trusted within
//! `winds.rs`'s `TRUSTED_TURN`. The loop is homotopic, off the axis, to
//! the polygon through its joints, so it winds as that polygon's turns
//! sum, a whole number of turns decided past half a turn or short of it.
//! A piece that does not settle is split, a branch cell where `Δ`
//! decides. On a cylinder the loop stands its radius off the axis; on a
//! cone off the apex, so the pieces settle once they are small beside
//! that. **A read that still does not settle** — a piece at the floor or
//! past the read's own bound on cells ([`WINDING_CELLS`]), a branch cell
//! `Δ` decides at no cut, a sum in band of half a turn — claims nothing:
//! the loop's partner winding is unclaimed, which every reader takes as
//! weaker, never wrong, and the sweep records what stopped it
//! (`Sweep::unclaimed`). It never refuses the section.
//!
//! Every cell is decided at the band through `k_stats` (D4). A cell no
//! test settles is split, down to a floor, where it escalates on its own
//! reading. A sweep that has read all the cells it may ([`CELLS`]) splits
//! no cell above the floor, and refuses by that cap: the reading of a cell
//! it could still have split says nothing about the band.

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{decide, decide_reported, gate_rejection, straddle};
use geom_core::{
    Band, Decide, Indeterminate, Interval, Margin, Point3, Real, Sign, SizedPass, Vec3,
    rounding_charge,
};

use geom_core::scalar_map::MapScalar as _;
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};

use crate::{SectionDomain, SectionError};

/// The cells the first cut makes of the turn: an eighth of a radian
/// each, fine enough that a branch point's cell is cut in a few halvings
/// on the poses measured, coarse enough to cost nothing beside them.
// work-bound: unspendable — every cell is read, and where the halving starts from turns on how many
const START: usize = 32;
/// The most cells one sweep reads before it refuses a cell it could
/// still split. Every cell read is charged and the cap is asked only at a
/// split, so a sweep that reaches it with cells still to read has read
/// more. The deepest sweep of the cylinder rows read under a
/// thousand, so the cap is thirty-fold headroom and bounds an in-band
/// pose's cost.
// work-bound: cap — the section refuses as `SectionError::Spent`
pub(crate) const CELLS: Cap = Cap::new(
    &Counted {
        name: "ruling_cells",
        unit: "cells of the ruling's turn",
    },
    (1 << 15) + 1,
);
/// The most cells a sweep has read, the winding read's among them, when
/// that read splits another piece ([`Sweeper::split_piece`]).
///
/// Past it the loop's winding is unclaimed and the section is answered, so
/// the count picks the claim. It stands apart from
/// [`CELLS`], which decides whether there is an answer: that one raised
/// moves no claim.
// work-bound: construction — the section is answered with the loop's winding unclaimed
const WINDING_CELLS: usize = 1 << 15;
/// The narrowest cell the sweep splits, in radians: `2π / 2⁴⁰`, where a
/// cell's ends still differ by thousands of ulps of the angle, so its
/// cosine and sine are read on two distinct points.
#[allow(clippy::cast_precision_loss)]
// period: owed — should read its carrier's or chart's period; filed in
// work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
const FLOOR: f64 = core::f64::consts::TAU / (1u64 << 40) as f64;
/// The bisections that place a cut end in its isolating cell: 2⁻⁴⁸ of
/// the cell, below the band at any lever the sweep reads before the
/// midpoint's side stops deciding, which ends it sooner.
///
/// The count is the resolution, and the midpoint reached is the end, or the
/// touch.
// work-bound: construction — the midpoint reached is the cut's end, or the touch
const SETTLE: u32 = 48;
/// The parts a zero's last stretch is read in ([`Sweeper::branch_side`],
/// [`Sweeper::passes`]): it can be cut no further, and a part's reading is
/// wider than its meetings by the part's own width.
// work-bound: construction — the stretch's reading is the hull of its parts'
const STRETCH_PARTS: u32 = 64;

/// **The cuts tried near `at` in a cell of `width`**, in order: `at`, then
/// an eighth and a quarter of the width either side. A cut whose reading
/// stands within the band of a zero holds the cells it ends undecided at
/// any width; one of these stands off it wherever the zero is simple.
/// The one ladder every cut the sweep places takes.
fn off_a_zero(at: f64, width: f64) -> impl Iterator<Item = f64> {
    [0.0, 0.125, -0.125, 0.25, -0.25]
        .into_iter()
        .map(move |f| at + f * width)
}

/// The least share of a cell that a cut at a band's edge takes off it
/// ([`Sweeper::split`]), so that each such cut shortens its cell: an end nearer
/// the band than that is at its edge.
const EDGE_SHARE: f64 = 1.0 / 64.0;

/// **The last place that `decides` from `end`, which does, toward `blind`**,
/// which does not, by bisection.
fn last_decided(end: f64, blind: f64, decides: impl Fn(f64) -> bool) -> f64 {
    let (reads, _) = (0..SETTLE).fold((end, blind), |(reads, blind), _| {
        let at = geom::mid_param(reads, blind);
        if decides(at) {
            (at, blind)
        } else {
            (reads, at)
        }
    });
    reads
}

/// **Where the band about `cell`'s middle ends**, toward whichever of its ends
/// `decides` and stands off it by [`EDGE_SHARE`] of the cell. Cut there, a cell
/// whose reading crosses the band slowly comes down to the band's own width,
/// between two ends that decide. The cut stands off the edge by that share of
/// the way to the end: at the edge itself, the cell that decides would end where
/// its reading only just does, and no cell there is as narrow as that reading.
fn band_edge<T: Real>(cell: &Cell<T>, decides: impl Fn(f64) -> bool) -> Option<f64> {
    let (mid, least) = (cell.mid(), EDGE_SHARE * cell.width());
    [cell.hi, cell.lo]
        .into_iter()
        .filter(|&end| decides(end))
        .map(|end| (end, last_decided(end, mid, &decides)))
        .find(|&(end, edge)| (edge - end).abs() > least)
        .map(|(end, edge)| edge + EDGE_SHARE * (end - edge))
}

geom_core::decisions! {
    /// **The rows the sweep decides on.**
    pub enum RulingRead {
        /// `Δ`'s sign, as a margin in metres.
        Discriminant,
        /// [`RulingRead::Discriminant`]'s two bounds disagree.
        DiscriminantStraddle,
        /// `Δ`'s slope's sign.
        Slope,
        /// [`RulingRead::Slope`]'s two bounds disagree.
        SlopeStraddle,
        /// A meeting's side of the ball the march ends at.
        Cut,
        /// [`RulingRead::Cut`]'s two bounds disagree.
        CutStraddle,
        /// A sheet's monotonicity against that ball over a cell.
        Monotone,
        /// [`RulingRead::Monotone`]'s two bounds disagree.
        MonotoneStraddle,
        /// Both meetings' side of the ball over a branch point's
        /// cell.
        Branch,
        /// [`RulingRead::Branch`]'s two bounds disagree.
        BranchStraddle,
        /// A piece of a loop clear of the partner's axis, and its
        /// turn about it trusted or the loop's whole turns
        /// decided (`Sweeper::winds_about`).
        Winds,
        /// A double root of `Δ` is a tangency.
        Tangency,
        /// Which way a crossing's second line turns from its first: their
        /// sine (`crossing_turn`).
        CrossingTurn,
        /// Which of a tangency's two closed-form rulings the sweep found
        /// ([`RuledCone::tangency_azimuth`]).
        TangencyRuling,
        /// Which way an apex's second ruling turns from its first, by the
        /// sign of their sine (`cones::turned`).
        ApexTurn,
        /// Which of an apex's two rulings an arc's azimuth is nearer.
        ApexRuling,
        /// Which nappe an arc that ends at an apex lies on.
        ApexNappe,
        /// Which side of a crossing's sector the section bends to: its
        /// sagitta (`crossing_side`).
        CrossingSide,
    }
}

impl RulingRead {
    /// The row's straddle row: a floor cell's two bounds straddling the
    /// band.
    const fn straddle(self) -> Self {
        match self {
            Self::Discriminant => Self::DiscriminantStraddle,
            Self::Slope => Self::SlopeStraddle,
            Self::Cut => Self::CutStraddle,
            Self::Monotone => Self::MonotoneStraddle,
            Self::Branch => Self::BranchStraddle,
            // A partner winding that does not settle claims nothing, so
            // it never escalates (`Sweeper::read_windings`).
            _ => unreachable!(),
        }
    }
}

/// **Which side of zero a reading is decided on**, its whole enclosure
/// past the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reads {
    /// Its lower end decided positive.
    Above,
    /// Its upper end decided negative.
    Below,
}

/// **A closed interval of a scalar**, its two ends read at the scalar:
/// the sweep's enclosure of a quantity over a cell of the ruling angle.
/// The ends are combined as an interval's are, so at `Interval` each end
/// is itself an enclosure and the bound is certified; at `f64` a reading
/// whose chain is charged its rounding ([`rounding_charge`]) is widened
/// by it, and the ruled cylinders' discriminant and slope are read as
/// computed, as are the ruled cone's (a subtraction and a negation of
/// values already charged).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Iv<T> {
    pub(crate) lo: T,
    pub(crate) hi: T,
}

impl<T: Real> Iv<T> {
    pub(crate) fn point(x: T) -> Self {
        Self { lo: x, hi: x }
    }

    /// The enclosure's centre: a selection, not a bound.
    fn mid(self) -> T {
        geom::mid_param(self.lo, self.hi)
    }

    fn of(a: T, b: T) -> Self {
        Self {
            lo: a.min(b),
            hi: a.max(b),
        }
    }

    fn hull(self, o: Self) -> Self {
        Self {
            lo: self.lo.min(o.lo),
            hi: self.hi.max(o.hi),
        }
    }

    /// Widened by `e` each way.
    fn widen(self, e: T) -> Self {
        Self {
            lo: self.lo - e,
            hi: self.hi + e,
        }
    }

    fn plus(self, o: Self) -> Self {
        Self {
            lo: self.lo + o.lo,
            hi: self.hi + o.hi,
        }
    }

    fn shift(self, k: T) -> Self {
        Self {
            lo: self.lo + k,
            hi: self.hi + k,
        }
    }

    fn scale(self, k: T) -> Self {
        Self::of(self.lo * k, self.hi * k)
    }

    fn times(self, o: Self) -> Self {
        let (a, b, c, d) = (
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        );
        Self {
            lo: a.min(b).min(c.min(d)),
            hi: a.max(b).max(c.max(d)),
        }
    }

    /// `k − self`.
    fn from(self, k: T) -> Self {
        Self {
            lo: k - self.hi,
            hi: k - self.lo,
        }
    }

    fn abs(self) -> Self {
        Self {
            lo: self.lo.max(T::zero() - self.hi).max(T::zero()),
            hi: (T::zero() - self.lo).max(self.hi),
        }
    }

    fn square(self) -> Self {
        let a = self.abs();
        Self {
            lo: a.lo.powi(2),
            hi: a.hi.powi(2),
        }
    }

    /// The root of the part of `self` at or above zero.
    fn sqrt(self) -> Self {
        Self {
            lo: self.lo.max(T::zero()).sqrt(),
            hi: self.hi.max(T::zero()).sqrt(),
        }
    }

    /// `self / o`, where `o` lies above zero.
    fn over(self, o: Self) -> Self {
        Self::of(self.lo / o.lo, self.lo / o.hi).hull(Self::of(self.hi / o.lo, self.hi / o.hi))
    }

    /// `−self`.
    fn neg(self) -> Self {
        self.from(T::zero())
    }

    /// The part both enclose, each an enclosure of one value; their hull
    /// where rounding parts them.
    fn meet(self, o: Self) -> Self {
        let met = Self {
            lo: self.lo.max(o.lo),
            hi: self.hi.min(o.hi),
        };
        let gap = met.lo - met.hi;
        Self {
            lo: gap.select_le_zero(met.lo, self.lo.min(o.lo)),
            hi: gap.select_le_zero(met.hi, self.hi.max(o.hi)),
        }
    }

    /// `self / o` where `o` stands clear of zero on either side, and
    /// every value ([`WIDE`]) where it does not: a selection on the
    /// enclosure's ends, not a decision.
    fn quotient(self, o: Self) -> Self {
        let wide = T::from_f64(WIDE);
        let above = self.over(o);
        let below = self.neg().over(o.neg());
        // `o.lo > 0`: above; `o.hi < 0`: below; else neither.
        let pick = |a: T, b: T, w: T| {
            o.lo.select_le_zero((T::zero() - o.hi).select_le_zero(w, b), a)
        };
        Self {
            lo: pick(above.lo, below.lo, T::zero() - wide),
            hi: pick(above.hi, below.hi, wide),
        }
    }

    /// The larger of the two ends' sizes: a ceiling on `|x|` over the
    /// enclosure.
    fn size(self) -> T {
        self.abs().hi
    }
}

/// The size [`Iv::quotient`] stands a quotient at whose divisor reaches
/// zero: every finite value lies inside it.
const WIDE: f64 = f64::MAX;

/// **An enclosure of a point**, axis by axis.
#[derive(Clone, Copy, Debug)]
pub(crate) struct V3<T> {
    pub(crate) x: Iv<T>,
    pub(crate) y: Iv<T>,
    pub(crate) z: Iv<T>,
}

impl<T: Real> V3<T> {
    fn at(p: Point3<T>) -> Self {
        Self {
            x: Iv::point(p.x),
            y: Iv::point(p.y),
            z: Iv::point(p.z),
        }
    }

    /// `v · k`.
    fn along(v: Vec3<T>, k: Iv<T>) -> Self {
        Self {
            x: k.scale(v.x),
            y: k.scale(v.y),
            z: k.scale(v.z),
        }
    }

    fn plus(self, o: Self) -> Self {
        Self {
            x: self.x.plus(o.x),
            y: self.y.plus(o.y),
            z: self.z.plus(o.z),
        }
    }

    fn widen(self, e: T) -> Self {
        Self {
            x: self.x.widen(e),
            y: self.y.widen(e),
            z: self.z.widen(e),
        }
    }

    /// `self − p`.
    fn less(self, p: Point3<T>) -> Self {
        Self {
            x: self.x.shift(T::zero() - p.x),
            y: self.y.shift(T::zero() - p.y),
            z: self.z.shift(T::zero() - p.z),
        }
    }

    fn dot(self, o: Self) -> Iv<T> {
        self.x
            .times(o.x)
            .plus(self.y.times(o.y))
            .plus(self.z.times(o.z))
    }

    fn norm(self) -> Iv<T> {
        self.x
            .square()
            .plus(self.y.square())
            .plus(self.z.square())
            .sqrt()
    }

    /// The constant vector `v`.
    fn of(v: Vec3<T>) -> Self {
        Self {
            x: Iv::point(v.x),
            y: Iv::point(v.y),
            z: Iv::point(v.z),
        }
    }

    /// `self · k`, `k` an enclosure.
    fn times(self, k: Iv<T>) -> Self {
        Self {
            x: self.x.times(k),
            y: self.y.times(k),
            z: self.z.times(k),
        }
    }

    /// `self · v`, `v` constant.
    fn toward(self, v: Vec3<T>) -> Iv<T> {
        self.x
            .scale(v.x)
            .plus(self.y.scale(v.y))
            .plus(self.z.scale(v.z))
    }

    /// `self × v`, `v` constant.
    fn cross(self, v: Vec3<T>) -> Self {
        Self {
            x: self.y.scale(v.z).plus(self.z.scale(T::zero() - v.y)),
            y: self.z.scale(v.x).plus(self.x.scale(T::zero() - v.z)),
            z: self.x.scale(v.y).plus(self.y.scale(T::zero() - v.x)),
        }
    }

    /// The box holding both.
    fn hull(self, o: Self) -> Self {
        Self {
            x: self.x.hull(o.x),
            y: self.y.hull(o.y),
            z: self.z.hull(o.z),
        }
    }

    /// The part both enclose, axis by axis ([`Iv::meet`]).
    fn meet(self, o: Self) -> Self {
        Self {
            x: self.x.meet(o.x),
            y: self.y.meet(o.y),
            z: self.z.meet(o.z),
        }
    }

    /// The enclosure's centre: a selection, not a bound.
    pub(crate) fn mid(self) -> Point3<T> {
        Point3::new(self.x.mid(), self.y.mid(), self.z.mid())
    }
}

/// **A cell of the ruling angle**, `[lo, hi]` radians, with enclosures
/// of its cosine and sine. The sweep's turn starts at a first cut a
/// quarter of a first cell or less off zero ([`off_a_zero`]), so its
/// cells lie within `[−π/64, 2π + π/64]`, each turning point of the
/// cosine and sine in it one of `0, π/2, π, 3π/2, 2π`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell<T> {
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) cos: Iv<T>,
    pub(crate) sin: Iv<T>,
    /// Half the angle between the two ends, as they entered: a lever that
    /// an enclosure scalar rounds outward.
    pub(crate) half_width: T,
    /// The cosine and sine at the middle of the two ends, as they entered.
    pub(crate) middle: (T, T),
}

/// **The step to a cell's end**, a place the sweep chose: at `Sym` a
/// number a reading over the box takes as its point
/// ([`Real::from_place`]).
fn cell_end<T: Real<Value = T>>(end: f64) -> T {
    T::from_place(end)
}

impl<T: Real<Value = T>> Cell<T> {
    /// The cell in `n` equal parts, in the angle's order.
    fn parts(&self, n: u32) -> impl Iterator<Item = Self> + use<T> {
        let (lo, hi, width) = (self.lo, self.hi, self.width());
        let at = move |k: u32| lo + width * (f64::from(k) / f64::from(n));
        (0..n).map(move |k| Self::new(at(k), if k + 1 == n { hi } else { at(k + 1) }))
    }

    /// The cell `[lo, hi]`, its ends places ([`cell_end`]).
    pub(crate) fn new(lo: f64, hi: f64) -> Self {
        Self::between([lo, hi], [lo, hi].map(cell_end))
    }

    /// The single angle `phi`.
    pub(crate) fn at(phi: f64) -> Self {
        Self::new(phi, phi)
    }
}

impl<T: Real> Cell<T> {
    /// The cell `[lo, hi]` whose ends entered as `ends`: the cosine and
    /// sine read at its ends, widened to `±1` where the cell holds a
    /// turning point of either, a turning point on a cut held by both
    /// cells. A cell's ends and each turning point's constant are compared
    /// exactly. A cell whose ends lie on one side of a constant is monotone
    /// up to the true turning point, which the constant misses by at most
    /// half an ulp, so its ends bound the cosine and sine: where the true
    /// point lies between an end and the constant, that end's own value is
    /// the extreme to its rounding.
    fn between([lo, hi]: [f64; 2], ends: [T; 2]) -> Self {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let [(sa, ca), (sb, cb)] = ends.map(T::sin_cos);
        let (mut cos, mut sin) = (Iv::of(ca, cb), Iv::of(sa, sb));
        let holds = |e: f64| lo <= e && e <= hi;
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        if holds(0.0) || holds(TAU) {
            cos.hi = T::one();
        }
        if holds(PI) {
            cos.lo = T::zero() - T::one();
        }
        if holds(FRAC_PI_2) {
            sin.hi = T::one();
        }
        if holds(PI + FRAC_PI_2) {
            sin.lo = T::zero() - T::one();
        }
        Self {
            lo,
            hi,
            cos,
            sin,
            half_width: (ends[1] - ends[0]) * T::from_f64(0.5),
            middle: {
                let (s, c) = geom::mid_param(ends[0], ends[1]).sin_cos();
                (c, s)
            },
        }
    }

    /// The single angle at the cell's middle.
    fn middle(&self) -> Self {
        let (c, s) = self.middle;
        Self {
            lo: self.mid(),
            hi: self.mid(),
            cos: Iv::point(c),
            sin: Iv::point(s),
            half_width: T::zero(),
            middle: self.middle,
        }
    }

    /// **`plain` met with its mean value over the cell**, `f(φ₀) ± |f′|·w/2`:
    /// `plain` and `slope` enclose a function and its slope there, and `mid`
    /// its value at [`Self::middle`]. `plain` is as wide as the cell times the
    /// slope of each part of the function; the other is second order in the
    /// width where the function's own slope vanishes.
    fn mean_value(&self, plain: Iv<T>, slope: Iv<T>, mid: Iv<T>) -> Iv<T> {
        let turn = slope.size() * self.half_width;
        plain.meet(Iv {
            lo: mid.lo - turn,
            hi: mid.hi + turn,
        })
    }

    fn mid(&self) -> f64 {
        geom::mid_param(self.lo, self.hi)
    }

    fn width(&self) -> f64 {
        self.hi - self.lo
    }
}

/// **The two sheets of meetings**: the quadratic's roots by the sign `σ`
/// of `√Δ` in them (`Plus` the `+`), joined at a branch point. For a
/// cylinder's rulings, whose leading coefficient is positive, `Plus` is
/// the larger; a cone's projective roots keep `σ` and not the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    Plus,
    Minus,
}

impl Sheet {
    fn sign<T: Real>(self) -> T {
        match self {
            Self::Plus => T::one(),
            Self::Minus => T::zero() - T::one(),
        }
    }
}

/// **A ruled side against its partner**, read over cells of the ruling
/// angle: the shape a ruled pair hands the sweep, built for a cylinder
/// against a cylinder or a sphere ([`RuledCylinders`],
/// [`RuledCylinderSphere`]) and a cone against a cylinder or a cone
/// ([`RuledCone`], [`DividedCone`]).
pub(crate) trait Ruled<T: Real> {
    /// The ruled wall's radius of curvature: the lever a cosine read
    /// against the ruling's turn is metered at.
    fn lever(&self) -> geom_core::Lever<T>;
    /// `Δ` over the cell as a margin in metres, of `Δ`'s sign.
    fn discriminant(&self, cell: &Cell<T>) -> Iv<T>;
    /// `Δ′` over the cell, of its sign, in metres per radian.
    fn discriminant_slope(&self, cell: &Cell<T>) -> Iv<T>;
    /// The meetings of the cell's rulings on `sheet`, the discriminant's
    /// root enclosed through zero where `Δ` straddles it.
    fn meeting(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T>;
    /// Their velocity along the angle, over a cell where [`Self::smooth`]
    /// is decided positive.
    fn velocity(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T>;
    /// **A floor on the distance of the cell's meetings on `sheet` from
    /// `center`**, for a side whose rulings may run along an asymptotic
    /// direction of the partner, where a meeting runs past every bound
    /// and [`Self::meeting`] encloses it by every value: `None` where the
    /// meetings are always bounded.
    fn far(&self, _cell: &Cell<T>, _sheet: Sheet, _center: Point3<T>) -> Option<T> {
        None
    }
    /// The margin whose positive reading makes both sheets smooth over
    /// the cell, so that [`Self::velocity`] reads: `Δ` itself, unless the
    /// side says otherwise.
    fn smooth(&self, cell: &Cell<T>) -> Iv<T> {
        self.discriminant(cell)
    }
    /// **A ceiling on the size of the rulings' clearance over the cell**
    /// (`Δ` is a margin of its sign, and may be only a floor on its
    /// size), where the side reads one: `None` for a side whose pose
    /// decides its tangencies before any sweep, so that the sweep never
    /// decides a double root of `Δ` itself.
    fn ceiling(&self, _cell: &Cell<T>) -> Option<T>
    where
        T: Real<Value = T>,
    {
        None
    }
}

/// **The thinner of two cylinders swept against the other.** The ruled
/// wall is `foot + ρ(cos φ·n + sin φ·v) + t·axis` in the pose's `frame`
/// (`foot` its origin, `n` its `u_ref`, square to both axes, and `v` its
/// `v_ref`, `axis × n`); the partner's axis runs through `foot + gap·n`
/// along `axis′`, with `cos = axis·axis′` and `beta = axis′·v`
/// (`cos² + beta² = 1`, `beta ≠ 0` for crossing axes). A ruling meets the
/// partner where `β²t² − 2β·ρ sin φ cos·t + C = 0`, whose discriminant is
/// `β²(r² − x²)`, `x = ρ cos φ − gap`, and whose roots are
/// `t = (ρ sin φ cos ± √(r² − x²))/β`. Its extremes over the turn are the
/// pose's margins: `r + ρ − e` (the gap level, where `e ≥ ρ`) and
/// `r − ρ − e` (the nest level).
///
/// **An elliptic wall** is read by the same two margins, `ρ` and `r` the
/// walls' half-widths along `n`. A cylinder of any section is
/// `foot + ρ cos φ·n + (p cos φ + q sin φ)·v + t·axis` in conjugate
/// diameters of its section ([`Silhouette`](super::cylinders::Silhouette)),
/// `p = 0` and `q = ρ` where it is round, and a point of the partner at the
/// offset `x` stands `(p′/r)·x ± (q′/r)·√(r² − x²)` along `v′ = axis′ × n`.
/// So the discriminant is the round pair's own, and the roots are
/// `t = ((p cos φ + q sin φ)·cos − (p′/r)·x ± (q′/r)·√(r² − x²))/β`
/// ([`Lean`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct RuledCylinders<T: Real> {
    /// The ruled wall's axis through the common perpendicular's foot on
    /// it, `u_ref` that perpendicular's unit direction.
    pub(crate) frame: geom::Frame<T>,
    /// The ruled wall's radius, or its half-width along `n`.
    pub(crate) rho: T,
    /// The partner's.
    pub(crate) r: T,
    pub(crate) gap: T,
    pub(crate) cos: T,
    pub(crate) beta: T,
    /// The ruled wall's curvature arm: the thinner wall's, the lesser
    /// of the two.
    pub(crate) lever: geom_core::Lever<T>,
    /// What an elliptic wall adds; `None` for two round ones.
    pub(crate) lean: Option<Lean<T>>,
}

/// **What an elliptic wall adds to a crossing pair's rulings**
/// ([`RuledCylinders`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct Lean<T: Real> {
    /// The ruled wall's `(p, q)`.
    pub(crate) ruled: (T, T),
    /// The partner's `(p′/r, q′/r)`.
    pub(crate) partner: (T, T),
    /// A bound on the size of either wall's section about its axis, the sum
    /// of their greater semi-axes.
    pub(crate) size: T,
}

impl<T: Real> RuledCylinders<T> {
    /// `x = ρ cos φ − gap` over the cell.
    fn x(&self, cell: &Cell<T>) -> Iv<T> {
        cell.cos.scale(self.rho).shift(T::zero() - self.gap)
    }

    /// `√(r² − x²)` over the cell, through zero where it straddles it,
    /// the radicand widened by its rounding.
    fn root(&self, cell: &Cell<T>) -> Iv<T> {
        let x = self.x(cell);
        let reach = self.rho + self.gap.abs();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        x.square()
            .from(self.r.powi(2))
            .widen(rounding_charge(self.r.powi(2) + reach.powi(2)))
            .sqrt()
    }

    /// The ruled wall's offset along `v` over the cell.
    fn across(&self, cell: &Cell<T>) -> Iv<T> {
        match self.lean {
            None => cell.sin.scale(self.rho),
            Some(Lean { ruled: (p, q), .. }) => cell.cos.scale(p).plus(cell.sin.scale(q)),
        }
    }

    /// The slope of [`Self::across`] along the angle.
    fn across_slope(&self, cell: &Cell<T>) -> Iv<T> {
        match self.lean {
            None => cell.cos.scale(self.rho),
            Some(Lean { ruled: (p, q), .. }) => {
                cell.sin.scale(T::zero() - p).plus(cell.cos.scale(q))
            }
        }
    }

    /// The numerator of the root on `sheet`, `s` the square root there; and
    /// its slope, `s` the root's own slope and the offsets their slopes.
    fn numerator(&self, along: Iv<T>, offset: Iv<T>, s: Iv<T>, sheet: Sheet) -> Iv<T> {
        match self.lean {
            None => along.plus(s.scale(sheet.sign())),
            Some(Lean {
                partner: (p, q), ..
            }) => along
                .plus(offset.scale(T::zero() - p))
                .plus(s.scale(sheet.sign::<T>() * q)),
        }
    }

    /// The size of the two sections about their axes: `ρ + r`, or an
    /// elliptic pair's own bound.
    fn sections(&self) -> T {
        self.lean.map_or(self.rho + self.r, |lean| lean.size)
    }

    /// The `1/β` the roots are divided by.
    fn tilt(&self) -> T {
        T::one() / self.beta
    }

    /// **The rounding the meetings carry** ([`rounding_charge`]): the
    /// frame's coordinates are of size `S`, `|foot| + ρ + r + |gap|`, and
    /// a root's numerator of `ρ + r`, divided by `β`; a ruling nearly
    /// parallel to the partner's axis levers both by `1/|β|`.
    fn charge(&self) -> (T, T) {
        let sections = self.sections();
        let size = match self.lean {
            None => {
                (self.frame.origin() - Point3::origin()).norm() + self.rho + self.r + self.gap.abs()
            }
            Some(_) => (self.frame.origin() - Point3::origin()).norm() + sections + self.gap.abs(),
        };
        // An elliptic partner's `p′` and `q′` stand over its half-width, so
        // the numerator's terms are larger than the sections by that much.
        let numerator = self.lean.map_or(self.rho + self.r, |lean| {
            sections + (sections + self.gap.abs()) * (lean.partner.0.abs() + lean.partner.1.abs())
        });
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let t = rounding_charge(size + numerator) * self.tilt().abs();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        (rounding_charge(size), t)
    }
}

impl<T: Real> Ruled<T> for RuledCylinders<T> {
    fn lever(&self) -> geom_core::Lever<T> {
        self.lever
    }

    fn discriminant(&self, cell: &Cell<T>) -> Iv<T> {
        self.x(cell).abs().from(self.r)
    }

    fn discriminant_slope(&self, cell: &Cell<T>) -> Iv<T> {
        self.x(cell).times(cell.sin)
    }

    fn meeting(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        let (point, along) = self.charge();
        let turned = match self.lean {
            None => cell.sin.scale(self.rho * self.cos),
            Some(_) => self.across(cell).scale(self.cos),
        };
        let t = self
            .numerator(turned, self.x(cell), self.root(cell), sheet)
            .scale(self.tilt())
            .widen(along);
        let f = &self.frame;
        V3::at(f.origin())
            .plus(V3::along(f.u_ref(), cell.cos.scale(self.rho)))
            .plus(V3::along(f.v_ref(), self.across(cell)))
            .plus(V3::along(f.axis(), t))
            .widen(point)
    }

    fn velocity(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        // `x′ = −ρ sin φ`, so `(√(r² − x²))′ = ρ·x·sin φ / √(r² − x²)`.
        let root = self.root(cell);
        let ds = self.x(cell).times(cell.sin).scale(self.rho).over(root);
        // `t′`'s rounding: the root's charge `along`, and `ds`'s quotient by
        // the root, which levers the numerator's rounding by `ρ/√(r² − x²)`
        // (`|x·sin φ| ≤ ρ + |gap|`, already in `along`'s size).
        let (_, along) = self.charge();
        let turned = match self.lean {
            None => cell.cos.scale(self.rho * self.cos),
            Some(_) => self.across_slope(cell).scale(self.cos),
        };
        let slid = cell.sin.scale(T::zero() - self.rho);
        let dt = self
            .numerator(turned, slid, ds, sheet)
            .scale(self.tilt())
            .widen(along * (T::one() + self.rho / root.lo));
        let f = &self.frame;
        V3::along(f.u_ref(), slid)
            .plus(V3::along(f.v_ref(), self.across_slope(cell)))
            .plus(V3::along(f.axis(), dt))
    }
}

/// **A cylinder's rulings against a sphere.** The ruled wall is
/// `foot + r(cos φ·n + sin φ·v) + t·axis`, `foot` the sphere's centre's
/// foot on the axis, `n` the unit direction from the axis toward the
/// centre and `v = axis × n`. With `w` from the centre, `w·axis = t`, so a
/// ruling meets the sphere where `t² − (R² − ρ²) = 0`, `ρ` the ruling's
/// distance from the centre, `ρ² = (r − d)² + 2rd(1 − cos φ)` at offset
/// `d`: `Δ` is `R − ρ` in metres, and the roots are `t = ±√(R² − ρ²)`.
/// Its extremes over the turn are the pose's margins: `R − |d − r|` at
/// `φ = 0` (the near reach) and `R − (d + r)` at `φ = π` (the far
/// reach).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct RuledCylinderSphere<T: Real> {
    pub(crate) foot: Point3<T>,
    pub(crate) n: Vec3<T>,
    pub(crate) v: Vec3<T>,
    pub(crate) axis: Vec3<T>,
    /// The cylinder's radius.
    pub(crate) r: T,
    /// The centre's distance from the axis.
    pub(crate) d: T,
    /// The sphere's radius.
    pub(crate) big_r: T,
    /// The cylinder's curvature arm.
    pub(crate) lever: geom_core::Lever<T>,
}

impl<T: Real> RuledCylinderSphere<T> {
    /// `1 − cos φ` over the cell, read where it keeps its relative
    /// precision: as `sin²φ / (1 + cos φ)` on a cell inside the half turn
    /// about `φ = 0`, where `1 − cos φ` would cancel, else directly. A
    /// selection on the cell's angles, not a decision.
    fn versine(cell: &Cell<T>) -> Iv<T> {
        use core::f64::consts::{FRAC_PI_2, PI};
        if cell.hi < FRAC_PI_2 || cell.lo > PI + FRAC_PI_2 {
            cell.sin.square().over(cell.cos.shift(T::one()))
        } else {
            cell.cos.from(T::one())
        }
    }

    /// `ρ² = (r − d)² + 2rd(1 − cos φ)` over the cell, both terms posed
    /// to their own relative precision, so `ρ` stays well-conditioned
    /// where it is least.
    fn reach_sq(&self, cell: &Cell<T>) -> Iv<T> {
        let (r, d) = (self.r, self.d);
        Self::versine(cell)
            .scale(T::from_f64(2.0) * r * d)
            .shift((r - d).powi(2))
    }

    /// `√(R² − ρ²)` over the cell, through zero where it straddles it.
    fn root(&self, cell: &Cell<T>) -> Iv<T> {
        self.reach_sq(cell).from(self.big_r.powi(2)).sqrt()
    }
}

impl<T: Real> Ruled<T> for RuledCylinderSphere<T> {
    fn lever(&self) -> geom_core::Lever<T> {
        self.lever
    }

    fn discriminant(&self, cell: &Cell<T>) -> Iv<T> {
        self.reach_sq(cell).sqrt().from(self.big_r)
    }

    /// `−rd·sin φ / R`: `Δ′ = −rd·sin φ / ρ` scaled by `ρ/R > 0`, so of
    /// its sign, and equal to it at a branch point, where `ρ = R`. It
    /// does not divide by `ρ`, which vanishes on a centre on the wall.
    fn discriminant_slope(&self, cell: &Cell<T>) -> Iv<T> {
        cell.sin.scale(T::zero() - self.r * self.d / self.big_r)
    }

    fn meeting(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        V3::at(self.foot)
            .plus(V3::along(self.n, cell.cos.scale(self.r)))
            .plus(V3::along(self.v, cell.sin.scale(self.r)))
            .plus(V3::along(self.axis, self.root(cell).scale(sheet.sign())))
    }

    fn velocity(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        // `t′ = ∓ρρ′/√(R² − ρ²)`, `ρρ′ = rd·sin φ`, read only where `Δ` is
        // decided positive, so the root is away from zero.
        let (r, d) = (self.r, self.d);
        let dt = cell
            .sin
            .scale(T::zero() - r * d * sheet.sign::<T>())
            .over(self.root(cell));
        V3::along(self.n, cell.sin.scale(T::zero() - r))
            .plus(V3::along(self.v, cell.cos.scale(r)))
            .plus(V3::along(self.axis, dt))
    }
}

/// **The partner of a cone's rulings as a quadric form**
/// `q(X) = κ|w|² + β(d·w)² + λ(d·w) + γ`, `w = X − P`, `d` unit, `P` a point
/// of the partner's axis beside the region: a cylinder of radius `r` about
/// the axis (`κ = 1`, `β = −1`, `λ = 0`, `γ = −r²`), the double cone of
/// half-angle `α` whose radius at `P` is `ρ` (`κ = −cos²α`, `β = 1`,
/// `λ = 2ρ sin α cos α`, `γ = ρ²cos²α`), or the sphere of radius `R` about
/// `P` (`κ = 1`, `β = λ = 0`, `γ = −R²`). An elliptic cylinder of semi-axes
/// `a` along `û` and `b` along `v̂`, the lesser `m`, about the axis through `P`
/// is `q(X) = (m/a)²(û·w)² + (m/b)²(v̂·w)² − m²` (`κ = β = λ = 0`, `γ = −m²`,
/// the two squares the [`OvalForm`]'s): the round cylinder of radius `m` about
/// that axis, of `X` carried by the shrink `S = (m/a)ûûᵀ + (m/b)v̂v̂ᵀ + ddᵀ`,
/// which lengthens nothing. The form's matrix has
/// norm at most one in all four, which the clearance ceiling reads. Its
/// value at a point is read factored, as a distance ([`Self::value`]), so
/// `γ` is never summed.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct Form<T: Real> {
    pub(crate) kind: FormKind<T>,
    pub(crate) at: Point3<T>,
    pub(crate) d: Vec3<T>,
    kappa: T,
    beta: T,
    lambda: T,
}

/// **Which partner a [`Form`] states**, with the numbers its own readings
/// take.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum FormKind<T: Real> {
    /// A cylinder, its radius: a ruling's clearance is read exactly.
    Cylinder(T),
    /// A double cone: its slope, its signed radius at the form's `P`, and its
    /// apex, which a reading at the apex alone asks for.
    Cone {
        slope: geom::ConeSlope<T>,
        rho: T,
        apex: Point3<T>,
    },
    /// A sphere, its radius: a ruling's clearance is read exactly.
    Sphere(T),
    /// An elliptic cylinder, its section.
    Elliptic(OvalForm<T>),
}

/// **An elliptic cylinder's section, as a [`Form`] reads it**: the shares that
/// shrink it to a round one.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct OvalForm<T: Real> {
    /// `û` and `v̂`.
    dirs: (Vec3<T>, Vec3<T>),
    /// `a` and `b`.
    semi: (T, T),
    /// `m/a` and `m/b`, each at most one.
    share: (T, T),
    /// `m`.
    least: T,
}

impl<T: Real> OvalForm<T> {
    /// The section's two directions, each with its share.
    fn axes(&self) -> [(Vec3<T>, T); 2] {
        [(self.dirs.0, self.share.0), (self.dirs.1, self.share.1)]
    }

    /// `S·w` square to the axis.
    fn shrunk(&self, w: V3<T>) -> V3<T> {
        let [x, y] = self
            .axes()
            .map(|(e, share)| V3::along(e, w.toward(e).scale(share)));
        x.plus(y)
    }

    /// [`Self::shrunk`] of a vector.
    fn shrunk_vec(&self, w: Vec3<T>) -> Vec3<T> {
        let [x, y] = self.axes().map(|(e, share)| e * (e.dot(w) * share));
        x + y
    }

    /// The signed distance from the wall of a point `w` off its axis, positive
    /// outside, as [`crate::implicit::elliptic_reach`] bounds it from below in
    /// size.
    pub(crate) fn residual(&self, w: Vec3<T>) -> T {
        let (x, y) = (
            self.dirs.0.dot(w) / self.semi.0,
            self.dirs.1.dot(w) / self.semi.1,
        );
        let twice = x.powi(2) + y.powi(2) - T::one();
        let slope2 = (x / self.semi.0).powi(2) + (y / self.semi.1).powi(2);
        let reach = crate::implicit::elliptic_reach(twice.abs(), slope2, self.least);
        twice.select_le_zero(T::zero() - reach, reach)
    }

    /// The greater semi-axis.
    fn greatest(&self) -> T {
        self.semi.0.max(self.semi.1)
    }

    /// Half the gradient of the form at `w` off its axis.
    pub(crate) fn half_gradient(&self, w: Vec3<T>) -> Vec3<T> {
        self.shrunk_vec(self.shrunk_vec(w))
    }
}

impl<T: Real> Form<T> {
    /// The wall of radius `r` about `axis`, its direction unit.
    pub(crate) fn cylinder(axis: geom::Line<T>, r: T) -> Self {
        Self {
            at: axis.origin,
            d: axis.dir.get(),
            kappa: T::one(),
            beta: T::zero() - T::one(),
            lambda: T::zero(),
            kind: FormKind::Cylinder(r),
        }
    }

    /// The double cone about `axis` whose signed radius at `axis.origin` is
    /// `rho`, of slope `slope`, its apex `apex`.
    pub(crate) fn cone(
        axis: geom::Line<T>,
        rho: T,
        slope: geom::ConeSlope<T>,
        apex: Point3<T>,
    ) -> Self {
        let (sin, cos) = slope.sin_cos();
        Self {
            at: axis.origin,
            d: axis.dir.get(),
            kappa: T::zero() - slope.squares().1,
            beta: T::one(),
            lambda: T::from_f64(2.0) * rho * sin * cos,
            kind: FormKind::Cone { slope, rho, apex },
        }
    }

    /// The sphere of radius `r` about `center`; `d` is any unit vector,
    /// which the form does not read (`β = 0`).
    pub(crate) fn sphere(center: Point3<T>, d: Vec3<T>, r: T) -> Self {
        Self {
            at: center,
            d,
            kappa: T::one(),
            beta: T::zero(),
            lambda: T::zero(),
            kind: FormKind::Sphere(r),
        }
    }

    /// The elliptic wall of `section` about the axis through `at` along
    /// `frame`'s.
    pub(crate) fn elliptic(
        at: Point3<T>,
        frame: &geom::Frame<T>,
        section: geom::SectionAxes<T>,
    ) -> Self {
        let (least, a, b) = (section.least(), section.semi_u(), section.semi_v());
        Self {
            at,
            d: frame.axis(),
            kappa: T::zero(),
            beta: T::zero(),
            lambda: T::zero(),
            kind: FormKind::Elliptic(OvalForm {
                dirs: (frame.u_ref(), frame.v_ref()),
                semi: (a, b),
                share: (least / a, least / b),
                least,
            }),
        }
    }

    /// The section of an elliptic wall.
    fn oval(&self) -> Option<OvalForm<T>> {
        match self.kind {
            FormKind::Elliptic(oval) => Some(oval),
            FormKind::Cylinder(_) | FormKind::Cone { .. } | FormKind::Sphere(_) => None,
        }
    }

    /// The point the partner is about: a cone's apex, and else `P`.
    pub(crate) fn centre(&self) -> Point3<T> {
        match self.kind {
            FormKind::Cone { apex, .. } => apex,
            FormKind::Cylinder(_) | FormKind::Sphere(_) | FormKind::Elliptic(_) => self.at,
        }
    }

    /// `∇q/2` at `P + w`.
    pub(crate) fn half_gradient(&self, w: Vec3<T>) -> Vec3<T> {
        if let Some(oval) = self.oval() {
            return oval.half_gradient(w);
        }
        w * self.kappa + self.d * (self.beta * self.d.dot(w) + self.lambda * T::from_f64(0.5))
    }

    /// Half the form's second derivative along `x` and `y`.
    fn half_second(&self, x: Vec3<T>, y: Vec3<T>) -> T {
        match self.oval() {
            Some(oval) => oval.shrunk_vec(x).dot(oval.shrunk_vec(y)),
            None => self.kappa * x.dot(y) + self.beta * self.d.dot(x) * self.d.dot(y),
        }
    }

    /// **`q` over the points `P + w`**, as the product of a distance off the
    /// partner and a sum of radii, and never as the squares' difference, which
    /// would round at the square of the points' distance from `P`.
    fn value(&self, w: V3<T>) -> Iv<T> {
        let from_axis = || w.cross(self.d).norm();
        match self.kind {
            FormKind::Cylinder(r) => {
                let off = from_axis();
                off.shift(T::zero() - r).times(off.shift(r))
            }
            FormKind::Elliptic(oval) => {
                let off = oval.shrunk(w).norm();
                off.shift(T::zero() - oval.least)
                    .times(off.shift(oval.least))
            }
            FormKind::Sphere(r) => {
                let off = w.norm();
                off.shift(T::zero() - r).times(off.shift(r))
            }
            FormKind::Cone { slope, rho, .. } => {
                let off = from_axis();
                let radius = w.toward(self.d).scale(slope.get()).shift(rho);
                radius
                    .plus(off.neg())
                    .times(radius.plus(off))
                    .scale(slope.squares().1)
            }
        }
    }
}

/// **A partner's residual at `p`, in metres**: its distance from the
/// cylinder's axis or the sphere's centre less the radius, or its signed
/// distance from the double cone ([`crate::cone_elevation`]), or an elliptic
/// wall's floor on it.
pub(crate) fn residual<T: Real>(form: &Form<T>, p: Point3<T>) -> T {
    // `d` is the partner line's own unit direction, as the form took it.
    let axis = geom::Line {
        origin: form.at,
        dir: geom_core::UnitVec3::along(form.d),
    };
    match form.kind {
        FormKind::Sphere(r) => (p - form.at).norm() - r,
        FormKind::Cylinder(r) => axis.distance(p) - r,
        FormKind::Cone { slope, rho, .. } => {
            crate::implicit::elevation_from_circle(axis, rho, slope, p)
        }
        FormKind::Elliptic(oval) => oval.residual(p - form.at),
    }
}

/// **A cone's rulings against a cylinder of either kind, another cone or a
/// sphere.** A ruling is
/// the whole line `B(φ) + t·v(φ)`, `v = cos α·â + sin α·e(φ)` along the unit
/// radial `e = cos φ·n + sin φ·m` (`n`, `m` unit, square to the axis and each
/// other), from its point `B = C + ρe` on a **circle of the cone beside the
/// region**, of centre `C` and signed radius `ρ` ([`RuledCone::circle`]). A
/// point of it stands `ρ + t sin α` off the axis: that is positive on the nappe
/// `v` opens into at azimuth `φ` and negative on the mirror nappe at `φ + π`,
/// so the turn of `φ` reads both nappes, each point of the double cone but the
/// apex on one ruling.
///
/// The circle is the better of two ([`super::cones`]): one beside the region, or
/// the apex, of radius zero, so that no length read here is a slender cone's
/// whole. The
/// partner's form along the ruling is `p₂t² + p₁t + p₀`: `p₂ = κ + β(d·v)²`,
/// `p₁ = ∇q(B)·v` and `p₀ = q(B)`. Its discriminant `E = p₁² − 4p₂p₀` does not
/// depend on where along the ruling `t` is measured, so not on the circle.
///
/// `Δ` is in metres and shares `E`'s sign: against a cylinder the
/// ruling's clearance itself, `r − δ`, `δ` the ruling's distance from
/// the axis; against a sphere likewise `R − δ`, `δ` its distance from
/// the centre; against a cone a floor on it, the greater of two
/// ([`RuledCone::clearance_length`]); against an elliptic
/// wall the floor `m − δ` on it, `δ` the distance from the axis of the ruling
/// carried by the form's shrink ([`Form`]), which brings no two points farther
/// apart.
///
/// Each sheet is a projective root of the quadratic,
/// `t_σ = (−p₁ + σ√E)/2p₂ = 2p₀/(−p₁ − σ√E)`, read by the form whose sum
/// adds ([`RuledCone::forms`]), so a sheet stays enclosed where `p₂` vanishes
/// (a ruling along an asymptotic direction of the partner): there one form stays
/// finite and the other sheet leaves every bound, which [`Ruled::far`] reads as
/// a floor on its distance.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct RuledCone<T: Real> {
    pub(crate) apex: Point3<T>,
    /// The cone's unit axis.
    pub(crate) axis: Vec3<T>,
    pub(crate) n: Vec3<T>,
    pub(crate) m: Vec3<T>,
    /// `(sin α, cos α)`.
    pub(crate) sc: (T, T),
    /// The circle the rulings are measured from: its centre on the axis, and
    /// its signed radius.
    pub(crate) circle: (Point3<T>, T),
    pub(crate) partner: Form<T>,
    /// The lever an angle along the rulings is read at: the region's
    /// farthest reach from the apex.
    pub(crate) lever: geom_core::Lever<T>,
}

/// A ruling's quadratic over a cell: `p₂`, `p₁`, `p₀`, their slopes along
/// the angle, `E` and its slope.
struct Quadratic<T: Real> {
    p2: Iv<T>,
    p1: Iv<T>,
    p0: Iv<T>,
    dp2: Iv<T>,
    dp1: Iv<T>,
    dp0: Iv<T>,
    e: Iv<T>,
    de: Iv<T>,
}

/// A ruling's `p₂` and `p₁` and the three coefficients' slopes along the
/// angle.
struct Coefficients<T: Real> {
    p2: Iv<T>,
    p1: Iv<T>,
    dp2: Iv<T>,
    dp1: Iv<T>,
    dp0: Iv<T>,
}

impl<T: Real> RuledCone<T> {
    /// `e` over the cell.
    fn radial(&self, cell: &Cell<T>) -> V3<T> {
        V3::along(self.n, cell.cos).plus(V3::along(self.m, cell.sin))
    }

    /// `e′` over the cell.
    fn radial_turn(&self, cell: &Cell<T>) -> V3<T> {
        V3::along(self.n, cell.sin.neg()).plus(V3::along(self.m, cell.cos))
    }

    /// `v` over the cell.
    pub(crate) fn dir(&self, cell: &Cell<T>) -> V3<T> {
        let (s, c) = self.sc;
        V3::of(self.axis * c)
            .plus(V3::along(self.n, cell.cos.scale(s)))
            .plus(V3::along(self.m, cell.sin.scale(s)))
    }

    /// `v′` over the cell.
    fn turn(&self, cell: &Cell<T>) -> V3<T> {
        self.radial_turn(cell).times(Iv::point(self.sc.0))
    }

    /// `C − P`.
    fn g(&self) -> Vec3<T> {
        self.circle.0 - self.partner.at
    }

    /// At least the distance from `P` of every point of the circle.
    fn reach(&self) -> T {
        self.g().norm() + self.circle.1.abs()
    }

    /// The distance between the apex and the partner's centre.
    fn apart(&self) -> T {
        (self.apex - self.partner.centre()).norm()
    }

    /// **The length that turns `E` into a floor on a ruling's clearance from a
    /// partner cone**, the lesser of two that each do: `16|u|`, `|u|` the
    /// distance between the apexes ([`RuledCone`]), and `20L`, `L` the
    /// farthest any point of the circle stands from `P` and the partner's
    /// radius there. So two slender cones, their apexes far apart, are read at
    /// the region's own size.
    ///
    /// **The first.** With `t` measured from the ruled cone's apex the partner's
    /// form at the ruling is that of `u + tv`, so `E = 4G(u)` with
    /// `G(u) = (u·Hv)² − (v·Hv)(u·Hu)`, `H` the form's matrix, of norm at most
    /// one. `G` is less the determinant of `H` on the plane of `u` and `v`, so
    /// `G = u·Mu` with `|M| ≤ 1`. The ruling moved by `s` until it is tangent has
    /// `G(u′) = 0`, so `|E| ≤ 4s(2|u| + s)`: for `s ≤ 2|u|` that is
    /// `s ≥ |E|/16|u|`, and a longer `s` is past `|E|/16|u| ≤ |u|/4` already.
    ///
    /// **The second.** Moved by `s` along a unit `w`, a ruling whose form is
    /// extreme at `X*` with the gradient `g` there has
    /// `E(s) = 4s²(w·Hv)² − 4p₂(q(X*) + s g·w + s² w·Hw)`, `H` as above. So
    /// `|E(s) − E| ≤ 8s² + 4|p₂g|s`, and a ruling turned tangent, `E(s) = 0`, was
    /// moved by at least `|E|/(2|p₂g| + √(4|p₂g|² + 8|E|))`. Nothing divides by
    /// `p₂`: `p₂g = p₂∇q(B) − p₁Hv`. With `|∇q(B)| ≤ 2L` and `|q(B)| ≤ L²` that
    /// is `|p₂g| ≤ 4L` and `|E| ≤ 8L²`, and the divisor is under `20L`.
    ///
    /// **Its rounding.** The terms of `E` are of `L²`, so over this length the
    /// reading rounds as a length of `L²/min(16|u|, 20L)` does, and the start is
    /// chosen for the lesser `L`, to a factor of four ([`super::cones`]).
    fn clearance_length(&self) -> T {
        (T::from_f64(16.0) * self.apart()).min(T::from_f64(20.0) * self.size())
    }

    /// **The length every reading here is formed of**, `L`: at least the
    /// distance of every point of the circle from `P`, and the partner's radius
    /// there. The terms of `E` are of `L²`, and a cell of width `w` leaves each
    /// of them `w` times that to either side.
    pub(crate) fn size(&self) -> T {
        let rho = match self.partner.kind {
            FormKind::Cone { rho, .. } => rho.abs(),
            FormKind::Cylinder(r) | FormKind::Sphere(r) => r,
            FormKind::Elliptic(oval) => oval.greatest(),
        };
        self.reach() + rho
    }

    /// `B − P` over the cell.
    fn base(&self, cell: &Cell<T>) -> V3<T> {
        V3::of(self.g()).plus(self.radial(cell).times(Iv::point(self.circle.1)))
    }

    /// The coefficients along the rulings at the radials `e`, turning at `turn`.
    fn coefficients(&self, e: V3<T>, turn: V3<T>) -> Coefficients<T> {
        let Form {
            d,
            kappa,
            beta,
            lambda,
            ..
        } = self.partner;
        let ((s, c), g, rho) = (self.sc, self.g(), self.circle.1);
        let two = T::from_f64(2.0);
        if let Some(oval) = self.partner.oval() {
            let [e, turn] = [e, turn].map(|x| oval.shrunk(x));
            let v = V3::of(oval.shrunk_vec(self.axis) * c).plus(e.times(Iv::point(s)));
            let w = V3::of(oval.shrunk_vec(g)).plus(e.times(Iv::point(rho)));
            let (dv, dw) = (turn.times(Iv::point(s)), turn.times(Iv::point(rho)));
            return Coefficients {
                p2: v.dot(v),
                p1: w.dot(v).scale(two),
                dp2: v.dot(dv).scale(two),
                dp1: dw.dot(v).plus(w.dot(dv)).scale(two),
                dp0: w.dot(dw).scale(two),
            };
        }
        let (de, dde) = (e.toward(d), turn.toward(d));
        let (ge, dge) = (e.toward(g), turn.toward(g));
        // `d·v`, `d·w` and `w·v` for `w = B − P = g + ρe`, and their slopes.
        let dv = de.scale(s).shift(c * d.dot(self.axis));
        let ddv = dde.scale(s);
        let dw = de.scale(rho).shift(d.dot(g));
        let ddw = dde.scale(rho);
        let wv = ge.scale(s).shift(c * g.dot(self.axis) + rho * s);
        let dwv = dge.scale(s);
        // `∇q(B)·d`'s part along `d`.
        let along = dw.scale(two * beta).shift(lambda);
        Coefficients {
            p2: dv.square().scale(beta).shift(kappa),
            p1: wv.scale(two * kappa).plus(along.times(dv)),
            dp2: dv.times(ddv).scale(two * beta),
            dp1: dwv
                .scale(two * kappa)
                .plus(ddw.times(dv).scale(two * beta))
                .plus(along.times(ddv)),
            dp0: dge.scale(two * kappa * rho).plus(along.times(ddw)),
        }
    }

    /// The ruling's quadratic over the cell, `E` and `p₂` met with their mean
    /// values there: where a ruling runs along the partner's asymptote or just
    /// past it, `p₂` and its slope are both small, and a sheet's root divides by
    /// it ([`Self::forms`]).
    fn quadratic(&self, cell: &Cell<T>) -> Quadratic<T> {
        let plain = self.quadratic_plain(cell);
        let mid = self.quadratic_plain(&cell.middle());
        Quadratic {
            e: cell.mean_value(plain.e, plain.de, mid.e),
            p2: cell.mean_value(plain.p2, plain.dp2, mid.p2),
            ..plain
        }
    }

    /// The ruling's quadratic over the cell, as the angle's enclosure gives it.
    fn quadratic_plain(&self, cell: &Cell<T>) -> Quadratic<T> {
        let two = T::from_f64(2.0);
        let four = T::from_f64(4.0);
        let Coefficients {
            p2,
            p1,
            dp2,
            dp1,
            dp0,
        } = self.coefficients(self.radial(cell), self.radial_turn(cell));
        let p0 = self.partner.value(self.base(cell));
        // Against an axis or a centre `E` is `4((r|v×d|)² − N²)`, `N` the
        // ruling's moment about it: a clearance times a sum, exact where the
        // two parts of `p₁² − 4p₂p₀` cancel.
        let clear = |reach: Iv<T>, n: Iv<T>| reach.plus(n.neg()).times(reach.plus(n)).scale(four);
        let (e, de) = match self.partner.kind {
            FormKind::Cylinder(r) | FormKind::Elliptic(OvalForm { least: r, .. }) => {
                let Across { n, dn, w, dw } = self.across(cell);
                let turning = w.dot(dw).scale(r.powi(2)).plus(n.times(dn).neg());
                (clear(w.norm().scale(r), n.abs()), turning.scale(two * four))
            }
            FormKind::Sphere(r) => {
                let (w, dw) = self.about(cell);
                (
                    clear(Iv::point(r), w.norm()),
                    w.dot(dw).scale(T::zero() - two * four),
                )
            }
            FormKind::Cone { .. } => (
                p1.square().plus(p2.times(p0).scale(T::zero() - four)),
                p1.times(dp1)
                    .scale(two)
                    .plus(dp2.times(p0).plus(p2.times(dp0)).scale(T::zero() - four)),
            ),
        };
        Quadratic {
            p2,
            p1,
            p0,
            dp2,
            dp1,
            dp0,
            e,
            de,
        }
    }

    /// **The rulings' moment about a cylinder's axis** and what it is over:
    /// `N = (B − P)·(v × d)` and `v × d`, with their slopes, each vector
    /// carried by an elliptic one's shrink.
    fn across(&self, cell: &Cell<T>) -> Across<T> {
        let d = self.partner.d;
        let (g, axis) = match self.partner.oval() {
            Some(oval) => (oval.shrunk_vec(self.g()), oval.shrunk_vec(self.axis)),
            None => (self.g(), self.axis),
        };
        let seen = |x: V3<T>| self.partner.oval().map_or(x, |oval| oval.shrunk(x));
        let (w, dw) = (
            seen(self.dir(cell)).cross(d),
            seen(self.turn(cell)).cross(d),
        );
        // `e·(v × d) = cos α e·(a × d)`, `e` square to its own `e × d`.
        let arm = axis.cross(d) * (self.circle.1 * self.sc.1);
        Across {
            n: w.toward(g).plus(seen(self.radial(cell)).toward(arm)),
            dn: dw.toward(g).plus(seen(self.radial_turn(cell)).toward(arm)),
            w,
            dw,
        }
    }

    /// `v × (B − P)`, whose length is the ruling's distance from a sphere's
    /// centre, and its slope.
    fn about(&self, cell: &Cell<T>) -> (V3<T>, V3<T>) {
        let g = self.g();
        // `v × e = cos α a × e = −cos α e × a`.
        let arm = self.axis * (T::zero() - self.circle.1 * self.sc.1);
        (
            self.dir(cell).cross(g).plus(self.radial(cell).cross(arm)),
            self.turn(cell)
                .cross(g)
                .plus(self.radial_turn(cell).cross(arm)),
        )
    }

    /// `δ = |N| / |v × d|`, the ruling's distance from a cylinder's axis,
    /// held inside `[0, r]` for `r` the most any point of the circle is from
    /// `P` (the distance between two of their points) where `|v × d|` reaches
    /// zero over the cell, and its slope along the angle, every value where
    /// `N` reaches zero (`δ` is not smooth there, and stands far from the
    /// radius).
    fn axis_distance(&self, cell: &Cell<T>) -> (Iv<T>, Iv<T>) {
        let wide = T::from_f64(WIDE);
        let Across { n, dn, w, dw } = self.across(cell);
        let den = w.norm();
        let reach = self.reach();
        let q = n.abs().quotient(den);
        let delta = Iv {
            lo: q.lo.max(T::zero()).min(reach),
            hi: q.hi.min(reach).max(T::zero()),
        };
        // `δ′ = sign(N)(N′D − N D′)/D²`, `D′ = (w·w′)/D`.
        let dden = w.dot(dw).quotient(den);
        let g = dn
            .times(den)
            .plus(n.times(dden).neg())
            .quotient(den.square());
        let slope = Iv {
            lo: n.lo.select_le_zero(
                n.hi.select_le_zero(T::zero() - g.hi, T::zero() - wide),
                g.lo,
            ),
            hi: n
                .lo
                .select_le_zero(n.hi.select_le_zero(T::zero() - g.lo, wide), g.hi),
        };
        (delta, slope)
    }

    /// `δ = |v × (B − P)|`, the ruling's distance from a sphere's centre (`v`
    /// unit), held inside `[0, r]` for `r` the most any point of the circle is
    /// from it, and its slope along the angle, every value where `δ` reaches
    /// zero (a ruling through the centre, where `δ` is not smooth and the
    /// clearance is the radius itself).
    fn centre_distance(&self, cell: &Cell<T>) -> (Iv<T>, Iv<T>) {
        let wide = T::from_f64(WIDE);
        let reach = self.reach();
        let (w, dw) = self.about(cell);
        let q = w.norm();
        let delta = Iv {
            lo: q.lo.max(T::zero()).min(reach),
            hi: q.hi.min(reach).max(T::zero()),
        };
        let g = w.dot(dw).quotient(q);
        let slope = Iv {
            lo: q.lo.select_le_zero(T::zero() - wide, g.lo),
            hi: q.lo.select_le_zero(wide, g.hi),
        };
        (delta, slope)
    }

    /// **The sheet's two projective forms**, `(−p₁ + σ√E, 2p₂)` and
    /// `(2p₀, −p₁ − σ√E)`, each a numerator and its divisor, and `−σp₁`, whose
    /// sign says which of the two sums adds: positive, the first's, and else the
    /// second's. The other sum cancels, and next to an apex that stands beside the
    /// partner it keeps few of its digits, so each sheet is read by the form that
    /// adds ([`Self::by_form`]).
    fn forms(q: &Quadratic<T>, sheet: Sheet) -> ([Quotient<T>; 2], Iv<T>) {
        let two = T::from_f64(2.0);
        let s = q.e.sqrt().scale(sheet.sign());
        let minus_p1 = q.p1.neg();
        (
            [
                (minus_p1.plus(s), q.p2.scale(two)),
                (q.p0.scale(two), minus_p1.plus(s.neg())),
            ],
            minus_p1.scale(sheet.sign()),
        )
    }

    /// The first form's reading where its sum adds over the whole cell, the
    /// second's where its own does, and `both` where the cell holds a ruling of
    /// each kind, its width then past either sum's rounding.
    fn by_form(adds: Iv<T>, first: T, second: T, both: T) -> T {
        adds.lo
            .select_le_zero(adds.hi.select_le_zero(second, both), first)
    }

    /// The sheet's `t` over the cell ([`Self::forms`]).
    fn root(&self, q: &Quadratic<T>, sheet: Sheet) -> Iv<T> {
        let (forms, adds) = Self::forms(q, sheet);
        let [first, second] = forms.map(|(num, den)| num.quotient(den));
        let both = first.meet(second);
        Iv {
            lo: Self::by_form(adds, first.lo, second.lo, both.lo),
            hi: Self::by_form(adds, first.hi, second.hi, both.hi),
        }
    }

    /// The point `B + t·v` over the cell, `t` the enclosure given.
    fn point(&self, cell: &Cell<T>, t: Iv<T>) -> V3<T> {
        let (s, c) = self.sc;
        V3::at(self.circle.0)
            .plus(V3::along(self.axis, t.scale(c)))
            .plus(self.radial(cell).times(t.scale(s).shift(self.circle.1)))
    }

    /// The velocity of the point at `t` along the angle, `t` moving at `dt`:
    /// `t′·v + (ρ + t sin α)·e′`.
    fn moving(&self, cell: &Cell<T>, t: Iv<T>, dt: Iv<T>) -> V3<T> {
        self.dir(cell).times(dt).plus(
            self.radial_turn(cell)
                .times(t.scale(self.sc.0).shift(self.circle.1)),
        )
    }

    /// A floor on how far from `center` the cell's points at `|t| ≥ far`
    /// stand.
    fn beyond(&self, cell: &Cell<T>, far: T, center: Point3<T>) -> T {
        far - self
            .point(cell, Iv::point(T::zero()))
            .less(center)
            .norm()
            .hi
    }
}

/// A projective form: its numerator, and the divisor under it.
type Quotient<T> = (Iv<T>, Iv<T>);

/// [`RuledCone::across`]'s readings.
struct Across<T: Real> {
    n: Iv<T>,
    dn: Iv<T>,
    w: V3<T>,
    dw: V3<T>,
}

impl<T: Real> RuledCone<T> {
    /// **The clearance over a cell and its slope along the angle**, as the
    /// angle's enclosure gives each.
    fn clearance_plain(&self, cell: &Cell<T>) -> (Iv<T>, Iv<T>) {
        match self.partner.kind {
            FormKind::Sphere(r) => {
                let (delta, slope) = self.centre_distance(cell);
                (delta.from(r), slope.neg())
            }
            FormKind::Cylinder(r) | FormKind::Elliptic(OvalForm { least: r, .. }) => {
                let (delta, slope) = self.axis_distance(cell);
                (delta.from(r), slope.neg())
            }
            FormKind::Cone { .. } => {
                let q = self.quadratic_plain(cell);
                let share = T::one() / self.clearance_length();
                (q.e.scale(share), q.de.scale(share))
            }
        }
    }
}

impl<T: Real> Ruled<T> for RuledCone<T> {
    fn lever(&self) -> geom_core::Lever<T> {
        self.lever
    }

    /// Met with its mean value over the cell: an apex a little off the partner
    /// has every ruling pass the partner by that little, and the clearance is
    /// flat where a ruling grazes it, however far off the circle stands.
    fn discriminant(&self, cell: &Cell<T>) -> Iv<T> {
        let (plain, slope) = self.clearance_plain(cell);
        cell.mean_value(plain, slope, self.clearance_plain(&cell.middle()).0)
    }

    fn discriminant_slope(&self, cell: &Cell<T>) -> Iv<T> {
        self.clearance_plain(cell).1
    }

    fn meeting(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        let q = self.quadratic(cell);
        self.point(cell, self.root(&q, sheet))
    }

    fn velocity(&self, cell: &Cell<T>, sheet: Sheet) -> V3<T> {
        // `t′ = −(p₂′t² + p₁′t + p₀′) / (2p₂t + p₁)`, `2p₂t + p₁ = σ√E`.
        let q = self.quadratic(cell);
        let t = self.root(&q, sheet);
        let dt = q
            .dp2
            .times(t.square())
            .plus(q.dp1.times(t))
            .plus(q.dp0)
            .quotient(q.e.sqrt().scale(sheet.sign()))
            .neg();
        self.moving(cell, t, dt)
    }

    /// `|t| ≥ |−p₁ + σ√E| / |2p₂|` and `≥ |2p₀| / |−p₁ − σ√E|`, each a
    /// floor whatever the divisor's sign, read by the form that adds
    /// ([`RuledCone::forms`]), and `|X − c| ≥ |t| − |B − c|`.
    fn far(&self, cell: &Cell<T>, sheet: Sheet, center: Point3<T>) -> Option<T> {
        let (forms, adds) = Self::forms(&self.quadratic(cell), sheet);
        let [first, second] = forms.map(|(num, den)| {
            let (n, d) = (num.abs().lo, den.size());
            d.select_le_zero(T::zero(), n / d)
        });
        let t = Self::by_form(adds, first, second, first.max(second));
        Some(self.beyond(cell, t, center))
    }

    /// `None` against a sphere, whose pose decides its tangencies in
    /// closed form before any sweep.
    fn ceiling(&self, cell: &Cell<T>) -> Option<T>
    where
        T: Real<Value = T>,
    {
        match self.partner.kind {
            FormKind::Cylinder(_) | FormKind::Cone { .. } | FormKind::Elliptic(_) => {
                Some(self.form_ceiling(cell))
            }
            FormKind::Sphere(_) => None,
        }
    }
}

impl<T: Real<Value = T>> RuledCone<T> {
    /// **The clearance ceiling over a cell**: at the ruling's point `X*`
    /// where the form is extreme along it (`t* = −p₁/2p₂`, the gradient
    /// `g` there square to the ruling), translating the ruling by `s`
    /// along `ĝ` moves the extreme to `q* + s|g| + s²k′`,
    /// `|k′| ≤ 1 + 1/|p₂|` (the form's matrix has norm at most one, for
    /// a cylinder of either kind and for a cone). Where `|g|² ≥ 4(1 + 1/|p₂|)|q*|` that
    /// has a root within `2|q*|/|g|`, where the ruling turns tangent, so
    /// its clearance is at most that; elsewhere it is no ceiling, and
    /// reads as every value ([`WIDE`]). `q* = −E/4p₂` is read from `E`
    /// by its mean value about the cell's middle,
    /// `|E| ≤ |E(φ₀)| + |E′|·w/2`, which is second order in the width
    /// where `E′` vanishes, as at a double root; the point `X*` itself
    /// moves to first order, so `q` read there directly would not be.
    pub(crate) fn form_ceiling(&self, cell: &Cell<T>) -> T {
        let Form {
            at,
            d,
            kappa,
            beta,
            lambda,
            ..
        } = self.partner;
        let wide = T::from_f64(WIDE);
        let two = T::from_f64(2.0);
        let q = self.quadratic(cell);
        let e = self.discriminant_reach(cell, &q);
        let value = e / (T::from_f64(4.0) * q.p2.abs().lo);
        let t = q.p1.quotient(q.p2.scale(two)).neg();
        let w = self.point(cell, t).less(at);
        let dw = w.toward(d);
        let gv = match self.partner.oval() {
            Some(oval) => oval.shrunk(oval.shrunk(w)).times(Iv::point(two)),
            None => w
                .times(Iv::point(two * kappa))
                .plus(V3::along(d, dw.scale(two * beta).shift(lambda))),
        };
        let g = gv.norm().lo;
        let k = T::one() + T::one() / q.p2.abs().lo;
        let room = T::from_f64(4.0) * k * value - g.powi(2);
        let ceiling = room.select_le_zero(two * value / g, wide);
        if ceiling.is_poison() { wide } else { ceiling }
    }

    /// **The most `|E|` is over a cell**, by its mean value about the
    /// cell's middle, `|E(φ₀)| + |E′|·w/2`, `q` the cell's own quadratic.
    fn discriminant_reach(&self, cell: &Cell<T>, q: &Quadratic<T>) -> T {
        let mid = self.quadratic(&Cell::at(cell.mid()));
        mid.e.size() + q.de.size() * cell.half_width
    }
}

impl<T: Decide> RuledCone<T> {
    /// **The ruling a tangency lies on**, from inside (a crossing) or from
    /// outside (a touch) alike: its azimuth `e` (unit, square to the axis)
    /// in closed form. The two surfaces share a tangent
    /// plane there, which holds a direction `w` the partner states: a
    /// cylinder's axis direction, or the line through the two apexes of a
    /// cone pair. The plane's normal is `n = cos α·e − sin α·a`, so
    /// `n·w = 0` gives `e·ŵ⊥ = k = tan α·(a·w)/|w⊥|`, `w⊥` the part of `w`
    /// square to the axis, and `e = k·ŵ⊥ ± √(1 − k²)·(a × ŵ⊥)`.
    ///
    /// - **It divides by no angle between the two axes**: every direction in
    ///   the plane stands `α` or more off the axis, so `w⊥` does not vanish.
    ///   The partner's own condition on `n·b` would divide by the square of
    ///   the sine between them.
    /// - **Off tangency, within the band**, the plane is still the ruled
    ///   cone's own, so the point stands on that cone and misses the
    ///   partner by their gap. Against a cylinder it is the ruling whose
    ///   distance from the axis is critical, tangent or not: the common
    ///   perpendicular is then square to the ruling, to its turn and to the
    ///   cylinder's axis.
    /// - **Two cones whose rulings meet at a small angle `ω`** have their
    ///   tangency with an error that grows as `ω⁻²`: `w` then comes within
    ///   `ω` of a ruling, where the root is steep. The error slides the
    ///   point along both surfaces and moves it off neither.
    ///
    /// `phi`, the angle the sweep found, picks the sign and nothing else,
    /// decided at the rulings' lever (`RulingRead::TangencyRuling`), since
    /// the tangency's point rests on it. The two azimuths meet only where
    /// `w` is itself a ruling: a cylinder along it is tangent along the whole ruling, and a
    /// partner's apex on it is decided before the sweep
    /// (`ConeDecision::PartnerApexOnCone`).
    ///
    /// # Errors
    ///
    /// [`SectionError::Escalated`] where the sign is in band, and
    /// [`SectionError::Unordered`] where it is decided `Zero`: the found
    /// ruling tells neither from the other.
    fn tangency_azimuth(&self, phi: f64, band: Band) -> Result<Vec3<T>, SectionError> {
        let ((sin, cos), a) = (self.sc, self.axis);
        let w = match self.partner.kind {
            FormKind::Cylinder(_) | FormKind::Elliptic(_) => self.partner.d,
            FormKind::Cone { apex, .. } => self.apex - apex,
            FormKind::Sphere(_) => unreachable!(
                "a sphere's tangencies are decided at its pose: its ceiling is none, so no \
                 sweep of it finds a tangency"
            ),
        };
        let (perp, across) = super::square_part(w, a);
        let along = perp / across;
        let side = a.cross(along);
        let k = sin * a.dot(w) / (cos * across);
        let off = ((T::one() - k) * (T::one() + k)).max(T::zero()).sqrt();
        // The found angle is a place: it is read on the value channel, and
        // what leaves is a sign.
        let values = self.projected();
        let found = values.dir(&Cell::at(phi)).mid() - Point3::origin();
        let picks = Margin::levered(side.projected().dot(found), values.lever);
        let off = match decide(RulingRead::TangencyRuling, picks, band)
            .map_err(SectionError::undecided)?
        {
            Sign::Positive => off,
            Sign::Negative => T::zero() - off,
            Sign::Zero => {
                return Err(SectionError::Unordered {
                    predicate: RulingRead::TangencyRuling.erased(),
                });
            }
        };
        Ok(along * k + side * off)
    }

    /// **The point of a tangency** the sweep found at the ruling angle
    /// `phi`, a touch or a crossing, on the tangency's own ruling
    /// ([`Self::tangency_azimuth`]): where the partner's form is extreme
    /// along it, its double root `t = −p₁/2p₂`.
    ///
    /// The found angle says which tangency and not where: over a box each
    /// member has its own ruling, and at one fixed angle most members have
    /// no meeting at all. So nothing about a tangency is read there.
    ///
    /// # Errors
    ///
    /// [`Self::tangency_azimuth`]'s.
    pub(crate) fn double_root(&self, phi: f64, band: Band) -> Result<DoubleRoot<T>, SectionError> {
        let ((sin, cos), axis) = (self.sc, self.axis);
        let e = self.tangency_azimuth(phi, band)?;
        let v = axis * cos + e * sin;
        let dv = axis.cross(e) * sin;
        let along = self.coefficients(V3::of(e), V3::of(axis.cross(e)));
        let [p2, p1] = [along.p2, along.p1].map(Iv::mid);
        let t = T::zero() - p1 / (T::from_f64(2.0) * p2);
        Ok(DoubleRoot {
            point: self.circle.0 + axis * (t * cos) + e * (self.circle.1 + t * sin),
            v,
            turn: axis.cross(e) * (self.circle.1 + t * sin),
            dv,
            e,
            p2,
        })
    }

    /// **The chart of a crossing tangency** ([`Crossing`]) the sweep found
    /// at the ruling angle `phi`, about its [`Self::double_root`]. A touch
    /// has none: its two slopes are not real.
    ///
    /// # Errors
    ///
    /// [`Self::double_root`]'s.
    pub(crate) fn crossing(&self, phi: f64, band: Band) -> Result<Crossing<T>, SectionError> {
        let DoubleRoot {
            point,
            v,
            turn,
            dv,
            e,
            p2,
        } = self.double_root(phi, band)?;
        let two = T::from_f64(2.0);
        let half = self.partner.half_gradient(point - self.partner.at);
        let form = |x, y| self.partner.half_second(x, y);
        // The point's radius off the axis, signed as the ruling's.
        let radius = turn.dot(self.axis.cross(e));
        // The form's second derivatives along the angle and the ruling: the
        // point turns at `turn` with the acceleration `−radius·e`.
        let (a, b, c) = (
            two * (form(turn, turn) - radius * half.dot(e)),
            two * (form(turn, v) + half.dot(dv)),
            two * p2,
        );
        let root = (b.powi(2) - a * c).max(T::zero()).sqrt();
        let slopes = [(root - b) / c, (T::zero() - root - b) / c];
        let gradient = half * two;
        let outward = match self.partner.kind {
            FormKind::Elliptic(_) => T::one(),
            FormKind::Cylinder(_) | FormKind::Cone { .. } | FormKind::Sphere(_) => {
                // copysign-mint: owed — the crossing's outward side, the sign of κ, which turns its
                // normal too; the nominal census not re-asked since it arrived;
                // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
                self.partner.kappa.unit_sign()
            }
        };
        Ok(Crossing {
            point,
            normal: (gradient * outward).normalize(),
            lines: slopes.map(|m| (v * m + turn).normalize()),
            slopes,
            form: [a, b, c],
            steps: [turn, v],
            gradient: gradient.norm(),
            outward,
        })
    }
}

/// **A tangency's point on the ruling it lies on**
/// ([`RuledCone::double_root`]): `v` the unit ruling at the radial `e`, `dv`
/// its turn along the angle, and `turn` the point's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DoubleRoot<T: Real> {
    pub(crate) point: Point3<T>,
    v: Vec3<T>,
    dv: Vec3<T>,
    e: Vec3<T>,
    turn: Vec3<T>,
    /// The partner's form's leading coefficient along `v`.
    p2: T,
}

/// **A crossing tangency's chart** ([`RuledCone::crossing`]): the partner's
/// form along the cone's rulings, `F(φ, t) = p₂t² + p₁t + p₀`, has a
/// critical point of value zero there, and its Hessian
/// `[[A, B], [B, C]]` (`A = F_φφ`, `B = F_φt`, `C = F_tt = 2p₂`) is
/// indefinite: its null directions `(1, m±)`, `m± = (−B ± √(B² − AC))/C`,
/// are the two branches, and their images `m±·v + t·v′` the node's lines.
/// Sheet `σ` leaves the node toward the side `e = ±1` of the angle
/// along `e·(1, m)`, `m` the root of sign `σe` (its `t′` is the mean
/// slope plus `σe·√(E″/2)/2p₂`, and `C = 2p₂`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossing<T: Real> {
    pub(crate) point: Point3<T>,
    /// The partner's unit normal there, outward.
    pub(crate) normal: Vec3<T>,
    /// The images of `(1, m+)` and `(1, m−)`, unit.
    pub(crate) lines: [Vec3<T>; 2],
    pub(crate) slopes: [T; 2],
    /// `[A, B, C]`.
    pub(crate) form: [T; 3],
    /// The images of a unit step in `φ` and in `t` there, `t·v′` and
    /// `v`: a step `(δφ, δt)` moves `δφ·t·v′ + δt·v` along the cone.
    pub(crate) steps: [Vec3<T>; 2],
    /// The norm of the partner's residual's gradient there, which turns
    /// the form's values into metres off the partner.
    pub(crate) gradient: T,
    /// `+1` where the partner's form grows outward (a cylinder), `−1`
    /// where it shrinks (a cone).
    pub(crate) outward: T,
}

/// **A cone whose apex lies on its partner, its rulings read with the
/// apex root divided out** (C5): `p₀` is decided `Zero`, so each ruling
/// meets the partner at its apex and once more, at `t = −p₁/p₂`. The one
/// sheet that leaves runs the whole turn, through the apex where `p₁`
/// vanishes (a ruling in the partner's tangent plane there: the node's
/// lines) and past every bound where `p₂` does. Read as a ruled side of
/// one sheet: `Δ` is `p₁/2`, in metres, whose simple zeros
/// ([`Disc::Rise`], [`Disc::Fall`]) are the sheet's passes through the
/// apex, and the sheet is smooth where `p₂` stands off zero.
pub(crate) struct DividedCone<'a, T: Real>(pub(crate) &'a RuledCone<T>);

impl<T: Real> DividedCone<'_, T> {
    fn t(&self, q: &Quadratic<T>) -> Iv<T> {
        q.p1.quotient(q.p2).neg()
    }
}

impl<T: Real> Ruled<T> for DividedCone<'_, T> {
    fn lever(&self) -> geom_core::Lever<T> {
        self.0.lever
    }

    fn discriminant(&self, cell: &Cell<T>) -> Iv<T> {
        self.0.quadratic(cell).p1.scale(T::from_f64(0.5))
    }

    fn discriminant_slope(&self, cell: &Cell<T>) -> Iv<T> {
        self.0.quadratic(cell).dp1.scale(T::from_f64(0.5))
    }

    fn smooth(&self, cell: &Cell<T>) -> Iv<T> {
        self.0.quadratic(cell).p2.abs().scale(self.0.apart())
    }

    fn meeting(&self, cell: &Cell<T>, _: Sheet) -> V3<T> {
        let q = self.0.quadratic(cell);
        self.0.point(cell, self.t(&q))
    }

    fn velocity(&self, cell: &Cell<T>, _: Sheet) -> V3<T> {
        // `t′ = −(p₁′p₂ − p₁p₂′)/p₂²`.
        let q = self.0.quadratic(cell);
        let t = self.t(&q);
        let dt = q
            .dp1
            .times(q.p2)
            .plus(q.p1.times(q.dp2).neg())
            .quotient(q.p2.square())
            .neg();
        self.0.moving(cell, t, dt)
    }

    fn far(&self, cell: &Cell<T>, _: Sheet, center: Point3<T>) -> Option<T> {
        let q = self.0.quadratic(cell);
        let d = q.p2.size();
        let t = d.select_le_zero(T::zero(), q.p1.abs().lo / d);
        Some(self.0.beyond(cell, t, center))
    }
}

/// **A component the sweep lists**: open between two ends, or a loop
/// the ball holds whole.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Swept<T: Real> {
    /// Its two ends in the order the sweep walks it, where it is open:
    /// each where it crosses the ball's boundary, placed in the cell that
    /// isolates that root ([`Sweeper::settle`]), or a node it ends at.
    pub(crate) ends: Option<[End<T>; 2]>,
    /// A point of it decided inside the ball (module docs: where).
    pub(crate) witness: Point3<T>,
    /// A loop of one sheet over the whole turn, which winds about the
    /// ruled side.
    pub(crate) encircles: bool,
    /// A loop the sweep read winding about the partner's axis (`Sweeper::winds_about`):
    /// read only where the sweep was handed that axis, and only for a
    /// loop the ball holds whole.
    pub(crate) winds_partner: bool,
}

impl<T: Real> Swept<T> {
    /// Its two cut ends, where both its ends are on the ball's boundary.
    pub(crate) fn cut_ends(&self) -> Option<[Point3<T>; 2]> {
        match self.ends {
            Some([End::Cut(a), End::Cut(b)]) => Some([a, b]),
            _ => None,
        }
    }
}

/// **Where a sheet passes through a node**: the ruling angle, the sheet,
/// and whether the walk runs it against the angle there. Which of the
/// node's rays an arc leaves along follows from the three.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pass {
    pub(crate) phi: f64,
    pub(crate) sheet: Sheet,
    pub(crate) backward: bool,
}

/// **A double root of `Δ` the sweep decided a tangency** (C5): `Δ` turns
/// once over the cell, monotone either side of a core where its slope
/// is in band, and the side's clearance ceiling over that core
/// ([`Ruled::ceiling`]) is decided `Zero` on [`RulingRead::Tangency`]. Below zero
/// either side (a maximum), the rulings touch the partner at one point
/// of the section; above it (a minimum), two arcs of the section cross
/// there, a node of the section the arcs either side end at (C5: a
/// `Zero` tangency whose section still has carriers).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touch<T: Real> {
    /// The core's middle, the angle it was found at.
    pub(crate) phi: f64,
    /// The ruling's double meeting there. It places the tangency among the
    /// sweep's own cells; the section's point of it is
    /// [`RuledCone::double_root`].
    at: Point3<T>,
    /// A minimum: the section's arcs cross there.
    pub(crate) crossing: bool,
    /// The ceiling's `Zero` margin.
    pub(crate) margin: geom_core::MarginDiag,
}

/// **What one sweep read**: the components inside the ball, and how
/// many loops the discriminant's arcs make before the ball cuts them or
/// a crossing cuts them into arcs between nodes (one per arc of `Δ > 0`
/// bounded by branch points, two over the whole turn: the count the
/// cylinder pairs' poses check theirs against).
#[derive(Clone, Debug)]
pub(crate) struct Sweep<T: Real> {
    pub(crate) components: Vec<Swept<T>>,
    /// The loops `Δ`'s arcs make, uncut.
    pub(crate) loops: usize,
    /// The double roots of `Δ` decided tangencies.
    pub(crate) touches: Vec<Touch<T>>,
    /// Each whole loop whose winding about the partner's axis did not
    /// settle, by the margin that failed: it claims none
    /// (`Sweeper::read_windings`).
    pub(crate) unclaimed: Vec<&'static str>,
}

/// **Why a sweep refused.**
#[derive(Clone, Debug)]
pub(crate) enum SweepRefusal {
    /// A cell at the floor, or one no further cut may place, on its own
    /// reading: a margin in the band.
    Escalated(Indeterminate),
    /// A cell no test settled, above the floor, when the sweep had read
    /// all the cells it may ([`CELLS`]).
    Spent(RanOut),
    /// Two of the sweep's readings disagree about the side of the ball
    /// one stretch of a sheet lies on. A winding about the partner's axis
    /// never refuses: one that does not settle claims nothing
    /// ([`Sweep::unclaimed`]).
    Inconsistent(&'static str),
}

/// **A sweep's refusal as the section value's**, for every ruled pair: an
/// escalation is the value's escalation, a spent cap its spent cap, and
/// readings that disagree are an unaccounted section, carrying their
/// cause.
impl From<SweepRefusal> for crate::intersect::SectionError {
    fn from(e: SweepRefusal) -> Self {
        match e {
            SweepRefusal::Escalated(diag) => Self::undecided_on(diag),
            SweepRefusal::Spent(cap) => Self::Spent(cap),
            SweepRefusal::Inconsistent(cause) => Self::Unaccounted {
                cause: cause.to_owned(),
            },
        }
    }
}

/// `Δ`'s reading of one cell of the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Disc {
    Positive,
    Negative,
    /// One simple zero, `Δ` rising through it as the angle grows.
    Rise,
    /// One simple zero, `Δ` falling.
    Fall,
    /// A double root decided a tangency ([`Touch`]): `Δ` positive about
    /// it where `crossing`, negative otherwise.
    Touch {
        crossing: bool,
    },
}

impl Disc {
    /// The side of zero a cell's arcs read it on.
    fn positive(self) -> Option<bool> {
        match self {
            Self::Positive | Self::Touch { crossing: true } => Some(true),
            Self::Negative | Self::Touch { crossing: false } => Some(false),
            Self::Rise | Self::Fall => None,
        }
    }
}

/// One arc of `Δ > 0` between its two branch cells.
struct Arc<T: Real> {
    rise: Cell<T>,
    fall: Cell<T>,
    smooth: Vec<Cell<T>>,
}

/// Why a partner winding read claims nothing: a piece's box, with its
/// joints, at the floor and not decided clear of the partner's axis.
const UNCLEARED: &str = "a piece of the loop's walk stood undecided or short of clear of the partner's axis at the floor";
/// A chord's turn about the axis not decided within
/// [`super::winds::TRUSTED_TURN`] at the floor.
const UNTRUSTED: &str =
    "a chord of the loop's walk turned past the trusted turn about the partner's axis at the floor";
/// A piece above the floor when the sweep had read [`WINDING_CELLS`].
const UNREAD: &str =
    "the loop's walk was still being cut when its winding read had all the cells it may take";
/// A branch cell whose `Δ` decides at no cut the split offers.
const UNCUT: &str = "a branch cell of the loop's walk read `Δ` undecided at every cut";
/// The walk's summed turns in band of half a turn.
const UNTURNED: &str =
    "the loop's whole turns about the partner's axis read in band of half a turn";

/// **One piece of a loop's walk** (module docs, "The partner's winding"):
/// a cell read on one sheet, run against the angle where `backward`, or a
/// branch cell read on both sheets at once, `rising` where `Δ` rises
/// through its zero as the angle grows, so that the walk enters it on the
/// minus sheet and leaves it on the plus.
#[derive(Clone, Copy, Debug)]
enum Piece<T: Real> {
    Sheet {
        cell: Cell<T>,
        sheet: Sheet,
        backward: bool,
    },
    Branch {
        cell: Cell<T>,
        rising: bool,
    },
}

impl<T: Real> Piece<T> {
    fn sheet(cell: Cell<T>, sheet: Sheet, backward: bool) -> Self {
        Self::Sheet {
            cell,
            sheet,
            backward,
        }
    }

    fn cell(&self) -> Cell<T> {
        match *self {
            Self::Sheet { cell, .. } | Self::Branch { cell, .. } => cell,
        }
    }

    /// **An arc's loop as a walk**: its rise, the plus sheet on to its
    /// fall, then the minus sheet back.
    fn arc(arc: &Arc<T>) -> Vec<Self> {
        let mut walk = vec![Self::Branch {
            cell: arc.rise,
            rising: true,
        }];
        walk.extend(
            arc.smooth
                .iter()
                .map(|&c| Self::sheet(c, Sheet::Plus, false)),
        );
        walk.push(Self::Branch {
            cell: arc.fall,
            rising: false,
        });
        walk.extend(
            arc.smooth
                .iter()
                .rev()
                .map(|&c| Self::sheet(c, Sheet::Minus, true)),
        );
        walk
    }
}

/// A sheet's reading of one cell against the ball.
#[derive(Clone, Copy, Debug)]
enum Leaf<T: Real> {
    Inside(Cell<T>),
    Outside(Cell<T>),
    /// One cut end in the cell: `entering` where the sheet enters the
    /// ball as the angle grows.
    Root {
        cell: Cell<T>,
        entering: bool,
        at: Point3<T>,
    },
}

impl<T: Real> Leaf<T> {
    fn cell(&self) -> &Cell<T> {
        match self {
            Self::Inside(cell) | Self::Outside(cell) | Self::Root { cell, .. } => cell,
        }
    }
}

/// One reading along a loop, in the loop's order.
#[derive(Clone, Copy, Debug)]
enum Event<T: Real> {
    /// The stretch here lies on this side, `true` inside; with a point
    /// of it decided inside, where the side is inside and one was read.
    Side(bool, Option<Point3<T>>),
    /// A cut end, `entering` along the loop's order, with a point decided
    /// inside beside it.
    Cut {
        entering: bool,
        at: Point3<T>,
        inside: Point3<T>,
    },
    /// A pass through a node of the section: a crossing tangency
    /// ([`Touch`]), or the apex of a cone whose apex root is divided out
    /// ([`DividedCone`]).
    Node { pass: Pass },
}

/// **The sweep of `ruled` against `ball`**, the ball the march ends at
/// (module docs).
///
/// # Errors
///
/// [`SweepRefusal`].
pub(crate) fn sweep<T: Decide<Value = T>, R: Ruled<T>>(
    ruled: &R,
    ball: impl Into<SectionDomain<T>>,
    band: Band,
) -> Result<Sweep<T>, SweepRefusal> {
    Sweeper::new(ruled, ball.into(), band, None).run()
}

/// [`sweep`], each loop the ball holds whole also read for its winding
/// about the axis of `about`, the partner's frame, where the partner has
/// an essential channel (`Sweeper::winds_about`): a cylinder or a cone,
/// not a sphere.
///
/// # Errors
///
/// [`SweepRefusal`]; a winding no piece of the loop's walk settles
/// claims nothing ([`Sweep::unclaimed`]).
pub(crate) fn sweep_about<T: Decide<Value = T>, R: Ruled<T>>(
    ruled: &R,
    ball: impl Into<SectionDomain<T>>,
    band: Band,
    about: Option<geom::Frame<T>>,
) -> Result<Sweep<T>, SweepRefusal> {
    Sweeper::new(ruled, ball.into(), band, about).run()
}

/// **An end of an arc of a sheet** ([`Swept::ends`]): a cut end on the
/// ball's boundary, or a node it ends at, where it passes through it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum End<T: Real> {
    Cut(Point3<T>),
    Node(Pass),
}

/// **What a divided sweep read**: the arcs inside the ball, and the
/// ruling angles of the sheet's passes through the apex the ball holds.
#[derive(Clone, Debug)]
pub(crate) struct Divided<T: Real> {
    pub(crate) arcs: Vec<Swept<T>>,
    pub(crate) nodes: Vec<f64>,
    /// As [`Sweep::unclaimed`].
    pub(crate) unclaimed: Vec<&'static str>,
}

/// **The sweep of a cone whose apex lies on its partner** ([`DividedCone`]):
/// the one sheet read round the turn, its passes through the apex found
/// as the simple zeros of `p₁` and read against the ball as a branch
/// point is (both sides of the zero at once, the cell halved toward it),
/// and the turn cut into arcs at those passes and at the cut ends.
///
/// # Errors
///
/// [`SweepRefusal`].
pub(crate) fn sweep_divided<T: Decide<Value = T>>(
    cone: &RuledCone<T>,
    ball: impl Into<SectionDomain<T>>,
    band: Band,
    about: Option<geom::Frame<T>>,
) -> Result<Divided<T>, SweepRefusal> {
    let side = DividedCone(cone);
    let mut sweeper = Sweeper::new(&side, ball.into(), band, about);
    let cells = sweeper.tiled()?;
    let mut events = Vec::new();
    for &(cell, disc) in &cells {
        match disc {
            Disc::Rise | Disc::Fall => events.extend(sweeper.passes(cell, disc == Disc::Rise)?),
            Disc::Positive | Disc::Negative | Disc::Touch { .. } => {
                for leaf in sweeper.leaves(&[cell], Sheet::Plus)? {
                    events.push(sweeper.event(leaf, Sheet::Plus, false));
                }
            }
        }
    }
    let nodes = events
        .iter()
        .filter_map(|e| match *e {
            Event::Node { pass } => Some(pass.phi),
            Event::Side(..) | Event::Cut { .. } => None,
        })
        .collect();
    let mut arcs = cut_noded(&events, true, events.len() / 2)?;
    // A loop the ball holds whole passes no node, so the sheet passes
    // through the apex nowhere on it: every cell is one of the sheet's.
    let turn: Vec<Piece<T>> = cells
        .iter()
        .map(|&(cell, _)| Piece::sheet(cell, Sheet::Plus, false))
        .collect();
    sweeper.read_windings(&mut arcs, || turn);
    Ok(Divided {
        arcs,
        nodes,
        unclaimed: sweeper.unclaimed,
    })
}

/// **A walk's readings cut into its arcs**: each stretch inside the ball
/// from a node or an entering cut end to the next node or leaving cut
/// end is an arc; a walk with neither is [`cut_loop`]'s, one loop where it
/// lies inside (witnessed at `events[middle]`), none where outside.
fn cut_noded<T: Real>(
    events: &[Event<T>],
    encircles: bool,
    middle: usize,
) -> Result<Vec<Swept<T>>, SweepRefusal> {
    let inconsistent =
        SweepRefusal::Inconsistent("the ruling sweep reads one stretch of a sheet on both sides");
    let boundary = |e: &Event<T>| {
        matches!(
            e,
            Event::Node { .. }
                | Event::Cut {
                    entering: false,
                    ..
                }
        )
    };
    if !events.iter().any(|e| matches!(e, Event::Node { .. })) {
        return cut_loop(events, encircles, middle);
    }
    let Some(start) = events.iter().position(boundary) else {
        return Err(inconsistent);
    };
    let n = events.len();
    let mut arcs = Vec::new();
    // The open arc: where it starts, the point beside an entering cut
    // end, and the points read inside along it.
    type Open<T> = (End<T>, Option<Point3<T>>, Vec<Point3<T>>);
    let opened = |e: Event<T>| -> Option<Open<T>> {
        match e {
            Event::Node { pass } => Some((End::Node(pass), None, Vec::new())),
            Event::Side(..) | Event::Cut { .. } => None,
        }
    };
    let closed =
        |(from, beside, points): Open<T>, to: End<T>| -> Result<Swept<T>, SweepRefusal> {
            let witness = points.get(points.len() / 2).copied().or(beside).ok_or(
                SweepRefusal::Inconsistent(
                    "the ruling sweep read an arc of a sheet with no point inside the ball",
                ),
            )?;
            Ok(Swept {
                ends: Some([from, to]),
                witness,
                encircles: false,
                winds_partner: false,
            })
        };
    let mut open = opened(events[start]);
    for k in 1..=n {
        open = match (open, events[(start + k) % n]) {
            (None, Event::Side(false, _)) => None,
            (
                None,
                Event::Cut {
                    entering: true,
                    at,
                    inside,
                },
            ) => Some((End::Cut(at), Some(inside), Vec::new())),
            (Some((from, beside, mut points)), Event::Side(true, at)) => {
                points.extend(at);
                Some((from, beside, points))
            }
            (
                Some(run),
                Event::Cut {
                    entering: false,
                    at,
                    ..
                },
            ) => {
                arcs.push(closed(run, End::Cut(at))?);
                None
            }
            (Some(run), Event::Node { pass }) => {
                arcs.push(closed(run, End::Node(pass))?);
                Some((End::Node(pass), None, Vec::new()))
            }
            _ => return Err(inconsistent),
        };
    }
    // Round the walk, it stands where it started.
    if open.is_some() != opened(events[start]).is_some() {
        return Err(inconsistent);
    }
    Ok(arcs)
}

/// Whether `cell` is as narrow as the sweep reads ([`FLOOR`]).
fn at_floor<T: Decide<Value = T>>(cell: &Cell<T>) -> bool {
    cell.width() <= FLOOR
}

/// **What stops a cell no test settled from being split.**
#[derive(Clone, Copy, Debug)]
enum Stuck {
    /// It is as narrow as the sweep reads ([`FLOOR`]).
    Floor,
    /// The sweep has read all the cells it may ([`CELLS`]).
    Spent(RanOut),
}

struct Sweeper<'a, T: Real, R> {
    ruled: &'a R,
    ball: SectionDomain<T>,
    band: Band,
    /// The cells read, under [`CELLS`].
    work: Counter,
    touches: Vec<Touch<T>>,
    /// The angles of the crossing tangencies the ball holds, each a node
    /// every walk through it passes.
    crossings: Vec<f64>,
    /// The partner's frame, its origin on its axis, where the sweep reads
    /// each whole loop's winding about that axis (`Sweeper::winds_about`).
    about: Option<geom::Frame<T>>,
    /// The windings read and not settled ([`Sweep::unclaimed`]).
    unclaimed: Vec<&'static str>,
}

impl<'a, T: Decide<Value = T>, R: Ruled<T>> Sweeper<'a, T, R> {
    fn new(
        ruled: &'a R,
        ball: SectionDomain<T>,
        band: Band,
        about: Option<geom::Frame<T>>,
    ) -> Self {
        Self {
            ruled,
            ball,
            band,
            work: Counter::new(Allowed::fixed(CELLS)),
            touches: Vec::new(),
            crossings: Vec::new(),
            about,
            unclaimed: Vec::new(),
        }
    }

    fn run(&mut self) -> Result<Sweep<T>, SweepRefusal> {
        let cells = self.tiled()?;
        // A crossing the ball holds is a node every walk through it
        // passes; one within band of its boundary is a node the walks may
        // or may not reach, and escalates.
        let mut crossings = Vec::new();
        for t in self.touches.iter().filter(|t| t.crossing) {
            let past = self.past(V3::at(t.at));
            match self.reads(RulingRead::Cut, past) {
                Some(Reads::Below) => crossings.push(t.phi),
                Some(Reads::Above) => {}
                None => return Err(self.escalate(RulingRead::Cut, past)),
            }
        }
        self.crossings = crossings;
        if cells.iter().all(|(_, d)| d.positive() == Some(true)) {
            let turn: Vec<Cell<T>> = cells.into_iter().map(|(c, _)| c).collect();
            let mut components = Vec::new();
            for sheet in [Sheet::Plus, Sheet::Minus] {
                let leaves = self.leaves(&turn, sheet)?;
                let events = self.walk(leaves, sheet, false);
                let mut sheets = cut_noded(&events, true, 0)?;
                self.read_windings(&mut sheets, || {
                    turn.iter()
                        .map(|&cell| Piece::sheet(cell, sheet, false))
                        .collect()
                });
                components.extend(sheets);
            }
            return Ok(Sweep {
                components,
                loops: 2,
                touches: core::mem::take(&mut self.touches),
                unclaimed: core::mem::take(&mut self.unclaimed),
            });
        }
        let arcs = arcs(cells)?;
        let mut components = Vec::new();
        for arc in &arcs {
            components.extend(self.arc_components(arc)?);
        }
        Ok(Sweep {
            components,
            loops: arcs.len(),
            touches: core::mem::take(&mut self.touches),
            unclaimed: core::mem::take(&mut self.unclaimed),
        })
    }

    /// **The turn tiled into cells of `Δ`** ([`Disc`]), in the turn's
    /// order.
    fn tiled(&mut self) -> Result<Vec<(Cell<T>, Disc)>, SweepRefusal> {
        let mut cells = Vec::new();
        #[allow(clippy::cast_precision_loss)]
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        let width = core::f64::consts::TAU / START as f64;
        // Each first cut where `Δ`'s side and the ball's decide
        // ([`Self::cut_at`]), the last the first's turn on, so the cells
        // tile the turn. A cut
        // after the first where `Δ` decides at none of the five angles
        // [`off_a_zero`] offers about it is dropped: a branch cell must
        // reach past the stretch in the band it stands in, so the cells
        // either side of it are read as one. The first cut is kept
        // wherever it stands, so every cell lies in the turn [`Cell`]
        // reads, and the turn is never read over no cell.
        let cuts: Vec<f64> = (0..START)
            .filter_map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let base = width * k as f64;
                let at = self.cut_at(base, width).unwrap_or(base);
                (k == 0 || self.discriminant_reads(at)).then_some(at)
            })
            .collect();
        let Some(&first) = cuts.first() else {
            return Err(SweepRefusal::Inconsistent(
                "the ruling sweep kept no first cut, so its turn holds no cell",
            ));
        };
        for (k, &lo) in cuts.iter().enumerate() {
            // period: owed — should read its carrier's or chart's period; filed in
            // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
            let hi = cuts
                .get(k + 1)
                .copied()
                .unwrap_or(first + core::f64::consts::TAU);
            self.discriminant_cell(Cell::new(lo, hi), &mut cells)?;
        }
        Ok(cells)
    }

    /// Counts a cell read.
    fn spend(&mut self) {
        self.work.spend(1);
    }

    /// **What stops an unsettled `cell` from being split again**, `None`
    /// where nothing does. The floor is asked first: no cap cuts a cell
    /// that stands there.
    fn stuck(&self, cell: &Cell<T>) -> Option<Stuck> {
        if at_floor(cell) {
            Some(Stuck::Floor)
        } else if self.work.admits(1) {
            None
        } else {
            Some(Stuck::Spent(self.work.ran_out()))
        }
    }

    /// **The refusal of a cell that is `stuck`** on `reading`: at the
    /// floor its reading is in the band, and escalates.
    fn refused(&self, stuck: Stuck, row: RulingRead, reading: Iv<T>) -> SweepRefusal {
        match stuck {
            Stuck::Floor => self.escalate(row, reading),
            Stuck::Spent(cap) => SweepRefusal::Spent(cap),
        }
    }

    /// **Which side of zero `reading` is decided on**: its lower end
    /// past the band above, or its upper end past it below. A reading
    /// that straddles zero, or reaches into the band, decides neither.
    fn reads(&self, row: RulingRead, reading: Iv<T>) -> Option<Reads> {
        if self.positive(row, Margin::of(reading.lo)) {
            Some(Reads::Above)
        } else if self.positive(row, Margin::of(T::zero() - reading.hi)) {
            Some(Reads::Below)
        } else {
            None
        }
    }

    fn positive(&self, row: RulingRead, m: Margin<T>) -> bool {
        matches!(decide(row, m, self.band), Ok(Sign::Positive))
    }

    /// The bounds of `reading` straddle the band: its lower end decided
    /// negative and its upper end positive, past both of the band's
    /// edges.
    fn straddles(&self, row: RulingRead, reading: Iv<T>) -> bool {
        self.positive(row, Margin::of(T::zero() - reading.lo))
            && self.positive(row, Margin::of(reading.hi))
    }

    /// **The escalation of a cell no test settled**, on the enclosure
    /// `reading`: bounds that straddle the band escalate as one straddle
    /// on the row's own straddle row, bounds both `Zero` as a `Zero` no
    /// side passes.
    fn escalate(&self, row: RulingRead, reading: Iv<T>) -> SweepRefusal {
        let name = row;
        let bound_as = |m: T| decide_reported(name, Margin::of(m), self.band);
        SweepRefusal::Escalated(match (bound_as(reading.lo), bound_as(reading.hi)) {
            (Err(e), _) | (_, Err(e)) => e.erased(),
            (Ok(lower), Ok(upper)) if lower.sign < upper.sign => {
                straddle(row.straddle(), lower, upper, self.band).erased()
            }
            (Ok(_), Ok(upper)) if upper.sign == Sign::Zero => {
                gate_rejection(name, upper, self.band, SizedPass::NonZero).erased()
            }
            (Ok(_), Ok(upper)) => unreachable!(
                "`{}` escalated an enclosure decided {:?} at both ends: the sweep \
                 escalates only a cell no test settled",
                name.erased(),
                upper.sign
            ),
        })
    }

    /// Whether `Δ`'s side decides at the single angle `phi`.
    fn discriminant_reads(&self, phi: f64) -> bool {
        self.reads(
            RulingRead::Discriminant,
            self.ruled.discriminant(&Cell::at(phi)),
        )
        .is_some()
    }

    /// Whether the ball's side of every meeting at the single angle `phi`
    /// decides. Read where the sheets are smooth ([`Ruled::smooth`]), and
    /// taken as decided elsewhere, where a meeting may have no bound.
    fn sides_read(&self, phi: f64) -> bool {
        let at = Cell::at(phi);
        !self.positive(
            RulingRead::Discriminant,
            Margin::of(self.ruled.smooth(&at).lo),
        ) || [Sheet::Plus, Sheet::Minus]
            .into_iter()
            .all(|sheet| self.reads(RulingRead::Cut, self.side(&at, sheet)).is_some())
    }

    /// **Where a cell of `Δ` is cut near `at`**, within a cell of `width`:
    /// the first of [`off_a_zero`]'s where `Δ`'s side and the ball's both
    /// decide, else the first where `Δ`'s does, `None` where it decides at
    /// none. The cells of `Δ` are the sheets' first leaves, so a cut within
    /// the band of the ball's boundary would hold the leaves either side of
    /// it undecided to the floor, whatever the band.
    fn cut_at(&self, at: f64, width: f64) -> Option<f64> {
        let decided = || off_a_zero(at, width).filter(|&phi| self.discriminant_reads(phi));
        decided()
            .find(|&phi| self.sides_read(phi))
            .or_else(|| decided().next())
    }

    /// **`cell` cut in two** near its middle, at the first of
    /// [`off_a_zero`]'s where the reading `decides`. A cell's end is a reading
    /// every test of the cell shares, so an end within the band of a zero would
    /// hold the cell undecided to the floor at any width. Where the band holds
    /// every place tried, the cut is its edge ([`band_edge`]).
    fn split(&self, cell: &Cell<T>, decides: impl Fn(f64) -> bool) -> (Cell<T>, Cell<T>) {
        let (mid, width) = (cell.mid(), cell.width());
        let at = off_a_zero(mid, width)
            .find(|&phi| decides(phi))
            .or_else(|| band_edge(cell, decides))
            .unwrap_or(mid);
        (Cell::new(cell.lo, at), Cell::new(at, cell.hi))
    }

    /// The signed distance of the meetings `x` past the ball's boundary.
    fn past(&self, x: V3<T>) -> Iv<T> {
        x.less(self.ball.center())
            .norm()
            .shift(T::zero() - self.ball.radius())
    }

    /// **The signed distance of the cell's meetings on `sheet` past the
    /// ball's boundary**: [`Self::past`] of their enclosure, raised to
    /// the side's floor on their distance where it has one
    /// ([`Ruled::far`]).
    fn side(&self, cell: &Cell<T>, sheet: Sheet) -> Iv<T> {
        let h = self.past(self.ruled.meeting(cell, sheet));
        match self.ruled.far(cell, sheet, self.ball.center()) {
            Some(floor) => Iv {
                lo: h.lo.max(floor - self.ball.radius()),
                hi: h.hi,
            },
            None => h,
        }
    }

    /// `Δ`'s reading of `cell`, split until each piece is one of
    /// [`Disc`], the pieces in the turn's order.
    fn discriminant_cell(
        &mut self,
        cell: Cell<T>,
        out: &mut Vec<(Cell<T>, Disc)>,
    ) -> Result<(), SweepRefusal> {
        let m = self.ruled.discriminant(&cell);
        self.spend();
        let kind = if self.positive(RulingRead::Discriminant, Margin::of(m.lo)) {
            Some(Disc::Positive)
        } else if self.positive(RulingRead::Discriminant, Margin::of(T::zero() - m.hi)) {
            Some(Disc::Negative)
        } else {
            self.branch(&cell, 1)
        };
        let kind = match kind {
            Some(kind) => Some(kind),
            None => self.touch(&cell)?.map(|t| {
                let crossing = t.crossing;
                self.touches.push(t);
                Disc::Touch { crossing }
            }),
        };
        if let Some(kind) = kind {
            out.push((cell, kind));
            return Ok(());
        }
        if let Some(stuck) = self.stuck(&cell) {
            return Err(self.refused(stuck, RulingRead::Discriminant, m));
        }
        let cut = self
            .cut_at(cell.mid(), cell.width())
            .or_else(|| band_edge(&cell, |phi| self.discriminant_reads(phi)));
        // The band's own width, which no cut narrows: read in parts.
        if let (None, Some(kind)) = (cut, self.branch(&cell, STRETCH_PARTS)) {
            out.push((cell, kind));
            return Ok(());
        }
        let at = cut.unwrap_or_else(|| cell.mid());
        let (l, r) = (Cell::new(cell.lo, at), Cell::new(at, cell.hi));
        self.discriminant_cell(l, out)?;
        self.discriminant_cell(r, out)
    }

    /// `Δ` monotone over `cell` with its ends decided on opposite sides:
    /// one simple zero, a branch point. Its slope is read over `parts` equal
    /// parts of the cell.
    fn branch(&self, cell: &Cell<T>, parts: u32) -> Option<Disc> {
        let slope = cell
            .parts(parts)
            .map(|part| self.ruled.discriminant_slope(&part))
            .reduce(Iv::hull)?;
        let monotone = self.positive(RulingRead::Slope, Margin::of(slope.lo))
            || self.positive(RulingRead::Slope, Margin::of(T::zero() - slope.hi));
        if !monotone {
            return None;
        }
        let end = |phi: f64| {
            self.reads(
                RulingRead::Discriminant,
                self.ruled.discriminant(&Cell::at(phi)),
            )
        };
        match (end(cell.lo), end(cell.hi)) {
            (Some(Reads::Below), Some(Reads::Above)) => Some(Disc::Rise),
            (Some(Reads::Above), Some(Reads::Below)) => Some(Disc::Fall),
            _ => None,
        }
    }

    /// **A double root of `Δ` in `cell`, decided a tangency** ([`Touch`]),
    /// for a side that reads a clearance ceiling ([`Ruled::ceiling`]):
    /// `Δ` decided on one side at both ends and turning between them (a
    /// maximum below zero, or a minimum above it), its slope decided at
    /// both ends; the core where the slope is in band found by bisection
    /// and widened by half its width either way; `Δ` monotone from each
    /// end to the core, every piece's slope decided; and the ceiling over
    /// the core decided on [`RulingRead::Tangency`]. `Zero` is the tangency; past it,
    /// or a cell of another shape, is none, and the cell is split; in
    /// band, it escalates.
    fn touch(&mut self, cell: &Cell<T>) -> Result<Option<Touch<T>>, SweepRefusal> {
        if self.ruled.ceiling(&Cell::at(cell.mid())).is_none() {
            return Ok(None);
        }
        let disc = |phi: f64| {
            self.reads(
                RulingRead::Discriminant,
                self.ruled.discriminant(&Cell::at(phi)),
            )
        };
        let slope = |phi: f64| {
            self.reads(
                RulingRead::Slope,
                self.ruled.discriminant_slope(&Cell::at(phi)),
            )
        };
        let (left, right, crossing) =
            match (disc(cell.lo), disc(cell.hi), slope(cell.lo), slope(cell.hi)) {
                (
                    Some(Reads::Below),
                    Some(Reads::Below),
                    Some(Reads::Above),
                    Some(Reads::Below),
                ) => (Reads::Above, Reads::Below, false),
                (
                    Some(Reads::Above),
                    Some(Reads::Above),
                    Some(Reads::Below),
                    Some(Reads::Above),
                ) => (Reads::Below, Reads::Above, true),
                _ => return Ok(None),
            };
        // The core: from the last angle whose slope reads `left` to the
        // first that reads `right`.
        let (mut l, mut r) = (cell.lo, cell.hi);
        let mut flat = None;
        for _ in 0..SETTLE {
            let mid = geom::mid_param(l, r);
            match slope(mid) {
                Some(x) if x == left => l = mid,
                Some(_) => r = mid,
                None => {
                    flat = Some(mid);
                    break;
                }
            }
        }
        if let Some(flat) = flat {
            let (mut a, mut b) = (flat, flat);
            for _ in 0..SETTLE {
                let mid = geom::mid_param(l, a);
                if slope(mid) == Some(left) {
                    l = mid
                } else {
                    a = mid
                }
                let mid = geom::mid_param(b, r);
                if slope(mid) == Some(right) {
                    r = mid
                } else {
                    b = mid
                }
            }
        }
        let width = 0.5 * (r - l);
        let (a, b) = ((l - width).max(cell.lo), (r + width).min(cell.hi));
        if disc(geom::mid_param(a, b)).is_some() {
            return Ok(None);
        }
        if !self.monotone_over(cell.lo, a, left) || !self.monotone_over(b, cell.hi, right) {
            return Ok(None);
        }
        let core = Cell::new(a, b);
        let Some(ceiling) = self.ruled.ceiling(&core) else {
            return Ok(None);
        };
        match decide_reported(RulingRead::Tangency, Margin::of(ceiling), self.band) {
            Ok(geom_core::Decided {
                sign: Sign::Zero,
                margin,
                ..
            }) => {
                let phi = geom::mid_param(a, b);
                Ok(Some(Touch {
                    phi,
                    at: self.chosen(phi, Sheet::Plus),
                    crossing,
                    margin,
                }))
            }
            Ok(_) => Ok(None),
            Err(diag) => Err(SweepRefusal::Escalated(diag.erased())),
        }
    }

    /// Whether `[lo, hi]` tiles into pieces each with `Δ`'s slope read
    /// `want`, within the floor and the budget.
    fn monotone_over(&mut self, lo: f64, hi: f64, want: Reads) -> bool {
        let mut open = vec![(lo, hi)];
        while let Some((lo, hi)) = open.pop() {
            if hi <= lo {
                continue;
            }
            let cell = Cell::new(lo, hi);
            self.spend();
            if self.reads(RulingRead::Slope, self.ruled.discriminant_slope(&cell)) == Some(want) {
                continue;
            }
            // Either stop leaves the slope unread here, so the cell is no
            // tangency's; what refuses is the cell that is split for it.
            if self.stuck(&cell).is_some() {
                return false;
            }
            let mid = cell.mid();
            open.extend([(lo, mid), (mid, hi)]);
        }
        true
    }

    /// **One arc's components**: its branch cells read sheet-wise, its
    /// two sheets' leaves, and the loop they make cut by the ball.
    fn arc_components(&mut self, arc: &Arc<T>) -> Result<Vec<Swept<T>>, SweepRefusal> {
        let mut smooth = arc.smooth.clone();
        let rise = self.branch_side(arc.rise, true, &mut smooth)?;
        let fall = self.branch_side(arc.fall, false, &mut smooth)?;
        let plus = self.leaves(&smooth, Sheet::Plus)?;
        // The leaf at the arc's middle, by the angle the arc spans: the
        // leaves tile `smooth`, which runs from the rise to the fall.
        let half = smooth.iter().map(Cell::width).sum::<f64>() / 2.0;
        let middle = plus
            .iter()
            .scan(0.0, |run, l| {
                *run += l.cell().width();
                Some(*run)
            })
            .position(|run| run >= half)
            .unwrap_or(plus.len().saturating_sub(1));
        // Along the loop: the first sheet from the rise to the fall, then
        // the second back, each through the crossings on the arc.
        let mut events = vec![Event::Side(rise, None)];
        events.extend(self.walk(plus, Sheet::Plus, false));
        events.push(Event::Side(fall, None));
        let mut back = self.leaves(&smooth, Sheet::Minus)?;
        back.reverse();
        events.extend(self.walk(back, Sheet::Minus, true));
        let mut components = cut_noded(&events, false, 1 + middle)?;
        self.read_windings(&mut components, || Piece::arc(arc));
        Ok(components)
    }

    /// **A walk along `sheet` over `leaves`**, in the walk's order
    /// (`backward`: against the angle), a pass through each crossing the
    /// leaves reach placed before the first leaf past its angle.
    fn walk(&self, leaves: Vec<Leaf<T>>, sheet: Sheet, backward: bool) -> Vec<Event<T>> {
        // The ruling angle's period, and half of it.
        let turn = geom_core::period::Period::<f64>::angle().length();
        let half = 0.5 * turn;
        // The leaves' angles unwrapped in the walk's own order: an arc read
        // across the turn's seam ([`arcs`]) steps back a turn there, and
        // the walk reads its angles on from its start.
        let mut offset = 0.0;
        let mut last: Option<f64> = None;
        let span: Vec<(f64, f64)> = leaves
            .iter()
            .map(|l| {
                let c = l.cell();
                if let Some(last) = last {
                    if !backward && c.lo + offset < last - half {
                        offset += turn;
                    } else if backward && c.hi + offset > last + half {
                        offset -= turn;
                    }
                }
                last = Some(if backward {
                    c.lo + offset
                } else {
                    c.hi + offset
                });
                (c.lo + offset, c.hi + offset)
            })
            .collect();
        let (lo, hi) = span
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &(a, b)| {
                (lo.min(a), hi.max(b))
            });
        // Each crossing at its angle in that frame, a turn either way.
        let mut pending: Vec<(f64, f64)> = self
            .crossings
            .iter()
            .flat_map(|&phi| {
                [-2.0, -1.0, 0.0, 1.0, 2.0]
                    .into_iter()
                    .map(move |k| (phi, phi + k * turn))
            })
            .filter(|&(_, at)| lo < at && at < hi)
            .collect();
        let node = |phi: f64| Event::Node {
            pass: Pass {
                phi,
                sheet,
                backward,
            },
        };
        let mut out = Vec::new();
        for (leaf, (a, b)) in leaves.into_iter().zip(span) {
            pending.retain(|&(phi, at)| {
                let past = if backward { b <= at } else { a >= at };
                if past {
                    out.push(node(phi));
                }
                !past
            });
            out.push(self.event(leaf, sheet, backward));
        }
        out.extend(pending.into_iter().map(|(phi, _)| node(phi)));
        out
    }

    /// **A branch point's side of the ball**, read sheet-wise: both
    /// meetings over its cell decided on one side. Otherwise the cell is
    /// halved toward the zero, the half clear of it joining `smooth` at
    /// the arc's `rising` end, and at the last shrunk to the stretch over
    /// which `Δ` stands in band ([`Self::in_band_stretch`]), so that what is
    /// read does not rest on where the cuts fell. That stretch is read in parts.
    fn branch_side(
        &mut self,
        mut cell: Cell<T>,
        rising: bool,
        smooth: &mut Vec<Cell<T>>,
    ) -> Result<bool, SweepRefusal> {
        let mut shrunk = false;
        loop {
            let both = self.sides_over(&cell, rising, if shrunk { STRETCH_PARTS } else { 1 });
            self.spend();
            // An arc with no cell clear of its branch points has no stretch
            // to witness it on: split until it has one.
            let side = if self.positive(RulingRead::Branch, Margin::of(T::zero() - both.hi)) {
                Some(true)
            } else if self.positive(RulingRead::Branch, Margin::of(both.lo)) {
                Some(false)
            } else {
                None
            };
            if let (Some(inside), false) = (side, smooth.is_empty()) {
                return Ok(inside);
            }
            if let Some(stuck) = self.stuck(&cell) {
                let (row, reading) = match side {
                    None => (RulingRead::Branch, both),
                    Some(_) => (RulingRead::Discriminant, self.ruled.discriminant(&cell)),
                };
                return Err(self.refused(stuck, row, reading));
            }
            // Cut where `Δ`'s side decides, off the middle where the zero
            // stands within the band of it.
            let cut = self.cut_at(cell.mid(), cell.width()).and_then(|at| {
                self.reads(
                    RulingRead::Discriminant,
                    self.ruled.discriminant(&Cell::at(at)),
                )
                .map(|reads| (at, reads == Reads::Above))
            });
            if cut.is_none() && !shrunk {
                shrunk = true;
                let inner = self.in_band_stretch(&cell);
                // The strip between the zero and the arc is positive.
                if rising && inner.hi < cell.hi {
                    smooth.insert(0, Cell::new(inner.hi, cell.hi));
                } else if !rising && cell.lo < inner.lo {
                    smooth.push(Cell::new(cell.lo, inner.lo));
                }
                cell = inner;
                continue;
            }
            let Some((at, positive)) = cut else {
                // The branch point placed to within the band of the zero:
                // where its side of the ball is still undecided, a
                // boundary within band of it.
                return Err(match side {
                    None => self.escalate(RulingRead::Branch, both),
                    Some(_) => {
                        self.escalate(RulingRead::Discriminant, self.ruled.discriminant(&cell))
                    }
                });
            };
            let (l, r) = (Cell::new(cell.lo, at), Cell::new(at, cell.hi));
            match (positive, rising) {
                // The zero in the left part: a rise's right part is
                // positive and joins the arc's start.
                (true, true) => {
                    smooth.insert(0, r);
                    cell = l;
                }
                (false, true) => cell = r,
                // A fall's left part is positive and joins its end.
                (true, false) => {
                    smooth.push(l);
                    cell = r;
                }
                (false, false) => cell = l,
            }
        }
    }

    /// Both sheets' meetings over a branch point's `cell` past the ball's
    /// boundary, read over `parts` equal parts of it from the arc's side and
    /// hulled. A part over which `Δ` stands below zero adds nothing: its
    /// rulings miss the partner, and a sheet's quotient there is no meeting.
    fn sides_over(&self, cell: &Cell<T>, rising: bool, parts: u32) -> Iv<T> {
        let over = |part: Cell<T>| {
            self.side(&part, Sheet::Plus)
                .hull(self.side(&part, Sheet::Minus))
        };
        // From the arc's own end, whose part always adds.
        let arc = if rising {
            cell.parts(parts).last()
        } else {
            cell.parts(parts).next()
        };
        let first = over(arc.unwrap_or(*cell));
        cell.parts(parts).fold(first, |sides, part| {
            let (most, with) = (self.ruled.discriminant(&part).hi, sides.hull(over(part)));
            Iv {
                lo: most.select_le_zero(sides.lo, with.lo),
                hi: most.select_le_zero(sides.hi, with.hi),
            }
        })
    }

    /// **The stretch of `cell` over which `Δ`'s side is undecided**, about its
    /// middle, where it is: `Δ` is monotone over the cell and decided at its
    /// ends, so each end is bisected toward the middle while it decides, and
    /// then stands off it to the nearest place tried where the ball's side
    /// decides too: what is clear of the stretch is leaves of the sheets, and
    /// a leaf's end within band of the ball would hold it undecided.
    fn in_band_stretch(&self, cell: &Cell<T>) -> Cell<T> {
        let edge = |end: f64| {
            let near = last_decided(end, cell.mid(), |at| self.discriminant_reads(at));
            (0..SETTLE)
                .rev()
                .map(|halvings| 0.5f64.powi(halvings as i32))
                .map(|share| near + (end - near) * share)
                .find(|&at| self.discriminant_reads(at) && self.sides_read(at))
                .unwrap_or(near)
        };
        Cell::new(edge(cell.lo), edge(cell.hi))
    }

    /// **A pass of a divided sheet through the apex in `cell`**, read
    /// against the ball as [`Self::branch_side`] reads a branch point:
    /// the cell's meetings decided inside (a node) or outside, else the
    /// cell cut where `Δ` decides and the half clear of the zero read
    /// leaf by leaf, in the turn's order about the pass, and at the last
    /// read in parts. `rising`: `Δ`
    /// reads below zero at the cell's start.
    fn passes(&mut self, mut cell: Cell<T>, rising: bool) -> Result<Vec<Event<T>>, SweepRefusal> {
        let start = if rising { Reads::Below } else { Reads::Above };
        let (mut before, mut after) = (Vec::new(), Vec::new());
        let mut parts = 1;
        let at_pass = loop {
            let h = cell
                .parts(parts)
                .map(|part| self.side(&part, Sheet::Plus))
                .reduce(Iv::hull)
                .unwrap_or_else(|| self.side(&cell, Sheet::Plus));
            self.spend();
            if self.positive(RulingRead::Branch, Margin::of(T::zero() - h.hi)) {
                // The cell's ends are points of the arcs either side,
                // decided inside with it: an arc between two passes reads
                // a point even where no leaf lies between them.
                let at = |phi: f64| Some(self.chosen(phi, Sheet::Plus));
                before.push(Event::Side(true, at(cell.lo)));
                after.insert(0, Event::Side(true, at(cell.hi)));
                break Event::Node {
                    pass: Pass {
                        phi: cell.mid(),
                        sheet: Sheet::Plus,
                        backward: false,
                    },
                };
            }
            if self.positive(RulingRead::Branch, Margin::of(h.lo)) {
                break Event::Side(false, None);
            }
            if let Some(stuck) = self.stuck(&cell) {
                return Err(self.refused(stuck, RulingRead::Branch, h));
            }
            let cut = self.cut_at(cell.mid(), cell.width()).and_then(|at| {
                self.reads(
                    RulingRead::Discriminant,
                    self.ruled.discriminant(&Cell::at(at)),
                )
                .map(|reads| (at, reads))
            });
            if cut.is_none() && parts == 1 {
                parts = STRETCH_PARTS;
                continue;
            }
            let Some((at, reads)) = cut else {
                return Err(self.escalate(RulingRead::Branch, h));
            };
            let (l, r) = (Cell::new(cell.lo, at), Cell::new(at, cell.hi));
            if reads == start {
                // The zero lies past the cut.
                for leaf in self.leaves(&[l], Sheet::Plus)? {
                    before.push(self.event(leaf, Sheet::Plus, false));
                }
                cell = r;
            } else {
                let mut right = Vec::new();
                for leaf in self.leaves(&[r], Sheet::Plus)? {
                    right.push(self.event(leaf, Sheet::Plus, false));
                }
                right.extend(after);
                after = right;
                cell = l;
            }
        };
        before.push(at_pass);
        before.extend(after);
        Ok(before)
    }

    /// **A sheet's leaves over `cells`**, each cell split until each
    /// piece is decided inside, outside, or one cut end.
    fn leaves(&mut self, cells: &[Cell<T>], sheet: Sheet) -> Result<Vec<Leaf<T>>, SweepRefusal> {
        let mut out = Vec::new();
        for &cell in cells {
            self.leaf(cell, sheet, &mut out)?;
        }
        Ok(out)
    }

    fn leaf(
        &mut self,
        cell: Cell<T>,
        sheet: Sheet,
        out: &mut Vec<Leaf<T>>,
    ) -> Result<(), SweepRefusal> {
        let x = self.ruled.meeting(&cell, sheet);
        let h = self.side(&cell, sheet);
        self.spend();
        if self.positive(RulingRead::Cut, Margin::of(T::zero() - h.hi)) {
            out.push(Leaf::Inside(cell));
            return Ok(());
        }
        if self.positive(RulingRead::Cut, Margin::of(h.lo)) {
            out.push(Leaf::Outside(cell));
            return Ok(());
        }
        if let Some(leaf) = self.monotone(&cell, sheet, x)? {
            out.push(leaf);
            return Ok(());
        }
        if let Some(stuck) = self.stuck(&cell) {
            return Err(self.refused(stuck, RulingRead::Cut, h));
        }
        let (l, r) = self.split(&cell, |phi| {
            self.reads(RulingRead::Cut, self.side(&Cell::at(phi), sheet))
                .is_some()
        });
        self.leaf(l, sheet, out)?;
        self.leaf(r, sheet, out)
    }

    /// **The sheet monotone against the ball over `cell`**: the distance
    /// from the ball's centre moves one way across it, so its two ends
    /// decide it, inside, outside, or one cut end between them. Read
    /// only where the side reads its sheets smooth ([`Ruled::smooth`]).
    fn monotone(
        &self,
        cell: &Cell<T>,
        sheet: Sheet,
        x: V3<T>,
    ) -> Result<Option<Leaf<T>>, SweepRefusal> {
        if !self.positive(
            RulingRead::Discriminant,
            Margin::of(self.ruled.smooth(cell).lo),
        ) {
            return Ok(None);
        }
        let dx = self.ruled.velocity(cell, sheet);
        let w = x.less(self.ball.center());
        let along = w.dot(dx);
        let scale = w.norm().hi * dx.norm().hi;
        // `(x − c)·x′` over `|x − c|·|x′|`, the cosine between the sheet's
        // tangent and the ray from the centre, levered by the ruling's.
        let lever = self.ruled.lever();
        let monotone = self.positive(
            RulingRead::Monotone,
            Margin::levered(along.lo / scale, lever),
        ) || self.positive(
            RulingRead::Monotone,
            Margin::levered((T::zero() - along.hi) / scale, lever),
        );
        if !monotone {
            return Ok(None);
        }
        let end = |phi: f64| self.reads(RulingRead::Cut, self.side(&Cell::at(phi), sheet));
        Ok(match (end(cell.lo), end(cell.hi)) {
            (Some(Reads::Below), Some(Reads::Below)) => Some(Leaf::Inside(*cell)),
            (Some(Reads::Above), Some(Reads::Above)) => Some(Leaf::Outside(*cell)),
            (Some(first), Some(_)) => {
                let entering = first == Reads::Above;
                Some(Leaf::Root {
                    cell: *cell,
                    entering,
                    at: self.settle(cell, sheet, entering)?,
                })
            }
            _ => None,
        })
    }

    /// **A cut end placed in its cell** by bisection on the sides of the
    /// meetings, stopping where the midpoint's side no longer decides
    /// past the band's escalation edge: a selection within the isolating
    /// cell, standing within that edge (`K·ε`, not the band's zero) of
    /// the boundary, plus its reading's own width. A midpoint whose
    /// reading straddles the band, its enclosure wider than the band
    /// about the boundary, cannot place the root there, and escalates on
    /// the cut's row.
    fn settle(
        &self,
        cell: &Cell<T>,
        sheet: Sheet,
        entering: bool,
    ) -> Result<Point3<T>, SweepRefusal> {
        let (mut lo, mut hi) = (cell.lo, cell.hi);
        let at = |phi: f64| self.ruled.meeting(&Cell::at(phi), sheet);
        for _ in 0..SETTLE {
            let mid = geom::mid_param(lo, hi);
            let past = self.side(&Cell::at(mid), sheet);
            match (self.reads(RulingRead::Cut, past), entering) {
                // Outside at `mid`: the root lies on the inside's side.
                (Some(Reads::Above), true) | (Some(Reads::Below), false) => lo = mid,
                (Some(Reads::Above), false) | (Some(Reads::Below), true) => hi = mid,
                (None, _) if self.straddles(RulingRead::Cut, past) => {
                    return Err(self.escalate(RulingRead::Cut, past));
                }
                (None, _) => return Ok(at(mid).mid()),
            }
        }
        Ok(at(geom::mid_param(lo, hi)).mid())
    }

    /// The meeting `sheet` has at the ruling `phi`.
    fn chosen(&self, phi: f64, sheet: Sheet) -> Point3<T> {
        self.ruled.meeting(&Cell::at(phi), sheet).mid()
    }

    /// **A leaf as one reading along its loop**, `backward` where the
    /// loop runs it against the angle. A cut end carries the meeting at
    /// its cell's inside end, decided inside by the leaf.
    fn event(&self, leaf: Leaf<T>, sheet: Sheet, backward: bool) -> Event<T> {
        let point = |phi: f64| self.chosen(phi, sheet);
        match leaf {
            Leaf::Inside(cell) => Event::Side(true, Some(point(cell.mid()))),
            Leaf::Outside(_) => Event::Side(false, None),
            Leaf::Root { cell, entering, at } => Event::Cut {
                entering: entering != backward,
                at,
                inside: point(if entering { cell.hi } else { cell.lo }),
            },
        }
    }

    /// **Each loop of `components` the ball holds whole read for its
    /// winding about the partner's axis** ([`Self::winds_about`]), over
    /// the walk `walk` gives, where the sweep was handed that axis. A
    /// walk is one sheet's turn or one arc's loop, so it makes one loop
    /// or none. A read that does not settle claims nothing (a weaker
    /// claim, never a wrong one), and is recorded with the margin that
    /// failed ([`Sweep::unclaimed`]).
    fn read_windings(&mut self, components: &mut [Swept<T>], walk: impl FnOnce() -> Vec<Piece<T>>) {
        let Some(frame) = self.about else {
            return;
        };
        if let Some(whole) = components.iter_mut().find(|c| c.ends.is_none()) {
            match self.winds_about(&frame, walk()) {
                Ok(winds) => whole.winds_partner = winds,
                Err(why) => self.unclaimed.push(why),
            }
        }
    }

    /// **Whether the loop `walk` runs round winds about `frame`'s axis**
    /// (module docs, "The partner's winding"): each piece's box, with the
    /// joints it shares with its neighbours, decided clear of the axis in
    /// the frame's plane and its turn there decided within
    /// [`super::winds::TRUSTED_TURN`]; a piece that is not is split. The
    /// turns' sum is then decided past half a turn or short of it.
    ///
    /// # Errors
    ///
    /// What did not settle, named: the margin of a piece at the floor,
    /// the read's bound on cells, a branch cell `Δ` decides at no cut, or
    /// a sum in band of half a turn. The caller claims nothing for it.
    fn winds_about(
        &mut self,
        frame: &geom::Frame<T>,
        mut walk: Vec<Piece<T>>,
    ) -> Result<bool, &'static str> {
        let trusted = T::from_f64(super::winds::TRUSTED_TURN);
        let lever = self.ruled.lever();
        loop {
            let boxes: Vec<V3<T>> = walk.iter().map(|p| self.piece_box(p)).collect();
            let n = boxes.len();
            let joint = |i: usize| boxes[(i + n - 1) % n].meet(boxes[i % n]);
            let start = frame.azimuth(joint(0).mid()).near(T::zero());
            let mut from = start;
            let mut unsettled = None;
            for (i, piece) in boxes.iter().enumerate() {
                let (into, out) = (joint(i), joint(i + 1));
                let clear = Margin::of(self.clearance(frame, piece.hull(into).hull(out)));
                if !self.positive(RulingRead::Winds, clear) {
                    unsettled = Some((i, UNCLEARED));
                    break;
                }
                let to = frame.azimuth(out.mid()).near(from);
                let short = Margin::levered(trusted - (to - from).abs(), lever);
                if !self.positive(RulingRead::Winds, short) {
                    unsettled = Some((i, UNTRUSTED));
                    break;
                }
                from = to;
            }
            match unsettled {
                None => return self.whole_turns(from - start, lever),
                Some((i, why)) => self.split_piece(&mut walk, i, why)?,
            }
        }
    }

    /// **The box a piece's meetings lie in**: its sheet's, or both sheets'
    /// over a branch cell.
    fn piece_box(&self, piece: &Piece<T>) -> V3<T> {
        match *piece {
            Piece::Sheet { cell, sheet, .. } => self.ruled.meeting(&cell, sheet),
            Piece::Branch { cell, .. } => self
                .ruled
                .meeting(&cell, Sheet::Plus)
                .hull(self.ruled.meeting(&cell, Sheet::Minus)),
        }
    }

    /// **How far the box `b` stands clear of `frame`'s axis**, read in
    /// the frame's plane: the largest of its rectangle's four distances
    /// past the axis, positive where the rectangle misses it.
    fn clearance(&self, frame: &geom::Frame<T>, b: V3<T>) -> T {
        let w = b.less(frame.origin());
        let (x, y) = (w.toward(frame.u_ref()), w.toward(frame.v_ref()));
        x.lo.max(T::zero() - x.hi).max(y.lo.max(T::zero() - y.hi))
    }

    /// **The walk's whole turns read from its turning `total`**: decided
    /// past half a turn (it winds) or short of it (it does not). The sum
    /// telescopes: each chord's turn ends at the azimuth the next one
    /// starts from, so `total` is the last joint's azimuth less the
    /// first's, the same joint read twice, a whole number of turns to
    /// rounding, and no closing check is read.
    fn whole_turns(&self, total: T, lever: geom_core::Lever<T>) -> Result<bool, &'static str> {
        match decide(
            RulingRead::Winds,
            Margin::levered(total.abs() - T::pi(), lever),
            self.band,
        ) {
            Ok(Sign::Positive) => Ok(true),
            Ok(Sign::Negative) => Ok(false),
            Ok(Sign::Zero) | Err(_) => Err(UNTURNED),
        }
    }

    /// **Piece `i` of `walk` split** where its `reading` did not settle:
    /// a sheet's cell in two, in the walk's order; a branch cell where
    /// `Δ` decides, the zero's half staying the branch, the positive half
    /// a cell of both sheets either side of it, the negative half dropped
    /// (no meeting lies over it).
    ///
    /// # Errors
    ///
    /// At the floor, `why`, the margin that did not settle; above it, past
    /// the read's bound on cells, [`UNREAD`]; [`UNCUT`].
    fn split_piece(
        &mut self,
        walk: &mut Vec<Piece<T>>,
        i: usize,
        why: &'static str,
    ) -> Result<(), &'static str> {
        let piece = walk[i];
        let cell = piece.cell();
        self.spend();
        // The floor first, as [`Self::stuck`].
        if at_floor(&cell) {
            return Err(why);
        }
        if self.work.spent() > WINDING_CELLS {
            return Err(UNREAD);
        }
        match piece {
            Piece::Sheet {
                sheet, backward, ..
            } => {
                let (l, r) = self.split(&cell, |_| true);
                let (a, b) = if backward { (r, l) } else { (l, r) };
                walk[i] = Piece::sheet(a, sheet, backward);
                walk.insert(i + 1, Piece::sheet(b, sheet, backward));
            }
            Piece::Branch { rising, .. } => {
                let cut = off_a_zero(cell.mid(), cell.width()).find_map(|at| {
                    self.reads(
                        RulingRead::Discriminant,
                        self.ruled.discriminant(&Cell::at(at)),
                    )
                    .map(|reads| (at, reads == Reads::Above))
                });
                let Some((at, positive)) = cut else {
                    return Err(UNCUT);
                };
                let (l, r) = (Cell::new(cell.lo, at), Cell::new(at, cell.hi));
                let (zero, clear) = match (positive, rising) {
                    (true, true) => (l, Some(r)),
                    (false, true) => (r, None),
                    (true, false) => (r, Some(l)),
                    (false, false) => (l, None),
                };
                walk[i] = Piece::Branch { cell: zero, rising };
                if let Some(c) = clear {
                    // A rise is entered on the minus sheet and left on the
                    // plus; a fall the other way round.
                    let (before, after) = if rising {
                        (
                            Piece::sheet(c, Sheet::Minus, true),
                            Piece::sheet(c, Sheet::Plus, false),
                        )
                    } else {
                        (
                            Piece::sheet(c, Sheet::Plus, false),
                            Piece::sheet(c, Sheet::Minus, true),
                        )
                    };
                    walk.insert(i + 1, after);
                    if i == 0 {
                        walk.push(before);
                    } else {
                        walk.insert(i, before);
                    }
                }
            }
        }
        Ok(())
    }
}

/// **`Δ`'s cells grouped into its arcs**: a rise, the positive cells
/// after it, a fall. The turn is read from just past a fall, so an arc
/// across the angle's seam is read whole.
fn arcs<T: Real>(cells: Vec<(Cell<T>, Disc)>) -> Result<Vec<Arc<T>>, SweepRefusal> {
    let inconsistent = SweepRefusal::Inconsistent(
        "the ruling sweep's cells of the discriminant do not alternate rise and fall",
    );
    let Some(after) = cells.iter().position(|(_, d)| *d == Disc::Fall) else {
        return if cells.iter().all(|(_, d)| d.positive() == Some(false)) {
            Ok(Vec::new())
        } else {
            Err(inconsistent)
        };
    };
    let n = cells.len();
    let mut arcs = Vec::new();
    let mut open: Option<(Cell<T>, Vec<Cell<T>>)> = None;
    for k in 1..=n {
        let (cell, kind) = cells[(after + k) % n];
        open = match (
            open,
            kind.positive()
                .map_or(kind, |p| if p { Disc::Positive } else { Disc::Negative }),
        ) {
            (None, Disc::Negative) => None,
            (None, Disc::Rise) => Some((cell, Vec::new())),
            (Some((rise, mut smooth)), Disc::Positive) => {
                smooth.push(cell);
                Some((rise, smooth))
            }
            (Some((rise, smooth)), Disc::Fall) => {
                arcs.push(Arc {
                    rise,
                    fall: cell,
                    smooth,
                });
                None
            }
            _ => return Err(inconsistent),
        };
    }
    if open.is_some() {
        return Err(inconsistent);
    }
    Ok(arcs)
}

/// An open stretch inside the ball, as [`cut_loop`] walks it.
type Stretch<T> = (Point3<T>, Point3<T>, Vec<Point3<T>>);

/// **One loop's readings cut into its components**: each stretch inside
/// the ball between an entering cut end and the next leaving one is an
/// open component; a loop no cut end crosses is one component where it
/// lies inside, none where outside, witnessed at `events[middle]`.
/// `encircles` is the loop's winding about the ruled side.
fn cut_loop<T: Real>(
    events: &[Event<T>],
    encircles: bool,
    middle: usize,
) -> Result<Vec<Swept<T>>, SweepRefusal> {
    let inconsistent =
        SweepRefusal::Inconsistent("the ruling sweep reads one stretch of a sheet on both sides");
    let Some(start) = events.iter().position(|e| {
        matches!(
            e,
            Event::Cut {
                entering: false,
                ..
            }
        )
    }) else {
        if events.iter().any(|e| !matches!(e, Event::Side(..))) {
            return Err(inconsistent);
        }
        let sides: Vec<bool> = events
            .iter()
            .filter_map(|e| match *e {
                Event::Side(inside, _) => Some(inside),
                Event::Cut { .. } | Event::Node { .. } => None,
            })
            .collect();
        let inside = sides.first().copied().unwrap_or(false);
        if sides.iter().any(|&s| s != inside) {
            return Err(inconsistent);
        }
        if !inside {
            return Ok(Vec::new());
        }
        let Some(Event::Side(true, Some(witness))) = events.get(middle).copied() else {
            return Err(SweepRefusal::Inconsistent(
                "the ruling sweep read a loop inside the ball but no point at its middle",
            ));
        };
        return Ok(vec![Swept {
            ends: None,
            witness,
            encircles,
            winds_partner: false,
        }]);
    };
    // From just past a leaving cut end: outside, until the next entering.
    let n = events.len();
    let mut out = Vec::new();
    // The open stretch: its entering cut end, the point beside it, and
    // the points read inside along it.
    let mut run: Option<Stretch<T>> = None;
    for k in 1..=n {
        run = match (run, events[(start + k) % n]) {
            (None, Event::Side(false, _)) => None,
            (
                None,
                Event::Cut {
                    entering: true,
                    at,
                    inside,
                },
            ) => Some((at, inside, Vec::new())),
            (Some((from, inside, mut points)), Event::Side(true, at)) => {
                points.extend(at);
                Some((from, inside, points))
            }
            (
                Some((from, inside, points)),
                Event::Cut {
                    entering: false,
                    at,
                    ..
                },
            ) => {
                out.push(Swept {
                    ends: Some([End::Cut(from), End::Cut(at)]),
                    witness: points.get(points.len() / 2).copied().unwrap_or(inside),
                    encircles: false,
                    winds_partner: false,
                });
                None
            }
            _ => return Err(inconsistent),
        };
    }
    if run.is_some() {
        return Err(inconsistent);
    }
    Ok(out)
}

/// **What a coverage read**: the cells, and the deepest halving of the
/// first cut's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Coverage {
    pub(crate) cells: usize,
    pub(crate) depth: u32,
}

/// **Why a coverage did not close**, with the cell it stopped in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Uncovered {
    /// **A meeting in no tube, proved**: the ruling at the cell's middle meets
    /// the partner inside the ball, and that meeting's box touches no tube's.
    Missed([f64; 2]),
    /// The walk stopped short, its cells or its halvings spent, and found no
    /// such meeting: it says nothing of the count.
    Short([f64; 2]),
}

/// Where a cell's rulings meet the partner on one of the two roots.
enum Met {
    /// Nowhere, or past the ball.
    Nowhere,
    /// In this box, where they do.
    In(crate::ssi::enclose::Box3),
    /// Neither form of the root encloses it.
    Unplaced,
}

/// The first cut's cells of the turn, for [`coverage`].
// work-bound: unspendable — every cell is read, and where the halving starts from turns on how many
const COVERAGE_START: i32 = 64;
/// The halvings of the first cut's cells [`coverage`] takes before it
/// gives up on a cell.
// work-bound: cap — the coverage is told as stopped short, to a debug assertion that asserts nothing then
pub(crate) const COVERAGE_DEPTH: u32 = 30;
/// The cells [`coverage`] reads before it gives up, at the least.
// work-bound: cap — the coverage is told as stopped short, to a debug assertion that asserts nothing then
pub(crate) const COVERAGE_CELLS: usize = 1 << 18;
/// The cells [`coverage`] reads per tube box before it gives up, where
/// that is more than [`COVERAGE_CELLS`]: a cell is covered where its
/// meetings' enclosure fits one box, so a chain of more boxes takes more
/// cells, the more the narrower the tube. A measurement: a cone pair's
/// two arcs through its apex at ε `1e-12` (cone axis `(1, 1, 1)`, a
/// sphere through the apex tilted near the critical, `8 426` and `12 189`
/// boxes) close within 34 cells a box and run past `COVERAGE_CELLS`; a
/// cone's crossing tangency whose lines close on the generator, and a
/// narrow cone pair's crossing moved off the frames, at ε `1e-12`, run
/// past 128 a box beside the crossing and close within 1 024 (hosted
/// probe, run 50225216657: the first row `728` s in debug, a row that
/// never ran past 128 no slower than at 128).
// work-bound: cap — the coverage is told as stopped short, to a debug assertion that asserts nothing then
pub(crate) const COVERAGE_CELLS_PER_BOX: usize = 1024;

/// **[`coverage`] over whichever of two walls closes it**: the narrower
/// cylinder's rulings first, a cone's last, and the other wall's where those
/// stop short. The section of a thin wall and a wide one goes round the thin
/// one, and folds beside its own two edges alone; on the wide one it lies
/// along a few rulings, near a flat of an elliptic one along almost one, whose
/// cells have to be cut to its breadth over the wall's.
pub(crate) fn coverage_of_either(
    (a, b): (&geom::Surface<f64>, &geom::Surface<f64>),
    ball: SectionDomain<f64>,
    tubes: &[crate::ssi::enclose::Box3],
) -> Result<Coverage, Uncovered> {
    let breadth = |s: &geom::Surface<f64>| match s {
        geom::Surface::Cylinder { radius, .. } => radius.get(),
        geom::Surface::EllipticCylinder { section, .. } => section.semi_u().max(section.semi_v()),
        _ => f64::INFINITY,
    };
    let (first, other) = if breadth(b) < breadth(a) {
        (b, a)
    } else {
        (a, b)
    };
    match coverage(first, other, ball, tubes) {
        Err(Uncovered::Short(at)) => match coverage(other, first, ball, tubes) {
            Err(Uncovered::Short(_)) => Err(Uncovered::Short(at)),
            read => read,
        },
        read => read,
    }
}

/// **A cell's rulings**, `p + t·a`, on enclosures: a cylinder's round its wall
/// along its axis, from its own frame; a cone's from its apex along its
/// generators, which turn.
struct Rulings {
    /// The base `p` and the direction `a`.
    at: [V3<Interval>; 2],
    /// Their slopes along the angle.
    slope: [V3<Interval>; 2],
}

type RulingsOver = Box<dyn Fn(&Cell<Interval>) -> Rulings>;
type BilinearForm = Box<dyn Fn(V3<Interval>, V3<Interval>) -> Iv<Interval>>;

/// The hull of an enclosure's two ends.
fn hull(i: Iv<Interval>) -> Interval {
    use geom_core::SpanLocate as _;
    i.lo.enclosure_hull(i.hi)
}

/// **A partner's form along a ruled wall's rulings** ([`coverage`]).
struct OnRulings {
    rulings: RulingsOver,
    /// The partner as `q(w, w) = k`, `w` a point's offset from its centre: the
    /// centre, `q` as the symmetric form it is of two vectors, and `k`.
    centre: Point3<Interval>,
    form: BilinearForm,
    level: Interval,
}

/// `(A, B, C)` of a cell's rulings, `A·t² + 2B·t + C` the partner's form on
/// them, and their discriminant `B² − AC`.
type Along = ([Iv<Interval>; 3], Iv<Interval>);

impl OnRulings {
    /// The rulings of `ruled` against `partner`, `None` for a pair that the
    /// coverage does not read.
    fn of(ruled: &geom::Surface<f64>, partner: &geom::Surface<f64>) -> Option<Self> {
        // from_f64: concrete — a radius or a half-angle the f64 surfaces store, exact as it is stored
        let lift = Interval::from_f64;
        // A frame at `Interval` is the enclosure of the rotation it holds
        // (its inclusion, `geom_core::scalar_map::Included`), the one lift;
        // its axes are read off that.
        let frame_at = |frame: geom::Frame<f64>| {
            use geom_core::scalar_map::Included as _;
            frame.included::<Interval>()
        };
        let along = |k: Vec3<Interval>| V3::along(k, Iv::point(Interval::one()));
        // A point on the section of semi-axes `m` and `n` along `u` and `v`,
        // off its centre, and its slope.
        type Turn = (Vec3<Interval>, Vec3<Interval>, Interval, Interval);
        let turn = |(u, v, m, n): Turn, cell: &Cell<Interval>| {
            let of = |x, y| V3::along(u, x).plus(V3::along(v, y));
            [
                of(cell.cos.scale(m), cell.sin.scale(n)),
                of(cell.sin.neg().scale(m), cell.cos.scale(n)),
            ]
        };
        let still = || V3::along(Vec3::zero(), Iv::point(Interval::zero()));
        let wall = |frame: geom::Frame<f64>, m: Interval, n: Interval| {
            let frame = frame_at(frame);
            let (o, a) = (frame.origin(), along(frame.axis()));
            let section = (frame.u_ref(), frame.v_ref(), m, n);
            Box::new(move |cell: &Cell<Interval>| {
                let [off, slope] = turn(section, cell);
                Rulings {
                    at: [V3::at(o).plus(off), a],
                    slope: [slope, still()],
                }
            })
        };
        let rulings: RulingsOver = match *ruled {
            geom::Surface::Cylinder { frame, radius } => {
                let rho = lift(radius.get());
                wall(frame, rho, rho)
            }
            geom::Surface::EllipticCylinder { frame, section } => {
                wall(frame, lift(section.semi_u()), lift(section.semi_v()))
            }
            geom::Surface::Cone(cone) => {
                let slope = cone.slope();
                let frame = frame_at(cone.apex_frame());
                let (s, c) = crate::implicit::cone_sin_cos(slope, lift);
                let (apex, up) = (frame.origin(), along(frame.axis() * c));
                let section = (frame.u_ref(), frame.v_ref(), s, s);
                Box::new(move |cell| {
                    let [off, slope] = turn(section, cell);
                    Rulings {
                        at: [V3::at(apex), up.plus(off)],
                        slope: [still(), slope],
                    }
                })
            }
            _ => return None,
        };
        let (centre_of, form, level): (Point3<Interval>, BilinearForm, Interval) = match *partner {
            geom::Surface::Cylinder { frame, radius } => {
                let frame = frame_at(frame);
                let b = frame.axis();
                (
                    frame.origin(),
                    Box::new(move |x, y| x.cross(b).dot(y.cross(b))),
                    lift(radius.get()).powi(2),
                )
            }
            geom::Surface::EllipticCylinder { frame, section } => {
                let frame = frame_at(frame);
                let (u, v) = (frame.u_ref(), frame.v_ref());
                let [ku, kv] =
                    [section.semi_u(), section.semi_v()].map(|s| Interval::one() / lift(s).powi(2));
                (
                    frame.origin(),
                    Box::new(move |x, y| {
                        let part = |d, k| x.toward(d).times(y.toward(d)).scale(k);
                        part(u, ku).plus(part(v, kv))
                    }),
                    Interval::one(),
                )
            }
            geom::Surface::Sphere { frame, radius } => (
                frame_at(frame).origin(),
                Box::new(|x, y| x.dot(y)),
                lift(radius.get()).powi(2),
            ),
            // `(d·w)² − cos²α|w|²`.
            geom::Surface::Cone(cone) => {
                let slope = cone.slope();
                let frame = frame_at(cone.apex_frame());
                let d = frame.axis();
                let c2 = crate::implicit::cone_sin_cos(slope, lift).1.powi(2);
                (
                    frame.origin(),
                    Box::new(move |x, y| {
                        let along = x.toward(d).times(y.toward(d));
                        along.plus(x.dot(y).scale(Interval::zero() - c2))
                    }),
                    Interval::zero(),
                )
            }
            _ => return None,
        };
        Some(Self {
            rulings,
            centre: centre_of,
            form,
            level,
        })
    }

    /// The form along `r`, read off its two ends alone.
    fn plain(&self, r: &Rulings) -> Along {
        let [p, a] = r.at;
        let w = p.less(self.centre);
        let (qa, qb) = ((self.form)(a, a), (self.form)(w, a));
        let qc = (self.form)(w, w).shift(Interval::zero() - self.level);
        ([qa, qb, qc], qb.square().plus(qc.times(qa).neg()))
    }

    /// [`Self::plain`] over a cell, its discriminant met with its mean-value form,
    /// `D(m) + D′·(φ − m)` about the cell's middle `m`. That form encloses `D`
    /// at every angle of the cell, since `D′` is enclosed over the whole cell
    /// and so at the angle between `φ` and `m` that the mean value theorem
    /// takes. Each of the two encloses the one function, so their meet does,
    /// and is no wider than either: it covers a cell sooner, and never one that
    /// is not covered. Beside a tangency `B²` and `AC` are all but equal all
    /// along the cell, and their own hulls part by the cell's width, where the
    /// mean-value form's error is of the width's square.
    fn over(&self, cell: &Cell<Interval>, r: &Rulings) -> Along {
        use geom_core::Bounds as _;
        let ([qa, qb, qc], plain) = self.plain(r);
        let ([p, a], [dp, da]) = (r.at, r.slope);
        let w = p.less(self.centre);
        let twice = |i: Iv<Interval>| i.plus(i);
        let slope = twice(
            qb.times((self.form)(dp, a).plus((self.form)(w, da)))
                .plus(qc.times((self.form)(a, da)).neg())
                .plus(qa.times((self.form)(w, dp)).neg()),
        );
        let mid = geom::mid_param(cell.lo, cell.hi);
        let (_, at) = self.plain(&(self.rulings)(&Cell::new(mid, mid)));
        // from_f64: concrete — an angle of the walk's own cut, exact as it is stored
        let lift = Interval::from_f64;
        let step = Iv {
            lo: lift(cell.lo) - lift(mid),
            hi: lift(cell.hi) - lift(mid),
        };
        let sloped = at.plus(slope.times(step));
        debug_assert!(
            hull(plain)
                .ends()
                .zip(hull(sloped).ends())
                .is_none_or(|(a, b)| a.lo() <= b.hi() && b.lo() <= a.hi()),
            "the two readings of one discriminant enclose no common value: {plain:?} and \
             {sloped:?}"
        );
        ([qa, qb, qc], plain.meet(sloped))
    }
}

/// **The ruling angle's coverage of a pair with a ruled cylinder or cone**, a
/// second reading of the count the sweep closed exhaustiveness on (C3):
/// every cell of `ruled`'s ruling angle has its rulings' meetings with
/// `partner` outside `ball` (the ball the march ends at), or inside one of
/// `tubes` (the found branches' tube boxes). A component the count missed
/// has meetings in no tube. It is read on certified enclosures at
/// `Interval` and from the operands alone, by the general quadratic
/// `At² + 2Bt + C` of a ruling `p + t·a`, roots `(−B ± √(B² − AC))/A`:
/// against a cylinder's axis `(o′, a′)` of radius `r`, with `w = p − o′`,
/// `A = |a × a′|²`, `B = (w × a′)·(a × a′)`, `C = |w × a′|² − r²`; against
/// an elliptic one, with `D = diag(1/a, 1/b)` in its section's axes,
/// `A = |Da|²`, `B = Da·Dw`, `C = |Dw|² − 1`; against
/// a sphere about `c` of radius `R`, with `w = p − c`, `A = a·a`,
/// `B = w·a`, `C = w·w − R²`; against a cone from `k` about `d` of
/// half-angle `α`, with `w = p − k`, `A = (d·a)² − cos²α|a|²`,
/// `B = (d·w)(d·a) − cos²α w·a`, `C = (d·w)² − cos²α|w|²`. A cone's
/// rulings run from its apex along its generators, `t` over both nappes,
/// and a root whose divisor reaches zero is read by the other form, or
/// past the ball by its floor. Neither the sweep's frame nor its closed
/// form enters it, so a defect in either does not hide itself here: it
/// is independent of the sweep in its algebra. It is not independent in
/// its enclosure arithmetic, which it shares with the sweep
/// ([`Cell::new`], [`Iv`], [`V3`]). Either of two cylinders may be ruled:
/// every section point lies on exactly one of its rulings. A cone's side
/// is read by the cone pairs' march (`ssi::march_cone_ruled`).
///
/// # Errors
///
/// The first cell it could not cover within [`COVERAGE_DEPTH`] halvings
/// and [`COVERAGE_CELLS`] cells, or [`COVERAGE_CELLS_PER_BOX`] a tube box
/// where that is more ([`Uncovered`]): [`Uncovered::Missed`] only where a
/// meeting in no tube is proved, on the middle ruling of a cell the walk
/// halves. The whole turn, short, for a pair it does not read.
pub(crate) fn coverage(
    ruled: &geom::Surface<f64>,
    partner: &geom::Surface<f64>,
    ball: impl Into<SectionDomain<f64>>,
    tubes: &[crate::ssi::enclose::Box3],
) -> Result<Coverage, Uncovered> {
    use crate::ssi::enclose::Box3;
    use geom_core::Bounds as _;
    let ball = ball.into();
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    let unread = Uncovered::Short([0.0, core::f64::consts::TAU]);
    // from_f64: concrete — a radius or a half-angle the f64 surfaces store, exact as it is stored
    let lift = Interval::from_f64;
    let Some(on) = OnRulings::of(ruled, partner) else {
        return Err(unread);
    };
    let (centre, radius) = (ball.center(), ball.radius());
    // `distance > reach` on `f64` readings each held a relative 1e-12 to
    // the safe side, far past the few roundings between them.
    let past = |distance: f64, reach: f64| distance * (1.0 - 1e-12) > reach * (1.0 + 1e-12);
    let clear = |bx: Box3| {
        let gap = |i: Interval, c: f64| {
            i.ends()
                .map_or(f64::NAN, |i| (i.lo() - c).max(c - i.hi()).max(0.0))
        };
        let (gx, gy, gz) = (
            gap(bx.x, centre.x),
            gap(bx.y, centre.y),
            gap(bx.z, centre.z),
        );
        past((gx.powi(2) + gy.powi(2) + gz.powi(2)).sqrt(), radius)
    };
    let mut read = Coverage { cells: 0, depth: 0 };
    #[allow(clippy::cast_precision_loss)]
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    let cut = |k: i32| core::f64::consts::TAU * f64::from(k) / f64::from(COVERAGE_START);
    // A cell carries the tubes its meetings may lie in, the ones its parent's
    // meetings touch: a half's meetings are among its parent's, so no other
    // holds one. The last cut first, as the walk has always read them.
    let every: std::rc::Rc<[Box3]> = tubes.into();
    let roots = (0..COVERAGE_START)
        .rev()
        .map(|k| (cut(k), cut(k + 1), 0u32, every.clone()));
    // The cell wall is a wall in cells read, but it stays in the visit
    // (`read.cells`) rather than being the walk's `Budget`: its refusal
    // names the cell it stopped in (`[lo, hi]`), which an `Exhausted`
    // cannot. The walk halves only while it has cells left, so the reads
    // that implies never bind first.
    let most = COVERAGE_CELLS.max(COVERAGE_CELLS_PER_BOX.saturating_mul(tubes.len()));
    let mut reads = Budget::implied_by_halvings(COVERAGE_START as usize, most);
    // Where a cell's rulings meet the partner, on each root.
    let met = |cell: &Cell<Interval>| -> [Met; 2] {
        let ruling = (on.rulings)(cell);
        let [p, a] = ruling.at;
        let ([big_a, qb, qc], disc) = on.over(cell, &ruling);
        // Off zero: the enclosure is certified and excludes it.
        let apart = |i: Iv<Interval>| hull(i).ends().is_some_and(|h| h.mig() > 0.0);
        if certified_hi(hull(disc)) < 0.0 {
            return [Met::Nowhere, Met::Nowhere];
        }
        [Interval::one(), Interval::zero() - Interval::one()].map(|sign| {
            // Each root by the form whose divisor stands off zero:
            // `(−B + σ√D)/A`, or `C/(−B − σ√D)` where `A` reaches
            // zero (a ruling along an asymptotic direction), and
            // by both where both do, the root in each, so in
            // their meet: the first form cancels where the root
            // nears the ruling's base, a cone's apex on its
            // partner, which the second reads without. Where
            // neither does, the root stands at least
            // `|−B + σ√D|/|A|` along the ruling, and is clear where
            // that puts it past the ball.
            let root = disc.sqrt().scale(sign);
            let (wide, narrow) = (qb.neg().plus(root), qb.neg().plus(root.neg()));
            let t = if apart(big_a) && apart(narrow) {
                // Each form's hull, its ends as points: the
                // meet of two enclosures of one root, which
                // `Iv::meet` reads exactly where its ends are.
                let flat = |i: Iv<Interval>| {
                    let h = hull(i);
                    let (lo, hi) = (certified_lo(h), certified_hi(h));
                    Iv {
                        lo: Interval::from_bounds(lo, lo),
                        hi: Interval::from_bounds(hi, hi),
                    }
                };
                let (one, other) = (flat(wide.quotient(big_a)), flat(qc.quotient(narrow)));
                // Both enclose the same root, so they share a
                // value: an empty meet is a wrong enclosure, not
                // a cell to read (`Iv::meet` would read their
                // hull).
                debug_assert!(
                    hull(one)
                        .ends()
                        .zip(hull(other).ends())
                        .is_none_or(|(a, b)| a.lo() <= b.hi() && b.lo() <= a.hi()),
                    "the ruling's two forms of one root enclose no common value \
                             over one cell: {one:?} and {other:?}"
                );
                one.meet(other)
            } else if apart(big_a) {
                wide.quotient(big_a)
            } else if apart(narrow) {
                qc.quotient(narrow)
            } else {
                let (n, d) = (
                    certified_lo(hull(wide.abs())),
                    certified_hi(hull(big_a.abs())),
                );
                let reach = certified_hi(hull(p.less(ball.center().map(lift)).norm()));
                let speed = certified_lo(hull(a.norm()));
                return if past(n / d * speed, reach + radius) {
                    Met::Nowhere
                } else {
                    Met::Unplaced
                };
            };
            let x = p.plus(a.times(t));
            let bx = Box3 {
                x: hull(x.x),
                y: hull(x.y),
                z: hull(x.z),
            };
            if clear(bx) { Met::Nowhere } else { Met::In(bx) }
        })
    };
    // A sphere that is the ball's own holds every meeting on the ball, which
    // no enclosure of one shows.
    let on_the_ball = matches!(
        partner,
        geom::Surface::Sphere { frame, radius: r }
            if frame.origin().equals_exactly(centre) && r.get() <= radius
    );
    // A meeting that is there, inside the ball and in no tube, on the one
    // ruling at `phi`: every tube is asked, those of the cell first.
    let missed = |phi: f64, near: &[Box3]| {
        let cell = Cell::<Interval>::new(phi, phi);
        let (_, disc) = on.plain(&(on.rulings)(&cell));
        let inside = |bx: Box3| {
            let far = |i: Interval, c: f64| {
                i.ends()
                    .map_or(f64::NAN, |i| (i.hi() - c).max(c - i.lo()))
                    .powi(2)
            };
            let off = far(bx.x, centre.x) + far(bx.y, centre.y) + far(bx.z, centre.z);
            past(radius, off.sqrt())
        };
        certified_lo(hull(disc)) > 0.0
            && met(&cell).iter().any(|m| match m {
                Met::In(bx) => {
                    (on_the_ball || inside(*bx))
                        && !near.iter().chain(tubes).any(|t| bx.touches(*t))
                }
                Met::Nowhere | Met::Unplaced => false,
            })
    };
    let walked = bisect_within(roots, &mut reads, |(lo, hi, depth, near)| {
        read.cells += 1;
        read.depth = read.depth.max(depth);
        let here = met(&Cell::<Interval>::new(lo, hi));
        let covered = here.iter().all(|m| match m {
            Met::Nowhere => true,
            Met::Unplaced => false,
            Met::In(bx) => near.iter().any(|t| bx.contained_in(*t)),
        });
        if covered {
            return Step::Settled;
        }
        let mid = geom::mid_param(lo, hi);
        // Read at every halving and not where the walk stops alone: the
        // halvings of a missed loop's first cell close on the loop's fold,
        // where a ruling's own two meetings are not told apart.
        if missed(mid, &near) {
            return Step::Stop(Uncovered::Missed([lo, hi]));
        }
        if depth >= COVERAGE_DEPTH || read.cells >= most {
            return Step::Stop(Uncovered::Short([lo, hi]));
        }
        let near: std::rc::Rc<[Box3]> = near
            .iter()
            .filter(|t| {
                here.iter().any(|m| match m {
                    Met::Nowhere => false,
                    Met::Unplaced => true,
                    Met::In(bx) => bx.touches(**t),
                })
            })
            .copied()
            .collect();
        Step::Halve([
            (lo, mid, depth + 1, near.clone()),
            (mid, hi, depth + 1, near),
        ])
    });
    match walked {
        Ok(None) => Ok(read),
        Ok(Some(cell)) => Err(cell),
        Err(Exhausted) => unreachable!("a coverage walk spends its cells before its reads"),
    }
}

#[cfg(test)]
mod crossing_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Cell, Iv, Ruled, RuledCylinders, SweepRefusal, V3, sweep};
    use crate::pair_section::{CcStance, CylinderCylinderPose, CylinderSpherePose};
    use crate::{ExtentBall, Reach};
    use geom::Surface;
    use geom_core::work::{Allowed, Cap, Counted, Counter};
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn wall(origin: (f64, f64, f64), axis: Vec3<f64>, radius: f64) -> Surface<f64> {
        let axis = axis.normalize();
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(origin.0, origin.1, origin.2),
                axis,
                axis.orthonormal_basis().0,
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    fn ruled(a: &Surface<f64>, b: &Surface<f64>) -> (RuledCylinders<f64>, f64) {
        let region = ExtentBall::fixture(Point3::origin(), 3.0);
        let pose = CylinderCylinderPose::decide(a, b, &Reach::Ball(region), band())
            .expect("two cylinders")
            .expect("a decided pose");
        let CcStance::Crossing { gap, .. } = pose.stance() else {
            panic!("crossing axes");
        };
        (pose.ruled().expect("a ruled side"), gap.abs())
    }

    /// **`Δ`'s extremes over the turn are the pose's margins**: the
    /// discriminant's margin read at every angle of a fine turn (its two
    /// extremes, at `0` and `π`, among them) reaches `r₁ + r₂ − e` at its
    /// most (the gap level, `e` at least the ruled radius) and
    /// `|r₁ − r₂| − e` at its least (the nest level), each the pose's
    /// closed-form margin negated, for walls that cross in one loop, in
    /// two, and clear each other, at a right angle and skew, in both
    /// orders.
    #[test]
    fn the_discriminants_extremes_are_the_poses_margins() {
        let z = Vec3::unit_z();
        let skew = Vec3::new(1.0, 0.4, 0.3);
        let poses = [
            (
                "one loop",
                wall((0.0, 0.4, 0.0), Vec3::unit_x(), 0.2),
                0.5,
                0.2,
            ),
            (
                "two loops",
                wall((0.0, 0.1, 0.0), Vec3::unit_x(), 0.2),
                0.5,
                0.2,
            ),
            (
                "clear",
                wall((0.0, 0.9, 0.0), Vec3::unit_x(), 0.2),
                0.5,
                0.2,
            ),
            (
                "skew, one loop",
                wall((0.1, 0.45, -0.2), skew, 0.3),
                0.5,
                0.3,
            ),
            (
                "skew, two loops",
                wall((0.0, 0.05, 0.1), skew, 0.25),
                0.5,
                0.25,
            ),
        ];
        for (what, b, r1, r2) in poses {
            let a = wall((0.0, 0.0, 0.0), z, r1);
            for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                let (ruled, e) = ruled(x, y);
                let (mut most, mut least) = (f64::NEG_INFINITY, f64::INFINITY);
                for k in 0..=4096 {
                    let m = ruled
                        .discriminant(&Cell::at(core::f64::consts::TAU * f64::from(k) / 4096.0));
                    most = most.max(m.hi);
                    least = least.min(m.lo);
                }
                let label = format!("{what} ({order})");
                assert!(
                    (least - ((r1 - r2).abs() - e)).abs() <= 1e-12,
                    "{label}: the least is the nest level, {least} against {}",
                    (r1 - r2).abs() - e
                );
                if e >= r1.min(r2) {
                    assert!(
                        (most - (r1 + r2 - e)).abs() <= 1e-12,
                        "{label}: the most is the gap level, {most} against {}",
                        r1 + r2 - e
                    );
                } else {
                    assert!(most > 0.0, "{label}: the walls cross");
                }
            }
        }
    }

    /// A side whose discriminant is zero at every angle, so no cell of its
    /// turn ever settles.
    struct Flat;

    impl Ruled<f64> for Flat {
        fn lever(&self) -> geom_core::Lever<f64> {
            geom_core::Lever::curvature_radius(1.0)
        }
        fn discriminant(&self, _: &Cell<f64>) -> Iv<f64> {
            Iv::point(0.0)
        }
        fn discriminant_slope(&self, _: &Cell<f64>) -> Iv<f64> {
            Iv::point(0.0)
        }
        fn meeting(&self, _: &Cell<f64>, _: super::Sheet) -> V3<f64> {
            V3::at(Point3::origin())
        }
        fn velocity(&self, _: &Cell<f64>, _: super::Sheet) -> V3<f64> {
            V3::at(Point3::origin())
        }
    }

    /// [`Flat`] swept with `cells` allowed: what it refused, and the cells
    /// it had read.
    fn flat_within(cells: usize) -> (SweepRefusal, usize) {
        let ball = ExtentBall::fixture(Point3::origin(), 1.0);
        let mut sweeper = super::Sweeper::new(&Flat, ball.into(), band(), None);
        sweeper.work = Counter::new(Allowed::fixed(Cap::new(
            &Counted {
                name: "a_rows_cells",
                unit: "cells",
            },
            cells,
        )));
        let refused = sweeper.run().expect_err("no cell of the turn settles");
        (refused, sweeper.work.spent())
    }

    /// **A slender cone's far apex costs the sweep no cells**, however thin the
    /// wall: a cone of 0.02 rad from an apex 40 off, across walls 1 to 40 times
    /// as wide as thick, takes about what it takes across the round one,
    /// the loops' winding about the wall read with it.
    ///
    /// Mutant, red: the discriminant read as `p₁² − 4p₂p₀` alone, whose two terms
    /// are then all but one number.
    #[test]
    fn a_far_apex_costs_a_thin_wall_no_cells() {
        let axis = Vec3::new(0.2, 1.0, 0.1).normalize();
        let n = axis.cross(Vec3::unit_x()).normalize();
        let slope = geom::ConeSlope::fixture_half_angle(0.02);
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let ball = ExtentBall::fixture(Point3::origin(), 4.0);
        let cells = |ratio: f64| {
            let section = geom::SectionAxes::fixture(1.0, 1.0 / ratio, Tol::witness());
            let apex = Point3::new(0.05, 0.0, 0.0) - axis * 40.0;
            let cone = super::RuledCone {
                apex,
                axis,
                n,
                m: axis.cross(n),
                sc: slope.sin_cos(),
                circle: (apex + axis * 40.0, 40.0 * slope.get()),
                partner: super::Form::elliptic(Point3::origin(), &frame, section),
                lever: ball.lever_from(apex),
            };
            let mut sweeper = super::Sweeper::new(&cone, ball.into(), band(), Some(frame));
            let swept = sweeper.run().expect("the cone crosses the wall twice");
            assert_eq!(swept.components.len(), 2, "{ratio}");
            sweeper.work.spent()
        };
        let round = cells(1.0);
        for ratio in [2.0, 8.0, 40.0] {
            let thin = cells(ratio);
            assert!(thin <= 4 * round, "{ratio}: {thin} cells for {round}");
        }
    }

    /// **A ball whose boundary passes through a meeting at a first cut is
    /// swept**: a rod of radius 0.1 across a pipe of radius 2, the ball
    /// about a point of their loop with its boundary through the loop's
    /// point at each of the pipe's and the rod's first cuts in turn (the
    /// `k`-th at `k` thirty-seconds of the turn), exactly and a few bands
    /// off. Each is one arc with two cut ends on the boundary. Red if a
    /// first cut is placed by the discriminant alone: it then stands in the
    /// band of the boundary, and the leaves it ends never decide.
    #[test]
    fn a_first_cut_on_the_balls_boundary_is_moved_off_it() {
        let pipe = wall((0.0, 0.0, 0.0), Vec3::unit_z(), 2.0);
        let rod = wall((0.3, 0.0, 0.0), Vec3::unit_y(), 0.1);
        let on = |phi: f64| {
            let (s, c) = phi.sin_cos();
            let x = 0.3 + 0.1 * c;
            Point3::new(x, (4.0 - x * x).sqrt(), 0.1 * s)
        };
        let width = core::f64::consts::TAU / super::START as f64;
        let e = band().zero();
        for (order, a, b) in [("pipe, rod", &pipe, &rod), ("rod, pipe", &rod, &pipe)] {
            let (ruled, _) = ruled(a, b);
            for k in 1..16 {
                for off in [0.0, 3.0 * e, -3.0 * e] {
                    let center = on(0.4 * width);
                    let radius = (on(width * f64::from(k)) - center).norm() + off;
                    let ball = ExtentBall::fixture(center, radius);
                    let swept = sweep(&ruled, ball, band())
                        .unwrap_or_else(|e| panic!("{order}, cut {k}, {off}: {e:?}"));
                    let [one] = swept.components.as_slice() else {
                        panic!("{order}, cut {k}, {off}: one arc: {:?}", swept.components);
                    };
                    let ends = one.cut_ends().expect("two cut ends");
                    for end in ends {
                        let past = (end - center).norm() - radius;
                        assert!(
                            past.abs() <= 2.0 * band().escalate(),
                            "{order}, cut {k}, {off}: an end {past} off the boundary"
                        );
                    }
                }
            }
        }
    }

    /// **A discriminant in the band over the whole turn escalates**: no
    /// first cut decides, and the first is kept anyway, so the turn is read
    /// as one cell, split to the floor. A sweep that dropped every first
    /// cut would read the turn over no cell.
    #[test]
    fn a_discriminant_in_the_band_over_the_whole_turn_escalates() {
        let got = sweep(&Flat, ExtentBall::fixture(Point3::origin(), 1.0), band());
        assert!(
            matches!(got, Err(SweepRefusal::Escalated(_))),
            "a turn in the band escalates: {got:?}"
        );
    }

    /// **A sweep out of cells says so, and one at the floor says the
    /// floor, asked first** ([`super::Sweeper::stuck`]): the cells that
    /// just reach the floor leave none to split it with, and the sweep
    /// escalates; one fewer stops it above the floor, and it names its cap
    /// and no margin, as the section value does after it. Red where the
    /// cap is asked first, or a spent cap escalates.
    #[test]
    fn a_sweep_out_of_cells_is_told_apart_from_one_at_the_floor() {
        let (_, to_the_floor) = flat_within(super::CELLS.size());
        let (at_both, read) = flat_within(to_the_floor);
        assert_eq!(read, to_the_floor);
        assert!(
            matches!(at_both, SweepRefusal::Escalated(_)),
            "at the floor with the cap spent: {at_both:?}"
        );
        let (above, _) = flat_within(to_the_floor - 1);
        let SweepRefusal::Spent(cap) = above else {
            panic!("above the floor with the cap spent: {above:?}")
        };
        assert_eq!(
            (cap.cap().name(), cap.spent(), cap.factor()),
            ("a_rows_cells", to_the_floor - 1, None)
        );
        let said = crate::SectionError::from(above);
        assert_eq!(said.refusal(), Ok(geom_core::ladder::Refusal::Unsettled));
        assert!(
            said.to_string().ends_with(geom_core::KERNEL_LIMIT_RECOURSE)
                && !said.to_string().contains("tolerance:"),
            "{said}"
        );
    }

    /// **The coverage reads a sphere's meetings**: two rings of the wall
    /// `r = 1/2` about `z` against a sphere at `(0.1, 0, 0.2)` of radius
    /// `0.7`, each enclosed by boxes about points of its closed form
    /// (`h² = R² − r² − d² + 2rd·cos θ` over the centre's height), are
    /// covered, and with either ring's boxes dropped its meetings are missed. The
    /// sweep's march is not read, so the default set holds the coverage's
    /// sphere arm to its quadratic without the slow set's carries.
    #[test]
    fn the_coverage_reads_a_spheres_meetings() {
        use crate::ssi::enclose::Box3;
        let (r, d, big) = (0.5f64, 0.1f64, 0.7f64);
        let c = wall((0.0, 0.0, 0.0), Vec3::unit_z(), r);
        let s = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(d, 0.0, 0.2), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
        };
        let ring = |sheet: f64| -> Vec<Box3> {
            (0..2048)
                .map(|k| {
                    let theta = core::f64::consts::TAU * f64::from(k) / 2048.0;
                    let h = (big * big - r * r - d * d + 2.0 * r * d * theta.cos()).sqrt();
                    let (sn, cs) = theta.sin_cos();
                    Box3::around(Point3::new(r * cs, r * sn, 0.2 + sheet * h), 0.01)
                })
                .collect()
        };
        let (upper, lower) = (ring(1.0), ring(-1.0));
        let both: Vec<Box3> = upper.iter().chain(&lower).copied().collect();
        let ball = ExtentBall::fixture(Point3::new(d, 0.0, 0.2), big);
        assert!(
            super::coverage(&c, &s, ball, &both).is_ok(),
            "both rings' boxes cover every cell"
        );
        for (which, kept) in [("upper", &lower), ("lower", &upper)] {
            assert!(
                matches!(
                    super::coverage(&c, &s, ball, kept),
                    Err(super::Uncovered::Missed(_))
                ),
                "the {which} ring's boxes dropped: its meetings missed"
            );
        }
    }

    /// **A cell's reading of the discriminant holds it at every angle of the
    /// cell**, on the rulings of either cylinder and of a cone, against each kind
    /// of partner. A cone's rulings turn their direction and a cylinder's their
    /// base, so each term of the slope is some pair's.
    ///
    /// Mutants, each red: any one of the slope's three terms dropped, and either
    /// half of the first.
    #[test]
    fn a_cells_discriminant_is_held_at_every_angle_of_it() {
        use geom_core::Bounds as _;
        let tol = Tol::witness();
        let frame = |at: (f64, f64, f64), axis: Vec3<f64>| {
            let axis = axis.normalize();
            let u = axis.orthonormal_basis().0;
            geom::Frame::new(Point3::new(at.0, at.1, at.2), axis, u)
        };
        let oval = |at, axis, semi: [f64; 2]| Surface::EllipticCylinder {
            frame: frame(at, axis),
            section: geom::SectionAxes::fixture(semi[0], semi[1], tol),
        };
        let cone = |at, axis, half| {
            let slope = geom::ConeSlope::fixture_half_angle(half);
            Surface::Cone(geom::Cone::at_apex(frame(at, axis), slope))
        };
        let (up, across) = (Vec3::new(0.1, 0.2, 1.0), Vec3::new(1.0, 0.3, 0.2));
        let ruled = [
            wall((0.1, 0.0, 0.0), across, 0.3),
            oval((0.1, 0.0, 0.0), across, [0.4, 0.1]),
            cone((-1.5, -0.4, -0.2), across, 0.3),
        ];
        let partners = [
            wall((0.0, 0.1, 0.0), up, 0.5),
            oval((0.0, 0.1, 0.0), up, [0.2, 0.7]),
            cone((0.0, 0.1, -2.0), up, 0.4),
            Surface::Sphere {
                frame: frame((0.1, 0.1, 0.2), up),
                radius: geom::Radius::fixture(0.6, tol),
            },
        ];
        for (i, ruled) in ruled.iter().enumerate() {
            for (j, partner) in partners.iter().enumerate() {
                let on = super::OnRulings::of(ruled, partner).expect("a pair it reads");
                for k in 0..6_u8 {
                    let lo = 1.1 * f64::from(k);
                    for width in [1e-4, 1e-2, 0.1] {
                        let cell = Cell::<Interval>::new(lo, lo + width);
                        let (_, held) = on.over(&cell, &(on.rulings)(&cell));
                        let held = super::hull(held).ends().expect("bounded");
                        for step in 0..=8_u8 {
                            let at = lo + width * f64::from(step) / 8.0;
                            let point = Cell::<Interval>::new(at, at);
                            let (_, d) = on.plain(&(on.rulings)(&point));
                            let d = super::hull(d).ends().expect("bounded");
                            assert!(
                                held.lo() <= d.hi() && d.lo() <= held.hi(),
                                "{i} ruled against {j}, {width} from {lo}: {d:?} at {at} out of \
                                 {held:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A coverage that stops short does not say that a meeting was
    /// missed**: a ring round a coaxial wall whose boxes only just hold it, so
    /// that no cell's meetings fit in one at any halving, and every meeting is
    /// in one.
    ///
    /// Mutant, red: the cell the walk stops short in told as a missed meeting.
    #[test]
    fn a_coverage_that_stops_short_is_no_missed_meeting() {
        use crate::ssi::enclose::Box3;
        let ruled = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let partner = wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5);
        let ring: Vec<Box3> = (0..2048)
            .flat_map(|k| {
                let theta = core::f64::consts::TAU * f64::from(k) / 2048.0;
                let (sn, cs) = theta.sin_cos();
                [1.0, -1.0]
                    .map(|side| Box3::around(Point3::new(0.5 * cs, 0.5 * sn, side * 0.51), 0.01))
            })
            .collect();
        let ball = ExtentBall::fixture(Point3::origin(), 2.0);
        let got = super::coverage(&ruled, &partner, ball, &ring);
        assert!(matches!(got, Err(super::Uncovered::Short(_))), "{got:?}");
    }

    /// **A meeting that one wall's walk stops short of is told missed by the
    /// other's** ([`super::coverage_of_either`]): the ring of
    /// `a_coverage_that_stops_short_is_no_missed_meeting`, its boxes on the half
    /// that the wall's walk comes to first and none on the half that the cone's
    /// does.
    ///
    /// Mutant, red: the pair told short where the first wall's walk is, whatever
    /// the second says.
    #[test]
    fn a_loss_that_one_wall_stops_short_of_is_proved_on_the_other() {
        use crate::ssi::enclose::Box3;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), -Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let wall = wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5);
        let half: Vec<Box3> = (0..2048)
            .map(|k| core::f64::consts::TAU * f64::from(k) / 2048.0)
            .filter(|theta| theta.cos() > 0.0)
            .flat_map(|theta| {
                let (sn, cs) = theta.sin_cos();
                [1.0, -1.0]
                    .map(|side| Box3::around(Point3::new(0.5 * cs, 0.5 * sn, side * 0.51), 0.01))
            })
            .collect();
        let ball = ExtentBall::fixture(Point3::origin(), 2.0);
        let [on_wall, on_cone] = [(&wall, &cone), (&cone, &wall)]
            .map(|(ruled, partner)| super::coverage(ruled, partner, ball, &half));
        assert!(
            matches!(on_wall, Err(super::Uncovered::Short(_))),
            "{on_wall:?}"
        );
        assert!(
            matches!(on_cone, Err(super::Uncovered::Missed(_))),
            "{on_cone:?}"
        );
        for pair in [(&wall, &cone), (&cone, &wall)] {
            let got = super::coverage_of_either(pair, ball.into(), &half);
            assert!(matches!(got, Err(super::Uncovered::Missed(_))), "{got:?}");
        }
    }

    /// **An elliptic wall's residual is signed, and a floor on the distance that
    /// is all but the distance near the wall**: on each semi-axis of a wall ten
    /// times as wide as thick, in and out, and never more than the distance to
    /// the nearest of its points.
    ///
    /// Mutants, each red: the sign lost inside, and twice the form read four
    /// times too long.
    #[test]
    fn an_elliptic_walls_residual_is_its_signed_distance_floor() {
        let (a, b) = (1.0, 0.1);
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let section = geom::SectionAxes::fixture(a, b, Tol::witness());
        let form = super::Form::elliptic(Point3::origin(), &frame, section);
        let super::FormKind::Elliptic(oval) = form.kind else {
            panic!("elliptic")
        };
        let distance = |x: f64, y: f64| {
            (0..100_000)
                .map(|k| (core::f64::consts::TAU * f64::from(k) / 1e5).sin_cos())
                .map(|(s, c)| (x - a * c).hypot(y - b * s))
                .fold(f64::INFINITY, f64::min)
        };
        for (x, y) in [(1.0, 0.0), (0.0, 0.1), (0.8, 0.06), (-0.6, 0.08)] {
            for share in [0.5, 0.9, 0.99, 1.01, 1.1, 2.0] {
                let (x, y) = (x * share, y * share);
                let got = oval.residual(Vec3::new(x, y, 0.3));
                let away = distance(x, y);
                assert_eq!(got > 0.0, share > 1.0, "({x}, {y}): {got}");
                assert!(
                    got.abs() <= away * (1.0 + 1e-3),
                    "({x}, {y}): {got} of {away}"
                );
                if (0.9..1.1).contains(&share) {
                    assert!(got.abs() > 0.5 * away, "({x}, {y}): {got} of {away}");
                }
            }
        }
    }

    /// **A meeting's velocity is its slope along the angle** on a pair with an
    /// elliptic wall, ruled or not, on both sheets: against the central
    /// difference of the meetings, all round.
    ///
    /// Mutants, each red: the slope of the ruled wall's offset turned over, or
    /// without its lean; the partner's lean left out of the root's slope.
    #[test]
    fn a_leaned_pairs_velocity_is_its_meetings_slope() {
        let oval = |origin: Point3<f64>, axis: Vec3<f64>, long: Vec3<f64>, [a, b]: [f64; 2]| {
            Surface::EllipticCylinder {
                frame: geom::Frame::new(origin, axis, long),
                section: geom::SectionAxes::fixture(a, b, Tol::witness()),
            }
        };
        let post = oval(
            Point3::new(0.05, -0.02, 0.1),
            Vec3::new(0.3, 0.1, 1.0),
            Vec3::new(1.0, 0.4, 0.0),
            [0.5, 0.3],
        );
        let across = Vec3::new(0.2, 1.0, 0.1);
        for (what, partner) in [
            ("a round drill", wall((0.0, 0.0, 0.1), across, 0.1)),
            ("a round pipe", wall((0.0, 0.1, 0.0), across, 0.9)),
            (
                "an elliptic drill",
                oval(
                    Point3::new(0.0, 0.0, 0.1),
                    across,
                    Vec3::new(0.3, 0.0, 1.0),
                    [0.2, 0.08],
                ),
            ),
        ] {
            let (pair, _) = ruled(&post, &partner);
            for sheet in [super::Sheet::Plus, super::Sheet::Minus] {
                for k in 0..48 {
                    let phi = core::f64::consts::TAU * (f64::from(k) + 0.3) / 48.0;
                    let h = 1e-5;
                    let mid = |v: V3<f64>| {
                        let at = |i: Iv<f64>| 0.5 * (i.lo + i.hi);
                        Vec3::new(at(v.x), at(v.y), at(v.z))
                    };
                    let at = |phi: f64| mid(pair.meeting(&Cell::at(phi), sheet));
                    let want = (at(phi + h) - at(phi - h)) * (0.5 / h);
                    let got = mid(pair.velocity(&Cell::at(phi), sheet));
                    assert!(
                        (got - want).norm() <= 1e-6 * (1.0 + want.norm()),
                        "{what} at {phi}: {got:?} against {want:?}"
                    );
                }
            }
        }
    }

    /// **The coverage reads a cone's rulings**: a cone ruled about `z`
    /// from the origin at `α = π/6`, against a coaxial wall of radius
    /// `ρ = 1/2` (rings at `z = ±ρ/tan α`, one on each nappe) and against
    /// a coaxial cone from `(0, 0, 1)` at `β = π/4` (rings where
    /// `tan α·|z| = tan β·|z − 1|`, at `z = tan β/(tan β ± tan α)`), each
    /// ring enclosed by boxes about points of its closed form, is covered,
    /// and with either ring's boxes dropped a cell is not. Red if the
    /// cone's rulings miss a nappe, or the cone partner's quadratic is not
    /// its form.
    #[test]
    fn the_coverage_reads_a_cones_rulings() {
        use crate::ssi::enclose::Box3;
        let cone = |apex: f64, half_angle: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::new(0.0, 0.0, apex), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(half_angle),
            ))
        };
        let alpha = core::f64::consts::FRAC_PI_6;
        let ruled = cone(0.0, alpha);
        let ring = |z: f64| -> Vec<Box3> {
            let r = z.abs() * alpha.tan();
            (0..2048)
                .map(|k| {
                    let theta = core::f64::consts::TAU * f64::from(k) / 2048.0;
                    let (sn, cs) = theta.sin_cos();
                    Box3::around(Point3::new(r * cs, r * sn, z), 0.01)
                })
                .collect()
        };
        let rho = 0.5;
        let (tb, ta) = (core::f64::consts::FRAC_PI_4.tan(), alpha.tan());
        for (what, partner, heights, ball) in [
            (
                "a coaxial wall",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), rho),
                [rho / ta, -rho / ta],
                ExtentBall::fixture(Point3::origin(), 2.0),
            ),
            (
                "a coaxial cone",
                cone(1.0, core::f64::consts::FRAC_PI_4),
                [tb / (tb + ta), tb / (tb - ta)],
                ExtentBall::fixture(Point3::new(0.0, 0.0, 1.4), 2.0),
            ),
        ] {
            let (one, two) = (ring(heights[0]), ring(heights[1]));
            let both: Vec<Box3> = one.iter().chain(&two).copied().collect();
            assert!(
                super::coverage(&ruled, &partner, ball, &both).is_ok(),
                "{what}: both rings' boxes cover every cell"
            );
            for (which, kept) in [("first", &two), ("second", &one)] {
                assert!(
                    matches!(
                        super::coverage(&ruled, &partner, ball, kept),
                        Err(super::Uncovered::Missed(_))
                    ),
                    "{what}: the {which} ring's boxes dropped, its meetings missed"
                );
            }
        }
    }

    /// **A sphere's `Δ` reaches the pose's margins at its extremes**: the
    /// margin read over a fine turn reaches the near reach `R − |d − r|`
    /// at its most and the far reach `R − (d + r)` at its least, the two
    /// margins the pose decides the count on, for a sphere crossing the
    /// wall in one loop, in two, centred on the wall, missing it, inside
    /// it, and on a turned axis, in both orders; and the slope is of the
    /// sign of `Δ`'s change across each cell of the turn.
    #[test]
    fn a_spheres_discriminant_extremes_are_the_poses_reaches() {
        let sphere = |c: (f64, f64, f64), radius: f64| Surface::Sphere {
            frame: geom::Frame::new(Point3::new(c.0, c.1, c.2), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let turned = Vec3::new(0.3, -0.2, 1.0);
        let poses = [
            (
                "one loop",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
                sphere((0.6, 0.0, 0.2), 0.3),
            ),
            (
                "two loops",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
                sphere((0.1, 0.0, 0.2), 0.7),
            ),
            (
                "centred on the wall",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
                sphere((0.0, 0.5, -0.1), 0.4),
            ),
            (
                "missing it",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
                sphere((1.2, 0.3, 0.0), 0.4),
            ),
            (
                "inside it",
                wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
                sphere((0.1, 0.1, 0.0), 0.2),
            ),
            (
                "turned, one loop",
                wall((0.1, -0.2, 0.3), turned, 0.4),
                sphere((0.6, 0.1, 0.5), 0.35),
            ),
            (
                "turned, two loops",
                wall((0.1, -0.2, 0.3), turned, 0.4),
                sphere((0.2, -0.1, 0.0), 0.9),
            ),
        ];
        for (what, c, s) in poses {
            for (order, x, y) in [("cylinder, sphere", &c, &s), ("sphere, cylinder", &s, &c)] {
                let label = format!("{what} ({order})");
                let pose = CylinderSpherePose::decide(x, y, band())
                    .expect("a cylinder and a sphere")
                    .unwrap_or_else(|e| panic!("{label}: a decided pose: {e:?}"));
                let ruled = pose.ruled().expect("an off-axis centre");
                let ((r, big_r), d) = (pose.radii(), pose.offset());
                let (mut most, mut least) = (f64::NEG_INFINITY, f64::INFINITY);
                let n = 4096;
                let at = |k: i32| core::f64::consts::TAU * f64::from(k) / f64::from(n);
                for k in 0..=n {
                    let m = ruled.discriminant(&Cell::at(at(k)));
                    most = most.max(m.hi);
                    least = least.min(m.lo);
                }
                for k in 0..n {
                    let rise = ruled.discriminant(&Cell::at(at(k + 1))).lo
                        - ruled.discriminant(&Cell::at(at(k))).lo;
                    let slope = ruled.discriminant_slope(&Cell::new(at(k), at(k + 1)));
                    assert!(
                        (rise <= 0.0 || slope.hi > 0.0) && (rise >= 0.0 || slope.lo < 0.0),
                        "{label}: cell {k}: `Δ` moves {rise} across a slope of {slope:?}"
                    );
                }
                assert!(
                    (most - (big_r - (d - r).abs())).abs() <= 1e-12,
                    "{label}: the most is the near reach, {most} against {}",
                    big_r - (d - r).abs()
                );
                assert!(
                    (least - (big_r - (d + r))).abs() <= 1e-12,
                    "{label}: the least is the far reach, {least} against {}",
                    big_r - (d + r)
                );
            }
        }
    }

    /// **A loop is witnessed where its sheets stand farthest apart**: the
    /// march seeds at the witness and its fit ends there, so a witness at
    /// the far ruling puts both ends of the fit on the loop's sharpest
    /// turn when the loop runs close to the node. For one loop and two,
    /// near the node and clear of it, on a turned wall, in both orders,
    /// every witness's ruling angle lies within a first cell of the near
    /// ruling, `φ = 0`.
    #[test]
    fn a_loop_is_witnessed_at_the_near_ruling() {
        let sphere = |c: (f64, f64, f64), radius: f64| Surface::Sphere {
            frame: geom::Frame::new(Point3::new(c.0, c.1, c.2), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let upright = wall((0.0, 0.0, 0.0), Vec3::unit_z(), 0.5);
        let turned = wall((0.1, -0.2, 0.3), Vec3::new(0.3, -0.2, 1.0), 0.4);
        let poses = [
            ("one loop", &upright, sphere((0.6, 0.0, 0.2), 0.3), 1),
            (
                "one loop near the node",
                &upright,
                sphere((0.2, 0.0, 0.0), 0.699),
                1,
            ),
            ("two loops", &upright, sphere((0.1, 0.0, 0.2), 0.7), 2),
            (
                "two loops near the node",
                &upright,
                sphere((0.2, 0.0, 0.0), 0.701),
                2,
            ),
            (
                "turned, one loop",
                &turned,
                sphere((0.6, 0.1, 0.5), 0.35),
                1,
            ),
            (
                "turned, two loops",
                &turned,
                sphere((0.2, -0.1, 0.0), 0.9),
                2,
            ),
        ];
        #[allow(clippy::cast_precision_loss)]
        let first_cell = core::f64::consts::TAU / super::START as f64;
        for (what, c, s, loops) in poses {
            for (order, x, y) in [("cylinder, sphere", c, &s), ("sphere, cylinder", &s, c)] {
                let label = format!("{what} ({order})");
                let pose = CylinderSpherePose::decide(x, y, band())
                    .expect("a cylinder and a sphere")
                    .unwrap_or_else(|e| panic!("{label}: a decided pose: {e:?}"));
                let ruled = pose.ruled().expect("an off-axis centre");
                let swept = sweep(&ruled, pose.sweep_ball(band()), band())
                    .unwrap_or_else(|e| panic!("{label}: the sweep: {e:?}"));
                assert_eq!(swept.components.len(), loops, "{label}: its loops");
                for c in &swept.components {
                    let w = c.witness - ruled.foot;
                    let phi = w.dot(ruled.v).atan2(w.dot(ruled.n));
                    assert!(
                        phi.abs() <= first_cell,
                        "{label}: witnessed at φ {phi}, past {first_cell} from the near ruling"
                    );
                }
            }
        }
    }

    /// **The clearance ceiling holds only where its translation meets
    /// the partner**: the unit cone's ruling along `(0, 1, 1)/√2` against
    /// three rods along `x` about `y = 0, z = 1` and one far off.
    /// Grazing (radius `1/√2`, the ruling tangent at `(0, 1/2, 1/2)`) the
    /// ceiling is the touch's own, within rounding; clear by `≈ 0.107`
    /// (radius `0.6`, `|g|² = 2 ≥ 4k|q*| = 1.12`) it is a ceiling, at or
    /// above that clearance (`2|q*|/|g| ≈ 0.198`); a thin rod `5` off
    /// (`|g|²` short of `4k|q*|`) reads no ceiling at all. A ceiling read
    /// past the condition, or below the clearance: red.
    #[test]
    fn the_clearance_ceiling_holds_only_where_its_condition_does() {
        use super::{Form, RuledCone, WIDE};
        use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};
        let cone = |origin: (f64, f64, f64), r: f64| RuledCone {
            apex: Point3::origin(),
            axis: Vec3::unit_z(),
            n: Vec3::unit_x(),
            m: Vec3::unit_y(),
            sc: FRAC_PI_4.sin_cos(),
            circle: (Point3::new(0.0, 0.0, 0.75), 0.75),
            partner: Form::cylinder(
                geom::Line {
                    origin: Point3::new(origin.0, origin.1, origin.2),
                    dir: geom_core::UnitVec3::exact_x(),
                },
                r,
            ),
            lever: ExtentBall::fixture(Point3::origin(), 10.0).lever(),
        };
        let at = Cell::at(FRAC_PI_2);
        let graze = cone((0.0, 0.0, 1.0), FRAC_1_SQRT_2).form_ceiling(&at);
        assert!(
            graze < 1e-12,
            "the graze's ceiling is its rounding: {graze:e}"
        );
        let clear = cone((0.0, 0.0, 1.0), 0.6).form_ceiling(&at);
        let clearance = FRAC_1_SQRT_2 - 0.6;
        assert!(
            clear >= clearance && clear < 0.2,
            "a ceiling at or above the clearance {clearance}: {clear}"
        );
        let far = cone((0.0, 5.0, 1.0), 0.1).form_ceiling(&Cell::at(-FRAC_PI_2));
        assert!(far >= WIDE, "no ceiling past the condition: {far:e}");
        // Over a cell about the graze, the ceiling bounds every ruling's
        // clearance in it, the edges' too: `r − δ`, `δ` the ruling's
        // distance from the rod's axis. The mean value's `|E′|·w/2` is what
        // reaches them; dropped, the ceiling is the middle's rounding.
        let eps = 0.02;
        let wide = cone((0.0, 0.0, 1.0), FRAC_1_SQRT_2)
            .form_ceiling(&Cell::new(FRAC_PI_2 - eps, FRAC_PI_2 + eps));
        let (s, c) = FRAC_PI_4.sin_cos();
        let (vy, vz) = (s * eps.cos(), c);
        let edge = FRAC_1_SQRT_2 - vy / (vy * vy + vz * vz).sqrt();
        assert!(
            edge > 0.0 && wide >= edge,
            "a wide cell's ceiling {wide:e} reaches its edge's clearance {edge:e}"
        );
        // Off the graze `E` is near linear over the cell, so its reach is
        // within a tenth of what it is at the cell's far edge, and never
        // under: half the mean value's lever falls short.
        let rod = cone((0.0, 0.0, 1.0), FRAC_1_SQRT_2);
        let (lo, hi) = (FRAC_PI_2 + 0.1, FRAC_PI_2 + 0.12);
        let cell = Cell::new(lo, hi);
        let reach = rod.discriminant_reach(&cell, &rod.quadratic(&cell));
        let far = [lo, hi]
            .map(|phi| rod.quadratic(&Cell::at(phi)).e.size())
            .into_iter()
            .fold(0.0, f64::max);
        assert!(
            far > 0.0 && far <= reach && reach < 1.1 * far,
            "the cell's reach {reach:e}, its far edge's {far:e}"
        );
    }

    /// **Two slender cones' rulings are cleared at the region's own size**: a
    /// boss of half-angle 0.1° and radius 1 at the origin, and a partner as
    /// slender about `x`, of radius 0.3 there, their apexes 594 m apart. The
    /// ruling at the height `y` beside the partner stands `0.3 − |y|` within it
    /// to a part in a hundred, and the floor on that is
    /// `(0.3 + |y|)/6.5` of it: `E = 4(0.3² − y²)` over twenty times the 1.3 that
    /// the region's lengths sum to.
    ///
    /// Mutant, red: the floor over the distance between the apexes alone.
    #[test]
    fn a_slender_cones_clearance_is_read_at_the_regions_size() {
        use super::{Form, Ruled, RuledCone};
        let slope = geom::ConeSlope::fixture_half_angle(0.1_f64.to_radians());
        let (radius, rho) = (1.0, 0.3);
        let apex = Point3::new(0.0, 0.0, -radius / slope.get());
        let cone = RuledCone {
            apex,
            axis: Vec3::unit_z(),
            n: Vec3::unit_x(),
            m: Vec3::unit_y(),
            sc: slope.sin_cos(),
            circle: (Point3::origin(), radius),
            partner: Form::cone(
                geom::Line {
                    origin: Point3::origin(),
                    dir: geom_core::UnitVec3::exact_x(),
                },
                rho,
                slope,
                Point3::new(-rho / slope.get(), 0.0, 0.0),
            ),
            lever: ExtentBall::fixture(Point3::origin(), 2.0).lever_from(apex),
        };
        for y in [-0.9, -0.5, -0.35, -0.2, 0.0, 0.1, 0.25, 0.4, 0.8] {
            let clearance = rho - f64::abs(y);
            let floor = cone.discriminant(&Cell::at(f64::asin(y))).mid();
            let share = (rho + f64::abs(y)) / 6.5;
            assert!(
                (floor / clearance / share - 1.0).abs() < 0.1,
                "at y = {y} the floor {floor:e} on {clearance}"
            );
        }
    }

    /// **An elliptic wall's ceiling is over the ruling's clearance too**: a wall
    /// of 4 to 1 about the line `y = 0, z = 1` along `x`, a hair clear of the
    /// ruling `y = z` near the sharp end of its section, against the distance
    /// between the two off the section's own points; and a wall that the ruling
    /// grazes has its rounding for one.
    ///
    /// Mutant: the gradient there read as a round wall's, eleven times as long,
    /// which brings the ceiling under the clearance.
    #[test]
    fn an_elliptic_walls_ceiling_is_over_its_clearance() {
        use super::{Form, RuledCone};
        use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, TAU};
        let semi = |least: f64| (4.0 * least, least);
        let ceiling = |least: f64| {
            let (a, b) = semi(least);
            let at = Point3::new(0.0, 0.0, 1.0);
            let frame = geom::Frame::new(at, Vec3::unit_x(), Vec3::unit_y());
            let section = geom::SectionAxes::fixture(a, b, geom_core::Tol::witness());
            RuledCone {
                apex: Point3::origin(),
                axis: Vec3::unit_z(),
                n: Vec3::unit_x(),
                m: Vec3::unit_y(),
                sc: FRAC_PI_4.sin_cos(),
                circle: (Point3::new(0.0, 0.0, 0.75), 0.75),
                partner: Form::elliptic(at, &frame, section),
                lever: ExtentBall::fixture(Point3::origin(), 10.0).lever(),
            }
            .form_ceiling(&Cell::at(FRAC_PI_2))
        };
        let graze = 1.0 / 17.0_f64.sqrt();
        let read = ceiling(graze);
        assert!(
            read < 1e-12,
            "the graze's ceiling is its rounding: {read:e}"
        );
        for hair in [1e-4, 1e-3] {
            let least = graze * (1.0 - hair);
            let (a, b) = semi(least);
            let clearance = (0..100_000)
                .map(|k| {
                    let (s, c) = (TAU * f64::from(k) / 1e5).sin_cos();
                    (a * c - 1.0 - b * s).abs() * FRAC_1_SQRT_2
                })
                .fold(f64::INFINITY, f64::min);
            let read = ceiling(least);
            assert!(
                read >= clearance && read < 3.0 * clearance,
                "{hair}: a ceiling at or above the clearance {clearance:e}: {read:e}"
            );
        }
    }

    /// **A branch cell split in the walk keeps the loop's order**: the rod
    /// through the cone (about `y = 0, z = 1` along `x`, radius `0.2`),
    /// whose arc loops wind about the rod. Each branch piece is split until
    /// it sheds a positive half: the rise's at the walk's start, so its
    /// minus half goes to the walk's end, and the fall's in the middle.
    /// The plus half must follow a rise and precede a fall, the minus half
    /// the other way round, and the split walk must read the winding the
    /// unsplit one does. Swapping the halves either side of the branch, or
    /// inserting the rise's minus half at the front: red.
    #[test]
    fn a_split_branch_cell_keeps_the_walks_order() {
        use super::{Arc, Form, Piece, RuledCone, Sheet, Sweeper, arcs};
        use core::f64::consts::FRAC_PI_4;
        let cone = RuledCone {
            apex: Point3::origin(),
            axis: Vec3::unit_z(),
            n: Vec3::unit_x(),
            m: Vec3::unit_y(),
            sc: FRAC_PI_4.sin_cos(),
            circle: (Point3::new(0.0, 0.0, 0.75), 0.75),
            partner: Form::cylinder(
                geom::Line {
                    origin: Point3::new(0.0, 0.0, 1.0),
                    dir: geom_core::UnitVec3::exact_x(),
                },
                0.2,
            ),
            lever: ExtentBall::fixture(Point3::origin(), 5.0).lever(),
        };
        let about = geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), Vec3::unit_y());
        let ball = ExtentBall::fixture(Point3::origin(), 5.0);
        let mut sweeper = Sweeper::new(&cone, ball.into(), band(), Some(about));
        let cells = sweeper.tiled().unwrap();
        let loops: Vec<Arc<f64>> = arcs(cells).unwrap();
        assert_eq!(loops.len(), 2, "two arcs of the discriminant");
        let is_sheet = |p: &Piece<f64>, want: Sheet, back: bool| matches!(*p, Piece::Sheet { sheet, backward, .. } if sheet == want && backward == back);
        for arc in &loops {
            let whole = Piece::arc(arc);
            assert_eq!(
                sweeper.winds_about(&about, whole.clone()),
                Ok(true),
                "round the rod"
            );
            // No size of the sweep's cap moves the claim.
            let sweeps = sweeper.work;
            sweeper.work = Counter::new(Allowed::fixed(Cap::new(
                &Counted {
                    name: "a_rows_cells",
                    unit: "cells",
                },
                0,
            )));
            assert_eq!(
                sweeper.winds_about(&about, whole.clone()),
                Ok(true),
                "round the rod with the sweep's cap spent"
            );
            // Past its own bound the read claims nothing, and says it was
            // the bound; at the floor it says the margin.
            sweeper.work.spend(super::WINDING_CELLS);
            let piece = |lo: f64, hi: f64| Piece::sheet(Cell::new(lo, hi), Sheet::Plus, false);
            let mut split = |lo, hi| sweeper.split_piece(&mut vec![piece(lo, hi)], 0, "a margin");
            assert_eq!(split(0.0, 1.0), Err(super::UNREAD));
            assert_eq!(split(0.0, super::FLOOR), Err("a margin"));
            sweeper.work = sweeps;
            // The rise, at the walk's start.
            let mut walk = whole.clone();
            let n = walk.len();
            while walk.len() == n {
                sweeper
                    .split_piece(&mut walk, 0, "the test's split")
                    .unwrap();
            }
            assert!(matches!(walk[0], Piece::Branch { rising: true, .. }));
            assert!(
                is_sheet(&walk[1], Sheet::Plus, false),
                "the rise's plus half after it"
            );
            assert!(
                is_sheet(walk.last().unwrap(), Sheet::Minus, true),
                "the rise's minus half at the walk's end, before the rise"
            );
            assert_eq!(
                walk[1].cell().lo,
                walk.last().unwrap().cell().lo,
                "one half, both sheets"
            );
            assert_eq!(
                sweeper.winds_about(&about, walk.clone()),
                Ok(true),
                "the split rise"
            );
            // The fall, in the middle.
            let fall = walk
                .iter()
                .position(|p| matches!(p, Piece::Branch { rising: false, .. }))
                .unwrap();
            let n = walk.len();
            let mut k = fall;
            while walk.len() == n {
                sweeper
                    .split_piece(&mut walk, k, "the test's split")
                    .unwrap();
                k = walk
                    .iter()
                    .position(|p| matches!(p, Piece::Branch { rising: false, .. }))
                    .unwrap();
            }
            assert!(
                is_sheet(&walk[k - 1], Sheet::Plus, false),
                "the fall's plus half before it"
            );
            assert!(
                is_sheet(&walk[k + 1], Sheet::Minus, true),
                "the fall's minus half after it"
            );
            assert_eq!(
                sweeper.winds_about(&about, walk),
                Ok(true),
                "the split fall"
            );
        }
    }
}
