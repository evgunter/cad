//! **The two meters the offset fit needs** — the regularity floor and
//! the collapse headroom (`crates/geom-brep/README.md` O3).
//!
//! Both are read off [`crate::patch_bound`]'s per-cell enclosures, and
//! both are **f64-substrate**: certification arithmetic produces an `f64` certified
//! enclosure, which is what a hull bound IS, so the numbers below are
//! the same on every lane (the `SsiCertificate::hull_sup` posture).
//!
//! # Meter 1 — the regularity floor (the tree's first inf-side
//! surface bound)
//!
//! The offset `S + d·n` is **undefined** where the chart normal
//! degenerates, so the fit door must refuse — never degrade — on a
//! patch whose `‖S_u × S_v‖` cannot be bounded away from zero. Every
//! surface bound the kernel had until now was sup-side
//! ([`geom_core::spline::SplineCoeffs::sup_norm_bound`] and its family); the
//! curve side's inf meter (`NurbsCurve3::speed_lower_bound`) is
//! one dimension down and does not lift directly, because the
//! quantity here is a **product** of two coefficient nets, not one.
//!
//! ## The derivation
//!
//! `S_u × S_v` is a quotient `M̃/W³` with a polynomial numerator
//! ([`geom_core::spline::derivative`], "The surface statement"); on an
//! integral patch `W ≡ 1`. On each of the cell's exact pieces, both
//! raised to one degree, `(S_u × S_v)·d ≥ min_k (m̃_k·d)/b_k` for any
//! unit `d`, so its norm is at least that. The direction is the piece's
//! own, the better of its coefficients' mean and their hull's point
//! nearest zero ([`geom_core::linalg::min_norm::hull_norm_inf`]):
//! structure, and the bound is sound for whatever direction it picks.
//! That reading is [`PatchCell::m_inf`]: the same statement, at the
//! same pieces, that [`PatchCell::m_sup`] reads from above, so the area
//! has one recipe per side and no interval product of cell enclosures
//! enters the floor.
//!
//! The SUP side is [`PatchCell::m_sup`], read as the same quotient's
//! largest coefficient norm over its denominator (D4 ¶2), so a rigid map
//! moves it only by rounding.
//!
//! ## Conservatism direction, stated
//!
//! `floor ≤ inf_cell ‖S_u × S_v‖`, always: each coefficient ratio is
//! taken in outward-rounded interval arithmetic and read from below,
//! and a ratio that does not certify answers `0.0`. So the meter can
//! **refuse a regular patch it failed to certify; it can never accept a
//! degenerate one**. It collapses to zero — the loud answer — as soon
//! as a piece is coarse enough that its coefficients' hull holds zero,
//! which is why the rational arm's piece count
//! ([`crate::patch_bound::RATIONAL_CERT_SPLITS`]) matters here more
//! than it does for a sup bound.
//!
//! ## The shared shape (#528's chart-region stretch)
//!
//! #528 wants a certified **inf-side** bound on a different surface
//! quantity — the chart's metric stretch, `inf ‖S_u‖` and
//! `inf ‖S_v‖` over a region — for the same structural reason: a
//! sup-side bound cannot tell a consumer that a chart does not fold.
//! The shape both need is: *a quantity's quotient on exact pieces →
//! the least coefficient ratio projected on the piece's own
//! direction* ([`geom_core::spline::QuotientPiece::inf_norm`]).
//! [`PatchCell::m_inf`] is that shape at the cross product; #528's
//! consumer would instantiate it at the two speeds (which
//! [`PatchRegularity::speed_u`] already carries the sup-side twin of).
//! Naming it is the whole obligation here — #528's consumer is not
//! built, and building it without a caller would guess its region
//! vocabulary.
//!
//! ## The margin and its lever, and why the lever is NOT `d`
//!
//! The certified quantity is `floor`, in **m² per unit parameter
//! area** — the natural units of `‖S_u × S_v‖`, and the number the
//! certificate actually consumes (it is what makes `1/‖S_u × S_v‖`
//! boundable). The *predicate* cannot classify an area rate against a
//! linear band, so it needs a lever, and the choice of lever is the
//! whole content of this paragraph.
//!
//! **The lever is the patch's own faster chart speed**:
//! [`offset_normal_floor`] classifies
//! `Margin::over_lever_down(floor, max(sup‖S_u‖, sup‖S_v‖))` — the
//! `over_lever` door's own named case, a chart-orientation area over
//! the length that scales it, with the quotient rounded down so the
//! lower bound stays one. The quotient is
//! `min(‖S_u‖, ‖S_v‖)·sin∠(S_u, S_v)` up to the sup-side slack: the
//! **thinness of the chart parallelogram**, in metres, and exactly
//! the length that goes to zero as the normal degenerates.
//!
//! **What it deliberately is not.** An earlier spelling levered the
//! dimensionless sine floor by `|d|`, reasoning that a normal
//! ambiguity of angle `θ` displaces the offset point by `|d|·θ`. That
//! reasoning is sound about the *certificate* and wrong about *this
//! predicate*, in the direction that matters: it makes the margin
//! grow with `|d|`, so the same fixed geometry is admitted at a large
//! offset and refused at a small one — permissive exactly where the
//! displacement is largest, and refusing a perfectly regular patch
//! for no reason but a small `d`. The subject of this meter — does
//! the chart normal degenerate? — does not depend on `d` at all, and
//! the margin must not either. The `|d|` dependence belongs where it
//! already is: the certificate consumes `floor` directly (`τ` and the
//! sign witness both divide by `‖m‖`), so nothing unsound reaches it
//! from a `d`-independent door.
//!
//! Sup-side denominators push the quotient DOWN, so the margin is
//! conservative in the same direction as the floor.
//!
//! # Meter 2 — the collapse headroom
//!
//! The offset of a surface with principal curvature `κ` (in the
//! chart-normal sign convention: `κ = II(t,t)/I(t,t)` with
//! `II = n·S_dd`, so an outward-normalled sphere of radius `r` has
//! `κ = −1/r`) folds exactly where `1 − d·κ = 0`. The meter certifies
//! `[κ_lo, κ_hi]` over the patch and refuses when `|d|` reaches the
//! critical distance on the folding side.
//!
//! `κ` is bounded through the two fundamental forms, both read off the
//! partials as BALLS about their coefficient vectors
//! ([`crate::patch_bound::PatchCell::balls`]; a rotation moves them only
//! by rounding, `[tolerance.residuals]`), in the **closed form** rather than as a
//! quotient of separately bounded quadratic forms
//! (`cell_curvature` carries the derivation and the measured reason):
//!
//! ```text
//! II: L = n·S_uu,  M = n·S_uv,  N = n·S_vv
//! I:  E = S_u·S_u, F = S_u·S_v, G = S_v·S_v
//! A = EG − F² = ‖S_u × S_v‖²   B = LG − 2MF + NE   C = LN − M²
//! κ± = H ± √(H² − K),   H = B/2A,   K = C/A
//! ```
//!
//! **This is the one place the two meters compose**: `II`'s entries
//! are read as `(m·S_xx)/‖m‖` with `m = S_u × S_v` and
//! `‖m‖ ∈ [floor, sup]`, and `A` is taken as `[floor², sup²]` — meter
//! 1's floor is what makes both exist.
//!
//! This is the fillet battery's radius-headroom shape one dimension
//! up: there, a blend radius against a spine's curvature; here, an
//! offset distance against a patch's.

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::interval::{
    add_up, certified_hi, certified_lo, cross, div_down, div_up, max_bound, min_bound,
};
use geom_core::{Band, Bounds, Ends, Indeterminate, Margin, Readable, SupSpeed};

use crate::dihedral::decide_reported;
use crate::patch_bound::{Ball, PatchBoundError, PatchCell, SpanCells, patch_cells_refined};
#[cfg(test)]
use crate::recourse::Reading;
use crate::recourse::{ReadAt, Refused, RefusedArm, RefusedSide, SizedDecision, SizedPass};
use crate::shape_operator::FundamentalForms;

/// The refinement ladder the door walks, coarsest first (D9: a fixed
/// geometric sequence in a fixed order — no value branch chooses it).
/// The first rung on which BOTH meters certify wins; if none does,
/// the finest rung's refusal is the answer.
///
/// A ladder rather than one fixed schedule because the cost is real
/// and the need is not uniform: a cylinder certifies at the first
/// rung and pays nothing more, while an exactly-umbilic patch (a
/// sphere band) needs the second before its certified curvature range
/// is inside a factor of two of the single value the surface actually
/// has — see [`patch_cells_refined`] for why the widths shrink only
/// linearly in the span size.
///
/// Two rungs and not more because a rung costs `splits²` cells: the
/// second already answers every fixture measured, and a third is a
/// decision for the first consumer that meets a patch needing it —
/// the refusal names the numbers, so that consumer will know.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`): the meters are those of the first rung
/// that certifies.
// work-bound: construction — the first rung that certifies gives the meters; where the finest does not, its refusal is the answer
pub const OFFSET_METER_LADDER: [usize; 2] = [16, 64];

geom_core::decisions! {
    /// The two offset meters: each is one decision, a clearance that
    /// passes on a positive margin (D4 ¶1 (i)), and this is its closed
    /// type.
    pub enum Meter {
        /// [`offset_normal_floor`]: is the chart normal bounded away from
        /// degeneracy?
        NormalFloor,
        /// [`offset_curvature_headroom`]: does `|d|` stay inside the fold
        /// radius on the side the face bends toward?
        CurvatureHeadroom,
    }
}

impl Meter {
    /// The meter's decision: its lever, the size its margin measures,
    /// and what it passes on. A definite refusal read over a body at
    /// rest is still the lever's: the stored description's base and
    /// distance are what it edits.
    fn decision(self) -> SizedDecision {
        match self {
            // A floor of exactly zero on a face with no pole, cusp or
            // pinch is the refinement ladder running out of rungs on a
            // regular patch, not the geometry: worth a report.
            Self::NormalFloor => SizedDecision {
                lever: "split the face clear of any pole, cusp or pinch",
                size: "thinness",
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: Some("if it has none, this may indicate a kernel bug worth reporting"),
            },
            Self::CurvatureHeadroom => SizedDecision {
                lever: "use an offset distance of smaller magnitude, or offset to the other side",
                size: "clearance",
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: None,
            },
        }
    }

    /// The one ending this meter's refusal carries on `arm`, read at
    /// `reading` ([`SizedDecision::recourse`]).
    #[must_use]
    pub fn recourse(self, arm: RefusedArm<'_>, reading: impl Into<ReadAt>) -> String {
        self.decision().recourse(arm, reading)
    }
}

/// A typed refusal of one of the two offset meters (D4 ¶3). Scalar
/// payloads echo the classified margin's ingredients — data, not a
/// decision.
///
/// `Display` renders the payload alone: where a refusal is read decides
/// its ending (D4 ¶1 (i)), so the door that reports it appends
/// [`MeterError::ending`], or renders both through
/// [`MeterError::render`]. A door whose user sets the metered size
/// under another name reads [`MeterError::ending_with_lever`] or
/// [`MeterError::render_with_lever`] instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeterError {
    /// `offset_normal_floor`: the patch's chart normal could not be
    /// bounded away from degeneracy, so the offset locus is not
    /// defined on it (or the bound is too weak to prove that it is).
    ///
    /// A `floor` of exactly zero is the loud answer of a cell the
    /// normal turns too far inside, which splitting the face clear of
    /// the degeneracy (a pole, cusp or pinch — a point the user can
    /// see) answers. A regular patch refusing here means
    /// [`OFFSET_METER_LADDER`] ran out of rungs on it, which is why the
    /// ending of a zero floor says a face with none of those is worth
    /// reporting; the payload renders the numbers that decide a further
    /// rung.
    NormalFloor {
        /// The certified lower bound on `‖S_u × S_v‖` (m² per unit
        /// parameter area) — zero when no cell could be certified.
        floor: f64,
        /// The lever the margin divided by, in metres per unit
        /// parameter — the patch's faster chart speed.
        speed_lever: f64,
        /// The verdict on the classified margin, the chart
        /// parallelogram's certified thinness in metres,
        /// `floor / max(sup‖S_u‖, sup‖S_v‖)`. The thinness is never
        /// negative, so it is [`Refused::Zero`] on every input the meter
        /// classifies.
        verdict: Refused,
    },
    /// `offset_curvature_headroom`: `|d|` reaches the patch's
    /// smallest certified curvature radius on the folding side, so
    /// the offset self-intersects (or the bound is too weak to prove
    /// that it does not). The message names `reach`, the distance a
    /// request must stay strictly inside, and the margin; `kappa` rides
    /// in the payload.
    CurvatureHeadroom {
        /// The certified critical distance on the folding side, in
        /// metres (`+∞` when the patch does not curve that way).
        reach: f64,
        /// The certified principal-curvature range, in 1/m.
        kappa: (f64, f64),
        /// The verdict on the classified margin `reach − |d|`, in
        /// metres.
        verdict: Refused,
    },
    /// A meter escalated: the margin landed in the ambiguity band or
    /// was refused (escalate-never-guess, D4 ¶3).
    ///
    /// It renders the classifier's payload without `Indeterminate`'s
    /// shared coincidence tail — a meter decides one face's own normal
    /// or curvature, so "declare the coincidence" has no object.
    Escalated {
        /// The meter that escalated.
        meter: Meter,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
}

impl core::fmt::Display for MeterError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NormalFloor {
                floor,
                speed_lever,
                verdict,
            } => write!(
                f,
                "the face's normal is not shown non-zero (margin {} m, from its length {} m² per \
                 unit parameter area over speed {} m)",
                verdict.margin().readable(),
                Readable(*floor),
                Readable(*speed_lever)
            ),
            Self::CurvatureHeadroom {
                reach,
                verdict: verdict @ Refused::Negative { .. },
                ..
            } => write!(
                f,
                "the offset distance's magnitude passes the face's curvature radius on its \
                 bending side, {} m (margin {} m), so the result folds over itself",
                Readable(*reach),
                verdict.margin().readable()
            ),
            Self::CurvatureHeadroom {
                reach,
                verdict: verdict @ Refused::Zero(_),
                ..
            } => write!(
                f,
                "the offset distance's magnitude is not shown below the face's curvature radius \
                 on its bending side, {} m (margin {} m), so the result may fold",
                Readable(*reach),
                verdict.margin().readable()
            ),
            Self::Escalated { source, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!("whether this face can be offset"),
                    ": {}"
                ),
                source.payload()
            ),
        }
    }
}

impl MeterError {
    /// The meter that refused.
    #[must_use]
    pub fn meter(&self) -> Meter {
        match self {
            Self::NormalFloor { .. } => Meter::NormalFloor,
            Self::CurvatureHeadroom { .. } => Meter::CurvatureHeadroom,
            Self::Escalated { meter, .. } => *meter,
        }
    }

    /// The ending this refusal's meter gives its verdict, read at
    /// `reading` ([`Meter::recourse`]).
    #[must_use]
    pub fn ending(&self, reading: impl Into<ReadAt>) -> String {
        self.end().render(reading)
    }

    /// [`Self::ending`]'s [`crate::recourse::End`], which a reader at
    /// rest stands the refusal by too.
    #[must_use]
    pub fn end(&self) -> crate::recourse::End<'_> {
        crate::recourse::End::Sized(self.meter().decision(), self.arm())
    }

    /// [`MeterError::ending`] for a caller whose user sets the metered
    /// size under another name: the same decision and the same arm,
    /// with `lever` in place of the decision's own.
    #[must_use]
    pub fn ending_with_lever(&self, lever: &'static str, reading: impl Into<ReadAt>) -> String {
        SizedDecision {
            lever,
            ..self.meter().decision()
        }
        .recourse(self.arm(), reading)
    }

    /// [`MeterError::render`] with [`MeterError::ending_with_lever`]'s
    /// ending.
    #[must_use]
    pub fn render_with_lever(&self, lever: &'static str, reading: impl Into<ReadAt>) -> String {
        format!("{self}. {}", self.ending_with_lever(lever, reading))
    }

    fn arm(&self) -> RefusedArm<'_> {
        match self {
            Self::NormalFloor { verdict, .. } | Self::CurvatureHeadroom { verdict, .. } => {
                verdict.arm()
            }
            Self::Escalated { source, .. } => RefusedArm::Undecided(source),
        }
    }

    /// The payload and the ending read at `reading`.
    #[must_use]
    pub fn render(&self, reading: impl Into<ReadAt>) -> String {
        format!("{self}. {}", self.ending(reading))
    }
}

