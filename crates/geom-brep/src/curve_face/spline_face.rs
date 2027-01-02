//! **The span × spline face arm** of the curve × face table
//! ([`super::Door::SplineFace`]): a line, circle, ellipse or NURBS span
//! against a NURBS chart, settled on boxes of the state `(t, u, v)` on
//! `F = C(t) − S(u, v)`. A line reads `C` and `C′` over a parameter
//! window in closed form, and a conic its evaluation there met, per
//! axis, with each one's range as a first harmonic over the window
//! ([`ArcWindow::extent`]); a NURBS span reads them off its
//! ruled sheet (`sheet`), whose enclosures are the span's control hull
//! and its hodograph's quotient bound, cut to the window.
//!
//! `F` is a displacement in metres, so a box is read against the band
//! with no meter: the box is **clear** where `|F|` over it is decided
//! past the band, its enclosure the meet of the componentwise one
//! (`C` over the parameter window minus the chart's box,
//! [`NurbsBoxes::rect_box`]) and the mean-value one `F(m) + J(X)(X − m)`,
//! or the mean-value one read along the one direction `F` stands off in
//! over the box ([`apart`]), which is what clears a span that runs beside
//! the chart, or ends beside its corner, a gap thinner than any box.
//! A box that is not clear is read by the **Krawczyk operator**
//! ([`crate::krawczyk`]), `J = [C′ | −S_u | −S_v]`: where its image lies
//! strictly inside `X`, `X` holds exactly one solution and every
//! Jacobian in it is invertible, so the meeting is transverse; `det J(X)`
//! definitely nonzero is read as well, which the inclusion already
//! implies, as the contract's own spelling of the second half. The
//! meeting's box is narrowed by the operator, then grown into the
//! largest box round it on which the test still holds, its **isolating
//! boxes**: every box inside one is accounted for by its meeting, and
//! only by it. Any other box is halved along its widest side in metres,
//! or, where its bend is what keeps it from reading clear, along the side
//! that bends it most, until its widest is at a floor; a box there that no
//! isolating box holds is a pass within the band, a tangency or a meeting
//! on a crease, and the arm
//! refuses: an in-band reading escalates and never prunes, and the
//! operator's "no solution here" is no clearance.
//!
//! The state is `(t, u, v)` and not the chart alone against the span's
//! two implicits: `F` is metric where an implicit residual needs a
//! divisor per implicit to be read as a distance, every analytic kind
//! reads it alike, and the meeting comes out with its chart point, so it
//! is placed on the sheet it was found on.
//!
//! - **No box straddles a crease** (an interior knot run of
//!   multiplicity at least the degree, `Knots::crease_values`), the
//!   span's or the chart's: the state is cut at both before the walk,
//!   and an isolating box is grown inside its own crease-free block. **The crease rule** has
//!   one home ([`Cuts::touch`]): a box touching a crease carries no
//!   Krawczyk proof, so no isolating box holds it, and at the floor it
//!   refuses [`Unsettled::Crease`]. That is what refuses a meeting within
//!   the band of a crease: the carrier there lies within the band of the
//!   crease's point, so every box holding the meeting's state touches
//!   the crease and is never decided past the band, and none is held. A
//!   box at the floor refuses under that label where a crease lies within
//!   the reach its test was read over; the label says where the refusal
//!   stands, not how far.
//! - **The span's ends are the end vertices'.** The walk reads the
//!   carrier a little past each end that no sector holds and that does
//!   not stand off the chart (below, [`END_REACH`]), as far as it runs
//!   smoothly (to its domain's end or the nearest crease beyond the end),
//!   so a meeting at an end is isolated like any other; one within the
//!   band of an end, or past it, is not reported. So a box at the floor
//!   wholly past an end, its carrier decided past the band of the end's
//!   point, holds no answer of the span's and settles; one within the band of an end refuses
//!   like any other. At every end, of every kind of span, the walk also
//!   tries an **end's box**: a box it reads, or one of the floor growths
//!   it tries a proof on, that holds the end's state (the end's parameter
//!   and its foot on the chart) and on which every solution lies within
//!   the band of the end, by the mean value theorem over the box
//!   ([`crate::krawczyk::solution_reach`]). It claims no solution, so
//!   it needs no reading past either domain: it is what reads an end
//!   the walk cannot read past (a NURBS span ending at its domain's end
//!   or on a crease of its own) and an end on the chart's domain edge.
//!   Any other meeting on an open chart's domain edge, inside the span or
//!   within a box at the floor that straddles an end, is isolated by no
//!   box inside the domain, so it refuses like any other unaccounted box.
//! - **A closed chart's seam is no edge of it.** In a channel the wall
//!   closes in ([`ClosedIn`]) a box is also grown across the seam, and
//!   read in the chart's cover ([`Cover`]): its part past the seam is the
//!   wall's at the other end, a period over, and `J` over it is the hull
//!   of both sides' partials. The wall there is continuous, and the mean
//!   value theorem along a segment needs only its one-sided partials, so
//!   the proof covers both sides at once, on a seam with a corner as on a
//!   smooth one. A box or a solution is accounted for by a proved box
//!   that holds any of its copies a period apart ([`Turns::covers`]), so
//!   a meeting proved from both sides is one, by the uniqueness each
//!   proof gives and by no distance; its chart point is stored in the
//!   half-open domain ([`Turns::home`]).
//! - **The sector at an end.** An end whose foot lies on an edge of the
//!   chart's domain, the face's rim or a closed chart's seam, is read
//!   first by its departure
//!   ([`Pair::sector`]): the span's tangent over a window leaving the
//!   end, against the chart's partials over a window inside that edge,
//!   along the rim and across it. Where the span leaves on the far side
//!   of the rim from the face's inward departure, every solution in that
//!   box of the state lies within the band of the end, at a tangent touch
//!   as at a transverse one and on a crease as off one; the box is the
//!   end's, and the walk does not read past that end. A departure to the
//!   face's side of the rim, or along it, certifies nothing. Where the
//!   edge of the domain is one point (a loft's wall at a pinned corner),
//!   the rim has no direction and the departure is read against the
//!   whole row of it ([`Pair::sector_on_a_point`]).
//! - A meeting must read ON the chart, the carrier's point within the
//!   band of the chart's at the meeting's chart point; two within the
//!   band of each other refuse.
//! - **A walk asked for a face leaves the rest of its surface out**
//!   ([`isolate_on`], [`OffTheFace`]): a box whose whole chart box the
//!   caller reads off the face, past the band, holds no meeting of the
//!   face and settles, at any size. So a meeting the walk can't isolate
//!   (one on the chart's edge, a graze, or a span lying along the chart)
//!   refuses only where the face may hold it. A box the caller reads in,
//!   in band or not at all goes on as any other.
//!
//! The walk is `geom_core::bisect::bisect_within`, with its piece budget
//! past the blocks it starts from.

use core::num::NonZeroUsize;

use geom::curves::boxes::ArcWindow;
use geom::{Conic, ConicPoly, Curve3, NurbsSurface};
use geom_core::SizedPass;
use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::interval::{certified_hi, certified_lo, dot, max_bound};
use geom_core::k_stats::{Wanting, one_sided};
use geom_core::solved::{
    Admitted, CandidateBound, Checked, Reach, Unadmitted, decide_admit, decide_reaching,
};
use geom_core::spline::Knots;
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{
    Band, Bounds, CertifiedBounds, Decide, Ends, Indeterminate, Interval, Margin, Point3, Real,
    Sign, Vec3,
};

use crate::ChartAxis;
use crate::krawczyk::{
    det3, image, inverse3, mag, meet3, midpoint, midpoints, norm, solution_reach,
};
use crate::pcurve_cache::spline_net_closes;
use crate::roots::{Unsettled, unadmitted};
use crate::ssi::enclose::{Box3, NurbsBoxes, UvWindow};

mod apart;

/// What the walk of a span and a chart counts: [`Budget::past`] those it
/// starts from is its cap.
const SPAN_CHART_BOXES: Counted = Counted {
    name: "span_chart_boxes",
    unit: "boxes of a span and a chart",
};

geom_core::decisions! {
    /// What an edge's crossings of a spline face read, box by box.
    pub enum SplineFaceRead {
        /// A box stands off the face.
        PastTheBand,
        /// A solution in an end's box is the end's.
        AtTheEnd,
        /// A box lies past an end of the span.
        PastTheEnd,
        /// An end's foot on the chart is stationary.
        EndFoot,
        /// A crossing found is on the face.
        RootOn,
        /// A crossing is at an end of the edge.
        RootAtEnd,
        /// Two crossings stand apart.
        RootsApart,
    }
}

/// Why [`isolate`] or [`settle`] gave no answer.
#[derive(Clone, Copy, Debug)]
pub enum SplineFaceRefusal {
    /// A decision the arm must read definite fell in the band's gap:
    /// whether a meeting lies ON the chart, or where it stands against
    /// an end of the span, a crease or the meeting before it.
    Escalated(Indeterminate),
    /// The walk reached a limit: [`Unsettled::Floor`] (a box at the floor
    /// not read past the band that no meeting accounts for: a pass within
    /// the band, a tangency, two meetings the band cannot part, or a
    /// meeting on an open chart's domain edge inside the span or in a box
    /// straddling an end), [`Unsettled::Crease`] (such a
    /// box within its floor reach of a crease among its block's sides, as
    /// a meeting within the band of a crease leaves one),
    /// [`Unsettled::Tangency`] (two meetings decided at one point),
    /// [`Unsettled::Meter`] (a meeting does not resolve onto the chart to
    /// the band), [`Unsettled::Reach`] (the span's speed bounds no reach
    /// for it) or [`Unsettled::Spent`].
    Unsettled(Unsettled),
    /// The arm could not read the pair: the carrier is a spiric, or a
    /// scalar, a knot or a speed of the carrier or the chart did not
    /// certify.
    Unread(&'static str),
    /// Two enclosures of one residual share no point: an argument behind
    /// one of them is wrong, a kernel fault.
    Fault(&'static str),
}

impl From<Unsettled> for SplineFaceRefusal {
    fn from(why: Unsettled) -> Self {
        Self::Unsettled(why)
    }
}

/// **One meeting of the span with the chart**: the parameter on the
/// span, the chart point it meets, and the carrier's point there.
#[derive(Clone, Copy, Debug)]
pub struct ChartMeeting<T: Real> {
    /// The parameter on the span, admitted by its point reading on the
    /// chart ([`geom_core::solved::decide_admit`]).
    pub t: T,
    /// What that check bounded: along, the span's length over the box
    /// the walk proved the meeting the one solution of, which every
    /// parameter the meeting could be stored at lies in.
    pub bound: CandidateBound,
    /// The chart point, `(u, v)`: the place the meeting was read at, an
    /// `f64` beside the stored `t` (`geom-core` README, DL5.2: a place
    /// is never a `T`).
    pub uv: (f64, f64),
    /// The carrier's point at `t`.
    pub point: Point3<T>,
}

/// How far past each end of the span that no sector holds the walk reads
/// the carrier, in escalation lengths at the span's pace (a lower bound
/// on its mean speed). A meeting at an end is a split point decided ON
/// within the band's zero, so its solution lies within `zero / sin θ` of the end, `θ`
/// the crossing's angle: where the carrier runs no slower near the end
/// than its pace, the reach covers every crossing steeper than
/// `zero / (1024·escalate) < 1/1024` rad, and any other is the end's box's
/// to account for or refuses.
///
/// Past an end that stands off its foot by more than the band it reads
/// nothing. A meeting of the carrier further on is not the span's:
/// isolating it buys nothing, and it may lie where the walk can't, such as
/// on the chart's edge. Where the foot was not the nearest and the end does
/// lie on the chart, its meeting is the end's box's to account for or
/// refuses.
///
/// No answer but a refusal rests on how far it reads: the walk reads every
/// box over the span itself whatever the reach, so a carrier slower than
/// its pace at an end, whose reach is the shorter for it, refuses more and
/// misses nothing.
const END_REACH: f64 = 1024.0;

/// The reaches a sector at an end is tried at ([`Pair::sector`]), as
/// fractions of the walk's `rho`, largest first. Each box is certified
/// before it is used, and the rung that holds sets where the walk starts
/// at that end: so the ladder can turn a refusal into an answer, never
/// into a wrong one.
const SECTOR_REACHES: [f64; 4] = [1.0 / 8.0, 1.0 / 64.0, 1.0 / 512.0, 1.0 / 4096.0];

/// The ball about a point in which the walk can read no box clear of it, in
/// escalation lengths, with room for the angle the span and the chart cross
/// at: the least an end's sector is tried at.
const BALL: f64 = 8.0;

/// The growth an isolating box is tried at, largest first, in
/// escalation lengths mapped through `Y`: each is re-proved by the test
/// before it is used, so the ladder bounds work and the reach of an
/// isolating box (`4096·|Y|·escalate` at most), never a decision.
const GROWTH: [f64; 5] = [4096.0, 512.0, 64.0, 8.0, 1.0];

/// The most times a meeting's box is narrowed by the operator before it is
/// narrowed by its parts ([`Pair::narrow`]). A narrowing that at least halves
/// the box reaches `f64` resolution in 64; a box that is not halved is still
/// proved to hold one solution, and is cut instead.
///
/// The crossing's stored parameter is read off the box it reached.
// work-bound: construction — the crossing's stored parameter is read off the box reached
const NARROWINGS: u32 = 64;

/// The most rounds a proved box is narrowed by its parts
/// ([`Pair::narrow_by_parts`]): each halves every part along its longest
/// coordinate, so 64 for each of the three reach `f64` resolution.
///
/// The crossing's stored parameter is read off the box it reached.
// work-bound: construction — the crossing's stored parameter is read off the box reached
const HALVINGS: u32 = 3 * NARROWINGS;

/// The most parts a proved box is held in: more, and it is left as wide as
/// its parts, and refuses where its middle is off the chart.
///
/// The crossing's stored parameter is read off the box it reached.
// work-bound: construction — the crossing's stored parameter is read off the box reached
const PARTS: usize = 512;

/// How many boxes past its blocks a walk opens before it asks which lie off
/// the face ([`OffTheFace`]); a box at the floor is asked about whatever the
/// count. **Cost alone**: reading a face's trim costs more than a walk of a few
/// boxes, which is what isolated meetings take.
/// No answer about the face rests on it. A meeting off the face may be
/// listed at one count and not at another, and the caller drops it.
// work-bound: construction — past it a box is left out as off the face where it would be cut on, so a meeting off the face is listed or not, and the caller drops it either way
const ASK_PAST: usize = 128;

/// **Whether every point of a chart box, `[u, v]`, lies off the face, past
/// the band** in metres along the surface: what the caller that asks for one
/// face's meetings hands the walk ([`isolate_on`]). `false` wherever that is
/// not decided.
pub type OffTheFace<'a> = &'a dyn Fn([(f64, f64); 2]) -> bool;

/// How far a box at the floor is grown, in its own sides, for the test
/// to reach a meeting beside it: the one growth (by its sides) every box
/// gets, and at the floor four times them, a work bound with no answer
/// but a refusal resting on it.
///
/// A box is also cut where it bends most, and may come to the floor a sliver,
/// whose own sides reach nothing. So at the floor it is tried again with each
/// side taken as long, in metres, as its longest ([`Cell::evened`]).
///
/// **A grown box is only tried, and what it settles it proves on itself.**
/// It accounts for `x` where every solution in it is within the band of an end
/// ([`Pair::holds_an_end`], whose bound is over the whole of the grown box), or
/// where it holds exactly one solution, which is then listed. Neither is
/// weaker for the box being larger: a second solution in it, or one farther from
/// the end than the band, is in the box that the bound and the test read, and
/// fails them. Nor for where it reaches: it stops at its block's sides, so at
/// the chart's edge, where the chart is; and what it holds past the span's end,
/// where the carrier is walked on, is a solution of the carrier, which
/// [`settle`] places against the end as any other.
const FLOOR_REACHES: [f64; 2] = [1.0, 4.0];

/// [`FLOOR_REACHES`] for a box across a closed wall's seam. Where the wall
/// runs `r` times as fast in its parameter on one side as on the other, the
/// test holds on a box some `r` times as wide as the one a meeting is in.
const SEAM_REACHES: [f64; 4] = [1.0, 4.0, 16.0, 64.0];

/// A box of the state, `[lo, hi]` per coordinate: `t`, `u`, `v`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell([(f64, f64); 3]);

impl Cell {
    fn mid(self) -> [f64; 3] {
        self.0.map(geom::bracket_mid)
    }

    fn interval(self, k: usize) -> Interval {
        Interval::from_bounds(self.0[k].0, self.0[k].1)
    }

    fn within(self, o: Self) -> bool {
        (0..3).all(|k| o.0[k].0 <= self.0[k].0 && self.0[k].1 <= o.0[k].1)
    }

    /// The box round both.
    fn round(self, o: Self) -> Self {
        Self(core::array::from_fn(|k| {
            (self.0[k].0.min(o.0[k].0), self.0[k].1.max(o.0[k].1))
        }))
    }

    fn strictly_within(self, o: Self) -> bool {
        (0..3).all(|k| o.0[k].0 < self.0[k].0 && self.0[k].1 < o.0[k].1)
    }

    // `!(a <= b)` is deliberate: a NaN side meets nothing.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn meet(self, o: Self) -> Option<Self> {
        let mut s = self.0;
        for (k, side) in s.iter_mut().enumerate() {
            *side = (side.0.max(o.0[k].0), side.1.min(o.0[k].1));
            if !(side.0 <= side.1) {
                return None;
            }
        }
        Some(Self(s))
    }

    /// The halves along coordinate `k`, lower first.
    fn halves(self, k: usize) -> [Self; 2] {
        let c = geom::bracket_mid(self.0[k]);
        let (mut lo, mut hi) = (self, self);
        lo.0[k].1 = c;
        hi.0[k].0 = c;
        [lo, hi]
    }

    /// The box with each side at least `metres` long at the speeds `speeds`,
    /// about its middle and inside `block`.
    fn evened(self, metres: f64, speeds: [f64; 3], block: Self) -> Self {
        Self(core::array::from_fn(|k| {
            let (lo, hi) = self.0[k];
            let short = ((metres / speeds[k] - (hi - lo)) / 2.0).max(0.0);
            (
                (lo - short).max(block.0[k].0).min(lo),
                (hi + short).min(block.0[k].1).max(hi),
            )
        }))
    }

    /// The box grown by `by` of its own sides each way, inside `block`.
    fn grown(self, by: f64, block: Self) -> Self {
        Self(core::array::from_fn(|k| {
            let w = (self.0[k].1 - self.0[k].0) * by;
            (
                (self.0[k].0 - w).max(block.0[k].0),
                (self.0[k].1 + w).min(block.0[k].1),
            )
        }))
    }
}

/// **The chart's turns**: each channel's domain, `u` then `v`, where the
/// wall closes in it, and `None` where it is open.
#[derive(Clone, Copy, Debug)]
struct Turns([Option<(f64, f64)>; 2]);

impl Turns {
    /// The side `s` of channel `k` moved by `turns` whole periods, its
    /// ends rounded outward; `None` where the channel is open.
    fn moved(self, k: usize, s: (f64, f64), turns: f64) -> Option<(f64, f64)> {
        if turns == 0.0 {
            return Some(s);
        }
        let (lo, hi) = self.0[k]?;
        let by = exact(turns) * (exact(hi) - exact(lo));
        Some((certified_lo(exact(s.0) + by), certified_hi(exact(s.1) + by)))
    }

    /// The copies of the side `s` of channel `k` no more than one period
    /// away, itself first.
    fn copies(self, k: usize, s: (f64, f64)) -> impl Iterator<Item = (f64, f64)> {
        [0.0, 1.0, -1.0]
            .into_iter()
            .filter_map(move |turns| self.moved(k, s, turns))
    }

    /// Whether `by` holds `x` or a copy of it a period away.
    fn covers(self, by: Cell, x: Cell) -> bool {
        let inside = |s: (f64, f64), of: (f64, f64)| of.0 <= s.0 && s.1 <= of.1;
        inside(x.0[0], by.0[0])
            && (0..2).all(|k| self.copies(k, x.0[k + 1]).any(|s| inside(s, by.0[k + 1])))
    }

    /// The chart point `x` of channel `k` taken into its half-open domain.
    fn home(self, k: usize, x: f64) -> f64 {
        match self.0[k] {
            Some((lo, hi)) if x < lo => (x + (hi - lo)).clamp(lo, hi.next_down()),
            Some((lo, hi)) if x >= hi => (x - (hi - lo)).clamp(lo, hi.next_down()),
            _ => x,
        }
    }

    /// `block` with each side on a seam carried past it as far as the
    /// block beside it across the seam runs: `cuts` are the chart's own,
    /// ascending, and the side stops short of the next crease.
    fn past_the_seams(self, block: Cell, cuts: [&[f64]; 2]) -> Cell {
        let mut out = block;
        for (k, cuts) in cuts.into_iter().enumerate() {
            let (Some((lo, hi)), [_, second, ..], [.., last, _]) = (self.0[k], cuts, cuts) else {
                continue;
            };
            if block.0[k + 1].0 == lo {
                out.0[k + 1].0 = certified_hi(exact(lo) - (exact(hi) - exact(*last))).next_up();
            }
            if block.0[k + 1].1 == hi {
                out.0[k + 1].1 = certified_lo(exact(hi) + (exact(*second) - exact(lo))).next_down();
            }
        }
        out
    }
}

/// **A closed wall read across its seam.** Its two boundary rows agree
/// only to the band, so the wall read there is `chart` with its last row
/// put on its first in each closed channel ([`ClosedIn`]), which is
/// continuous across the seam: the Krawczyk test is of that wall, and
/// `own` adds the chart's own partials to `J`, since rows a gap apart
/// bound no partials (the gap over a knot span does). `J` then excludes a
/// second solution on either side of the chart itself as well as on the
/// closed wall. That the meeting lies on the chart is [`settle`]'s to
/// decide, at the band.
struct Cover<'a, T: CertifiedBounds> {
    turns: Turns,
    domain: [(f64, f64); 2],
    own: NurbsBoxes<'a, T>,
}