impl crate::recourse::Ended for MeterError {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

impl core::error::Error for MeterError {}

/// The smallest `|x|` over the enclosure — zero when it straddles, and
/// zero when it is refused, which is the conservative answer.
///
/// **The refusal arm is asked by name.** Interval arithmetic's refusal is its
/// decoration, not a NaN pair, so a refused enclosure carries ordinary
/// endpoints and `i.lo() > 0.0` can be TRUE of one — a quotient by a
/// divisor not proven away from zero is the shape that reaches here.
///
/// The **mignitude**, and the same quantity `ssi::enclose`'s
/// `zero_free_lower_bound` reads for the transversality margin. Kept
/// separate rather than shared: that one is a *decision* helper on a
/// residual channel and answers `0.0` for a straddling interval
/// because a straddling residual proves nothing; this one is a
/// coefficient-hull *assembly* term and answers `0.0` for the same
/// arithmetic reason. One spelling would have to pick one of the two
/// docs, and the shared body is four comparisons.
pub fn mig(i: Interval) -> f64 {
    i.ends().map_or(0.0, Ends::mig)
}

/// One cell's chart-normal facts: the enclosure of `S_u × S_v` and a
/// certified lower bound on its magnitude (module docs, meter 1); the
/// upper bound is the cell's own [`PatchCell::m_sup`].
#[derive(Clone, Copy, Debug)]
pub struct CellNormal {
    /// Componentwise enclosure of `m = S_u × S_v` on the cell, the
    /// cross product of its signed enclosures — the numerator meter 2
    /// normalizes.
    pub m: [Interval; 3],
    /// Certified LOWER bound on `‖m‖` over the cell, in
    /// [`PatchRegularity::floor`]'s units (m² per unit parameter
    /// area) — the regularity floor, [`PatchCell::m_inf`]. `0.0` when
    /// the area quotient could not separate the cell's normal from
    /// zero.
    pub floor: f64,
}

/// Meter 1, per cell (module docs): the area quotient's floor.
///
/// It reads the DESCRIBED patch on both arms ([`PatchCell`], "What the
/// enclosure encloses"), so an inf-side read needs no caveat about
/// which patch it is about. A cell whose `m_inf` is not a finite
/// non-negative number reads the conservative `0.0`.
pub fn cell_normal(cell: &PatchCell) -> CellNormal {
    let floor = if cell.m_inf >= 0.0 && cell.m_inf.is_finite() {
        cell.m_inf
    } else {
        0.0
    };
    CellNormal {
        m: cross(&cell.s_u, &cell.s_v),
        floor,
    }
}

/// The whole-patch reading of meter 1 — every field a certified bound
/// (module docs).
#[derive(Clone, Copy, Debug)]
pub struct PatchRegularity {
    /// `inf ‖S_u × S_v‖` from below, over the whole patch — an AREA
    /// RATE, m² per unit parameter area, which is `‖S_u × S_v‖`'s own
    /// unit and the module docs' one spelling of it.
    pub floor: f64,
    /// `sup ‖S_u × S_v‖` from above, in [`PatchRegularity::floor`]'s
    /// units; NaN when any cell's [`PatchCell::m_sup`] is.
    pub sup: f64,
    /// `sup ‖S_u‖` (m per unit parameter) — a [`SupSpeed`] by
    /// signature: every consumer of it meters an overshoot (the
    /// regularity lever below, the refinement schedule's split
    /// selection), where over-stating the speed refuses and
    /// under-stating admits a fold.
    pub speed_u: SupSpeed<f64>,
    /// `sup ‖S_v‖` (m per unit parameter); see
    /// [`PatchRegularity::speed_u`] for the bound direction.
    pub speed_v: SupSpeed<f64>,
    /// `floor / (speed_u · speed_v)` — a dimensionless lower bound on
    /// `sin∠(S_u, S_v)`. A DIAGNOSTIC: the predicate classifies
    /// [`PatchRegularity::thinness`], not this (module docs).
    pub sine_floor: f64,
    /// How many cells the fold ran over.
    pub cells: u32,
}

impl PatchRegularity {
    /// The lever the regularity predicate divides by: the patch's
    /// faster chart speed, in metres per unit parameter, folded on the
    /// rate type so a refused axis refuses the lever.
    pub fn speed_lever(&self) -> SupSpeed<f64> {
        self.speed_u.max(self.speed_v)
    }

    /// The margin [`offset_normal_floor`] classifies — the chart
    /// parallelogram's certified thinness in metres,
    /// `floor / max(sup‖S_u‖, sup‖S_v‖)`, which is
    /// `min(‖S_u‖, ‖S_v‖)·sin∠(S_u, S_v)` up to the sup-side slack.
    /// The quotient rounds DOWN ([`div_down`]): a lower bound over an
    /// upper bound stays a lower bound only that way.
    ///
    /// Deliberately UNGUARDED, so this and the predicate are the same
    /// number on every input: a zero lever leaves `0/0`, which
    /// escalates rather than certifying, and an infinite one leaves a
    /// zero margin, which refuses. Both are the loud answer.
    /// **Why the tag comes off here.** The rate pair's
    /// [`to_param`](SupSpeed::to_param) door crosses a model-space
    /// LENGTH to parameter units, and `floor` is not one: it is an
    /// area rate (m² per unit parameter area), so `floor / lever` is
    /// m per unit parameter — itself a rate, and an inf-side one
    /// (`≤ min(‖S_u‖, ‖S_v‖)·sin∠`, under-stated by the sup in the
    /// denominator). What makes it the metres the predicate
    /// classifies is the module's own unit-parameter-cell convention
    /// (module docs, *The margin and its lever*), which is
    /// [`Margin::over_lever_down`]'s argument and not the rate pair's. So
    /// the quotient leaves this door untyped rather than reaching for
    /// one whose dimensional argument does not cover it.
    pub fn thinness(&self) -> f64 {
        div_down(self.floor, self.speed_lever().get())
    }
}

/// Meter 1, whole patch: the min of the per-cell floors, the max of
/// the per-cell sups (module docs).
pub fn patch_regularity(cells: &[PatchCell]) -> PatchRegularity {
    let mut floor = f64::INFINITY;
    let mut sup = 0.0f64;
    let mut speed_u = SupSpeed::new(0.0f64);
    let mut speed_v = SupSpeed::new(0.0f64);
    for cell in cells {
        let n = cell_normal(cell);
        // `cell_normal` never answers a NaN floor — it reads a refused
        // cell's as zero, the conservative reading — so a plain `<` is
        // the whole fold. The sup
        // CAN be NaN, and `max_bound` carries it to the end.
        if n.floor < floor {
            floor = n.floor;
        }
        sup = max_bound(sup, cell.m_sup);
        speed_u = speed_u.max(SupSpeed::new(cell.s_u_sup));
        speed_v = speed_v.max(SupSpeed::new(cell.s_v_sup));
    }
    if cells.is_empty() {
        floor = 0.0;
    }
    let denom = speed_u.get() * speed_v.get();
    let sine_floor = if denom > 0.0 && denom.is_finite() {
        div_down(div_down(floor, speed_u.get()), speed_v.get())
    } else {
        0.0
    };
    #[allow(clippy::cast_possible_truncation)]
    PatchRegularity {
        floor,
        sup,
        speed_u,
        speed_v,
        sine_floor,
        cells: cells.len() as u32,
    }
}

/// **`offset_normal_floor`** — the regularity predicate (module
/// docs). Margin: the chart parallelogram's certified thinness,
/// `floor / max(sup‖S_u‖, sup‖S_v‖)` in metres; classified against
/// the run's linear band. **It takes no `d`**, deliberately — see the
/// module docs' lever paragraph for why an earlier `|d|` lever was
/// inverted with respect to the risk it was supposed to meter.
///
/// # Errors
///
/// [`MeterError::NormalFloor`] when the margin is certifiably at or
/// below zero, [`MeterError::Escalated`] when it lands in the
/// ambiguity band or is refused.
pub fn offset_normal_floor(reg: &PatchRegularity, band: Band) -> Result<(), MeterError> {
    let meter = Meter::NormalFloor;
    let margin = Margin::over_lever_down(reg.floor, reg.speed_lever().get());
    let decided = decide_reported(meter, margin, band).map_err(|source| MeterError::Escalated {
        meter,
        source: source.erased(),
    })?;
    match Refused::of(decided, band) {
        None => Ok(()),
        Some(verdict) => Err(MeterError::NormalFloor {
            floor: reg.floor,
            speed_lever: reg.speed_lever().get(),
            verdict,
        }),
    }
}

/// The whole-patch reading of meter 2 (module docs).
#[derive(Clone, Copy, Debug)]
pub struct PatchCollapse {
    /// Certified lower bound on the principal curvatures (1/m).
    pub kappa_lo: f64,
    /// Certified upper bound on the principal curvatures (1/m).
    pub kappa_hi: f64,
    /// The critical distance on the FOLDING side for this `d`'s sign,
    /// in metres: `+∞` when the patch does not curve that way, NaN when
    /// a cell's curvature could not be bounded.
    pub reach: f64,
    /// `reach − |d|` — the margin the predicate classifies.
    pub headroom: f64,
}

/// Two fundamental forms as enclosures ([`cell_curvature`]'s reading) in
/// a tangent frame, off the bounds `(sup, inf)` on its cross product's
/// norm, the balls of its two vectors, and those of three vectors whose
/// parts along the normal are the second form's entries; or `None` when
/// its normal could not be bounded away from zero or a ball is refused.
fn cell_forms(
    (sup, floor): (f64, f64),
    [b_u, b_v]: [Ball; 2],
    [b_uu, b_uv, b_vv]: [Ball; 3],
) -> Option<FundamentalForms<Interval>> {
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(floor > 0.0) || !sup.is_finite() {
        return None;
    }
    // Every form is read from the partials as BALLS about their
    // coefficient vectors (`PatchCell::balls`), never from per-coordinate
    // boxes folded into a dot product or a norm, so a rotation moves the
    // curvature range only by rounding (DESIGN `[tolerance.residuals]`).
    if ![b_u, b_v, b_uu, b_uv, b_vv].iter().all(Ball::is_certified) {
        return None;
    }
    // `L = (m·S_uu)/‖m‖` and its two siblings, `m = S_u × S_v`, with
    // `‖m‖ ∈ [floor, sup]` — meter 1's floor is exactly what makes this
    // division legal (interval arithmetic refuses a zero-touching
    // divisor).
    let mag = Interval::from_bounds(floor, sup);
    let m_ball = b_u.cross(&b_v);
    // `m/‖m‖` is a unit vector, so no entry passes its own vector's norm:
    // the tighter bound where the floor is far under the area's true least.
    let entry = |b: &Ball| {
        let most = certified_hi(b.norm_sq().sqrt());
        (m_ball.dot(b) / mag).clamped_to(-most, most)
    };
    let (l, m, nn) = (entry(&b_uu), entry(&b_uv), entry(&b_vv));
    Some(FundamentalForms {
        e: b_u.norm_sq(),
        f: b_u.dot(&b_v),
        g: b_v.norm_sq(),
        l,
        m,
        n: nn,
        a: mag.sqr(),
    })
}

/// **A cell its chart lies flat on, by the net**: the control points
/// active on the cell's knot span lie in one plane, decided exactly
/// ([`exactly_coplanar`]), so every point of the span, an affine
/// combination of them (the weights positive), lies in that plane, and
/// the chart bends nowhere on it, whatever its cell bound reads. Such a
/// span is a wall's collapsed side beside a flat triangle or a flat
/// sector, where the cell bound reads no curvature (the normal not
/// bounded from zero at the collapsed side) though there is none.
///
/// `false` where a control coordinate is a box wider than a point: the
/// chart then stands for many, whose points are not one another's.
fn flat_cell(net: &geom::surfaces::NurbsSurface<Interval>, cell: &PatchCell) -> bool {
    let mid = geom_core::bracket_mid::<f64>;
    let point = |x: Interval| geom_core::Bounds::ends(x)?.point();
    let Some(window) = net.window_at(mid(cell.u), mid(cell.v)) else {
        return false;
    };
    let control = net.control();
    let mut points = Vec::new();
    for iu in window.span_u().window() {
        for iv in window.span_v().window() {
            let at = control.get(iu * window.stride() + iv);
            let Some([Some(x), Some(y), Some(z)]) = at.map(|p| p.to_array().map(point)) else {
                return false;
            };
            points.push(geom_core::Point3::new(x, y, z));
        }
    }
    exactly_coplanar(&points)
}

/// **Whether `points` span a plane and lie in it, in exact arithmetic**:
/// three of them not on one line (their cross product exactly nonzero),
/// and every point's orientation determinant against those three exactly
/// zero ([`geom_core::exact::det3`] over [`geom_core::exact::Dyadic`]).
/// `false` for a non-finite coordinate, or points on one line.
pub(crate) fn exactly_coplanar(points: &[geom_core::Point3<f64>]) -> bool {
    use geom_core::exact::{Dyadic, cross, det3, sub};
    let exact = |p: &geom_core::Point3<f64>| -> Option<[Dyadic; 3]> {
        Some([Dyadic::of(p.x)?, Dyadic::of(p.y)?, Dyadic::of(p.z)?])
    };
    let Some(exact_points) = points.iter().map(exact).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let Some(a) = exact_points.first() else {
        return false;
    };
    let offsets: Vec<[Dyadic; 3]> = exact_points.iter().map(|p| sub(p, a)).collect();
    let Some(b) = offsets.iter().find(|d| d.iter().any(|c| !c.is_zero())) else {
        return false;
    };
    let Some(c) = offsets
        .iter()
        .find(|d| cross(b, d).iter().any(|x| !x.is_zero()))
    else {
        return false;
    };
    offsets.iter().all(|d| det3(d, b, c).is_zero())
}

/// One cell's certified principal-curvature range, or `None` when its
/// normal could not be bounded away from zero (meter 1's refusal is
/// the caller's, and it fires first).
///
/// The principal curvatures are the eigenvalues of the shape operator
/// `W = I⁻¹·II`, equivalently the roots of `det(II − κ·I) = 0`, i.e.
/// `κ² A − κ B + C = 0` with
///
/// ```text
/// A = EG − F² = ‖S_u × S_v‖²      B = L G − 2 M F + N E      C = L N − M²
/// H = B / 2A   (mean)             K = C / A   (Gaussian)
/// κ± = H ± √(H² − K)
/// ```
///
/// **TWO sound assemblies, the tighter end of each winning** — the
/// regularity floor's join, one level up. Neither alone is good
/// enough, and the reason is instructive:
///
/// - The closed form's `√(H² − K)` is a **square root of a
///   cancellation**. On an umbilic patch `H² − K` is identically
///   zero, so its enclosure is pure interval slack `δ` and the root
///   contributes `√δ` — an amplifier, not an attenuator. Measured on
///   the sphere-band fixture it alone reported `κ ∈ [−11.6, 6.4]`
///   where the surface has the single value `−0.5`.
/// - Gershgorin on the shape operator has no root at all: its radius
///   is `|W₁₂|`, which for an umbilic patch is a two-term
///   cancellation (`GM − FN = 0`) whose enclosure is `O(δ)`, linear.
///   That is what brings the same fixture inside a factor of three.
///
/// The closed form still wins where the off-diagonal entries are
/// genuinely large and the discriminant genuinely positive (a patch
/// with well-separated principal curvatures in a skew chart), so both
/// run and the intersection is taken.
///
/// A quadratic-form estimate — `|II| ≤ max(L, N) + |M|` over
/// `λ_min(I) ≥ det/tr` — is worse than either: it throws away every
/// correlation between the two forms at once.
///
/// The forms are [`FundamentalForms`], the shape operator's one home,
/// read at interval cells here and at a point jet by the SSI point
/// decisions.
///
/// `A` is taken from meter 1's own bounds (`[floor², sup²]`) rather
/// than re-derived as `E·G − F·F`, because that difference does not
/// cancel in interval arithmetic and the floor is the tighter — and
/// already certified — fact.
///
/// A cell of a wall whose ruling vanishes at a side is read in its divided
/// frame as well ([`crate::patch_bound::DividedCell`]), whose own readings
/// bound the same surface's curvatures, so the tighter end of the two wins
/// again.
fn cell_curvature(cell: &PatchCell) -> Option<(f64, f64)> {
    let [b_u, b_v, b_uu, b_uv, b_vv] = cell.balls;
    let own = frame_curvature((cell.m_sup, cell.m_inf), [b_u, b_v], [b_uu, b_uv, b_vv]);
    let divided = cell
        .divided
        .and_then(|d| frame_curvature(d.area, d.frame, d.form));
    match (own, divided) {
        (Some(a), Some(b)) => Some((max_bound(a.0, b.0), min_bound(a.1, b.1))),
        (own, divided) => own.or(divided),
    }
}

/// [`cell_curvature`] in one tangent frame, off what [`cell_forms`] takes.
fn frame_curvature(area: (f64, f64), frame: [Ball; 2], form: [Ball; 3]) -> Option<(f64, f64)> {
    let forms = cell_forms(area, frame, form)?;
    // Assembly A — the closed form `κ± = H ± √(H² − K)`.
    let (h, k) = (forms.mean(), forms.gauss());
    // **The refusal is asked here, not left to the finiteness check at
    // the end.** Both divisions above are by `A`, which is not proven
    // away from zero on a cell whose normal barely separated, and a
    // refused quotient carries real endpoints: `k_hi.is_finite()`
    // would pass on one.
    if !k.is_certified() {
        return None;
    }
    let h_ends = h.ends()?;
    // `H² − K` is nonnegative at every real point (the principal
    // curvatures are real): the outside fact that clamps the radicand.
    // A sound enclosure of it reaches zero, so a refused root is a
    // refused enclosure upstream, and it refuses the cell.
    let root = (h.sqr() - k).clamped_to(0.0, f64::INFINITY).sqrt().mag();
    if root.is_nan() {
        return None;
    }
    // Each join of a certified end with a magnitude rounds outward
    // (`add_up`), so the range cannot land an ulp inside.
    let (a_hi, a_lo) = (add_up(h_ends.hi(), root), -add_up(-h_ends.lo(), root));
    // Assembly B — Gershgorin on the shape operator `W = I⁻¹·II`,
    // `I⁻¹ = (1/A)·[[G, −F], [−F, E]]`. Its eigenvalues ARE the
    // principal curvatures (real, since `W` is similar to a symmetric
    // matrix), so every one lies within `|W₁₂|` of `W₁₁` or within
    // `|W₂₁|` of `W₂₂`.
    let [[w11, w12], [w21, w22]] = forms.weingarten();
    // The same refusal, for the same reason, over Gershgorin's four
    // entries.
    if !w12.is_certified() || !w21.is_certified() {
        return None;
    }
    let (w11, w22) = (w11.ends()?, w22.ends()?);
    let b_hi = max_bound(add_up(w11.hi(), w12.mag()), add_up(w22.hi(), w21.mag()));
    let b_lo = min_bound(-add_up(-w11.lo(), w12.mag()), -add_up(-w22.lo(), w21.mag()));
    // Both assemblies are sound, so the tighter end of each wins.
    let (k_hi, k_lo) = (min_bound(a_hi, b_hi), max_bound(a_lo, b_lo));
    if !k_hi.is_finite() || !k_lo.is_finite() {
        return None;
    }
    Some((k_lo, k_hi))
}

/// **The certified principal-curvature range over `cells`**, in the
/// chart-normal sign convention (module docs, meter 2): `[κ_lo, κ_hi]`
/// holds every principal curvature at every point of every cell. A cell
/// whose normal is not certifiably non-degenerate, or no cell at all,
/// leaves the range unbounded.
pub(crate) fn patch_curvature(cells: &[PatchCell]) -> (f64, f64) {
    let mut kappa_lo = f64::INFINITY;
    let mut kappa_hi = f64::NEG_INFINITY;
    for cell in cells {
        match cell_curvature(cell) {
            Some((lo, hi)) => {
                kappa_lo = kappa_lo.min(lo);
                kappa_hi = kappa_hi.max(hi);
            }
            None => {
                kappa_lo = f64::NEG_INFINITY;
                kappa_hi = f64::INFINITY;
            }
        }
    }
    if cells.is_empty() {
        kappa_lo = f64::NEG_INFINITY;
        kappa_hi = f64::INFINITY;
    }
    (kappa_lo, kappa_hi)
}

/// **A certified lower bound on the chart's length scale at `p`, over
/// `reach`**: the largest radius `r ≤ reach` such that a certified bound
/// on the principal curvatures of every cell within `r` of `p` is at most
/// `1/r`. The true length scale is at least it; its slack has no bound,
/// and comes from:
///
/// - the curvature bound itself ([`patch_curvature`]'s per-cell bound,
///   on cells at the rational arm's resolution on both arms), which
///   over-reads, most on a flat chart at uneven speed;
/// - a cell whose curvature the bound refuses (a pole, a cell whose
///   normal is not bounded from zero) anywhere within `r`, which reads
///   as unbounded and stops the radius at that cell's distance;
/// - curvature off the face's trim, and distance read in space rather
///   than along the sheet: a cell near in space but far along the chart
///   counts.
///
/// A cell's distance from `p` is that of its spatial enclosure, the
/// chart at the cell's low corner plus its partials' enclosures over the
/// cell's sides (mean value, componentwise), up to the rounding of that
/// corner and those sums. The enclosure holds the cell, so a cell counts
/// at no more than its distance. A cell whose partials do not certify, or
/// whose distance reads NaN, bounds nothing and counts at distance `0`.
///
/// The bound is a lower end only ([`crate::classify_seam`] brackets the
/// arm between it and the reach), so its slack can cost an escalation and
/// never decide a class. `p` and `reach` are each what a caller's scalar
/// holds them in, read outward ([`ChartArmCells::arm_outward`]).
///
/// # Errors
///
/// [`ChartArmRefusal`], where no bound is read, naming why.
pub(crate) fn chart_arm(
    net: &geom::surfaces::NurbsSurface<Interval>,
    p: [Ends; 3],
    reach: Ends,
) -> Result<f64, ChartArmRefusal> {
    // Asked before the chart is bounded: a poisoned question is refused as
    // one on any chart.
    if arm_question_is_poison(&p, 0.0) {
        return Err(ChartArmRefusal::Poisoned);
    }
    ChartArmCells::of(net)?.arm_outward(p, 0.0, reach)
}

/// [`chart_arm`] over `reach`, or over as much of it as no crease of the
/// chart lies within ([`ChartArmCells::clear_of_creases`]).
///
/// # Errors
///
/// As [`chart_arm`], and [`ChartArmRefusal::CreaseWithinReach`] only where a
/// cell beside a crease may hold `p`.
pub(crate) fn chart_arm_short_of_creases(
    net: &geom::surfaces::NurbsSurface<Interval>,
    p: [Ends; 3],
    reach: Ends,
) -> Result<f64, ChartArmRefusal> {
    if arm_question_is_poison(&p, 0.0) {
        return Err(ChartArmRefusal::Poisoned);
    }
    let cells = ChartArmCells::of(net)?;
    let clear = cells.clear_of_creases(p)?;
    let (lo, hi) = reach.pair();
    cells.arm_over(p, 0.0, (lo.min(clear), hi.min(clear)))
}

/// **[`chart_arm`] on a screw's wall, the same at every point of it**: the
/// least radius that the wall bends at anywhere, cut at the reach. The wall
/// is one section turned, so its bend is read once, whatever the turns
/// ([`geom::surfaces::screw_fit::ScrewNet::bend`]).
///
/// # Errors
///
/// [`ChartArmRefusal`], where no bound is read, naming why.
pub(crate) fn screw_arm(
    net: &geom::surfaces::screw_fit::ScrewNet,
    reach: Option<Ends>,
) -> Result<f64, ChartArmRefusal> {
    let reach = reach.ok_or(ChartArmRefusal::Poisoned)?;
    let bend = net.bend().ok_or(ChartArmRefusal::PatchBound)?;
    let point = |x: f64| Interval::from_bounds(x, x);
    // A wall that does not bend has no least radius.
    let arm = if bend > 0.0 {
        min_bound(reach.lo(), certified_lo(point(1.0) / point(bend)))
    } else {
        reach.lo()
    };
    if arm > 0.0 {
        Ok(arm)
    } else {
        Err(ChartArmRefusal::Unbounded)
    }
}

/// Whether an arm's question names no bounded box of points or no slack: a
/// slack is a finite length.
fn arm_question_is_poison(p: &[Ends; 3], slack: f64) -> bool {
    let bounded = |x: &Ends| x.lo().is_finite() && x.hi().is_finite();
    !(p.iter().all(bounded) && slack.is_finite() && slack >= 0.0)
}

/// **A chart's cells as [`chart_arm`] reads them, built once**, so the
/// arm is read at many points of one chart without bounding its cells
/// again at each ([`ChartArmCells::arm`]).
#[derive(Clone)]
pub struct ChartArmCells {
    net: geom::surfaces::NurbsSurface<Interval>,
    cells: std::rc::Rc<Vec<ArmCell>>,
    crease_u: Vec<f64>,
    crease_v: Vec<f64>,
    /// Whether each cell is a whole span cell of `net`, which a reading
    /// may cut finer ([`FinerCells`]).
    spans: bool,
    /// [`Self::finer`].
    finer: Option<CellResolution>,
}

impl core::fmt::Debug for ChartArmCells {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            cells,
            net: _,
            crease_u: _,
            crease_v: _,
            spans: _,
            finer: _,
        } = self;
        f.debug_struct("ChartArmCells")
            .field("cells", &cells.len())
            .finish_non_exhaustive()
    }
}

impl ChartArmCells {
    /// The chart's cells and their curvature schedule.
    ///
    /// # Errors
    ///
    /// [`ChartArmRefusal::PatchBound`] where the patch bound refuses the
    /// chart.
    pub fn of(net: &geom::surfaces::NurbsSurface<Interval>) -> Result<Self, ChartArmRefusal> {
        // An integral chart's raw spans are coarser than the schedule a
        // turning span needs; a rational chart's are cut to it already.
        let cut = if net.constant_weight().is_some() {
            ArmCells::Refined
        } else {
            ArmCells::OwnCount
        };
        let cells = chart_arm_cells(net, cut).ok_or(ChartArmRefusal::PatchBound)?;
        Ok(Self::on(net, cells))
    }

    /// The chart's cells at the patch bound's own count for it
    /// ([`crate::patch_bound::patch_cells_across_creases`]): an integral
    /// chart's span cells whole, a rational chart's at
    /// [`CellResolution::Sixteenths`]. Each bounds its own part of the chart,
    /// so an arm read over them bounds [`Self::of`]'s from below. They are
    /// the finest an edge's contact reads ([`Self::beside_edge`]), bounded
    /// once per chart ([`chart_arm_cells`]).
    ///
    /// # Errors
    ///
    /// [`ChartArmRefusal::PatchBound`] where the patch bound refuses the
    /// chart.
    pub fn at_own_count(
        net: &geom::surfaces::NurbsSurface<Interval>,
    ) -> Result<Self, ChartArmRefusal> {
        let cells = chart_arm_cells(net, ArmCells::OwnCount).ok_or(ChartArmRefusal::PatchBound)?;
        Ok(Self {
            // A rational chart's cells are cut already.
            spans: net.constant_weight().is_some(),
            ..Self::on(net, cells)
        })
    }

    /// **The chart's cells as an edge's contact reads its arm off them**, at
    /// `cut`, and whether a finer cut bounds it more tightly
    /// ([`Self::finer`]). The one place that says which cuts a chart has: a
    /// rational chart any, and past each its own count's; an integral chart
    /// two, its span cells each read whole, at whatever bend that says, and
    /// its own count's, which cuts the ones that say nothing. A twisted wall's
    /// span cells mostly say little and are dear to cut, and a crossing of
    /// any size is decided at what they say.
    ///
    /// # Errors
    ///
    /// As [`Self::at_own_count`].
    pub fn beside_edge(
        net: &geom::surfaces::NurbsSurface<Interval>,
        cut: CellResolution,
    ) -> Result<Self, ChartArmRefusal> {
        if cut == CellResolution::Sixteenths {
            return Self::at_own_count(net);
        }
        if net.constant_weight().is_some() {
            return Ok(Self {
                spans: false,
                finer: Some(CellResolution::Sixteenths),
                ..Self::at_own_count(net)?
            });
        }
        let chart = SpanCells::of(net).map_err(|_| ChartArmRefusal::PatchBound)?;
        let held = cells_at(&chart, cut, chart.cells());
        let cells = held
            .iter()
            .flat_map(|c| c.iter().cloned())
            .map(ArmCell::of)
            .collect();
        Ok(Self {
            finer: Some(CellResolution::Sixteenths),
            ..Self::on(net, std::rc::Rc::new(cells))
        })
    }

    /// The cut that bounds the chart more tightly than these cells, where
    /// there is one ([`Self::beside_edge`]).
    pub(crate) fn finer(&self) -> Option<CellResolution> {
        self.finer
    }

    fn on(net: &geom::surfaces::NurbsSurface<Interval>, cells: std::rc::Rc<Vec<ArmCell>>) -> Self {
        Self {
            crease_u: crease_points(net.knot_values_u()),
            crease_v: crease_points(net.knot_values_v()),
            net: net.clone(),
            cells,
            spans: false,
            finer: None,
        }
    }

    /// [`chart_arm`] at `p` within `reach`, over these cells.
    ///
    /// # Errors
    ///
    /// As [`chart_arm`].
    pub fn arm(&self, p: geom_core::Point3<f64>, reach: f64) -> Result<f64, ChartArmRefusal> {
        self.arm_within(p, 0.0, reach)
    }

    /// **[`Self::arm_within`] read outward from brackets**: a lower bound on
    /// the arm at every point within `slack` of any point of the box `p`,
    /// over every reach in `reach`'s bracket.
    ///
    /// **An arm is read only where every member's is**: a crease within the
    /// slack and the reach's upper end refuses, as it does for a member
    /// that long, so no box answers a question one of its members is
    /// refused.
    ///
    /// The box is read at its middle, the farthest any point of it lies
    /// from there added to the slack, rounded up. The cells are walked to
    /// the reach's upper end, and the radius read there is cut at its lower
    /// one: the walk to a reach is the walk to a longer one cut at it, the
    /// cells past the reach holding no radius below it. An upper end of `∞`
    /// takes in the whole chart, so a rational chart with a crease anywhere
    /// refuses. A bracket of one number is read as that number, so at a
    /// point scalar this is [`Self::arm_within`] itself.
    ///
    /// # Errors
    ///
    /// As [`Self::arm_within`], over the slack and reach walked, and
    /// [`ChartArmRefusal::Poisoned`] where the box is not bounded or the
    /// slack is no finite length.
    pub fn arm_outward(
        &self,
        p: [Ends; 3],
        slack: f64,
        reach: Ends,
    ) -> Result<f64, ChartArmRefusal> {
        self.arm_over(p, slack, reach.pair())
    }

    /// [`Self::arm_outward`] over the reaches from `lo` to `hi`.
    fn arm_over(
        &self,
        p: [Ends; 3],
        slack: f64,
        (lo, hi): (f64, f64),
    ) -> Result<f64, ChartArmRefusal> {
        if arm_question_is_poison(&p, slack) {
            return Err(ChartArmRefusal::Poisoned);
        }
        let (middle, slack) = box_about_its_middle(p, slack);
        let walked = self.arm_within(middle, slack, hi)?;
        let arm = walked.min(lo);
        if arm > 0.0 {
            Ok(arm)
        } else {
            Err(ChartArmRefusal::Unbounded)
        }
    }

    /// **A reach within which no point of the box `p` has a crease of the
    /// chart**: the greatest short of the nearest cell beside one, `∞` where
    /// the chart has none. An arm over any reach up to it is not refused for a
    /// crease ([`Self::arm_outward`]).
    ///
    /// # Errors
    ///
    /// [`ChartArmRefusal::CreaseWithinReach`] where a cell beside a crease may
    /// hold a point of the box, which no reach clears.
    fn clear_of_creases(&self, p: [Ends; 3]) -> Result<f64, ChartArmRefusal> {
        let (middle, slack) = box_about_its_middle(p, 0.0);
        let mut clear = f64::INFINITY;
        for held in self.cells.iter().filter(|held| self.beside_crease(held)) {
            let d = clear_by(held.distance(&self.net, middle), slack);
            // A distance that reads NaN is none.
            if d > 0.0 {
                clear = clear.min(d.next_down());
            } else {
                return Err(ChartArmRefusal::CreaseWithinReach);
            }
        }
        Ok(clear)
    }

    /// Whether `held` has a crease of the chart along a side.
    fn beside_crease(&self, held: &ArmCell) -> bool {
        let on = |c: &[f64], (lo, hi): (f64, f64)| c.iter().any(|&k| k == lo || k == hi);
        on(&self.crease_u, held.cell.u) || on(&self.crease_v, held.cell.v)
    }