impl<T: CertifiedBounds> Cover<'_, T> {
    /// The hull of `read` over the parts of `w` in the domain, each moved
    /// there by its whole periods. `w` reaches no more than one period
    /// past the domain ([`Turns::past_the_seams`]).
    fn over(&self, w: UvWindow, read: impl Fn(UvWindow) -> Box3) -> Box3 {
        let parts = |k: usize, s: (f64, f64)| -> Vec<(f64, f64)> {
            let (lo, hi) = self.domain[k];
            self.turns
                .copies(k, s)
                .filter(|s| s.1 >= lo && s.0 <= hi)
                .map(|s| (s.0.max(lo), s.1.min(hi)))
                .collect()
        };
        let vs = parts(1, (w.v.start(), w.v.end()));
        parts(0, (w.u.start(), w.u.end()))
            .into_iter()
            .flat_map(|u| vs.iter().map(move |&v| window(u, v)))
            .map(|w| w.map_or_else(nowhere, &read))
            .reduce(Box3::hull)
            .unwrap_or_else(nowhere)
    }
}

/// The box that certifies nothing.
fn nowhere() -> Box3 {
    let [x, y, z] = poison();
    Box3 { x, y, z }
}

/// **The channels a wall closes in**, `u` then `v`: its net closes there
/// at the band ([`spline_net_closes`]), and its two boundary rows carry the
/// same weights. The net's rows bound the wall's two ends only so: points on
/// one another under other weights are the same curve at another speed, or
/// another curve, and a wall that closes that way is read as open, where a
/// crossing at its seam refuses.
#[derive(Clone, Copy, Debug)]
pub struct ClosedIn([bool; 2]);

impl ClosedIn {
    /// Those of `chart`, decided at `band`.
    #[must_use]
    pub fn of<T: Decide>(chart: &NurbsSurface<T>, band: Band) -> Self {
        let weights = chart.held_weights();
        // Alike as numbers, or as one symbol: two equal brackets may hold two
        // weights, under which the two ends are two curves, so the wall is
        // read as open.
        let alike = |a: T, b: T| {
            let numbers = a.point_value().zip(b.point_value());
            numbers.map_or_else(|| a.same_in_every_channel(b), |(a, b)| a == b)
        };
        Self([ChartAxis::U, ChartAxis::V].map(|channel| {
            spline_net_closes(chart, channel, band)
                && seam_rows(chart, channel)
                    .into_iter()
                    .all(|(a, b)| alike(weights[a], weights[b]))
        }))
    }

    /// Whether the wall closes in either channel.
    #[must_use]
    pub fn any(self) -> bool {
        let [u, v] = self.0;
        u || v
    }

    /// Whether the wall closes in `channel`.
    pub(crate) fn holds(self, channel: ChartAxis) -> bool {
        let [u, v] = self.0;
        match channel {
            ChartAxis::U => u,
            ChartAxis::V => v,
        }
    }

    /// `chart` with its last row put on its first in each closed channel:
    /// `None` where no channel closes.
    ///
    /// # Errors
    ///
    /// [`SplineFaceRefusal::Unread`] where the net so changed is refused.
    fn closed<T: CertifiedBounds>(
        self,
        chart: &NurbsSurface<T>,
    ) -> Result<Option<NurbsSurface<T>>, SplineFaceRefusal> {
        if self.0 == [false; 2] {
            return Ok(None);
        }
        let mut control = chart.control().to_vec();
        for (channel, closed) in [ChartAxis::U, ChartAxis::V].into_iter().zip(self.0) {
            if closed {
                for (a, b) in seam_rows(chart, channel) {
                    control[b] = control[a];
                }
            }
        }
        NurbsSurface::new(
            chart.knot_values_u().clone(),
            chart.knot_values_v().clone(),
            control,
            chart.held_weights().to_vec(),
        )
        .map(Some)
        .map_err(|_| SplineFaceRefusal::Unread("the chart closed on its seam forms no net"))
    }
}

/// The net's indices along its first and its last row in `channel`, a pair
/// for each control point of the row.
fn seam_rows<T: Real>(chart: &NurbsSurface<T>, channel: ChartAxis) -> Vec<(usize, usize)> {
    let (nu, nv) = chart.control_counts();
    match channel {
        ChartAxis::U => (0..nv).map(|j| (j, (nu - 1) * nv + j)).collect(),
        ChartAxis::V => (0..nu).map(|i| (i * nv, i * nv + nv - 1)).collect(),
    }
}

/// A chart window, `u` by `v`: the sheet's is `t` by `{0}`.
fn window(u: (f64, f64), v: (f64, f64)) -> Option<UvWindow> {
    UvWindow::new(u.0, u.1, v.0, v.1)
}

/// The sheet's window over the parameter `t`, `None` where `t` does not
/// certify: a NURBS carrier is read off boxes over the window, which
/// carry no decoration of `t`'s, so the refusal is asked here.
fn certified_window(t: Interval) -> Option<UvWindow> {
    window(t.ends()?.pair(), (0.0, 0.0))
}

/// The enclosure of a vector that does not certify, which fails every
/// test.
fn poison() -> [Interval; 3] {
    [Interval::from_bounds(f64::NAN, f64::NAN); 3]
}

/// The point enclosure of `x`.
fn exact(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// **A conic's first harmonic per world axis, read over the window
/// `t`**: `read` of the conic's height along each axis
/// ([`Conic::height_along`], `c + p·cos θ + q·sin θ` about the point it
/// stores) over the window's [`ArcWindow`], from the low end's floor to
/// the high end's ceiling. The point and the tangent along an axis are
/// each such a harmonic, which an evaluation at the interval `t` reads as
/// two independent enclosures of `cos θ` and `sin θ`. Refused (meeting
/// nothing) on a point window, and where `t` does not certify: the
/// window is built from `t`'s ends as exact points, which would carry no
/// refusal of `t`'s.
fn window_harmonics(
    c: &dyn Conic<Interval>,
    t: Interval,
    read: impl Fn(&ConicPoly<Interval>, &ArcWindow<Interval>) -> (Interval, Interval),
) -> [Interval; 3] {
    let Some(window) = t
        .ends()
        .filter(|t| t.lo() < t.hi())
        .map(|t| ArcWindow::new(exact(t.lo()), exact(t.hi())))
    else {
        return poison();
    };
    [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|n| {
        let (lo, hi) = read(&c.height_along(Point3::origin(), n), &window);
        // Each end certified, so the rebuild carries no refusal away.
        Interval::from_bounds(certified_lo(lo), certified_hi(hi))
    })
}

/// The span's carrier crossed into certification arithmetic:
/// `C(t) = o + d·t`, a conic lifted to its certified enclosure and read
/// through its own evaluator (about the point it stores), or a NURBS
/// carrier read off its ruled sheet ([`sheet`]).
enum Path<'a, T: CertifiedBounds> {
    Line { o: [Interval; 3], d: [Interval; 3] },
    Conic { curve: Box<Curve3<Interval>> },
    Spline { boxes: Box<NurbsBoxes<'a, T>> },
}

impl<'a, T: CertifiedBounds> Path<'a, T> {
    fn of(carrier: &'a SpanCarrier<'a, T>) -> Option<Self> {
        let (sheet, carrier) = (carrier.sheet.as_ref(), carrier.curve);
        let p = |p: Point3<T>| [p.x, p.y, p.z].map(Interval::from_certified);
        let v = |v: Vec3<T>| [v.x, v.y, v.z].map(Interval::from_certified);
        let path = match *carrier {
            Curve3::Line(geom::Line { origin, dir }) => Self::Line {
                o: p(origin),
                d: v(dir.get()),
            },
            Curve3::Circle(_) | Curve3::Ellipse(_) => Self::Conic {
                curve: Box::new(geom_core::scalar_map::Reads::read_brackets(carrier)),
            },
            Curve3::Nurbs(_) => {
                return sheet.map(|s| Self::Spline {
                    boxes: Box::new(NurbsBoxes::new(s)),
                });
            }
            // A periodic spline's span is read on its clamped view, a
            // spline with a sheet; the loop itself has none.
            Curve3::Spiric { .. } | Curve3::Periodic(_) => return None,
        };
        let all = match &path {
            Self::Line { o, d } => o.iter().chain(d).all(|c| c.is_certified()),
            // A datum that does not certify leaves every reading of the
            // lifted conic uncertified.
            Self::Conic { .. } => {
                let zero = Interval::zero();
                path.at(zero)
                    .iter()
                    .chain(&path.tangent(zero))
                    .all(|c| c.is_certified())
            }
            Self::Spline { .. } => true,
        };
        all.then_some(path)
    }

    fn at(&self, t: Interval) -> [Interval; 3] {
        match self {
            Self::Line { o, d } => core::array::from_fn(|k| o[k] + d[k] * t),
            Self::Conic { curve } => curve.conic().map_or_else(poison, |c| {
                let p = c.point_at(t);
                let read = window_harmonics(c, t, |height, window| height.extent(window));
                meet3([p.x, p.y, p.z], read).unwrap_or([p.x, p.y, p.z])
            }),
            Self::Spline { boxes, .. } => match certified_window(t) {
                Some(w) => {
                    let b = boxes.rect_box(w);
                    [b.x, b.y, b.z]
                }
                None => poison(),
            },
        }
    }

    fn tangent(&self, t: Interval) -> [Interval; 3] {
        match self {
            Self::Line { d, .. } => *d,
            Self::Conic { curve } => curve.conic().map_or_else(poison, |c| {
                let d = c.derivative_at(t);
                let read = window_harmonics(c, t, |height, window| {
                    let (p, q) = height.pair();
                    window.extent(Interval::zero(), q, -p)
                });
                meet3([d.x, d.y, d.z], read).unwrap_or([d.x, d.y, d.z])
            }),
            Self::Spline { boxes, .. } => match certified_window(t) {
                Some(w) => {
                    let b = boxes.deriv_box(w, true);
                    [b.x, b.y, b.z]
                }
                None => poison(),
            },
        }
    }

    /// An upper bound on the carrier's speed over `domain`, and a lower
    /// one, or zero where none certifies; NaN where the upper does not
    /// certify. A NURBS carrier's are its sheet's meter
    /// ([`NurbsSurface::stretch_floor`], [`NurbsBoxes::speed_sup`]): the
    /// quotient bound `geom::NurbsCurve3`'s own speed bounds read, which
    /// this arm's sole `CertifiedBounds` scalar cannot call.
    fn speeds(&self, domain: (f64, f64)) -> (f64, f64) {
        let (a, b) = match self {
            Self::Line { d, .. } => (norm(*d), norm(*d)),
            Self::Conic { curve } => curve.conic().map_or(
                (Interval::from_bounds(f64::NAN, f64::NAN), Interval::zero()),
                |c| (c.speed_hi(), c.speed_lo()),
            ),
            Self::Spline { boxes } => {
                let fast =
                    window(domain, (0.0, 0.0)).map_or(f64::NAN, |w| boxes.speed_sup(w, true));
                let slow = Interval::from_certified(boxes.surface().stretch_floor(true));
                let slow = slow.ends().map_or(0.0, Ends::lo);
                return if fast.is_finite() {
                    (fast, slow)
                } else {
                    (f64::NAN, f64::NAN)
                };
            }
        };
        let Some((a, b)) = a.ends().zip(b.ends()) else {
            return (f64::NAN, f64::NAN);
        };
        (a.hi().max(b.hi()), a.lo().min(b.lo()))
    }
}

/// **A NURBS carrier's ruled sheet**, `S(t, s) = C(t)`: the carrier's
/// knots along `t`, two copies of its net along `s` at degree one. The
/// sheet's net is the carrier's, so its enclosures over a window
/// `[t₀, t₁] × {0}` ([`NurbsBoxes`]: the control hull, the hodograph's
/// quotient bound, each cut to the window below a knot span) are the
/// carrier's over `[t₀, t₁]`, and its creases along `t` are the
/// carrier's. `None` for any other carrier, or where the net does not
/// form one.
fn sheet<T: Decide>(carrier: &Curve3<T>) -> Option<NurbsSurface<T>> {
    let Curve3::Nurbs(net) = carrier else {
        return None;
    };
    let twice = NonZeroUsize::new(2)?;
    let across = Knots::new(vec![(T::zero(), twice), (T::one(), twice)], 1).ok()?;
    let control = net.control().iter().flat_map(|&p| [p, p]).collect();
    let knots = net.knot_values().clone();
    NurbsSurface::over_one_column(knots, across, control, net.held_weights()).ok()
}

/// **A span's carrier as [`isolate`] reads it**: the carrier, and a NURBS
/// carrier's ruled sheet ([`sheet`]), built from it here and nowhere else.
pub struct SpanCarrier<'a, T: Real> {
    curve: &'a Curve3<T>,
    sheet: Option<NurbsSurface<T>>,
}