    /// **[`chart_arm`] at once for every point within `slack` of `p`**:
    /// each cell counted at its distance from `p` less `slack`, no more
    /// than its distance from any such point, so the arm read bounds the
    /// arm at each of them from below.
    ///
    /// # Errors
    ///
    /// As [`chart_arm`], and [`ChartArmRefusal::Poisoned`] where `slack`
    /// is not a finite length.
    pub fn arm_within(
        &self,
        p: geom_core::Point3<f64>,
        slack: f64,
        reach: f64,
    ) -> Result<f64, ChartArmRefusal> {
        if reach.is_nan()
            || !(slack.is_finite() && slack >= 0.0)
            || !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
        {
            return Err(ChartArmRefusal::Poisoned);
        }
        let net = &self.net;
        let clear = |d: f64| clear_by(d, slack);
        let mut finer = None;
        let mut near = Vec::new();
        for (k, held) in self.cells.iter().enumerate() {
            let (cell, d) = (&held.cell, clear(held.distance(net, p)));
            if d > reach {
                continue;
            }
            if self.beside_crease(held) {
                return Err(ChartArmRefusal::CreaseWithinReach);
            }
            // At the points read, a bend that says nothing of the cell is
            // read off its pieces, as no bend is.
            let bend = held.bend();
            if let Some(kappa) = bend
                && (d > 0.0 || !self.spans || !turns_whole(cell, kappa))
            {
                near.push((d, kappa));
                continue;
            }
            // A cell read so is asked whether its net lies flat, which
            // reads it exactly, so only where it is needed.
            if flat_cell(net, cell) {
                near.push((d, 0.0));
                continue;
            }
            // Clear of the points read, it stops the arm at its distance;
            // at them it leaves none, so there it is cut finer, and a piece
            // that still bounds none at them ends the reading.
            if d > 0.0 || !self.spans {
                near.push((d, f64::INFINITY));
                continue;
            }
            let pieces = finer
                .get_or_insert_with(|| FinerCells::of(net))
                .as_ref()
                .and_then(|finer| finer.pieces(k, cell))
                .ok_or(ChartArmRefusal::Unbounded)?;
            for piece in pieces.iter() {
                // A piece lies in its cell, and bends no more.
                let (d, kappa) = (
                    clear(cell_distance(net, piece, p)),
                    cell_bend(piece).or(bend),
                );
                match kappa {
                    None if d <= 0.0 => return Err(ChartArmRefusal::Unbounded),
                    _ if d > reach => {}
                    kappa => near.push((d, kappa.unwrap_or(f64::INFINITY))),
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut kappa, mut arm) = (0.0_f64, reach);
        for (d, k) in near {
            if d >= arm {
                break;
            }
            kappa = kappa.max(k);
            let fit = 1.0 / kappa;
            if fit < d {
                arm = d;
                break;
            }
            arm = arm.min(fit);
        }
        if arm > 0.0 {
            Ok(arm)
        } else {
            Err(ChartArmRefusal::Unbounded)
        }
    }
}

/// A distance at least `d` less `slack`, which may round, and no less than
/// zero.
fn clear_by(d: f64, slack: f64) -> f64 {
    (d - slack).max(0.0)
}

/// The box `p`'s middle, and how far any point within `slack` of the box
/// lies from there, rounded up.
fn box_about_its_middle(p: [Ends; 3], slack: f64) -> (geom_core::Point3<f64>, f64) {
    // Between the two ends whatever the halves round to.
    let middle = p.map(|x| geom_core::mid_param(x.lo(), x.hi()).clamp(x.lo(), x.hi()));
    let slack = if p.iter().all(|x| x.point().is_some()) {
        slack
    } else {
        let point = |x: f64| Interval::from_bounds(x, x);
        let square = middle
            .iter()
            .zip(&p)
            .map(|(&m, &x)| (Interval::from(x) - point(m)).powi(2))
            .fold(point(0.0), |sum, d| sum + d);
        certified_hi(point(slack) + point(certified_hi(square)).sqrt())
    };
    let [x, y, z] = middle;
    (geom_core::Point3::new(x, y, z), slack)
}

/// A cell's largest principal curvature in magnitude, bounded from above
/// ([`cell_curvature`]), `None` where it is not.
fn cell_bend(cell: &PatchCell) -> Option<f64> {
    cell_curvature(cell).map(|(lo, hi)| (-lo).max(hi))
}

/// Whether a bend of at most `kappa` would let the chart's normal turn a
/// whole turn across `cell`: a bound that says nothing of the cell, read
/// over too much of the chart at once. A twisted wall's span cell can read
/// a bend a thousand times its own so, and leave an arm as much too short,
/// which a crossing sine levered at it reads a coarse ε's touch at.
fn turns_whole(cell: &PatchCell, kappa: f64) -> bool {
    let across = cell.s_u_sup * (cell.u.1 - cell.u.0) + cell.s_v_sup * (cell.v.1 - cell.v.0);
    // period: angle — a turn of the normal at f64, where Period::angle() would read the same τ
    kappa * across > core::f64::consts::TAU
}

/// **An integral chart's span cells cut into [`CellResolution::Quarters`]**
/// ([`span_cell_cells`]'s memo, which the turn bound reads too), so a span
/// cell whose curvature its whole does not bound, or bounds too loosely to
/// say anything of it (one holding a collapsed side, or too coarse for a
/// twisted wall), bounds it on the pieces clear of what stops it.
struct FinerCells<'n>(SpanCells<'n>);

impl<'n> FinerCells<'n> {
    /// `None` where the patch bound refuses the chart's span cells.
    fn of(net: &'n geom::surfaces::NurbsSurface<Interval>) -> Option<Self> {
        SpanCells::of(net).ok().map(Self)
    }

    /// The pieces of `cell`, the `k`th of an integral chart's cells read
    /// whole: its `k`th span cell, both lists in ascending `(u, v)` with one
    /// cell a pair of nonempty spans. `None` where it is another's.
    fn pieces(&self, k: usize, cell: &PatchCell) -> Option<std::rc::Rc<Vec<PatchCell>>> {
        let &(at, u, v) = self.0.cells().get(k)?;
        ((u, v) == (cell.u, cell.v)).then(|| span_cell_cells(&self.0, CellResolution::Quarters, at))
    }
}

/// **Why [`chart_arm`] read no arm.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartArmRefusal {
    /// The patch bound refuses the chart as a whole: an integral chart
    /// with a C⁰ crease anywhere, or a degree-0 direction.
    PatchBound,
    /// A rational chart's C⁰ crease bounds a cell within the reach of the
    /// point, at its longest where it is known to a bracket: no curvature is
    /// read across it.
    CreaseWithinReach,
    /// A cell containing the point has no bounded curvature (a pole, a
    /// normal not bounded from zero).
    Unbounded,
    /// The point, the slack or the reach is poison: not a number, not
    /// bounded, or a value the scalar does not certify.
    Poisoned,
}

/// The distance from `p` to `cell`'s spatial enclosure ([`chart_arm`]):
/// the chart at the cell's low corner, plus, per coordinate, the partials'
/// enclosures times each side's extent, signed toward either end. No farther
/// than any point of the cell, to a rounding: the enclosures round outward,
/// the sums and the root here in plain `f64`. `0`, the vacuous lower bound,
/// where a partial does not certify or the distance reads NaN: either way
/// no enclosure was read.
fn cell_distance(
    net: &geom::surfaces::NurbsSurface<Interval>,
    cell: &PatchCell,
    p: geom_core::Point3<f64>,
) -> f64 {
    box_distance(cell_box(net, cell), p)
}

/// The spatial enclosure of `cell` that [`cell_distance`] reads, by
/// coordinate; `None` where a number of it does not certify.
fn cell_box(
    net: &geom::surfaces::NurbsSurface<Interval>,
    cell: &PatchCell,
) -> Option<[(f64, f64); 3]> {
    let ends = |s: [Interval; 3]| Some([s[0].ends()?, s[1].ends()?, s[2].ends()?]);
    let (s_u, s_v) = ends(cell.s_u).zip(ends(cell.s_v))?;
    let corner = net
        .ders(Interval::point(cell.u.0), Interval::point(cell.v.0))
        .point;
    let corner = ends(corner.to_array())?;
    let (du, dv) = (cell.u.1 - cell.u.0, cell.v.1 - cell.v.0);
    Some([0, 1, 2].map(|i| {
        let (c, su, sv) = (corner[i], s_u[i], s_v[i]);
        (
            c.lo() + (su.lo() * du).min(0.0) + (sv.lo() * dv).min(0.0),
            c.hi() + (su.hi() * du).max(0.0) + (sv.hi() * dv).max(0.0),
        )
    }))
}

/// The distance from `p` to the box `place`, `0` where there is none or it
/// reads NaN.
fn box_distance(place: Option<[(f64, f64); 3]>, p: geom_core::Point3<f64>) -> f64 {
    let Some([x, y, z]) = place else {
        return 0.0;
    };
    let gap = |(lo, hi): (f64, f64), q: f64| (lo - q).max(q - hi).max(0.0);
    let g = [gap(x, p.x), gap(y, p.y), gap(z, p.z)];
    let d = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    if d.is_nan() { 0.0 } else { d }
}

/// **How finely [`window_normal_turn`] cuts a chart's span cells into
/// pieces**, the quotient statement's on each
/// ([`crate::patch_bound::SpanCells::cut`]). Each resolution's
/// cells enclose the chart; a finer one encloses it more tightly, at more
/// cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellResolution {
    /// One piece per span cell.
    Span,
    /// Four pieces per span direction.
    Quarters,
    /// Eight pieces per span direction.
    Eighths,
    /// Sixteen, the patch bound's own count for a rational chart
    /// ([`crate::patch_bound::RATIONAL_CERT_SPLITS`]).
    Sixteenths,
}

impl CellResolution {
    /// **The ladder a reader climbs**, coarsest first: each rung's cells
    /// cost more than the last's and enclose the chart more tightly, so
    /// a reading the coarser cells carry never pays for the finer. It
    /// stops short of [`Self::Sixteenths`], whose cells cost a validation
    /// seconds on a sweep's wall for spans the eighths do not already
    /// carry.
    pub const LADDER: [Self; 3] = [Self::Span, Self::Quarters, Self::Eighths];

    /// The pieces per span direction.
    const fn splits(self) -> usize {
        match self {
            Self::Span => 1,
            Self::Quarters => 4,
            Self::Eighths => 8,
            Self::Sixteenths => crate::patch_bound::RATIONAL_CERT_SPLITS,
        }
    }
}

/// A chart's interior crease values, each the point a carrier's knot is.
fn crease_points(knots: &geom_core::spline::Knots<Interval>) -> Vec<f64> {
    knots
        .crease_values()
        .iter()
        .map(|k| certified_lo(*k))
        .collect()
}

/// A chart's data, bit for bit: its degrees, knots, control points and
/// weights, each number both its bracket's ends, the key every memo of a
/// reading of it is held under. A bracket that does not certify is NaN at
/// both, whatever its ends.
fn chart_key(net: &geom::surfaces::NurbsSurface<Interval>) -> Vec<u64> {
    let (ku, kv) = (net.knot_values_u(), net.knot_values_v());
    let ends = crate::memo::ends_bits;
    let mut key = vec![
        ku.degree() as u64,
        kv.degree() as u64,
        ku.values().len() as u64,
    ];
    key.extend(ku.values().iter().chain(kv.values()).flat_map(|&k| ends(k)));
    key.extend(
        net.control()
            .iter()
            .flat_map(|p| [p.x, p.y, p.z])
            .chain(net.held_weights().iter().copied())
            .flat_map(ends),
    );
    key
}

/// How finely [`chart_arm_cells`] cuts a chart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArmCells {
    /// As [`crate::patch_bound::cells_across_creases`]: an integral
    /// chart's spans whole, and a rational chart's in
    /// [`crate::patch_bound::RATIONAL_CERT_SPLITS`] pieces a direction.
    OwnCount,
    /// Every span in that many pieces a direction.
    Refined,
}

/// A chart's cells held under a key, each beside what an arm reads of it at
/// any point; `None` where the patch bound refused it.
type WholeCells = Option<std::rc::Rc<Vec<ArmCell>>>;

/// **A chart's cell as an arm reads it**: with what of the reading is the
/// cell's own, whatever the point, read when an arm first asks it.
#[derive(Clone)]
struct ArmCell {
    cell: PatchCell,
    /// [`cell_box`].
    place: core::cell::OnceCell<Option<[(f64, f64); 3]>>,
    /// [`cell_bend`].
    bend: core::cell::OnceCell<Option<f64>>,
}

impl ArmCell {
    fn of(cell: PatchCell) -> Self {
        Self {
            cell,
            place: core::cell::OnceCell::new(),
            bend: core::cell::OnceCell::new(),
        }
    }

    fn distance(
        &self,
        net: &geom::surfaces::NurbsSurface<Interval>,
        p: geom_core::Point3<f64>,
    ) -> f64 {
        box_distance(*self.place.get_or_init(|| cell_box(net, &self.cell)), p)
    }

    fn bend(&self) -> Option<f64> {
        *self.bend.get_or_init(|| cell_bend(&self.cell))
    }
}

type CellMemo<V> = core::cell::RefCell<crate::memo::Memo<Vec<u64>, V>>;

/// The bytes each memo of a chart's cells holds on a thread: a thousand
/// or so rational span cells, at 256 [`PatchCell`]s each. The map's own
/// table is not weighed, a sixteenth more under the lightest entries.
// work-bound: unspendable — no loop: the size of a memo, past which cells are read again
const CELLS_ROOM: usize = 256 << 20;

/// The bytes of an entry's key and cells.
fn cells_weight<C>(key: &Vec<u64>, cells: &std::rc::Rc<Vec<C>>) -> usize {
    size_of::<(Vec<u64>, std::rc::Rc<Vec<C>>)>()
        + key.capacity() * size_of::<u64>()
        + size_of::<(usize, usize, Vec<C>)>()
        + cells.capacity() * size_of::<C>()
}

std::thread_local! {
    /// A chart's cells: one that refuses weighs its numbers.
    static ARM_CELLS: CellMemo<WholeCells> =
        core::cell::RefCell::new(crate::memo::Memo::weighing(CELLS_ROOM, |key, cells| {
            cells.as_ref().map_or_else(
                || size_of::<(Vec<u64>, WholeCells)>() + key.capacity() * size_of::<u64>(),
                |cells| cells_weight(key, cells),
            )
        }));
    static SPAN_CELL_CELLS: CellMemo<std::rc::Rc<Vec<PatchCell>>> =
        core::cell::RefCell::new(crate::memo::Memo::weighing(CELLS_ROOM, cells_weight));
}

/// How often this thread bounded a chart's cells whole
/// ([`chart_arm_cells`]) and one span cell's ([`span_cell_cells`]), and how
/// often it asked for the first, held or not.
#[cfg(test)]
pub(crate) fn cells_bounded() -> [u64; 3] {
    let (held, whole) = crate::memo::counts(&ARM_CELLS);
    [whole, crate::memo::counts(&SPAN_CELL_CELLS).1, held + whole]
}

/// A chart's cells cut as `cut` says, `None` where the patch bound
/// refuses it: through a thread-local memo keyed by the chart
/// ([`chart_key`]) and the cut, so a chart read at each of its vertices
/// and beside each of its edges is bounded once. A pure function of the
/// key ([`crate::memo`]): the bound reads the chart's numbers and no
/// tolerance, and every scalar reads it at the chart's brackets. Two
/// things of a number are not in the key, and neither reaches an answer:
/// the ends of one that does not certify, since no cell it reaches
/// certifies, and the decoration of one that does, since a cell is asked
/// only whether it certifies.
fn chart_arm_cells(net: &geom::surfaces::NurbsSurface<Interval>, cut: ArmCells) -> WholeCells {
    let mut key = chart_key(net);
    key.push(u64::from(cut == ArmCells::Refined));
    crate::memo::read(&ARM_CELLS, key, || {
        match cut {
            ArmCells::OwnCount => crate::patch_bound::cells_across_creases(net),
            ArmCells::Refined => {
                crate::patch_bound::cells_refined(net, crate::patch_bound::RATIONAL_CERT_SPLITS)
            }
        }
        .ok()
        .map(|cells| std::rc::Rc::new(cells.into_iter().map(ArmCell::of).collect()))
    })
}

/// The cells of the span cell `cell` of `chart` at `resolution`
/// ([`SpanCells::cut`]): through a bounded thread-local memo keyed by what
/// the cut reads and no more ([`SpanCells::key`]), so a span cell read
/// beside each edge of the chart, at each validation, is cut once, one no
/// window meets never is, and an entry's size is one window's, however long
/// the chart is. A pure function of the key ([`crate::memo`]).
fn span_cell_cells(
    chart: &SpanCells<'_>,
    resolution: CellResolution,
    cell: (usize, usize),
) -> std::rc::Rc<Vec<PatchCell>> {
    let splits = resolution.splits();
    crate::memo::read(&SPAN_CELL_CELLS, chart.key(splits, cell), || {
        std::rc::Rc::new(chart.cut(splits, cell))
    })
}