impl<'a, T: Decide> SpanCarrier<'a, T> {
    /// `curve`, with its ruled sheet where it is a NURBS.
    #[must_use]
    pub fn of(curve: &'a Curve3<T>) -> Self {
        Self {
            curve,
            sheet: sheet(curve),
        }
    }
}

/// What meeting a box with its image came to ([`Pair::met_with_its_image`]).
enum Met {
    /// The meet took nothing more off it.
    Still(Cell),
    /// It was still shrinking.
    Shrinking(Cell),
    /// The image misses it: it holds no solution.
    Missed,
}

/// The pair, read over boxes of the state.
struct Pair<'a, T: CertifiedBounds> {
    path: Path<'a, T>,
    boxes: NurbsBoxes<'a, T>,
    /// Where the chart's boxes are read across its seams.
    cover: Option<Cover<'a, T>>,
    /// Metres per unit of each coordinate, upper bounds.
    speeds: [f64; 3],
}

impl<T: CertifiedBounds> Pair<'_, T> {
    /// `C` over `t` minus the chart's box over `w`
    /// ([`NurbsBoxes::rect_box`]).
    fn gap(&self, t: Interval, w: UvWindow) -> [Interval; 3] {
        let read = |w| self.boxes.rect_box(w);
        let s = match &self.cover {
            Some(cover) => cover.over(w, read),
            None => read(w),
        };
        let c = self.path.at(t);
        [c[0] - s.x, c[1] - s.y, c[2] - s.z]
    }

    /// `F` at the state `m`, enclosed.
    fn at(&self, m: [f64; 3]) -> [Interval; 3] {
        match UvWindow::new(m[1], m[1], m[2], m[2]) {
            Some(w) => self.gap(exact(m[0]), w),
            None => poison(),
        }
    }

    /// `J = [C′ | −S_u | −S_v]` over `x`, by rows.
    fn jacobian(&self, x: Cell) -> [[Interval; 3]; 3] {
        let Some(w) = window(x.0[1], x.0[2]) else {
            return [poison(); 3];
        };
        let ct = self.path.tangent(x.interval(0));
        let part = |along_u: bool| match &self.cover {
            Some(cover) => cover.over(w, |w| {
                let own = cover.own.deriv_box(w, along_u);
                self.boxes.deriv_box(w, along_u).hull(own)
            }),
            None => self.boxes.deriv_box(w, along_u),
        };
        let (su, sv) = (part(true), part(false));
        let (su, sv) = ([su.x, su.y, su.z], [sv.x, sv.y, sv.z]);
        let zero = exact(0.0);
        core::array::from_fn(|r| [ct[r], zero - su[r], zero - sv[r]])
    }

    /// `F` over `x`: the componentwise enclosure met with the mean-value
    /// one. `None` where the two share no point.
    fn residual(
        &self,
        x: Cell,
        jac: &[[Interval; 3]; 3],
        fm: [Interval; 3],
    ) -> Option<[Interval; 3]> {
        let Some(w) = window(x.0[1], x.0[2]) else {
            return Some(poison());
        };
        let plain = self.gap(x.interval(0), w);
        let m = x.mid();
        let d: [Interval; 3] = core::array::from_fn(|k| x.interval(k) - exact(m[k]));
        let mv = core::array::from_fn(|r| (0..3).fold(fm[r], |acc, k| acc + jac[r][k] * d[k]));
        meet3(plain, mv)
    }

    /// The Krawczyk test over `x` (module docs): the image, where it
    /// lies strictly inside `x` and `det J(x)` excludes zero.
    fn krawczyk(&self, x: Cell) -> Option<Cell> {
        self.krawczyk_with(x, &self.jacobian(x), self.at(x.mid()))
    }

    /// [`Self::krawczyk`] with `jac` an enclosure of `J` over `x` and `fm`
    /// of `F` at its middle.
    fn krawczyk_with(&self, x: Cell, jac: &[[Interval; 3]; 3], fm: [Interval; 3]) -> Option<Cell> {
        let det = det3(*jac);
        if !det.ends().is_some_and(|det| det.mig() > 0.0) {
            return None;
        }
        let k = Cell(image(x.0, fm, jac)?);
        k.strictly_within(x).then_some(k)
    }

    /// The meeting in `x`, which the test proved there, narrowed: met with
    /// its image until the meet stops shrinking, and by its parts where that
    /// is slow, as on a box across a seam that the wall runs at two speeds
    /// beside.
    fn narrow(&self, x: Cell) -> Cell {
        match self.met_with_its_image(x) {
            Met::Still(x) => x,
            Met::Shrinking(x) => self.narrow_by_parts(x),
            Met::Missed => {
                debug_assert!(false, "{PROVED_AND_MISSED}");
                x
            }
        }
    }

    /// `x` met with its image until the meet stops shrinking or
    /// [`NARROWINGS`] are spent.
    fn met_with_its_image(&self, mut x: Cell) -> Met {
        for _ in 0..NARROWINGS {
            let Some(k) = image(x.0, self.at(x.mid()), &self.jacobian(x)) else {
                return Met::Still(x);
            };
            match Cell(k).meet(x) {
                Some(next) if next == x => return Met::Still(x),
                Some(next) => x = next,
                None => return Met::Missed,
            }
        }
        Met::Shrinking(x)
    }

    /// **The one solution in `x` narrowed by the parts that can hold it**:
    /// every part met with its image and halved, round after round, `x` the
    /// first. A part whose image misses it holds no solution and goes; what
    /// stays holds the one `x` was proved to have, and the box handed back is
    /// round all of it. Partials that spread over `x` close on each other in
    /// its parts, and across a seam the parts come to lie on one side of it or
    /// at it.
    ///
    /// It is done when one part is left that its image takes nothing more off,
    /// or when three halvings take nothing off the whole. Stopping sooner than
    /// it could leaves a wider box, which can refuse and answers nothing.
    fn narrow_by_parts(&self, x: Cell) -> Cell {
        let mut parts = vec![x];
        let mut held = x;
        let mut idle = 0;
        for _ in 0..HALVINGS {
            let mut still = true;
            parts.retain_mut(|p| match self.met_with_its_image(*p) {
                Met::Still(met) => {
                    *p = met;
                    true
                }
                Met::Shrinking(met) => {
                    *p = met;
                    still = false;
                    true
                }
                Met::Missed => false,
            });
            let Some(all) = parts.iter().copied().reduce(Cell::round) else {
                debug_assert!(false, "{PROVED_AND_MISSED}");
                return held;
            };
            idle = if all == held { idle + 1 } else { 0 };
            held = all;
            if (still && parts.len() == 1) || idle == 3 || parts.len() > PARTS {
                return held;
            }
            parts = parts
                .into_iter()
                .flat_map(|p| p.halves(self.widest(p).0))
                .collect();
        }
        held
    }

    /// The largest box round the meeting `root` inside `block` on which
    /// the test holds, if one does past `proved`, the box it was found
    /// in.
    fn grown(&self, root: Cell, proved: Cell, block: Cell, band: Band) -> Option<Cell> {
        let y = inverse3(midpoints(&self.jacobian(root)))?;
        let c = root.mid();
        for g in GROWTH {
            let mut grown = root;
            for k in 0..3 {
                let r = (0..3).map(|q| y[k][q].abs()).sum::<f64>() * g * band.escalate();
                grown.0[k] = (
                    (c[k] - r).min(root.0[k].0).max(block.0[k].0),
                    (c[k] + r).max(root.0[k].1).min(block.0[k].1),
                );
            }
            if !grown.within(proved) && self.krawczyk(grown).is_some() {
                return Some(grown);
            }
        }
        None
    }

    /// Whether `x` lies past an end of the span `(a, b)` and past the band
    /// of that end's point: its `t` side lies wholly above `b` or wholly
    /// below `a`, and the carrier over it is decided past the band from
    /// the carrier's point at that end.
    fn past_an_end(&self, x: Cell, (a, b): (f64, f64), band: Band, wanting: &mut Wanting) -> bool {
        let (lo, hi) = x.0[0];
        let end = if lo > b {
            b
        } else if hi < a {
            a
        } else {
            return false;
        };
        let (c, e) = (self.path.at(x.interval(0)), self.path.at(exact(end)));
        let gap = norm(core::array::from_fn(|k| c[k] - e[k]));
        let past = one_sided(
            SplineFaceRead::PastTheEnd,
            Margin::of(gap),
            band,
            "a proof: a box not shown past the end is refused, as one inside the span is",
        );
        wanting.note(&past);
        past.prunes(SizedPass::Positive).is_some()
    }

    /// The state of the span's end at the parameter `end`: `end` and the
    /// foot on `chart` of the carrier's point there, with an enclosure of
    /// `F` at that state. The point's enclosure only seeds the foot, so its
    /// middle is taken. `None` where the run's best iterate does not read
    /// as a foot at `band` ([`crate::stopped_foot::foot`]); what that
    /// reading left undecided then goes on `lacked` for every box, since an
    /// end with no foot has no box of its own to say it of.
    ///
    /// A far foot is taken whether or not it was read for the nearest:
    /// [`Self::sector_at`] gives a sector only where `F` at the state is
    /// certified within the band, and an end without one is walked as the
    /// rest of the span is.
    fn end_state(
        &self,
        end: f64,
        chart: &NurbsSurface<T>,
        band: Band,
        lacked: &mut Vec<(Cell, Wanting)>,
    ) -> Option<End> {
        let c = self.path.at(exact(end));
        let [x, y, z] = midpoint(&c);
        // The run is read at its brackets' middles, as the point is: a
        // seed is structure.
        let run = chart.project_at(Point3::new(x, y, z));
        let mid = |v: T| v.middle().unwrap_or(f64::NAN);
        let middle = |a: geom::Along<T>| match a {
            geom::Along::Free(r) => geom::Along::Free(mid(r)),
            geom::Along::Edge(r) => geom::Along::Edge(mid(r)),
        };
        let run = geom::SurfaceProjectionRun {
            stop: run.stop,
            iterations: run.iterations,
            nearest: run.nearest,
            best: run.best.map(|b| geom::SurfaceProjection {
                u: b.u,
                v: b.v,
                foot: b.foot.map(mid),
                distance: mid(b.distance),
                along: b.along.map(middle),
            }),
        };
        let (foot, wanting) = Wanting::reading(
            "an end with no foot shown holds no box, and the walk reads every box itself",
            || crate::stopped_foot::foot(run, band, SplineFaceRead::EndFoot).ok(),
        );
        let Some(foot) = foot else {
            let every = Cell([(f64::NEG_INFINITY, f64::INFINITY); 3]);
            lack(lacked, every, |held| *held = wanting);
            return None;
        };
        let (u, v) = (foot.iterate().u, foot.iterate().v);
        let at = [end, u, v];
        Some(End {
            at: Cell(at.map(|c| (c, c))),
            f: self.at(at),
        })
    }

    /// **Whether `x` is an end's box** (module docs): it holds the state
    /// of an end, and every solution in it lies within the band of that
    /// end ([`crate::krawczyk::solution_reach`], `jac` an enclosure of `J`
    /// over `x`).
    fn holds_an_end(
        &self,
        x: Cell,
        jac: &[[Interval; 3]; 3],
        ends: &[End],
        band: Band,
        wanting: &mut Wanting,
    ) -> bool {
        ends.iter().any(|e| {
            e.at.within(x)
                && solution_reach(e.f, jac, self.speeds).is_some_and(|r| {
                    let at = one_sided(
                        SplineFaceRead::AtTheEnd,
                        Margin::of(Interval::from_bounds(0.0, r)),
                        band,
                        ENDS,
                    );
                    wanting.note(&at);
                    at.prunes(SizedPass::Zero).is_some()
                })
        })
    }

    /// **The sector at an end** (module docs): the box of the state
    /// `[t, t + τ]` (into the span, `into` its sign) by a window of the
    /// chart on the inner side of a domain edge, the nearest the end's
    /// foot first and the others after it in turn, if every solution in it
    /// is certified within the band of the end, tried at each of
    /// [`SECTOR_REACHES`] of `rho`, largest first.
    /// `domain` is the span by the chart's domain.
    ///
    /// The base is the end's parameter and its foot moved onto that edge,
    /// `g = F` there. Over the box, `F − g = c·Δt − r·Δr − q·Δq` by the
    /// mean value theorem along the segment from the base (the chart is
    /// continuous across a crease, so its partials' hull over the window
    /// holds every one-sided value the segment meets): `c` the span's
    /// departure `±C′`, `r` the partial along the edge (the rim's
    /// tangent), `q` the partial across it, signed inward, `Δt, Δq ≥ 0`.
    /// With `z` along `r` and `w` the face's inward departure, `q` less
    /// its part along `z`: the `z` row bounds `|Δr|`, and where the span
    /// leaves against `w` (`w·c ≤ −α`) while the face enters along it
    /// (`w·q ≥ β`), the `w` row bounds `Δt` and `Δq` by `g` alone. A
    /// departure into the face's side, or one along the rim, certifies
    /// nothing, and neither does an end whose foot on the edge lies past
    /// the band of it.
    ///
    /// Each box tried and left undecided goes on `lacked`: a floor inside
    /// one is refused for want of it.
    fn sector(
        &self,
        end: &End,
        into: f64,
        domain: Cell,
        rho: f64,
        band: Band,
        lacked: &mut Vec<(Cell, Wanting)>,
    ) -> Option<Cell> {
        let foot = end.at.0;
        // The domain edges by their distance from the foot, in metres,
        // nearest first: each its coordinate (1 for `u`, 2 for `v`), its
        // value, and the inward sign. Each is tried in turn and the first
        // that certifies a sector is the end's: a foot at a corner of the
        // chart stands on two edges, and which reads nearer by a float
        // is the projection's rounding, not the geometry's. A sector is
        // certified whichever edge it is read on, so trying more edges
        // admits nothing uncertified.
        let mut edges: Vec<(f64, usize, f64, f64)> = [(1, 0), (1, 1), (2, 0), (2, 1)]
            .into_iter()
            .map(|(k, side)| {
                let e = if side == 0 {
                    domain.0[k].0
                } else {
                    domain.0[k].1
                };
                let gap = (foot[k].0 - e).abs() * self.speeds[k];
                (gap, k, e, if side == 0 { 1.0 } else { -1.0 })
            })
            .collect();
        edges.sort_by(|p, q| p.0.total_cmp(&q.0));
        #[cfg(test)]
        if crate::pcurve_cache::mutants::sector_nearest_edge_only() {
            edges.truncate(1);
        }
        edges.into_iter().find_map(|(_, k, edge, inward)| {
            self.sector_at(end, into, domain, rho, band, (k, edge, inward), lacked)
        })
    }

    /// [`Self::sector`] read on the domain edge `(k, edge, inward)`.
    // `!(a > 0)` is deliberate: a NaN bound certifies nothing.
    #[allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_arguments)]
    fn sector_at(
        &self,
        end: &End,
        into: f64,
        domain: Cell,
        rho: f64,
        band: Band,
        (k, edge, inward): (usize, f64, f64),
        lacked: &mut Vec<(Cell, Wanting)>,
    ) -> Option<Cell> {
        let foot = end.at.0;
        let t0 = foot[0].0;
        let j = 3 - k;
        let mut base = [t0, foot[1].0, foot[2].0];
        base[k] = edge;
        let g = self.at(base);
        // An end off its rim reads no sector: `|g|` past the band, or
        // not certified.
        if !(certified_lo(norm(g)) <= band.escalate()) {
            return None;
        }
        let pt = |v: Vec3<f64>| [exact(v.x), exact(v.y), exact(v.z)];
        let v3 = |v: [f64; 3]| Vec3::new(v[0], v[1], v[2]);
        let unit = |v: Vec3<f64>| v.checked_direction().ok().map(|(d, _)| d);
        // On a span a few bands long a share of it is less than the end's own
        // ball, so the largest is no less than that.
        let [widest, narrower @ ..] = SECTOR_REACHES.map(|share| rho * share);
        let widest = max_bound(widest, BALL * band.escalate());
        for r in core::iter::once(widest).chain(narrower) {
            let dt = (r / self.speeds[0]).min(domain.0[0].1 - domain.0[0].0);
            let t = if into > 0.0 {
                (t0, t0 + dt)
            } else {
                (t0 - dt, t0)
            };
            let mut x = Cell([t, (0.0, 0.0), (0.0, 0.0)]);
            let along = r / self.speeds[j];
            x.0[j] = (
                (base[j] - along).max(domain.0[j].0),
                (base[j] + along).min(domain.0[j].1),
            );
            let across = r / self.speeds[k];
            x.0[k] = if inward > 0.0 {
                (edge, (edge + across).min(domain.0[k].1))
            } else {
                ((edge - across).max(domain.0[k].0), edge)
            };
            let Some(w) = window(x.0[1], x.0[2]) else {
                continue;
            };
            let part = |along_u: bool| {
                let b = self.boxes.deriv_box(w, along_u);
                [b.x, b.y, b.z]
            };
            let c = self.path.tangent(x.interval(0)).map(|v| exact(into) * v);
            let rr = part(j == 1);
            let q = part(k == 1).map(|v| exact(inward) * v);
            let Some(z) = unit(v3(midpoint(&rr))) else {
                continue;
            };
            let qm = v3(midpoint(&q));
            let Some(wd) = unit(qm - z * qm.dot(z)) else {
                continue;
            };
            let (z, wd) = (pt(z), pt(wd));
            let (wc, wq, wr) = (dot(&wd, &c), dot(&wd, &q), dot(&wd, &rr));
            let (zc, zq, zr) = (dot(&z, &c), dot(&z, &q), dot(&z, &rr));
            let (wg, zg) = (dot(&wd, &g), dot(&z, &g));
            if ![wc, wq, wr, zc, zq, zr, wg, zg]
                .iter()
                .all(|v| v.is_certified())
            {
                continue;
            }
            // `α`, `β`, `μ`: how far the span leaves, the face enters and
            // the rim runs, each from below; `γ`: the face's lean along
            // `w` as it runs along the rim, from above.
            let (alpha, beta, mu, gamma) = (
                exact(-certified_hi(wc)),
                exact(certified_lo(wq)),
                exact(certified_lo(zr)),
                exact(mag(wr)),
            );
            if !(certified_lo(mu) > 0.0) {
                continue;
            }
            let lean = gamma / mu;
            let alpha = alpha - lean * exact(mag(zc));
            let beta = beta - lean * exact(mag(zq));
            if !(certified_lo(alpha) > 0.0 && certified_lo(beta) > 0.0) {
                continue;
            }
            let reach_g = exact(mag(wg)) + lean * exact(mag(zg));
            let t_far = reach_g / exact(certified_lo(alpha));
            let q_far = reach_g / exact(certified_lo(beta));
            let r_far = (exact(mag(zg))
                + exact(mag(zc)) * exact(certified_hi(t_far))
                + exact(mag(zq)) * exact(certified_hi(q_far)))
                / exact(certified_lo(mu));
            let metres = [
                exact(certified_hi(norm(c))) * exact(certified_hi(t_far)),
                exact(certified_hi(norm(rr))) * exact(certified_hi(r_far)),
                exact(certified_hi(norm(q))) * exact(certified_hi(q_far)),
            ];
            let far = metres
                .iter()
                .fold(0.0, |a, &m| max_bound(a, certified_hi(m)));
            if far.is_nan() {
                continue;
            }
            let at = one_sided(
                SplineFaceRead::AtTheEnd,
                Margin::of(Interval::from_bounds(0.0, far)),
                band,
                ENDS,
            );
            if at.prunes(SizedPass::Zero).is_some() {
                return Some(x);
            }
            lack(lacked, x, |wanting| wanting.note(&at));
        }
        None
    }

    /// **The sector at an end on a row that is one point** (module docs):
    /// the box `[t, t + τ]` by a window inside a domain edge, over the
    /// *whole* of the row along that edge, where the whole row stands within
    /// the band of the end at `t0` (a loft's wall at a pinned corner). `None`
    /// where no edge is such a row or none certifies.
    ///
    /// The rim has no direction there, so [`Self::sector_at`]'s `μ` is zero,
    /// and it needs none: every point of the row is one place, so the base
    /// of the mean value theorem is taken at the solution's own parameter
    /// along the row, and `F − g = c·Δt − q·Δq`, `g` the enclosure of `F`
    /// over the row. Where the span leaves against a direction `w`
    /// (`w·c ≤ −α`) along which the face enters over the whole row
    /// (`w·q ≥ β`), `g` alone bounds `Δt` and `Δq`. It asks for no foot,
    /// which the chart does not single out on such a row.
    // `!(a <= b)` is deliberate: a NaN bound certifies nothing.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn sector_on_a_point(
        &self,
        t0: f64,
        into: f64,
        domain: Cell,
        rho: f64,
        band: Band,
        lacked: &mut Vec<(Cell, Wanting)>,
    ) -> Option<Cell> {
        let c0 = self.path.at(exact(t0));
        for (k, low) in [(1, true), (1, false), (2, true), (2, false)] {
            let j = 3 - k;
            let edge = if low { domain.0[k].0 } else { domain.0[k].1 };
            let mut x = Cell([(t0, t0), (0.0, 0.0), (0.0, 0.0)]);
            x.0[j] = domain.0[j];
            x.0[k] = (edge, edge);
            let Some(row) = window(x.0[1], x.0[2]) else {
                continue;
            };
            let row = self.boxes.rect_box(row);
            let g = [c0[0] - row.x, c0[1] - row.y, c0[2] - row.z];
            // A row that is not one point of the end's reads no sector here.
            if !(certified_hi(norm(g)) <= band.escalate()) {
                continue;
            }
            for reach in SECTOR_REACHES {
                let r = rho * reach;
                let dt = (r / self.speeds[0]).min(domain.0[0].1 - domain.0[0].0);
                x.0[0] = if into > 0.0 {
                    (t0, t0 + dt)
                } else {
                    (t0 - dt, t0)
                };
                let across = r / self.speeds[k];
                x.0[k] = if low {
                    (edge, (edge + across).min(domain.0[k].1))
                } else {
                    ((edge - across).max(domain.0[k].0), edge)
                };
                let Some(w) = window(x.0[1], x.0[2]) else {
                    continue;
                };
                let c = self.path.tangent(x.interval(0)).map(|v| exact(into) * v);
                let q = self.boxes.deriv_box(w, k == 1);
                let inward = exact(if low { 1.0 } else { -1.0 });
                let q = [q.x, q.y, q.z].map(|v| inward * v);
                let [mx, my, mz] = midpoint(&q);
                let Ok((wd, _)) = Vec3::new(mx, my, mz).checked_direction() else {
                    continue;
                };
                let wd = [exact(wd.x), exact(wd.y), exact(wd.z)];
                let (wc, wq, wg) = (dot(&wd, &c), dot(&wd, &q), dot(&wd, &g));
                if ![wc, wq, wg].iter().all(|v| v.is_certified()) {
                    continue;
                }
                let (alpha, beta) = (-certified_hi(wc), certified_lo(wq));
                if !(alpha > 0.0 && beta > 0.0) {
                    continue;
                }
                let g_reach = exact(mag(wg));
                let far = max_bound(
                    certified_hi(exact(certified_hi(norm(c))) * (g_reach / exact(alpha))),
                    certified_hi(exact(certified_hi(norm(q))) * (g_reach / exact(beta))),
                );
                if far.is_nan() {
                    continue;
                }
                let at = one_sided(
                    SplineFaceRead::AtTheEnd,
                    Margin::of(Interval::from_bounds(0.0, far)),
                    band,
                    "with no sector shown, the walk reads past the end instead",
                );
                if at.prunes(SizedPass::Zero).is_some() {
                    return Some(x);
                }
                lack(lacked, x, |wanting| wanting.note(&at));
            }
        }
        None
    }

    /// The coordinate whose side of `x` is the longest in metres, and
    /// that length.
    fn widest(&self, x: Cell) -> (usize, f64) {
        (0..3)
            .map(|k| (k, (x.0[k].1 - x.0[k].0) * self.speeds[k]))
            .fold((0, f64::NEG_INFINITY), |a, b| if b.1 > a.1 { b } else { a })
    }
}