/// The cells of each of `at`'s span cells at `resolution`
/// ([`span_cell_cells`]).
fn cells_at<'a>(
    chart: &SpanCells<'_>,
    resolution: CellResolution,
    at: impl IntoIterator<Item = &'a crate::patch_bound::SpanCell>,
) -> Vec<std::rc::Rc<Vec<PatchCell>>> {
    at.into_iter()
        .map(|&(at, ..)| span_cell_cells(chart, resolution, at))
        .collect()
}

/// **How far the chart's unit normal turns over a chain of `windows`**
/// (`[u_lo, u_hi, v_lo, v_hi]`, each meeting the next), in radians: a
/// certified upper bound on the angle between the chart's normals at any
/// two points of the windows, the sum of each window's, read off the
/// chart's cells.
///
/// A window is a box, so the chart's straight segment between any two
/// of its points stays in it, and the chart carries that segment to a
/// path on the surface no longer than `sup‖S_u‖·Δu + sup‖S_v‖·Δv` over
/// the box's widths (each cell's [`PatchCell::s_u_sup`] and
/// [`PatchCell::s_v_sup`]). Along the path the unit normal turns at most
/// at the largest principal curvature's magnitude per metre (the shape
/// operator's norm, each cell's principal range, [`cell_curvature`]), so
/// the turn is at most their product, the largest over the cells that
/// meet the window, rounded up.
///
/// The windows are the knot domain's: one past a closed channel's seam is
/// its caller's to name there ([`crate::chart_cover::windows_in_domain`]).
/// The cells are the quotient statement's on each span cell the window
/// meets, cut at `resolution` ([`CellResolution`]), each span cell's
/// through a memo ([`span_cell_cells`]).
///
/// `None` where a window has no bound: one that does not meet the cells'
/// domain, one a crease value of the chart's knots lies in (the normal is
/// not continuous across it), one meeting a cell whose curvature or
/// speed the bound refuses, or one not finite; and where the patch bound
/// refuses the chart.
pub(crate) fn window_normal_turn(
    net: &geom::surfaces::NurbsSurface<Interval>,
    windows: &[[f64; 4]],
    resolution: CellResolution,
) -> Option<f64> {
    let chart = SpanCells::of(net).ok()?;
    let span_cells = chart.cells();
    let (crease_u, crease_v) = (
        crease_points(net.knot_values_u()),
        crease_points(net.knot_values_v()),
    );
    let domain = span_cells.iter().fold(
        [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ],
        |[u0, u1, v0, v1], &(_, u, v)| [u0.min(u.0), u1.max(u.1), v0.min(v.0), v1.max(v.1)],
    );
    let up = certified_hi;
    let point = |x: f64| Interval::from_bounds(x, x);
    windows
        .iter()
        .map(|&[u_lo, u_hi, v_lo, v_hi]| {
            // The box is clipped to the domain, which holds every point of
            // the chart a window names (an image past a closed chart's
            // seam is named in the domain first,
            // `chart_cover::windows_in_domain`): a box past it by its own
            // rounding holds no point of the image there. A box that does
            // not meet the domain is read off the chart, which no cell
            // covers.
            let (u_lo, u_hi, v_lo, v_hi) = (
                u_lo.max(domain[0]),
                u_hi.min(domain[1]),
                v_lo.max(domain[2]),
                v_hi.min(domain[3]),
            );
            let creased = |c: &[f64], lo: f64, hi: f64| c.iter().any(|&k| lo <= k && k <= hi);
            #[allow(clippy::neg_cmp_op_on_partial_ord)]
            let empty = !(u_lo <= u_hi && v_lo <= v_hi);
            if empty || creased(&crease_u, u_lo, u_hi) || creased(&crease_v, v_lo, v_hi) {
                return None;
            }
            let meets = |u: (f64, f64), v: (f64, f64)| {
                u.0 <= u_hi && u.1 >= u_lo && v.0 <= v_hi && v.1 >= v_lo
            };
            let met = span_cells.iter().filter(|&&(_, u, v)| meets(u, v));
            let cells = cells_at(&chart, resolution, met);
            // The largest principal curvature's magnitude, and the
            // largest speeds along each chart direction, over the cells.
            let (mut bend, mut s_u, mut s_v) = (0.0, 0.0, 0.0);
            for cell in cells
                .iter()
                .flat_map(|c| c.iter())
                .filter(|c| meets(c.u, c.v))
            {
                let (lo, hi) = cell_curvature(cell)?;
                bend = max_bound(bend, max_bound(-lo, hi));
                s_u = max_bound(s_u, cell.s_u_sup);
                s_v = max_bound(s_v, cell.s_v_sup);
            }
            let widths = [up(point(u_hi) - point(u_lo)), up(point(v_hi) - point(v_lo))];
            let path = up(point(s_u) * point(widths[0]) + point(s_v) * point(widths[1]));
            let turn = up(point(bend) * point(path));
            turn.is_finite().then_some(turn)
        })
        .try_fold(0.0, |sum, turn| Some(add_up(sum, turn?)))
}

/// **Which sides of a chart's line are read** ([`BesideLine`]). A line at an
/// end of the chart's domain has the chart at one side only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineSides {
    /// Both.
    Both,
    /// Where the coordinate that the line holds is greater.
    Above,
    /// Where it is less.
    Below,
}

/// **A strip of a chart beside one of its lines**: the stretch `run` of
/// `line`, low end first, and what the surface holds within the length
/// `within` of it, at `sides`.
#[derive(Clone, Copy, Debug)]
pub struct BesideLine<T> {
    /// The line.
    pub line: crate::ChartLine<T>,
    /// The stretch of it, in the coordinate that moves along it.
    pub run: (T, T),
    /// The sides read.
    pub sides: LineSides,
    /// How far to each of them, a length on the surface.
    pub within: f64,
}

/// **A lower bound on the radius the chart bends at beside a line**: the
/// reciprocal of a certified upper bound on the principal curvatures'
/// magnitude everywhere in the strip ([`BesideLine`]), `f64::MAX` where the
/// chart is flat there.
///
/// The strip is a length on the surface, and the cells say how wide that is in
/// the chart. A path at unit speed crosses the line's coordinate at
/// `‖S_y‖·|sin|/‖S_x × S_y‖` at most, for `x` the coordinate the line holds and
/// `y` the other, so it covers at most `sup‖S_y‖/inf‖S_x × S_y‖` per metre over
/// the cells it stays in. (`1/‖S_x‖` is that rate only where the two directions are
/// square to each other: on a skew chart its lines stand nearer than that.) The
/// strip is widened by that until it meets no
/// further cell: a path from the line no longer than `within` then never
/// leaves the cells read across the line. Along it the cells read are the
/// run's own, and what lies past the run's ends is not bounded.
///
/// The run is cut to the knot domain, as [`window_normal_turn`] cuts a window.
///
/// `None` where there is no bound: a strip that runs past an end of the domain
/// at a side it is asked for (all of it, at the outer side of a line at the
/// domain's end), one that a crease value of the chart's knots lies
/// in or that meets the run, one that meets a cell whose curvature the bound
/// refuses or whose area it does not show past zero, or one not finite; and
/// where the patch bound refuses the chart.
pub(crate) fn bend_radius_beside(
    net: &geom::surfaces::NurbsSurface<Interval>,
    strip: &BesideLine<Ends>,
    resolution: CellResolution,
) -> Option<f64> {
    let chart = SpanCells::of(net).ok()?;
    let span_cells = chart.cells();
    let creases = [
        crease_points(net.knot_values_u()),
        crease_points(net.knot_values_v()),
    ];
    let across = match strip.line.axis {
        crate::ssi::ChartAxis::U => 0,
        crate::ssi::ChartAxis::V => 1,
    };
    let along = 1 - across;
    let domain = span_cells.iter().fold(
        [(f64::INFINITY, f64::NEG_INFINITY); 2],
        |[u, v], &(_, a, b)| [(u.0.min(a.0), u.1.max(a.1)), (v.0.min(b.0), v.1.max(b.1))],
    );
    let creased =
        |axis: usize, (lo, hi): (f64, f64)| creases[axis].iter().any(|&k| lo <= k && k <= hi);
    let run = (
        strip.run.0.lo().max(domain[along].0),
        strip.run.1.hi().min(domain[along].1),
    );
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    let empty = !(run.0 <= run.1);
    if empty || creased(along, run) {
        return None;
    }
    let (at, ends) = (strip.line.value, domain[across]);
    // The strip `width` of the chart to each side asked for. A side that is not
    // stops at the line, and at the domain's end where that is the line.
    let strip_at = |width: f64| {
        let below = || -add_up(-at.lo(), width);
        let above = || add_up(at.hi(), width);
        let (lo, hi) = match strip.sides {
            LineSides::Both => (below(), above()),
            LineSides::Above => (at.lo().max(ends.0), above()),
            LineSides::Below => (below(), at.hi().min(ends.1)),
        };
        (ends.0 <= lo && lo <= hi && hi <= ends.1).then_some((lo, hi))
    };
    let mut width = 0.0;
    // A turn that is not the last meets a cell that the one before did not.
    loop {
        let held = strip_at(width)?;
        if creased(across, held) {
            return None;
        }
        let meets = |u: (f64, f64), v: (f64, f64)| {
            let cell = [u, v];
            // A cell that ends at the line is at a side of it.
            let at_a_side = match strip.sides {
                LineSides::Both => true,
                LineSides::Above => cell[across].1 > held.0,
                LineSides::Below => cell[across].0 < held.1,
            };
            at_a_side
                && [(across, held), (along, run)]
                    .into_iter()
                    .all(|(axis, (lo, hi))| cell[axis].0 <= hi && cell[axis].1 >= lo)
        };
        let met = span_cells.iter().filter(|&&(_, u, v)| meets(u, v));
        let (mut bend, mut crossed) = (0.0, 0.0);
        let mut read = false;
        for cell in cells_at(&chart, resolution, met)
            .iter()
            .flat_map(|c| c.iter())
            .filter(|c| meets(c.u, c.v))
        {
            read = true;
            let (lo, hi) = cell_curvature(cell)?;
            bend = max_bound(bend, max_bound(-lo, hi));
            let other = [cell.s_u_sup, cell.s_v_sup][along];
            crossed = max_bound(crossed, div_up(other, cell.m_inf));
        }
        let wide = certified_hi(
            Interval::from_bounds(strip.within, strip.within)
                * Interval::from_bounds(crossed, crossed),
        );
        // A line at the domain's end has no cell at its outer side.
        if !(read && wide.is_finite() && bend.is_finite()) {
            return None;
        }
        if wide <= width {
            return Some(if bend > 0.0 {
                div_down(1.0, bend).min(f64::MAX)
            } else {
                f64::MAX
            });
        }
        width = wide;
    }
}

/// Meter 2, whole patch: the certified curvature range and the
/// folding-side headroom for this `d` (module docs).
///
/// A cell whose normal is not certifiably non-degenerate contributes
/// an unbounded range — meter 1 is the predicate that names that
/// case, and it runs first.
pub fn patch_collapse(cells: &[PatchCell], d: f64) -> PatchCollapse {
    let (kappa_lo, kappa_hi) = patch_curvature(cells);
    // The fold is `1 − d·κ = 0`. For `d > 0` only positive κ folds;
    // for `d < 0` only negative κ does. `κ⁺` is the folding-side
    // curvature magnitude, and `1/κ⁺` the critical distance.
    let k_fold = if d > 0.0 {
        kappa_hi.max(0.0)
    } else {
        (-kappa_lo).max(0.0)
    };
    // An unbounded `κ⁺` is a cell whose curvature could not be read,
    // not a fold at zero distance: its headroom is the poisoned margin
    // the predicate escalates on, never a sign-certain refusal.
    let reach = if !k_fold.is_finite() {
        f64::NAN
    } else if k_fold > 0.0 {
        (1.0 / k_fold).next_down()
    } else {
        f64::INFINITY
    };
    PatchCollapse {
        kappa_lo,
        kappa_hi,
        reach,
        headroom: reach - d.abs(),
    }
}

/// Both door meters, over the refinement ladder (module docs): the
/// first rung on which BOTH certify wins, and its readings are what
/// the certificate carries. A rung that fails escalates to the next;
/// the finest rung's refusal is returned as the door's.
///
/// # Errors
///
/// [`MeterError`] from the finest rung tried, or the patch-bound
/// assembly's own refusal.
pub fn meter_patch(
    base: &geom::surfaces::NurbsSurface<f64>,
    d: f64,
    band: Band,
) -> Result<(PatchRegularity, PatchCollapse), MeterResult> {
    // One rung: a patch-bound refusal ends the ladder (the outer
    // `Result`); a meter's verdict is the rung's own (the inner one).
    let rung = |splits| -> Result<Result<(PatchRegularity, PatchCollapse), MeterError>, _> {
        let cells = patch_cells_refined(base, splits).map_err(MeterResult::PatchBound)?;
        let reg = patch_regularity(&cells);
        let coll = patch_collapse(&cells, d);
        Ok(offset_normal_floor(&reg, band)
            .and_then(|()| offset_curvature_headroom(&coll, band))
            .map(|()| (reg, coll)))
    };
    // The ladder is a non-empty array, so this pattern is irrefutable
    // and the finest rung's verdict is the answer by construction.
    let [coarser @ .., finest] = OFFSET_METER_LADDER;
    for splits in coarser {
        if let Ok(readings) = rung(splits)? {
            return Ok(readings);
        }
    }
    rung(finest)?.map_err(MeterResult::Meter)
}

/// What [`meter_patch`] refuses with: a meter's own verdict, or the
/// patch-bound assembly's structural refusal underneath it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeterResult {
    /// A meter refused (or escalated) at the finest rung tried.
    Meter(MeterError),
    /// The per-cell assembly could not be built at all.
    PatchBound(PatchBoundError),
}