/// Why a box not shown to be an end's is read as any box is.
const ENDS: &str = "a proof: a member's solutions there are the end's, and one isolated instead is \
                    placed against that end by a decision that holds them";

/// Adds what `note` notes to `lacked` as the box `x`'s, where it notes
/// anything.
fn lack(lacked: &mut Vec<(Cell, Wanting)>, x: Cell, note: impl FnOnce(&mut Wanting)) {
    let mut wanting = Wanting::default();
    note(&mut wanting);
    if wanting.undecided().is_some() {
        lacked.push((x, wanting));
    }
}

/// An end of the span as the walk reads it: its state, and an enclosure
/// of `F` there.
struct End {
    at: Cell,
    f: [Interval; 3],
}

/// A meeting the walk isolated: its narrowed box, and every box the
/// test proved it the one solution of.
struct Found {
    root: Cell,
    isolating: Vec<Cell>,
}

impl Found {
    fn holds(&self, x: Cell, turns: Turns) -> bool {
        self.isolating.iter().any(|b| turns.covers(*b, x))
    }
}

/// **The meetings the walk isolated** ([`isolate`]), read in
/// certification arithmetic and not yet placed against the span's ends
/// or one another ([`settle`]).
#[derive(Clone, Debug)]
pub struct Isolated {
    /// The span, its ends' enclosures' outer ends.
    span: (f64, f64),
    /// An upper bound on the carrier's speed wherever the walk read it.
    speed: f64,
    /// Each meeting's narrowed box, `(t, u, v)`, ascending in `t`, and
    /// past the domain where it was proved across a seam.
    roots: Vec<[(f64, f64); 3]>,
    turns: Turns,
}

/// [`isolate_on`] over the whole chart: no box is off it.
///
/// # Errors
///
/// [`isolate_on`]'s.
pub fn isolate<T: CertifiedBounds>(
    carrier: &SpanCarrier<'_, T>,
    params: (T, T),
    chart: &NurbsSurface<T>,
    closed: ClosedIn,
    band: Band,
) -> Result<Isolated, SplineFaceRefusal> {
    isolate_on(carrier, params, chart, closed, band, None)
}

/// **The walk** (module docs): every meeting of `carrier` over `params`
/// with `chart`, each isolated by the Krawczyk test and read clear of the
/// span's and the chart's creases, every decision taken on an enclosure.
/// A NURBS carrier is read off its ruled sheet ([`SpanCarrier`]), and the
/// chart across its seams in the channels it is `closed` in.
/// [`settle`] places them; the curve × face table's lane composes the
/// three ([`crate::NurbsLane::chart_meetings`]).
///
/// With `off`, every meeting of the face it reads: one off the face may be
/// listed or left out, so its caller places each on the face and reads
/// nothing from their number.
///
/// # Errors
///
/// [`SplineFaceRefusal`], as its variants say.
pub fn isolate_on<T: CertifiedBounds>(
    carrier: &SpanCarrier<'_, T>,
    params: (T, T),
    chart: &NurbsSurface<T>,
    closed: ClosedIn,
    band: Band,
    off: Option<OffTheFace<'_>>,
) -> Result<Isolated, SplineFaceRefusal> {
    isolate_asking(
        carrier,
        params,
        chart,
        closed,
        band,
        off.map(|off| (off, ASK_PAST)),
    )
}