/// **`offset_curvature_headroom`** — the collapse predicate (module
/// docs). Margin: `reach − |d|` in metres, the distance between the
/// requested offset and the patch's certified fold radius on the
/// folding side; classified against the run's linear band.
///
/// # Errors
///
/// [`MeterError::CurvatureHeadroom`] when the margin is certifiably
/// at or below zero, [`MeterError::Escalated`] when it lands in the
/// ambiguity band or is refused.
pub fn offset_curvature_headroom(coll: &PatchCollapse, band: Band) -> Result<(), MeterError> {
    let meter = Meter::CurvatureHeadroom;
    let decided = decide_reported(meter, Margin::of(coll.headroom), band).map_err(|source| {
        MeterError::Escalated {
            meter,
            source: source.erased(),
        }
    })?;
    match Refused::of(decided, band) {
        None => Ok(()),
        Some(verdict) => Err(MeterError::CurvatureHeadroom {
            reach: coll.reach,
            kappa: (coll.kappa_lo, coll.kappa_hi),
            verdict,
        }),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use geom::surfaces::NurbsSurface;
    use geom_core::MarginDiag;
    use geom_core::predicate::COINCIDENCE_RECOURSE;
    use geom_core::scalar_map::Included as _;

    use super::*;
    use crate::recourse::Classified;

    const SPLIT: &str = "Recourse: split the face clear of any pole, cusp or pinch";
    const DISTANCE: &str =
        "Recourse: use an offset distance of smaller magnitude, or offset to the other side";
    const REPORT: &str = "; if it has none, this may indicate a kernel bug worth reporting";
    const UNREAD: &str = "; an unreadable margin may indicate a kernel bug worth reporting";
    const UNREAD_AT_REST: &str =
        "; an unreadable margin may indicate a kernel or file defect worth reporting";

    /// `K = 10`: a margin `m` passes at every tolerance below `m/10`.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn zero(meter: Meter, margin: f64) -> Refused {
        Refused::Zero(Classified {
            margin: MarginDiag::value(margin),
            band: band(),
            predicate: meter.erased(),
        })
    }

    fn negative(margin: f64) -> Refused {
        Refused::Negative {
            margin: MarginDiag::value(margin),
        }
    }

    /// `floor` is twice the thinness `m` and the lever is 2, so a
    /// payload that rendered one number for the other would read
    /// differently.
    fn floor_of(m: f64, verdict: Refused) -> MeterError {
        MeterError::NormalFloor {
            floor: 2.0 * m,
            speed_lever: 2.0,
            verdict,
        }
    }

    fn floor_zero(m: f64) -> MeterError {
        floor_of(m, zero(Meter::NormalFloor, m))
    }

    fn headroom(verdict: Refused) -> MeterError {
        MeterError::CurvatureHeadroom {
            reach: 1e-3,
            kappa: (-1e3, 0.0),
            verdict,
        }
    }

    fn escalated(meter: Meter, margin: MarginDiag) -> MeterError {
        MeterError::Escalated {
            meter,
            source: Indeterminate {
                margin,
                band: band(),
                predicate: meter.erased(),
                terminal_sliver: false,
            },
        }
    }

    /// Every arm of both meters ends in its decision's one recourse,
    /// pinned whole at a build and at rest (D4 ¶1 (i)/(iv)): the lever
    /// on every arm; the conditional tighten, valued at `m/K`, only on
    /// a band-decided arm whose margin is positive (a zero verdict
    /// inside the band, or an undecided margin); the lever alone
    /// straddling zero; the report clause on a floor that shows no size —
    /// zero, in band on the refused side, or sign-certain, at a build and
    /// at rest alike — which no tolerance resolves, and where the
    /// decision has none, the lever alone there;
    /// and a poisoned margin keeps the lever and says what it may mean.
    /// Read with another lever, each ending keeps its shape and swaps the
    /// lever alone.
    #[test]
    fn each_meter_arm_ends_in_its_decisions_recourse() {
        let straddle = MarginDiag::enclosure(-2e-9, 4e-9);
        let rows: [(MeterError, String); 16] = [
            (
                floor_zero(5e-10),
                format!(
                    "{SPLIT}, or, if this thinness is intended, tighten the tolerance below \
                     5e-11 m"
                ),
            ),
            (floor_zero(0.0), format!("{SPLIT}{REPORT}")),
            (floor_of(-1e-3, negative(-1e-3)), format!("{SPLIT}{REPORT}")),
            (
                escalated(Meter::NormalFloor, MarginDiag::value(5e-9)),
                format!(
                    "{SPLIT}, or, if this thinness is intended, tighten the tolerance below \
                     5e-10 m"
                ),
            ),
            (escalated(Meter::NormalFloor, straddle), SPLIT.to_owned()),
            (
                escalated(Meter::NormalFloor, MarginDiag::value(-5e-9)),
                format!("{SPLIT}{REPORT}"),
            ),
            (
                escalated(Meter::NormalFloor, MarginDiag::INVALID),
                format!("{SPLIT}{UNREAD}"),
            ),
            (
                headroom(zero(Meter::CurvatureHeadroom, 5e-10)),
                format!(
                    "{DISTANCE}, or, if this clearance is intended, tighten the tolerance below \
                     5e-11 m"
                ),
            ),
            (
                headroom(zero(Meter::CurvatureHeadroom, -5e-10)),
                DISTANCE.to_owned(),
            ),
            (
                headroom(zero(Meter::CurvatureHeadroom, 0.0)),
                DISTANCE.to_owned(),
            ),
            (headroom(negative(-1e-4)), DISTANCE.to_owned()),
            (
                escalated(Meter::CurvatureHeadroom, MarginDiag::value(5e-9)),
                format!(
                    "{DISTANCE}, or, if this clearance is intended, tighten the tolerance below \
                     5e-10 m"
                ),
            ),
            (
                escalated(Meter::CurvatureHeadroom, MarginDiag::enclosure(2e-9, 4e-9)),
                format!(
                    "{DISTANCE}, or, if this clearance is intended, tighten the tolerance below \
                     2e-10 m"
                ),
            ),
            (
                escalated(Meter::CurvatureHeadroom, straddle),
                DISTANCE.to_owned(),
            ),
            (
                escalated(Meter::CurvatureHeadroom, MarginDiag::value(-5e-9)),
                DISTANCE.to_owned(),
            ),
            (
                escalated(Meter::CurvatureHeadroom, MarginDiag::INVALID),
                format!("{DISTANCE}{UNREAD}"),
            ),
        ];
        for (error, want) in rows {
            for reading in [Reading::Build, Reading::AtRest] {
                // A poisoned margin's note names the file at rest.
                let want = match (reading, &error) {
                    (Reading::AtRest, MeterError::Escalated { meter, source })
                        if source.margin.is_invalid() =>
                    {
                        match meter {
                            Meter::NormalFloor => format!("{SPLIT}{UNREAD_AT_REST}"),
                            Meter::CurvatureHeadroom => format!("{DISTANCE}{UNREAD_AT_REST}"),
                        }
                    }
                    _ => want.clone(),
                };
                assert_eq!(error.ending(reading), want, "{error:?} at {reading:?}");
                let text = error.render(reading);
                assert_eq!(text, format!("{error}. {want}"), "{reading:?}");
                assert_eq!(text.matches("Recourse:").count(), 1, "{text}");
                assert!(!text.contains(COINCIDENCE_RECOURSE), "{text}");
                let own = match error.meter() {
                    Meter::NormalFloor => SPLIT,
                    Meter::CurvatureHeadroom => DISTANCE,
                };
                let swapped = want.replacen(own, "Recourse: pull the lever", 1);
                assert_ne!(swapped, want, "{error:?}: the lever is not where it was");
                assert_eq!(
                    error.ending_with_lever("pull the lever", reading),
                    swapped,
                    "{error:?} at {reading:?}"
                );
                assert_eq!(
                    error.render_with_lever("pull the lever", reading),
                    format!("{error}. {swapped}"),
                    "{error:?} at {reading:?}"
                );
            }
        }
    }

    /// **An unreadable curvature escalates; it is not a fold.** No cell
    /// bounds the curvature here, so the folding side's `κ⁺` is
    /// unbounded: the meter escalates on a poisoned margin rather than
    /// refusing sign-certain on a reach of `−5e-324` m that no thinner
    /// offset could clear.
    #[test]
    fn an_unreadable_curvature_escalates_rather_than_folding() {
        for d in [0.1, -0.1] {
            let coll = patch_collapse(&[], d);
            assert!(coll.reach.is_nan(), "d = {d}: {coll:?}");
            let verdict = offset_curvature_headroom(&coll, band());
            assert!(
                matches!(
                    verdict,
                    Err(MeterError::Escalated {
                        meter: Meter::CurvatureHeadroom,
                        source,
                    }) if source.margin.is_invalid()
                ),
                "d = {d}: expected an escalation on a poisoned margin, got {verdict:?}"
            );
        }
    }

    /// Each definite payload pinned whole: the floor, the lever and the
    /// thinness each render as themselves, and the fold's lead follows
    /// its verdict.
    #[test]
    fn each_meter_payload_renders_its_own_numbers() {
        let rows = [
            (
                floor_zero(5e-10),
                "the face's normal is not shown non-zero (margin 5e-10 m, from its length 1e-9 m² \
                 per unit parameter area over speed 2 m)",
            ),
            (
                floor_zero(0.0),
                "the face's normal is not shown non-zero (margin 0 m, from its length 0 m² per \
                 unit parameter area over speed 2 m)",
            ),
            (
                headroom(zero(Meter::CurvatureHeadroom, 5e-10)),
                "the offset distance's magnitude is not shown below the face's curvature radius \
                 on its bending side, 0.001 m (margin 5e-10 m), so the result may fold",
            ),
            (
                headroom(negative(-1e-4)),
                "the offset distance's magnitude passes the face's curvature radius on its bending \
                 side, 0.001 m (margin -0.0001 m), so the result folds over itself",
            ),
        ];
        for (error, want) in rows {
            let text = error.to_string();
            assert_eq!(text, want);
            assert_eq!(
                crate::recourse::repeated_words(&text),
                Vec::<String>::new(),
                "a word said twice: {text}"
            );
        }
    }

    /// **The ruling's prohibitions, over every arm and reading.** No
    /// ending advises lowering or loosening the tolerance; every ending
    /// names its meter's lever first; and the tighten appears exactly on
    /// a band-decided arm whose margin a smaller tolerance passes (a
    /// zero verdict or an undecided margin, positive), never on a
    /// sign-certain arm, a margin on the refused side, at zero,
    /// straddling zero, or poisoned.
    #[test]
    fn no_meter_ending_lowers_or_tightens_where_the_ruling_forbids() {
        let mut rows = Vec::new();
        for meter in [Meter::NormalFloor, Meter::CurvatureHeadroom] {
            let lever = meter.decision().lever;
            let build = |m, verdict| match meter {
                Meter::NormalFloor => floor_of(m, verdict),
                Meter::CurvatureHeadroom => headroom(verdict),
            };
            for margin in [5e-10, 1e-10, 0.0, -0.0, -5e-10, -1e-3] {
                rows.push((build(margin, zero(meter, margin)), lever, margin > 0.0));
                rows.push((build(margin, negative(margin)), lever, false));
            }
            let escalations = [
                (MarginDiag::value(5e-9), true),
                (MarginDiag::enclosure(2e-9, 4e-9), true),
                (MarginDiag::enclosure(-2e-9, 4e-9), false),
                (MarginDiag::value(-5e-9), false),
                (MarginDiag::value(0.0), false),
                (MarginDiag::INVALID, false),
            ];
            for (margin, tightens) in escalations {
                rows.push((escalated(meter, margin), lever, tightens));
            }
        }
        for (error, lever, tightens) in rows {
            for reading in [Reading::Build, Reading::AtRest] {
                let ending = error.ending(reading);
                assert!(
                    ending.starts_with(&format!("Recourse: {lever}")),
                    "{error:?} at {reading:?} lacks its lever: {ending}"
                );
                for word in ["lower", "loosen"] {
                    assert!(!ending.contains(word), "{error:?}: {ending}");
                }
                assert_eq!(
                    ending.contains("tighten"),
                    tightens,
                    "{error:?} at {reading:?}: {ending}"
                );
            }
        }
    }

    /// Each meter carries its classified verdict, margin and band
    /// together: a margin inside the zero band refuses as
    /// [`Refused::Zero`], a definitely negative one as
    /// [`Refused::Negative`], and a positive one passes.
    #[test]
    fn each_meter_carries_its_verdict() {
        let band = band();
        // A lever of 2 makes the thinness half the floor, so a door that
        // put one where the other belongs reads differently.
        let reg = |floor| PatchRegularity {
            floor,
            sup: 4.0,
            speed_u: SupSpeed::new(2.0),
            speed_v: SupSpeed::new(1.0),
            sine_floor: floor / 2.0,
            cells: 1,
        };
        let coll = |headroom| PatchCollapse {
            kappa_lo: -1e3,
            kappa_hi: 0.0,
            reach: 1e-3,
            headroom,
        };
        let verdict = |e: MeterError| match e {
            MeterError::NormalFloor { verdict, .. }
            | MeterError::CurvatureHeadroom { verdict, .. } => Some(verdict),
            MeterError::Escalated { .. } => None,
        };
        for floor in [0.0, 1e-9] {
            let got = offset_normal_floor(&reg(floor), band).unwrap_err();
            assert_eq!(
                got,
                MeterError::NormalFloor {
                    floor,
                    speed_lever: 2.0,
                    verdict: zero(Meter::NormalFloor, floor / 2.0),
                },
                "{floor}"
            );
        }
        assert!(offset_normal_floor(&reg(1.0), band).is_ok());
        for (margin, want) in [
            (5e-10, zero(Meter::CurvatureHeadroom, 5e-10)),
            (-5e-10, zero(Meter::CurvatureHeadroom, -5e-10)),
            (-1e-3, negative(-1e-3)),
        ] {
            let got = offset_curvature_headroom(&coll(margin), band).unwrap_err();
            assert_eq!(verdict(got), Some(want), "{margin}");
        }
        assert!(offset_curvature_headroom(&coll(1e-3), band).is_ok());
        let escalation = offset_curvature_headroom(&coll(5e-9), band).unwrap_err();
        assert!(
            matches!(
                escalation,
                MeterError::Escalated {
                    meter: Meter::CurvatureHeadroom,
                    ..
                }
            ),
            "{escalation:?}"
        );
    }

    /// **A window's normal turn holds the normal's turn along both chart
    /// directions, at either curvature's sign** ([`window_normal_turn`]).
    /// The chart `z = a(u − ½)² + b(v − ½)²` over the unit square, with
    /// `x = u` and `y = v`, bends at `2a` along `u` and `2b` along `v`:
    /// saddles with `|a|, |b|` of `1` and `¼` (or `¼` and `1`) and
    /// opposite signs, and troughs with one of them zero, each either way
    /// up. A box long in `u` and one long in `v`, each with both widths
    /// nonzero, each read a turn that holds the angle between the normals
    /// at the box's long ends. Red under a path that drops either
    /// direction's term, and, on a trough bent downward (whose greater
    /// principal curvature is enclosed at zero, as the saddle's is not
    /// tightly enough), under a bend that keeps only the greater
    /// curvature and not the lesser's magnitude.
    #[test]
    fn a_windows_normal_turn_holds_the_saddles_turn_both_ways() {
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        // `(u − ½)²`'s quadratic Bernstein coefficients.
        let c = [0.25, -0.25, 0.25];
        for (a, b) in [
            (-1.0, 0.25),
            (1.0, -0.25),
            (0.25, -1.0),
            (-0.25, 1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (0.0, 1.0),
        ] {
            let control = (0..3)
                .flat_map(|i| {
                    (0..3).map(move |j| {
                        let (u, v) = (f64::from(i) / 2.0, f64::from(j) / 2.0);
                        geom_core::Point3::new(u, v, a * c[i as usize] + b * c[j as usize])
                    })
                })
                .collect();
            let net = geom::surfaces::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap();
            let normal = |u: f64, v: f64| {
                let n = geom_core::Vec3::new(-2.0 * a * (u - 0.5), -2.0 * b * (v - 0.5), 1.0);
                n / n.norm()
            };
            for [u_lo, u_hi, v_lo, v_hi] in [[0.1, 0.9, 0.45, 0.55], [0.45, 0.55, 0.1, 0.9]] {
                let (u_m, v_m) = ((u_lo + u_hi) / 2.0, (v_lo + v_hi) / 2.0);
                let read = if u_hi - u_lo > v_hi - v_lo {
                    normal(u_lo, v_m)
                        .dot(normal(u_hi, v_m))
                        .clamp(-1.0, 1.0)
                        .acos()
                } else {
                    normal(u_m, v_lo)
                        .dot(normal(u_m, v_hi))
                        .clamp(-1.0, 1.0)
                        .acos()
                };
                for resolution in CellResolution::LADDER {
                    let turn = window_normal_turn(
                        &net.included(),
                        &[[u_lo, u_hi, v_lo, v_hi]],
                        resolution,
                    )
                    .expect("a regular saddle's window is read");
                    assert!(
                        read <= turn,
                        "a {a}, b {b}, box {:?} at {resolution:?}: the normals turn {read} past {turn}",
                        [u_lo, u_hi, v_lo, v_hi]
                    );
                }
            }
        }
    }

    /// A quadratic section of knots `knots` through `control`, swept along
    /// `sweep`.
    fn swept_section(knots: &[f64], control: &[[f64; 2]], sweep: [f64; 3]) -> NurbsSurface<f64> {
        use geom_core::spline::KnotVector;
        let ends = |x: f64| core::iter::repeat_n(x, 3);
        let u = ends(0.0)
            .chain(knots.iter().copied())
            .chain(ends(1.0))
            .collect();
        let at = |[x, y]: [f64; 2], far: f64| {
            geom_core::Point3::new(x + far * sweep[0], y + far * sweep[1], far * sweep[2])
        };
        NurbsSurface::new(
            KnotVector::clamped(u, 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control
                .iter()
                .flat_map(|&p| [at(p, 0.0), at(p, 1.0)])
                .collect(),
            vec![1.0; 2 * control.len()],
        )
        .unwrap()
    }

    /// [`bend_radius_beside`] the column of `net` at `u`, all of it: the
    /// largest that a cut of the ladder shows.
    fn radius_beside(
        net: &NurbsSurface<f64>,
        u: f64,
        sides: LineSides,
        within: f64,
    ) -> Option<f64> {
        let ends = |x: f64| Bounds::ends(x).unwrap();
        let strip = BesideLine {
            line: crate::ChartLine {
                axis: crate::ssi::ChartAxis::U,
                value: ends(u),
            },
            run: (ends(0.0), ends(1.0)),
            sides,
            within,
        };
        let read = |cut| bend_radius_beside(&net.included(), &strip, cut);
        CellResolution::LADDER
            .into_iter()
            .filter_map(read)
            .reduce(f64::max)
    }

    /// **A radius bounds the bend at each side that it is asked for, as far
    /// as it is asked, and no further**: a section with a tight bend before
    /// its knot and a gentle one after it.
    #[test]
    fn a_radius_beside_a_line_is_read_at_the_sides_and_as_far_as_asked() {
        use LineSides::{Above, Below, Both};
        let net = swept_section(
            &[0.5],
            &[[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [3.0, 0.5]],
            [0.0, 0.0, 1.0],
        );
        // The least radius over the section's points within `within` of the
        // one at `u`, at the sides asked for.
        let least = |u: f64, sides: LineSides, within: f64| {
            let at = net.eval(u, 0.0);
            (0..=20_000)
                .map(|i| f64::from(i) / 20_000.0)
                .filter(|&w| (net.eval(w, 0.0) - at).norm() <= within)
                .filter(|&w| match sides {
                    Both => true,
                    Above => w > u || u == 0.0,
                    Below => w < u || u == 1.0,
                })
                .map(|w| {
                    let jet = net.ders(w, 0.0);
                    jet.du.norm().powi(3) / jet.du.cross(jet.duu).norm()
                })
                .fold(f64::INFINITY, f64::min)
        };
        let mut read = Vec::new();
        for (u, sides, within) in [
            (0.5, Below, 1e-2),
            (0.5, Above, 1e-2),
            (0.5, Both, 1e-2),
            (0.55, Both, 1e-2),
            (0.55, Both, 0.2),
            (0.0, Above, 1e-2),
            (1.0, Below, 1e-2),
        ] {
            let name = format!("at {u}, {sides:?}, within {within}");
            let got = radius_beside(&net, u, sides, within).expect(&name);
            let true_least = least(u, sides, within);
            assert!(
                got <= true_least && 4.0 * got >= true_least,
                "{name}: read {got}, the section's {true_least}"
            );
            read.push(got);
        }
        assert!(1.5 * read[0] < read[1], "the two sides differ: {read:?}");
        assert!(
            1.5 * read[4] < read[3],
            "the wider strip meets the tight bend: {read:?}"
        );
        for (u, sides, within) in [
            (0.0, Both, 1e-2),
            (1.0, Both, 1e-2),
            (0.0, Below, 1e-2),
            (0.5, Above, 1e2),
            (0.5, Both, f64::NAN),
        ] {
            let got = radius_beside(&net, u, sides, within);
            assert_eq!(got, None, "at {u}, {sides:?}, within {within}");
        }
    }

    /// **The strip is a length on the surface, on a skew chart too**: the two
    /// lines of the chart five thousandths of its coordinate apart stand half a
    /// thousandth apart in space, so a strip of one reaches past the other to
    /// where the wall bends, though a step along the coordinate alone is longer.
    #[test]
    fn a_strip_on_a_skew_chart_reaches_as_far_as_its_length() {
        let section = [[0.0, 0.0], [0.25, 0.0], [0.75, 0.0], [1.0, 0.25]];
        let at = 0.5 - 5e-3;
        for (sweep, flat) in [([0.0, 0.0, 1.0], true), ([10.0, 0.0, 1.0], false)] {
            let net = swept_section(&[0.5], &section, sweep);
            let got = radius_beside(&net, at, LineSides::Both, 1e-3).unwrap();
            assert_eq!(got > 1e3, flat, "swept along {sweep:?}: {got}");
        }
    }

    /// A wall ruled between two arcs that share some of their stations, on
    /// one placement of its stations over the knot rectangle.
    struct RuledWall {
        net: NurbsSurface<f64>,
        /// Whether the stations run along `u`.
        across_u: bool,
        /// Whether they run from its high end.
        high: bool,
    }

    /// The four charts of a wall ruled between two quadratic arcs, their
    /// stations along either axis and from either end, under `weights` (one
    /// per station, the same on both arcs). The arcs share each station
    /// that `shared` says.
    fn ruled_between(weights: [f64; 3], shared: [bool; 3]) -> Vec<RuledWall> {
        let a = [[0.1, 0.2, 0.3], [1.1, 0.2, 0.3], [2.0, 0.3, 0.9]];
        let b = [[0.1, 0.9, 0.2], [0.7, 1.0, 0.3], [1.2, 1.8, -0.4]];
        let kv = |p: usize| {
            let ends = |x: f64| core::iter::repeat_n(x, p + 1);
            geom_core::spline::KnotVector::clamped(ends(0.0).chain(ends(1.0)).collect(), p).unwrap()
        };
        let mut walls = Vec::new();
        for (across_u, high) in [(true, false), (true, true), (false, false), (false, true)] {
            let (nu, nv) = if across_u { (3, 2) } else { (2, 3) };
            let (mut control, mut held) = (Vec::new(), Vec::new());
            for (i, j) in (0..nu).flat_map(|i| (0..nv).map(move |j| (i, j))) {
                let (k, arc) = if across_u { (i, j) } else { (j, i) };
                let k = if high { 2 - k } else { k };
                let [x, y, z] = if arc == 0 || shared[k] { a[k] } else { b[k] };
                control.push(geom_core::Point3::new(x, y, z));
                held.push(weights[k]);
            }
            let net = NurbsSurface::new(kv(nu - 1), kv(nv - 1), control, held).unwrap();
            walls.push(RuledWall {
                net,
                across_u,
                high,
            });
        }
        walls
    }

    /// **Each cell of an integral chart is cut into its own pieces.** A wall
    /// of three by two span cells, no two alike: the pieces that
    /// [`FinerCells`] gives for a cell tile that cell, and are its cut; asked
    /// for a cell by another's place, it gives none.
    #[test]
    fn a_span_cell_is_cut_into_its_own_pieces() {
        use geom_core::{Point3, spline::KnotVector};
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.5, 3.0, 3.0, 3.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 3.0, 3.0, 3.0], 2).unwrap();
        let points = (0..20u32).map(|k| {
            let (i, j) = (f64::from(k / 4), f64::from(k % 4));
            Point3::new(i, j, (i * i * 0.3 + j * j * j * 0.1).sin())
        });
        let net = NurbsSurface::new(ku, kv, points.collect(), vec![1.0; 20])
            .unwrap()
            .included();
        let whole = chart_arm_cells(&net, ArmCells::OwnCount).unwrap();
        let chart = SpanCells::of(&net).unwrap();
        let finer = FinerCells::of(&net).unwrap();
        assert_eq!(whole.len(), 6);
        for (k, ArmCell { cell, .. }) in whole.iter().enumerate() {
            let pieces = finer.pieces(k, cell).unwrap();
            assert_eq!(pieces.len(), 16, "cell {k}");
            let hull = |side: fn(&PatchCell) -> (f64, f64)| {
                pieces
                    .iter()
                    .map(side)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |hull, s| {
                        (hull.0.min(s.0), hull.1.max(s.1))
                    })
            };
            assert_eq!((hull(|c| c.u), hull(|c| c.v)), (cell.u, cell.v), "cell {k}");
            let cut = chart.cut(CellResolution::Quarters.splits(), chart.cells()[k].0);
            assert_eq!(format!("{pieces:?}"), format!("{cut:?}"), "cell {k}");
            assert!(finer.pieces((k + 1) % 6, cell).is_none(), "cell {k}");
        }
    }

    /// **A ruled wall's collapsed corner bounds its curvature.** Each
    /// quarter of a wall ruled between two arcs from one point bounds its
    /// bend, the pieces beside the point too, on whichever side of the
    /// rectangle the point is, at uneven weights, where the arcs leave the
    /// point along one tangent, so that the ruling vanishes twice over, and
    /// where they meet again at their other end, so that it vanishes at
    /// both. The bound is no less than the bend at any point of the piece,
    /// down to a thousandth of it from the side, and no more than a hundred
    /// times the most there; and the divided frame holds the ruling, the
    /// area and the mixed partial's part along the normal, each over the
    /// factor. Red where the factor is not divided out (no bend is
    /// bounded), at one end alone where it vanishes at both, and where it is
    /// divided at wrong ratios.
    #[test]
    fn a_ruled_walls_collapsed_corner_bounds_its_curvature() {
        let from_a_point = [true, false, false];
        let along_a_tangent = [true, true, false];
        let a_lens = [true, false, true];
        for (weights, shared) in [from_a_point, along_a_tangent, a_lens]
            .into_iter()
            .flat_map(|shared| [([1.0; 3], shared), ([1.0, 0.6, 1.7], shared)])
        {
            for wall in ruled_between(weights, shared) {
                let RuledWall {
                    net,
                    across_u,
                    high,
                } = &wall;
                let lifted = net.included();
                let chart = SpanCells::of(&lifted).unwrap();
                let (at, ..) = chart.cells()[0];
                let cells = chart.cut(4, at);
                assert_eq!(cells.len(), 16);
                for cell in &cells {
                    let what = format!(
                        "across u {across_u}, high {high}, {weights:?}, {shared:?}, {:?} x {:?}",
                        cell.u, cell.v
                    );
                    let bend = cell_bend(cell);
                    assert!(bend.is_some(), "{what}: no bend");
                    let bend = bend.unwrap();
                    let mut most = 0.0_f64;
                    let along = |(lo, hi): (f64, f64), f: f64| lo + (hi - lo) * f;
                    let shares = [0.001, 0.1, 0.5, 0.9, 0.999];
                    let held = cell.divided.expect("a frame that does not vanish");
                    for (f, g) in shares.iter().flat_map(|&f| shares.map(move |g| (f, g))) {
                        let (u, v) = (along(cell.u, f), along(cell.v, g));
                        let jet = net.ders(u, v);
                        // The factor there, and what of the frame it divides.
                        let x = if *across_u { u } else { v };
                        let t = if *high { 1.0 - x } else { x };
                        let s = match shared {
                            [_, true, _] => t * t,
                            [_, _, true] => t * (1.0 - t),
                            _ => t,
                        };
                        let (k, ruling) = if *across_u { (1, jet.dv) } else { (0, jet.du) };
                        let cross = jet.du.cross(jet.dv);
                        let n = cross / cross.norm();
                        let centre = |ball: &Ball| {
                            let [x, y, z] = ball.centre.map(geom_core::interval::middle_of);
                            geom_core::Vec3::new(x, y, z)
                        };
                        // An evaluation at `f64`, over a small factor.
                        let slack = 1e-9 + 1e-14 / s;
                        let y = &held.frame[k];
                        assert!(
                            (ruling / s - centre(y)).norm() <= y.reach + slack,
                            "{what}: ruling"
                        );
                        // The normal's own error over the factor, times the
                        // mixed partial's length, is the slack here.
                        let (mixed, bends) = (jet.duv / s, &held.form[1]);
                        let off = (mixed - centre(bends)).dot(n).abs();
                        assert!(
                            off <= bends.reach + slack * (1.0 + mixed.norm()),
                            "{what}: mixed, {off}"
                        );
                        let area = cross.norm() / s;
                        assert!(
                            held.area.1 <= area + slack && area <= held.area.0 + slack,
                            "{what}: {area} outside {:?}",
                            held.area
                        );
                        let k = crate::shape_operator::max_principal_curvature(&jet);
                        assert!(k <= bend * (1.0 + 1e-6), "{what}: {k} past {bend}");
                        most = most.max(k);
                    }
                    assert!(bend <= 100.0 * most, "{what}: {bend} over {most}");
                }
            }
        }
    }

    /// **Only a side that is one exact point has its factor divided out.**
    /// Four walls each miss one condition the divided frame's statement is
    /// made under, and none is read in it:
    /// - the span's own end is not clamped, so a pair of equal controls
    ///   beside it leaves the ruling there as long as the next pair makes
    ///   it, and ranges with a factor divided out would not hold the wall's
    ///   curvature;
    /// - the pair at the side has unequal weights, so the difference of the
    ///   homogeneous rows holds a multiple of the point itself, and the
    ///   ruling is not that difference over the weight;
    /// - the pair parts along `z` alone;
    /// - the pair is two equal boxes, whose members part.
    ///
    /// Red where any of the four is let through.
    #[test]
    fn a_side_that_is_not_one_exact_point_is_not_divided() {
        let a = [
            [0.0, 0.1, 0.2],
            [1.0, -0.4, 0.6],
            [2.1, 0.3, -0.5],
            [2.9, 0.0, 0.4],
        ];
        let b = [
            [0.2, 1.0, 0.7],
            [1.2, 0.6, -0.8],
            [1.8, 1.5, 0.9],
            [3.1, 0.8, -0.6],
        ];
        // A wall whose arcs share station `at` but for `apart` along `z`,
        // that pair's coordinates boxes of half-width `h`.
        let wall = |knots: &[f64], at: usize, apart: f64, h: f64, pair: [f64; 2]| {
            let n = knots.len() - 3;
            let (mut control, mut weights) = (Vec::new(), Vec::new());
            for (arc, i) in (0..2).flat_map(|arc| (0..n).map(move |i| (arc, i))) {
                let mut p = if arc == 0 || i == at { a[i] } else { b[i] };
                if arc == 1 && i == at {
                    p[2] += apart;
                }
                let h = if i == at { h } else { 0.0 };
                let [x, y, z] = p.map(|c| Interval::from_bounds(c - h, c + h));
                control.push(geom_core::Point3::new(x, y, z));
                weights.push(Interval::point(if i == at { pair[arc] } else { 1.0 }));
            }
            let kv = |k: &[f64], p| {
                let kv = geom_core::spline::KnotVector::clamped(k.to_vec(), p).unwrap();
                geom_core::spline::Knots::from(kv).fixture_at(Interval::point)
            };
            NurbsSurface::new(kv(&[0.0, 0.0, 1.0, 1.0], 1), kv(knots, 2), control, weights).unwrap()
        };
        let one = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let two = [0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
        let read = |net: &NurbsSurface<Interval>, span: usize| {
            let chart = SpanCells::of(net).unwrap();
            let (at, ..) = chart.cells()[span];
            let cells = chart.cut(4, at);
            cells.iter().any(|c| c.divided.is_some())
        };
        assert!(read(&wall(&one, 0, 0.0, 0.0, [0.7; 2]), 0), "one point");
        // Its second span's controls start at the shared pair, inside the
        // knot vector.
        assert!(!read(&wall(&two, 1, 0.0, 0.0, [0.7; 2]), 1), "not clamped");
        assert!(!read(&wall(&one, 0, 0.0, 0.0, [0.7, 1.9]), 0), "weights");
        assert!(!read(&wall(&one, 0, 0.3, 0.0, [0.7; 2]), 0), "apart");
        assert!(!read(&wall(&one, 0, 0.0, 0.02, [0.7; 2]), 0), "boxes");
    }

    /// **A moving chart's turn holds every member's, and its arm is no
    /// longer than any member's.** The trough `z = a(u − ½)²` over the unit
    /// square, `a` anywhere in `[0.05, 0.1]`: over the box `u ∈ [0.1, 0.9]` a
    /// member's normals turn `2·atan(0.8a)`, and at the trough's middle its
    /// radius of curvature is `1/(2a)`. Red where the net is read at its
    /// brackets' low ends, whose turn is under the member's at `a = 0.1` and
    /// whose arm is over it, and where a wide net is read as none.
    #[test]
    fn a_moving_charts_turn_and_arm_bound_every_members() {
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let height = |a: f64, i: usize| a * [0.25, -0.25, 0.25][i];
        let trough = |a: f64| {
            let control = (0..9)
                .map(|k| {
                    let (u, v) = (0.5 * (k / 3) as f64, 0.5 * (k % 3) as f64);
                    geom_core::Point3::new(u, v, height(a, k / 3))
                })
                .collect();
            geom::surfaces::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9])
                .unwrap()
                .included()
        };
        let member = trough(0.1);
        let control = (0..9)
            .map(|k| {
                let p = member.control()[k];
                let ends = [height(0.05, k / 3), height(0.1, k / 3)];
                let z = Interval::from_bounds(ends[0].min(ends[1]), ends[0].max(ends[1]));
                geom_core::Point3::new(p.x, p.y, z)
            })
            .collect();
        let moving = geom::surfaces::NurbsSurface::new(
            member.knot_values_u().clone(),
            member.knot_values_v().clone(),
            control,
            member.held_weights().to_vec(),
        )
        .unwrap();
        for resolution in CellResolution::LADDER {
            let turn = window_normal_turn(&moving, &[[0.1, 0.9, 0.5, 0.5]], resolution)
                .expect("the moving trough's window is read");
            for a in [0.05_f64, 0.075, 0.1] {
                let read = 2.0 * (0.8 * a).atan();
                assert!(read <= turn, "a {a}, {resolution:?}: {read} past {turn}");
            }
        }
        let at = [0.5, 0.5, 0.0].map(|x| geom_core::Bounds::ends(x).unwrap());
        let arm = ChartArmCells::at_own_count(&moving)
            .and_then(|cells| cells.arm_outward(at, 0.0, geom_core::Bounds::ends(20.0).unwrap()))
            .expect("the moving trough has an arm");
        assert!(
            arm > 0.0 && arm <= 5.0,
            "past the member's at a = 0.1: {arm}"
        );
    }

    /// **A chart is bounded once, however often its arm is asked**: twelve
    /// asks at four points of one chart and of its copy at another
    /// address, integral and rational, bound its cells once, and each
    /// answer is the bits of one read over cells bounded for it alone. The
    /// span cells, a coarser cut of the integral chart, are cells of their
    /// own; a rational chart has the one cut. A chart apart in one control
    /// point's last bit is another chart. What is each cell's own is held
    /// from ask to ask too. Red where the arm bounds its
    /// chart, or places its cells, at every ask, where the cut or a control point is left out of
    /// the key, and where a rational chart is held twice.
    #[test]
    fn a_charts_arm_is_asked_often_and_its_cells_bounded_once() {
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let chart = |middle: f64, height: f64| {
            let control = (0..9)
                .map(|k| {
                    let (u, v) = (0.5 * (k / 3) as f64, 0.5 * (k % 3) as f64);
                    geom_core::Point3::new(u, v, height * [0.25, -0.25, 0.25][k / 3])
                })
                .collect();
            let weights = (0..9).map(|k| [1.0, middle, 1.0][k / 3]).collect();
            geom::surfaces::NurbsSurface::new(kv(), kv(), control, weights)
                .unwrap()
                .included()
        };
        let asks = [0.1, 0.4, 0.5, 0.9]
            .map(|u| [u, 0.5, 0.0].map(|x: f64| geom_core::Bounds::ends(x).unwrap()));
        let reach = geom_core::Bounds::ends(20.0).unwrap();
        for (what, middle, cuts) in [("integral", 1.0, 2), ("rational", 0.8, 1)] {
            crate::memo::clear(&ARM_CELLS);
            let derived = |before: (u64, u64)| {
                let now = crate::memo::counts(&ARM_CELLS);
                (now.0 - before.0, now.1 - before.1)
            };
            let before = crate::memo::counts(&ARM_CELLS);
            let read: Vec<f64> = (0..3)
                .flat_map(|_| {
                    let copy = chart(middle, 0.2);
                    asks.map(|p| chart_arm(&copy, p, reach).unwrap())
                })
                .collect();
            assert_eq!(derived(before), (11, 1), "{what}: twelve asks, one bound");
            let held = ChartArmCells::of(&chart(middle, 0.2)).unwrap();
            assert!(
                held.cells.iter().all(|cell| cell.place.get().is_some()),
                "{what}: where each cell is stays read from ask to ask"
            );
            crate::memo::clear(&ARM_CELLS);
            let fresh = ChartArmCells::of(&chart(middle, 0.2)).unwrap();
            for (k, &held) in read.iter().enumerate() {
                let fresh = fresh.arm_outward(asks[k % 4], 0.0, reach).unwrap();
                assert_eq!(held.to_bits(), fresh.to_bits(), "{what}: ask {k}");
            }

            crate::memo::clear(&ARM_CELLS);
            let before = crate::memo::counts(&ARM_CELLS);
            let one = chart(middle, 0.2);
            ChartArmCells::of(&one).unwrap();
            ChartArmCells::at_own_count(&one).unwrap();
            assert_eq!(derived(before).1, cuts, "{what}: its cuts");
            ChartArmCells::of(&chart(middle, 0.2_f64.next_up())).unwrap();
            assert_eq!(derived(before).1, cuts + 1, "{what}: another chart");
        }
    }

    /// **A span cell is held by what it reads, however long its chart is.**
    /// Two charts of eight spans a way, apart in one control point at the
    /// far corner: the cell at the near corner is cut once for both, and is
    /// what it reads alone; the cell at the far corner is cut for each. An
    /// entry of a chart of 64 spans weighs what one of 8 does. Red where the
    /// key holds the whole chart, and where it leaves out the splits.
    #[test]
    fn a_span_cell_is_held_by_the_window_it_reads() {
        let kv = |spans: usize| {
            let inner = (1..spans).map(|k| k as f64 / spans as f64);
            let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
            geom_core::spline::KnotVector::clamped(knots, 2).unwrap()
        };
        let chart = |spans: usize, last: f64| {
            let n = spans + 2;
            let mut control: Vec<_> = (0..n * n)
                .map(|k| {
                    let (u, v) = ((k / n) as f64, (k % n) as f64);
                    geom_core::Point3::new(u, v, 0.1 * (u * u - v))
                })
                .collect();
            control[n * n - 1].z += last;
            let weights = vec![1.0; n * n];
            geom::surfaces::NurbsSurface::new(kv(spans), kv(spans), control, weights)
                .unwrap()
                .included()
        };
        crate::memo::clear(&SPAN_CELL_CELLS);
        let misses = || crate::memo::counts(&SPAN_CELL_CELLS).1;
        let before = misses();
        let quarters = CellResolution::Quarters;
        for last in [0.0, 0.25] {
            let net = chart(8, last);
            let cells = SpanCells::of(&net).unwrap();
            assert_eq!(cells.cells().len(), 64);
            let (near, far) = (cells.cells()[0].0, cells.cells()[63].0);
            let held = span_cell_cells(&cells, quarters, near);
            assert_eq!(
                format!("{held:?}"),
                format!("{:?}", cells.cut(quarters.splits(), near))
            );
            span_cell_cells(&cells, quarters, far);
        }
        assert_eq!(
            misses() - before,
            3,
            "the near cell once, the far one twice"
        );
        let net = chart(8, 0.0);
        let cells = SpanCells::of(&net).unwrap();
        let near = cells.cells()[0].0;
        span_cell_cells(&cells, CellResolution::Eighths, near);
        span_cell_cells(&cells, quarters, cells.cells()[1].0);
        assert_eq!(misses() - before, 5, "another cut, another cell");
        let weight = |spans: usize| {
            let net = chart(spans, 0.0);
            let cells = SpanCells::of(&net).unwrap();
            crate::memo::clear(&SPAN_CELL_CELLS);
            span_cell_cells(&cells, quarters, cells.cells()[0].0);
            crate::memo::weight(&SPAN_CELL_CELLS)
        };
        assert_eq!(weight(8), weight(64));
    }

    /// **Each number a span cell reads is in its key**: the near cell of a
    /// chart of four spans a way is cut again where one number of its window
    /// has moved by a rounding (a control point's coordinate, a weight, a
    /// knot of either axis), and is held where one past its window has. Red
    /// where the key leaves one out, and the cell of another chart answers.
    #[test]
    fn each_number_a_span_cell_reads_is_in_its_key() {
        let near_cell_misses = |moved: Option<(usize, usize)>| {
            let up = |x: f64, what, at| {
                if moved == Some((what, at)) {
                    x.next_up()
                } else {
                    x
                }
            };
            let kv = |axis: usize| {
                let inner = (1..4).map(|k| up(k as f64 / 4.0, axis, k));
                let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
                geom_core::spline::KnotVector::clamped(knots, 2).unwrap()
            };
            let point = |k: usize| {
                let (u, v) = ((k / 6) as f64, (k % 6) as f64);
                geom_core::Point3::new(up(u, 4, k), up(v, 5, k), up(1.0 + u * u - v, 2, k))
            };
            // Not one constant, so that each is read as it stands.
            let weight = |k: usize| up(1.0 + 0.01 * (k % 5) as f64, 3, k);
            let net = geom::surfaces::NurbsSurface::new(
                kv(0),
                kv(1),
                (0..36).map(point).collect(),
                (0..36).map(weight).collect(),
            )
            .unwrap()
            .included();
            let cells = SpanCells::of(&net).unwrap();
            let before = crate::memo::counts(&SPAN_CELL_CELLS).1;
            span_cell_cells(&cells, CellResolution::Quarters, cells.cells()[0].0);
            crate::memo::counts(&SPAN_CELL_CELLS).1 - before
        };
        crate::memo::clear(&SPAN_CELL_CELLS);
        assert_eq!((near_cell_misses(None), near_cell_misses(None)), (1, 0));
        // What moved, and where: a knot of `u` or `v`, a control's `z`, a
        // weight, a control's `x` or `y`.
        for read in [
            (0, 1),
            (0, 2),
            (1, 1),
            (1, 2),
            (2, 0),
            (2, 14),
            (3, 1),
            (3, 8),
            (4, 14),
            (5, 14),
        ] {
            assert_eq!(near_cell_misses(Some(read)), 1, "{read:?} moved");
        }
        for past in [(2, 3), (2, 35), (3, 35), (4, 35), (5, 3)] {
            assert_eq!(near_cell_misses(Some(past)), 0, "{past:?} moved");
        }
    }

    /// **A held chart weighs its cells, and its weights are in its key**:
    /// one rational span cell weighs its 256 cells, and a refused chart its
    /// key's numbers, and a chart apart in one weight's last bit is bounded
    /// for itself. Red where an entry weighs as one whatever it holds, so
    /// that nothing bounds the memo, where its key is not weighed, and where
    /// the weights are left out of the key.
    #[test]
    fn a_held_chart_weighs_its_cells_and_is_keyed_by_its_weights() {
        let kv = |knots: Vec<f64>| geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
        let point = |u: usize, v: usize| geom_core::Point3::new(u as f64, v as f64, 0.0);
        let ruled = |weight: f64| {
            let k = || kv(vec![0.0, 0.0, 1.0, 1.0]);
            let control = (0..4).map(|k| point(k / 2, k % 2)).collect();
            geom::surfaces::NurbsSurface::new(k(), k(), control, vec![1.0, 1.0, 1.0, weight])
                .unwrap()
                .included()
        };
        crate::memo::clear(&ARM_CELLS);
        ChartArmCells::of(&ruled(0.8)).unwrap();
        let one = crate::memo::weight(&ARM_CELLS);
        let cells = 256 * size_of::<ArmCell>();
        assert!(cells < one && one < cells + 4096, "{one} against {cells}");
        let before = crate::memo::counts(&ARM_CELLS).1;
        ChartArmCells::of(&ruled(0.8_f64.next_up())).unwrap();
        assert_eq!(crate::memo::counts(&ARM_CELLS).1 - before, 1);
        let two = crate::memo::weight(&ARM_CELLS);
        assert_eq!(two, 2 * one);
        // A degree-1 chart's interior knot is a crease, which refuses it.
        let creased = geom::surfaces::NurbsSurface::new(
            kv(vec![0.0, 0.0, 0.5, 1.0, 1.0]),
            kv(vec![0.0, 0.0, 1.0, 1.0]),
            (0..6).map(|k| point(k / 2, k % 2)).collect(),
            vec![1.0; 6],
        )
        .unwrap()
        .included();
        assert!(ChartArmCells::of(&creased).is_err());
        let refused = crate::memo::weight(&ARM_CELLS) - two;
        let numbers = chart_key(&creased).len() * size_of::<u64>();
        assert!(
            numbers < refused && refused < 4 * numbers,
            "{refused} against {numbers}"
        );
    }

    /// **A moving cell is no farther than its nearest member's**: the chart
    /// `(u + v, −u − v, u)` over the unit square moving by `±0.1` along each
    /// axis at once, read 0.5 off its low corner along `x`, which climbs in
    /// both parameters, and along `y`, which falls in both. A member stands
    /// 0.4 away. Red where the corner is read at the other end of its
    /// bracket: nothing in the partials widens those two sides to cover it.
    #[test]
    fn a_moving_cell_is_no_farther_than_its_nearest_member() {
        let kv = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let corners = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        let still = corners.map(|(u, v)| geom_core::Point3::new(u + v, -u - v, u));
        let shell = geom::surfaces::NurbsSurface::new(kv(), kv(), still.to_vec(), vec![1.0; 4])
            .unwrap()
            .included();
        let moves = |x: f64| Interval::from_bounds(x - 0.1, x + 0.1);
        let moving = geom::surfaces::NurbsSurface::new(
            shell.knot_values_u().clone(),
            shell.knot_values_v().clone(),
            still
                .map(|p| geom_core::Point3::new(moves(p.x), moves(p.y), moves(p.z)))
                .to_vec(),
            shell.held_weights().to_vec(),
        )
        .unwrap();
        let cells = ChartArmCells::at_own_count(&moving).unwrap();
        assert_eq!(cells.cells.len(), 1, "one span, one cell");
        let cell = &cells.cells[0].cell;
        for p in [[-0.5, 0.0, 0.0], [0.0, 0.5, 0.0]] {
            let [x, y, z] = p;
            let read = cell_distance(&cells.net, cell, geom_core::Point3::new(x, y, z));
            assert!(
                read <= 0.4 + 1e-12,
                "{p:?}: {read}, where a member stands 0.4 away"
            );
        }
    }

    /// **A cell whose partial does not certify counts as touching the
    /// point.** The unit square in `z = 0`, read from `(0.5, 0.5, 10)`:
    /// at `10` with certified partials, and at `0` once `S_u`'s `z`
    /// component is a point bracket that does not certify. Red under a
    /// read of its ordinary ends, which still say `10`.
    #[test]
    fn a_refused_partial_puts_its_cell_at_the_point() {
        let kv = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| geom_core::Point3::new(x, y, 0.0))
            .to_vec();
        let net = geom::surfaces::NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap();
        let p =
            |x: f64, y: f64, z: f64| [Interval::point(x), Interval::point(y), Interval::point(z)];
        let cell = PatchCell {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
            s_u: p(1.0, 0.0, 0.0),
            s_v: p(0.0, 1.0, 0.0),
            s_uu: p(0.0, 0.0, 0.0),
            s_uv: p(0.0, 0.0, 0.0),
            s_vv: p(0.0, 0.0, 0.0),
            s_u_sup: 1.0,
            s_v_sup: 1.0,
            m_sup: 1.0,
            m_inf: 1.0,
            divided: None,
            balls: [
                p(1.0, 0.0, 0.0),
                p(0.0, 1.0, 0.0),
                p(0.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
            ]
            .map(|b| Ball::of_box(&b)),
        };
        let at = geom_core::Point3::new(0.5, 0.5, 10.0);
        assert_eq!(
            cell_distance(&net.included(), &cell, at),
            10.0,
            "the certified cell"
        );
        let mut refused = cell;
        refused.s_u[2] = geom_core::test_support::refused_point(0.0);
        assert_eq!(
            cell_distance(&net.included(), &refused, at),
            0.0,
            "the refused cell"
        );
    }

    /// **A refused cell refuses the patch's chart speed.** One cell
    /// whose `S_u` enclosure is refused, beside a healthy one, in both
    /// orders: the fold answers NaN for `sup ‖S_u‖` and for
    /// `sup ‖S_u × S_v‖`, the lever NaN with them, and the predicate
    /// escalates. Red under the inherent
    /// `f64::max`, which returns the healthy cell's speed and so
    /// certifies a lever over the cells it could read.
    #[test]
    fn a_refused_cell_poisons_the_chart_speed_fold() {
        let p =
            |x: f64, y: f64, z: f64| [Interval::point(x), Interval::point(y), Interval::point(z)];
        let healthy = PatchCell {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
            s_u: p(1.0, 0.0, 0.0),
            s_v: p(0.0, 1.0, 0.0),
            s_uu: p(0.0, 0.0, 0.0),
            s_uv: p(0.0, 0.0, 0.0),
            s_vv: p(0.0, 0.0, 0.0),
            s_u_sup: 1.0,
            s_v_sup: 1.0,
            m_sup: 1.0,
            m_inf: 1.0,
            divided: None,
            balls: [
                p(1.0, 0.0, 0.0),
                p(0.0, 1.0, 0.0),
                p(0.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
            ]
            .map(|b| Ball::of_box(&b)),
        };
        let refused = PatchCell {
            u: (1.0, 2.0),
            s_u: [
                Interval::refused(),
                Interval::point(0.0),
                Interval::point(0.0),
            ],
            s_u_sup: f64::NAN,
            m_sup: f64::NAN,
            m_inf: 0.0,
            balls: [Ball::refused(); 5],
            ..healthy
        };
        for (order, cells) in [
            ("refused last", [healthy, refused]),
            ("refused first", [refused, healthy]),
        ] {
            let reg = patch_regularity(&cells);
            assert!(
                reg.speed_u.get().is_nan(),
                "{order}: sup ‖S_u‖ = {:e} dropped the refused cell",
                reg.speed_u.get()
            );
            assert!(
                reg.speed_v.get().is_finite(),
                "{order}: the healthy axis must stay readable"
            );
            assert!(
                reg.sup.is_nan(),
                "{order}: sup ‖S_u × S_v‖ = {:e} dropped the refused cell",
                reg.sup
            );
            assert!(
                reg.speed_lever().get().is_nan(),
                "{order}: the lever dropped the refused axis"
            );
            assert!(
                matches!(
                    offset_normal_floor(&reg, band()),
                    Err(MeterError::Escalated { .. })
                ),
                "{order}: a refused lever must escalate"
            );
        }
        // The lever folds the two axes on the type: a NaN on either
        // side survives, whichever side it is on.
        for (su, sv) in [(f64::NAN, 1.0), (1.0, f64::NAN)] {
            let reg = PatchRegularity {
                floor: 1.0,
                sup: 1.0,
                speed_u: SupSpeed::new(su),
                speed_v: SupSpeed::new(sv),
                sine_floor: 0.0,
                cells: 1,
            };
            assert!(
                reg.speed_lever().get().is_nan(),
                "speed_lever({su:e}, {sv:e}) dropped the NaN"
            );
        }
    }
}