/// [`isolate_on`], asking past the count beside `off` ([`ASK_PAST`]).
// `!(a < b)` is deliberate: a NaN end refuses.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn isolate_asking<T: CertifiedBounds>(
    carrier: &SpanCarrier<'_, T>,
    params: (T, T),
    chart: &NurbsSurface<T>,
    closed: ClosedIn,
    band: Band,
    off: Option<(OffTheFace<'_>, usize)>,
) -> Result<Isolated, SplineFaceRefusal> {
    let unread = SplineFaceRefusal::Unread;
    let path = Path::of(carrier).ok_or(unread(
        "the carrier is not a line, a circle, an ellipse or a NURBS, or a scalar of it does not certify",
    ))?;
    let (start, end) = (
        Interval::from_certified(params.0),
        Interval::from_certified(params.1),
    );
    let Some((start, end)) = start.ends().zip(end.ends()) else {
        return Err(unread("an end of the span does not certify"));
    };
    let (a, b) = (start.lo(), end.hi());
    if !(a < b) {
        return Err(unread("the span's ends do not certify forward"));
    }
    // The carrier's own cuts along `t`: its domain's ends and its creases.
    let ts = match &carrier.sheet {
        Some(s) => cuts(s, true)?,
        None => vec![f64::NEG_INFINITY, f64::INFINITY],
    };
    let carried = (ts[0], ts[ts.len() - 1]);
    if !(carried.0 <= a && b <= carried.1) {
        return Err(unread("the span leaves its carrier's domain"));
    }
    let (fast, least) = path.speeds(carried);
    // The span's pace: a lower bound on its mean speed over `[a, b]`, the
    // larger of the carrier's least speed (a NURBS meter is signed, and
    // may read nothing on a bent piece) and its chord over its parameter
    // length. It sizes only the reach and the floor below.
    let (ca, cb) = (path.at(exact(a)), path.at(exact(b)));
    let chord = norm(core::array::from_fn(|k| cb[k] - ca[k]));
    let mean = chord.ends().map_or(0.0, |chord| {
        certified_lo(exact(chord.lo()) / (exact(b) - exact(a)))
    });
    let pace = least.max(mean);
    if !(fast.is_finite() && pace > 0.0) {
        return Err(unread("the carrier's speed does not certify"));
    }
    let boxes = NurbsBoxes::new(chart);
    let (us, vs) = (cuts(chart, true)?, cuts(chart, false)?);
    let (du, dv) = ((us[0], us[us.len() - 1]), (vs[0], vs[vs.len() - 1]));
    let domain = UvWindow::new(du.0, du.1, dv.0, dv.1).ok_or(unread("the chart has no domain"))?;
    let speeds = [
        fast,
        boxes.speed_sup(domain, true),
        boxes.speed_sup(domain, false),
    ];
    if !speeds.iter().all(|s| s.is_finite() && *s > 0.0) {
        return Err(unread("the chart's speeds do not certify"));
    }
    let pair = Pair {
        path,
        boxes,
        cover: None,
        speeds,
    };
    // The same pair across the seams of a closed wall.
    let turns = Turns([closed.0[0].then_some(du), closed.0[1].then_some(dv)]);
    let wall = closed.closed(chart)?;
    let across = match &wall {
        Some(wall) => {
            let boxes = NurbsBoxes::new(wall);
            let speed = |k: usize| max_bound(speeds[k], boxes.speed_sup(domain, k == 1));
            Some(Pair {
                path: Path::of(carrier).ok_or(unread("the carrier does not certify"))?,
                speeds: [fast, speed(1), speed(2)],
                boxes,
                cover: Some(Cover {
                    turns,
                    domain: [du, dv],
                    own: NurbsBoxes::new(chart),
                }),
            })
        }
        None => None,
    };
    // The shortest side a box is cut to, in metres: `tangency_floor`'s
    // form over the shorter of the span (its length bounded below by its
    // pace) and the chart. That length is no
    // parting radius, and the floor bounds no decision: a box at it that
    // no meeting holds refuses, so no answer but a refusal rests on it.
    let reach_of = |(lo, hi): (f64, f64), speed: f64| (hi - lo) * speed;
    let rho = reach_of((a, b), pace).min(reach_of(du, speeds[1]) + reach_of(dv, speeds[2]));
    let floor = (rho * band.escalate()).sqrt() / 8.0;
    // The span's ends, each at its foot on the chart (module docs), and
    // the sector at each: where it holds, the end's solutions are
    // accounted for on the span's side and the walk does not read past it.
    // The boxes that would have accounted for an end's solutions and were
    // not shown to, each beside its undecided reading.
    let mut lacked: Vec<(Cell, Wanting)> = Vec::new();
    let feet = [a, b].map(|end| pair.end_state(end, chart, band, &mut lacked));
    let whole = Cell([(a, b), du, dv]);
    let sectors = [(0, 1.0), (1, -1.0)].map(|(i, into)| {
        feet[i]
            .as_ref()
            .and_then(|end| pair.sector(end, into, whole, rho, band, &mut lacked))
            .or_else(|| pair.sector_on_a_point([a, b][i], into, whole, rho, band, &mut lacked))
    });
    // Past each other end of the span that does not stand off the chart
    // ([`END_REACH`]), as far as the carrier runs smoothly: to its
    // domain's end or its nearest crease beyond the end, whichever comes
    // first. A crease at an end is then a side of the walk, not a line
    // through it, so the end's meeting is the end's.
    let reach = END_REACH * band.escalate() / pace;
    let before = ts
        .iter()
        .copied()
        .filter(|&k| k <= a)
        .fold(carried.0, f64::max);
    let after = ts
        .iter()
        .copied()
        .filter(|&k| k >= b)
        .fold(carried.1, f64::min);
    let stops_at = |i: usize| {
        let off = |end: &End| certified_lo(norm(end.f)) > band.escalate();
        sectors[i].is_some() || feet[i].as_ref().is_some_and(off)
    };
    let t = (
        if stops_at(0) {
            a
        } else {
            (a - reach).max(before)
        },
        if stops_at(1) {
            b
        } else {
            (b + reach).min(after)
        },
    );
    let mut tcuts = vec![t.0];
    tcuts.extend(ts[1..ts.len() - 1].iter().filter(|&&k| t.0 < k && k < t.1));
    tcuts.push(t.1);
    let mut blocks: Vec<Cell> = Vec::new();
    for t in tcuts.windows(2) {
        for u in us.windows(2) {
            for v in vs.windows(2) {
                blocks.push(Cell([(t[0], t[1]), (u[0], u[1]), (v[0], v[1])]));
            }
        }
    }
    let cut_lines = Cuts {
        lines: [
            &tcuts[1..tcuts.len() - 1],
            &us[1..us.len() - 1],
            &vs[1..vs.len() - 1],
        ],
    };
    let end_states: Vec<End> = feet.into_iter().flatten().collect();
    // Each end's state and its copies a period away, on the wall as it is
    // read across its seams.
    let across = across.map(|across| {
        let mut ends = Vec::new();
        for end in &end_states {
            let [t, u, v] = end.at.0;
            for u in turns.copies(0, u) {
                for v in turns.copies(1, v) {
                    let at = Cell([t, u, v]).mid();
                    ends.push(End {
                        at: Cell(at.map(|c| (c, c))),
                        f: across.at(at),
                    });
                }
            }
        }
        (across, ends)
    });
    let mut ends: Vec<Cell> = sectors.into_iter().flatten().collect();
    let mut found: Vec<Found> = Vec::new();
    let pieces = blocks.iter().map(|&x| (x, x));
    // Every block is a root read once, so the budget walls the
    // refinement past them: the span's knot spans times the chart's
    // cells, thousands on a carrier fitted at a fine band.
    let cap = Allowed::fixed(Cap::new(
        &SPAN_CHART_BOXES,
        Budget::past(blocks.len()).left(),
    ));
    let mut budget = Budget::new(cap.limit());
    let mut opened = 0_usize;
    let walked = bisect_within(pieces, &mut budget, |(x, block): (Cell, Cell)| {
        opened += 1;
        if held(&found, &ends, x, turns) {
            return Step::Settled;
        }
        let jac = pair.jacobian(x);
        let fm = pair.at(x.mid());
        let Some(f) = pair.residual(x, &jac, fm) else {
            return Step::Stop(SplineFaceRefusal::Fault(
                "two enclosures of the residual over a box are disjoint",
            ));
        };
        // How far off zero `F` is over the box: by its axes, and along the
        // one direction its linear part stands off in ([`apart`]).
        let mut gap = norm(f);
        let mut bends = None;
        if gap.ends().is_none_or(|g| g.lo() <= band.escalate())
            && let Some(along) = apart::along(x, &jac, fm, band.escalate())
        {
            bends = along.cut;
            if let Some(g) = gap.ends().filter(|g| along.off > g.lo()) {
                gap = Interval::from_bounds(along.off, max_bound(g.hi(), along.off));
            }
        }
        let clear = one_sided(
            SplineFaceRead::PastTheBand,
            Margin::of(gap),
            band,
            "a proof: a member's box past the band has every part past it, and holds no solution",
        );
        if clear.prunes(SizedPass::Positive).is_some() {
            return Step::Settled;
        }
        // A box touching an interior crease carries no proof, so it is cut on to the
        // escalation length, where its carrier is decided past the band of
        // the crease or refuses.
        let creased = cut_lines.touch(x, block);
        let (k, length) = pair.widest(x);
        let at_floor = !(length > if creased { band.escalate() } else { floor });
        // Read on `x`, then on `x` grown inside its block, so a meeting
        // beside `x` is isolated before its neighbours are walked to the
        // floor.
        let reaches: &[f64] = if at_floor {
            &FLOOR_REACHES
        } else {
            &FLOOR_REACHES[..1]
        };
        // No box touching an interior crease carries a proof (the crease
        // rule): the block a box is grown in stops an `f64` short of each. A
        // seam is no such line, and a box across it holds both sides'
        // partials ([`Cover`]).
        let inner = cut_lines.inside(block);
        let evened = at_floor.then(|| x.evened(length, pair.speeds, inner));
        let evened = evened.filter(|&even| even != x);
        let grown = (core::iter::once(x).chain(evened)).flat_map(|from| {
            reaches.iter().filter_map(move |&by| {
                let g = from.grown(by, inner);
                g.within(inner).then_some(g)
            })
        });
        // And then across a closed wall's seam, where the growth meets one.
        let seam_block = turns.past_the_seams(inner, [&us, &vs]);
        let seam_reaches: &[f64] = if at_floor {
            &SEAM_REACHES
        } else {
            &SEAM_REACHES[..1]
        };
        let straddling = across.iter().flat_map(|(across, ends)| {
            seam_reaches.iter().filter_map(move |&by| {
                let g = x.grown(by, seam_block);
                (!g.within(inner) && g.within(seam_block)).then_some((g, across, ends, seam_block))
            })
        });
        let mut proof = None;
        let inside = (!creased).then_some(x).into_iter().chain(grown);
        let inside = inside.map(|g| (g, &pair, &end_states, inner));
        for (g, pair, end_states, within) in inside.chain(straddling) {
            let (jg, fg) = if g == x {
                (jac, fm)
            } else {
                (pair.jacobian(g), pair.at(g.mid()))
            };
            // Each reading on `g` stands alone: an end's box accounts for
            // the solutions in `g` whatever the proof below finds there, and
            // a proved solution inside it is the end's (below).
            let mut held_by = false;
            lack(&mut lacked, g, |wanting| {
                held_by = pair.holds_an_end(g, &jg, end_states, band, wanting);
            });
            if held_by {
                ends.push(g);
                if held(&found, &ends, x, turns) {
                    return Step::Settled;
                }
            }
            proof = pair.krawczyk_with(g, &jg, fg).map(|k| (g, k, pair, within));
            if proof.is_some() {
                break;
            }
        }
        // A box the test proves holds one solution; one whose narrowed box
        // lies in a box already proved is that meeting's, the solution
        // there being the only one.
        if let Some((proved, k, by, within)) = proof {
            let root = by.narrow(k);
            let same = |f: &&mut Found| f.holds(root, turns);
            match found.iter_mut().find(same) {
                Some(f) => f.isolating.push(proved),
                // The one solution in an end's box is the end's.
                None if an_ends(&ends, root, turns) => ends.push(proved),
                None => {
                    let mut isolating = vec![proved];
                    isolating.extend(by.grown(root, proved, within, band));
                    // Proved beside a seam from one side, it is grown across
                    // it too, so that it holds what the other side proves of
                    // it where the rows overlap.
                    if let Some((across, _)) = across.as_ref().filter(|_| within != seam_block) {
                        isolating.extend(across.grown(root, proved, seam_block, band));
                    }
                    found.push(Found { root, isolating });
                }
            }
            if held(&found, &ends, x, turns) {
                return Step::Settled;
            }
        }
        // What the box was not shown: the walk rests on it where it cuts
        // the box and then runs out, or refuses at it.
        let mut wanting = Wanting::default();
        wanting.note(&clear);
        for (_, want) in lacked.iter().filter(|(by, _)| turns.covers(*by, x)) {
            wanting = wanting.then(*want);
        }
        // A box wholly off the face holds none of its meetings.
        if off.is_some_and(|(off, past)| {
            (at_floor || opened > blocks.len().saturating_add(past)) && off([x.0[1], x.0[2]])
        }) {
            return Step::Settled;
        }
        if !at_floor {
            // Where the box's bend holds the reading along its way back, on
            // the side that bends it most, and past the floor where that
            // side is the short one: a box a gap thin beside the chart is
            // clear long before all its sides are at the floor. A side no
            // longer than the band's zero is no different from a point.
            let k = bends
                .filter(|&k| (x.0[k].1 - x.0[k].0) * pair.speeds[k] > band.zero())
                .unwrap_or(k);
            let [lo, hi] = x.halves(k);
            return Step::HalveWanting([(lo, block), (hi, block)], wanting);
        }
        // Past an end, and past the band of it, at the floor: no meeting
        // past an end is reported, so this box holds none of the span's
        // answers, and its floor is no refusal of the span's.
        if pair.past_an_end(x, (a, b), band, &mut wanting) {
            return Step::Settled;
        }
        // Within the band at the floor, and no meeting holds it: a pass
        // within the band, a tangency, a meeting on the chart's edge, or
        // one on a crease.
        // Labelled by the reach the test was read over: a crease within
        // it is where the refusal stands. The refusal rests on the box not
        // being shown clear, nor an end's, nor past one: what was undecided
        // of those goes on the record, and a clear test that was decided.
        if clear.undecided().is_none() {
            let _ = clear.rests();
        }
        let _ = wanting.rests();
        let near_crease = cut_lines.touch(x.grown(FLOOR_REACHES[1], block), block);
        Step::Stop(
            if near_crease {
                Unsettled::Crease
            } else {
                Unsettled::Floor
            }
            .into(),
        )
    });
    match walked {
        // The walk left what it cut for want of as it ran out.
        Err(geom_core::bisect::Exhausted) => {
            return Err(Unsettled::Spent(cap.ran_out(cap.limit())).into());
        }
        Ok(Some(refusal)) => return Err(refusal),
        Ok(None) => {}
    }
    found.sort_by(|p, q| p.root.0[0].0.total_cmp(&q.root.0[0].0));
    Ok(Isolated {
        span: (a, b),
        speed: pair.speeds[0],
        roots: found.iter().map(|f| f.root.0).collect(),
        turns,
    })
}

/// The chart's parameters along `u` (`along_u`) or `v` at which the walk
/// is cut: its domain's ends and its creases strictly inside, each as its
/// enclosure's lower end.
fn cuts<T: CertifiedBounds>(
    chart: &NurbsSurface<T>,
    along_u: bool,
) -> Result<Vec<f64>, SplineFaceRefusal> {
    let knots = if along_u {
        chart.knot_values_u()
    } else {
        chart.knot_values_v()
    };
    let (lo, hi) = knots.domain();
    let (lo, hi) = (Interval::from_certified(lo), Interval::from_certified(hi));
    let creases: Vec<Interval> = knots
        .crease_values()
        .into_iter()
        .map(Interval::from_certified)
        .collect();
    let creases: Option<Vec<_>> = creases.iter().map(|k| k.ends()).collect();
    let (Some(lo), Some(hi), Some(creases)) = (lo.ends(), hi.ends(), creases) else {
        return Err(SplineFaceRefusal::Unread(
            "a knot of the chart does not certify",
        ));
    };
    let (lo, hi) = (lo.lo(), hi.hi());
    let mut out = vec![lo];
    out.extend(creases.iter().map(|k| k.lo()).filter(|&k| lo < k && k < hi));
    out.push(hi);
    Ok(out)
}

/// The interior crease parameters of the state along each coordinate:
/// the carrier's along `t`, the chart's along `u` and `v`.
#[derive(Clone, Copy)]
struct Cuts<'a> {
    lines: [&'a [f64]; 3],
}

impl Cuts<'_> {
    /// `block` with each side on a crease moved one `f64` step inward: the
    /// largest box inside it that touches no crease, which a proof's box
    /// is grown within.
    fn inside(self, block: Cell) -> Cell {
        let mut out = block;
        for (k, lines) in self.lines.iter().enumerate() {
            let (lo, hi) = block.0[k];
            if lines.contains(&lo) {
                out.0[k].0 = lo.next_up();
            }
            if lines.contains(&hi) {
                out.0[k].1 = hi.next_down();
            }
        }
        out
    }

    /// **The crease rule** (module docs): whether `x` touches a crease
    /// among its block's sides, on the carrier or on the chart. Such a box
    /// carries no proof, and at the floor it refuses [`Unsettled::Crease`].
    fn touch(self, x: Cell, block: Cell) -> bool {
        self.lines.iter().enumerate().any(|(k, lines)| {
            [block.0[k].0, block.0[k].1]
                .into_iter()
                .any(|c| lines.contains(&c) && x.0[k].0 <= c && c <= x.0[k].1)
        })
    }
}

/// Whether a meeting or an end accounts for `x`.
fn held(found: &[Found], ends: &[Cell], x: Cell, turns: Turns) -> bool {
    found.iter().any(|f| f.holds(x, turns)) || an_ends(ends, x, turns)
}

/// Whether an end's box holds `x`.
fn an_ends(ends: &[Cell], x: Cell, turns: Turns) -> bool {
    ends.iter().any(|e| turns.covers(*e, x))
}

/// A box proved to hold a solution whose image misses it: every solution in
/// a box is in its image, so one of the two readings is wrong.
const PROVED_AND_MISSED: &str = "spline face: no part of a proved box holds its solution";

/// A meeting's box that does not hold its own middle: the walk's fault.
const BOX_MISSES_ITS_MIDDLE: &str = "spline face: a meeting's box does not hold its middle";

/// **The enclosure a meeting's stored parameter is admitted inside**
/// (`geom_core::solved::Encloses`): the carrier's parameters of the box
/// [`isolate`] proved holds the meeting as the one solution, and an upper
/// bound on the carrier's speed wherever the walk read it. The walk's own
/// result: only [`Isolated::meeting_box`] makes one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MeetingBox {
    within: (f64, f64),
    speed: f64,
}

impl Isolated {
    /// The enclosure of the meeting whose box is `root`, one of
    /// [`Isolated::roots`].
    fn meeting_box(&self, root: Cell) -> MeetingBox {
        MeetingBox {
            within: root.0[0],
            speed: self.speed,
        }
    }
}

impl geom_core::solved::Encloses for MeetingBox {
    fn over(&self) -> (f64, f64) {
        self.within
    }

    /// The span's length over the box: its speed times its width, rounded
    /// outward.
    fn length(&self) -> Option<f64> {
        Some(certified_hi(
            exact(self.speed) * (exact(self.within.1) - exact(self.within.0)),
        ))
    }
}

impl MeetingBox {
    /// A box a row states, as the walk would have isolated it.
    #[cfg(test)]
    pub(super) const fn stated(within: (f64, f64), speed: f64) -> Self {
        Self { within, speed }
    }

    /// **The check a meeting's stored parameter is admitted by**
    /// ([`settle`]): `candidate` lies in the box, and the carrier's point
    /// there is within the band's zero of `foot`, the chart's point at the
    /// box's middle (`SplineFaceRead::RootOn`). The admitted parameter leaves
    /// with the box's length along the span for its reach, beside the
    /// carrier's point there.
    pub(super) fn admit<T: geom_core::Certifies>(
        self,
        carrier: &Curve3<T>,
        foot: Point3<T>,
        candidate: f64,
        band: Band,
    ) -> Result<(Admitted<T>, Point3<T>), Unadmitted> {
        decide_admit(SplineFaceRead::RootOn, candidate, &self, band, |t| {
            let point = carrier.eval(t);
            Checked {
                residual: Margin::of((point - foot).norm()),
                witness: point,
            }
        })
    }
}

/// **The meetings strictly inside the span**, ascending, from what
/// [`isolate`] found: each read ON the chart, then placed in metres
/// against the span's ends and the meeting before it. A meeting at an
/// end of the span is not reported: it is the end vertex's. Each is a
/// parameter whose point reads ON the chart, with the chart point it was
/// found at, not an enclosure of the true meeting.
///
/// The stored parameter is the middle of the meeting's box, and the
/// door admits no parameter outside the box ([`MeetingBox`]), so each
/// placing is decided for all the box holds
/// ([`geom_core::solved::decide_reaching`]): the span's length over the
/// box is the meeting's reach, and a meeting is apart from an end, or
/// from the meeting before it, only where the nearest point of its reach
/// is, and at an end only where the farthest is. A box that holds an end
/// of the span is therefore never apart from it.
///
/// # Errors
///
/// [`SplineFaceRefusal`], as its variants say.
pub fn settle<T: geom_core::Certifies>(
    carrier: &Curve3<T>,
    chart: &NurbsSurface<T>,
    isolated: &Isolated,
    band: Band,
) -> Result<Vec<ChartMeeting<T>>, SplineFaceRefusal> {
    let (a, b) = isolated.span;
    let gap_as = |row, p: Point3<T>, q: Point3<T>, reach: Option<Reach>| {
        decide_reaching(row, Margin::of((p - q).norm()), reach, band)
            .map_err(SplineFaceRefusal::Escalated)
    };
    let ends = [a, b].map(|t| carrier.eval_at(t));
    let mut out: Vec<ChartMeeting<T>> = Vec::with_capacity(isolated.roots.len());
    for &root in &isolated.roots {
        let root = Cell(root);
        if root.0[0].1 <= a || root.0[0].0 >= b {
            continue;
        }
        let [tm, um, vm] = root.mid();
        let (um, vm) = (isolated.turns.home(0, um), isolated.turns.home(1, vm));
        let foot = chart.eval_at(um, vm);
        let (t, point) = isolated
            .meeting_box(root)
            .admit(carrier, foot, tm, band)
            .map_err(|refused| {
                unadmitted(refused, SplineFaceRefusal::Escalated, || {
                    SplineFaceRefusal::Fault(BOX_MISSES_ITS_MIDDLE)
                })
            })?;
        let (t, bound) = t.into_parts();
        let along = bound.along();
        let mut at_end = false;
        for end in ends {
            at_end |= gap_as(SplineFaceRead::RootAtEnd, point, end, along)? == Sign::Zero;
        }
        if at_end {
            continue;
        }
        if let Some(before) = out.last()
            && gap_as(
                SplineFaceRead::RootsApart,
                point,
                before.point,
                Reach::both(along, before.bound.along()),
            )? == Sign::Zero
        {
            return Err(Unsettled::Tangency.into());
        }
        out.push(ChartMeeting {
            t,
            bound,
            uv: (um, vm),
            point,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod rows;

#[cfg(test)]
mod sector_rows;

#[cfg(test)]
mod closed_wall_rows;

#[cfg(test)]
mod review_6157_rows;

#[cfg(test)]
mod review_r2_rows;

#[cfg(test)]
mod past_end_rows;

#[cfg(test)]
mod off_the_face_rows;

#[cfg(test)]
mod apart_rows;

#[cfg(test)]
mod crossing_parameter_rows;

#[cfg(test)]
mod floor_box_rows;
