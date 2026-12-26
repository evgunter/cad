//! **The sealed verbs kernel (PATHS-DESIGN §2c, round 12).**
//!
//! Every value here holds NOTHING but binding bits and verb-authored
//! arguments, and every function is PURE over its parameters. The
//! enforcement is SIGNATURE PURITY, and it is ENFORCED, not a
//! convention: no signature in this module admits a `Core`, a previous
//! leg or an incoming carrier. The whole inventory is
//! [`DirectedPoint`] `{ at, dir }` (the one incoming-state currency),
//! the two `Pending*` values (a fillet verb's OWN authored incoming,
//! carried forward as its output), and [`ArcResolver`], whose `Guide`
//! is the discrete-choice ledger and carries no geometry. A verb over
//! the bare state that reaches for "what leg produced this point" has
//! nothing in scope to read, and the compiler says so. The doctest
//! below pins [`DirectedPoint`]'s SHAPE — the incoming-state currency
//! has no carrier field — and nothing wider: it is not a universal
//! over every function in the crate (a chain-side kernel in `path.rs`
//! holds the emitted chain itself). The statement that IS true is PATHS-DESIGN §4's: no
//! signature in this sealed verb module admits a `Core`, a previous
//! leg or an incoming carrier. (Rustdoc on this toolchain does not
//! check the error code written after `compile_fail`; the failure to
//! compile is what is enforced.)
//!
//! ```compile_fail,E0609
//! use profile::path::DirectedPoint;
//! // The directed point is position and tangent, and nothing else:
//! // there is no carrier field to read, so a carrier-aware verb is
//! // unwritable against it.
//! fn reads_the_carrier(dp: DirectedPoint<f64>) -> f64 {
//!     dp.carrier.radius
//! }
//! ```
//!
//! Re-introducing carrier-awareness therefore requires WIDENING A
//! SIGNATURE here — the loud reviewable act such a change should be.
//! (Rust module visibility alone is NOT the seal: as a child of
//! `path`, this module could name `super::Core`; it is the parameter
//! types that make the old wall unwritable.)
//!
//! The chain (`path.rs`) threads these values through the verb
//! functions and applies their EMISSIONS (append-leg / insert-arc /
//! extend-ray) to the accumulating loop on the far side of this module
//! boundary; the §4 junction checks read the chain's own intrinsic
//! leg data and stay chain-side. The tip's record of its arriving leg
//! (`Incoming`) is that leg's end tangent, its lever arm and the
//! straight run it rides — no carrier — so no emission can ask which
//! carrier the arriving leg had, and every extension's incoming run
//! is a segment of its own. The arc-carrier RESOLUTION machinery (`arc_fillet::resolve`, unchanged
//! bit for bit) is the kernel's arc half: it is already pure over
//! `FilletSide` values.
//!
//! # The spec family (§2c rounds 5–9): `ArcData` as standalone types
//!
//! The modes are standalone value types so that admissibility is a
//! TRAIT MATRIX: an inadmissible (state, mode) pair is a missing impl —
//! unrepresentable, not refused. The matrix (DOF-derived, state-keyed)
//! is documented at each impl; the wire records the one unified
//! [`ArcData`](super::program::ArcData) enum.

use crate::gate::Gate;
use geom_core::k_stats::decide;
use geom_core::period::{Exact, Extent, NotForward, Period, TurnRows};
use geom_core::{Band, Decide, InfSpeed, Margin, Point2, Real, Sign, Tol, Told, Vec2};

use super::arc_fillet::{ArcFilletTrims, ArrivalSide, IncomingSide, SideCarrier};
use super::{PathError, UnitVec2, unit_from_components};
use crate::sugar::ArcSweep;

/// A monomorphized handle on the arc-carrier resolution machinery
/// (`arc_fillet::resolve`), captured by the arc-involving verb AT CALL
/// TIME — which is what keeps the `Decide + Bounds` obligation on the
/// fused verbs alone (§2c "Bounds"): the generic lattice doors that
/// later complete the arrival call through this pointer without ever
/// naming the bound.
///
/// The leading guide is the chain's own: a resolution is where the
/// discrete choices live, so it is where a recording pass writes them
/// down and a guided pass reads them back.
///
/// The `usize` is the fillet step whose fit this is: a drawing pass
/// files a refused fit's overruns against it.
///
/// The round is the fillet's radius, and the way the path turns at the
/// corner that was asked for, where the step says one.
pub(crate) type ArcResolver<T> = fn(
    &mut crate::structure::Guide<T>,
    usize,
    IncomingSide<T>,
    ArrivalSide<T>,
    (T, Option<ArcSide>),
    Tol,
) -> Result<ArcFilletTrims<T>, PathError<T>>;

// ------------------------------------------------------------------
// Bare state values (the binding bits, nothing else).
// ------------------------------------------------------------------

/// A directed point: position + tangent — the §2 binding bits and
/// NOTHING else. The kernel's one incoming-state currency.
#[derive(Clone, Copy, Debug)]
pub struct DirectedPoint<T: Real> {
    /// The bound position.
    pub at: Point2<T>,
    /// The bound (or intrinsic incoming) direction.
    pub dir: super::UnitVec2<T>,
}

/// **Where a fillet's incoming side starts**: the tip its run leaves,
/// and the side's own point ahead of that tip, where its verb has one
/// (the `p` it was written with, or the end it derives).
///
/// Every reader derives from these two what it needs: where the side is
/// anchored, whether its run is drawn on an exact fit, and whether the
/// trimmed run holds that point
/// ([`IncomingSide::run_short_of_full`](super::arc_fillet::IncomingSide::run_short_of_full)).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SideStart<T: Real> {
    /// The tip the side's run leaves.
    pub tip: Point2<T>,
    /// The side's own point, which its run passes or ends at.
    pub ahead: Option<Point2<T>>,
}

impl<T: Real> SideStart<T> {
    /// A side with no point of its own: it is anchored at the tip.
    pub(crate) fn at_tip(tip: Point2<T>) -> Self {
        Self { tip, ahead: None }
    }

    /// A side whose run must pass `point`, or end there.
    pub(crate) fn passing(tip: Point2<T>, point: Point2<T>) -> Self {
        Self {
            tip,
            ahead: Some(point),
        }
    }

    /// The point the fillet may not trim.
    pub(crate) fn anchor(&self) -> Point2<T> {
        self.ahead.unwrap_or(self.tip)
    }
}

/// An incoming side that is a RAY: a bare fillet's, which extends the
/// tip's direction, or a fused `End`'s whose target is ahead on it.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct RaySide<T: Real> {
    pub(crate) start: SideStart<T>,
    /// The ray's direction.
    pub(crate) dir: UnitVec2<T>,
}

impl<T: Real> RaySide<T> {
    /// Whether an arc verb authored the side, so that its run is an arc
    /// verb's leg drawn straight: a bare fillet's side has no point of
    /// its own, and a fused `End`'s has its target.
    pub(crate) fn is_an_arc_verbs(&self) -> bool {
        self.start.ahead.is_some()
    }
}

/// An incoming side that is an ARC its fused verb authored: the carrier
/// is the verb's own argument data, not knowledge about a neighbour.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct ArcSideRun<T: Real> {
    pub(crate) start: SideStart<T>,
    /// The authored carrier centre.
    pub(crate) centre: Point2<T>,
    /// The authored travel sense.
    pub(crate) winding: ArcSweep,
    /// The side circle's radius as its mode spells it: the authored
    /// radius where the mode authors one (`Radius`, `Sweep`, `ArcLen`),
    /// the built arc's for `End`, and otherwise the distance from
    /// `centre` to the anchor.
    pub(crate) radius: T,
    /// Whether the chain head the side's run leaves lies on the side's
    /// circle (about `centre` through its anchor) by the incoming mode's
    /// own algebra ([`crate::Held::ByConstruction`]), or only to its
    /// `Center` equidistance decision ([`crate::Held::ByDecision`]).
    pub(crate) head_on_circle: crate::Held,
    /// The authored point the side's circle passes through that its
    /// run does not keep: a `Via` incoming's `q`.
    pub(crate) through: Option<Point2<T>>,
}

/// **A fillet's incoming side, as its verb fixes it**: the one value the
/// fit and the run in are drawn from.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub enum BoundSide<T: Real> {
    /// The mode's circle.
    Arc(ArcSideRun<T>),
    /// The heading's own ray.
    Ray(RaySide<T>),
}

impl<T: Real> BoundSide<T> {
    /// The side as the resolution machinery's value.
    pub(crate) fn incoming(&self) -> IncomingSide<T> {
        match self {
            Self::Ray(side) => IncomingSide {
                start: side.start,
                carrier: SideCarrier::Ray(side.dir),
            },
            Self::Arc(side) => IncomingSide {
                start: side.start,
                carrier: SideCarrier::Circle {
                    centre: side.centre,
                    winding: side.winding,
                },
            },
        }
    }
}

/// An opened fillet whose incoming side is a ray.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PendingRay<T: Real> {
    pub side: RaySide<T>,
    /// The fillet radius.
    pub radius: T,
}

/// An opened fillet whose incoming side is an ARC the fused verb
/// AUTHORED (§2c: a fillet that needs an arc carrier cannot LEARN it —
/// so it authors it).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PendingArc<T: Real> {
    pub side: ArcSideRun<T>,
    /// The fillet radius.
    pub radius: T,
    /// The captured resolution machinery (see [`ArcResolver`]).
    pub resolver: ArcResolver<T>,
}

/// An opened fillet: the arrival-side state value. The variant is the
/// FILLET VERB's own authorship (its incoming half), carried forward as
/// the verb's output state — never read back from the chain.
#[derive(Clone, Debug)]
pub(crate) enum Pending<T: Real> {
    /// A straight incoming side: `fillet(r)` / `fillet_arc(r, …)`, and a
    /// fused `End` whose target is ahead on the heading.
    Ray(PendingRay<T>),
    /// `arc_fillet(…, r)` / `arc_fillet_arc(…, r, …)` — authored arc
    /// incoming.
    Arc(PendingArc<T>),
}

impl<T: Real> Pending<T> {
    /// The fillet radius (mode-independent).
    pub(crate) fn radius(&self) -> T {
        match self {
            Pending::Ray(p) => p.radius,
            Pending::Arc(p) => p.radius,
        }
    }

    /// The incoming side.
    pub(crate) fn side(&self) -> BoundSide<T> {
        match self {
            Pending::Ray(p) => BoundSide::Ray(p.side),
            Pending::Arc(p) => BoundSide::Arc(p.side),
        }
    }
}

// ------------------------------------------------------------------
// The spec family: standalone value types + the side bit.
// ------------------------------------------------------------------

/// The one discrete bit every endpoint-free/derived mode carries in its
/// own dress (§2c): which half-plane of the departure tangent the
/// carrier centre sits on. `Left` of travel curves the arc CCW.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcSide {
    /// Centre on the left of travel (counterclockwise arc).
    Left,
    /// Centre on the right of travel (clockwise arc).
    Right,
}

impl ArcSide {
    /// The other side.
    pub(crate) fn opposite(self) -> Self {
        match self {
            ArcSide::Left => ArcSide::Right,
            ArcSide::Right => ArcSide::Left,
        }
    }

    /// The winding an arc travelled with its centre on this side.
    pub(crate) fn winding(self) -> ArcSweep {
        match self {
            ArcSide::Left => ArcSweep::Ccw,
            ArcSide::Right => ArcSweep::Cw,
        }
    }

    /// The signed left-normal factor: +1 for `Left`, −1 for `Right`.
    pub(crate) fn sign<T: Real>(self) -> T {
        match self {
            ArcSide::Left => T::one(),
            ArcSide::Right => -T::one(),
        }
    }
}

/// Mode `Radius { r, side }`: a tangent circle at a directed point has
/// one free length + a side bit, so the centre is DERIVED — never
/// authored. It names a carrier and no end, so it is a fillet's side and
/// no leg: the arrival's, at its anchor (§2c "arrival halves"), or the
/// incoming one, tangent to the heading at the tip.
#[derive(Clone, Copy, Debug)]
pub struct Radius<T> {
    /// The carrier radius.
    pub r: T,
    /// Which side of the tangent the centre sits on.
    pub side: ArcSide,
}

/// Leg / fused-incoming mode `Bulge { p, b }`: chord-relative, so it is
/// admissible exactly where the chord exists — leg targets and the
/// fused verbs' incoming specs (the target is in the args), never
/// arrivals (§2c round 6).
#[derive(Clone, Copy, Debug)]
pub struct Bulge<T, Tgt> {
    /// The authored endpoint (or [`Start`](super::Start) to close).
    pub p: Tgt,
    /// The authored bulge (M2 convention, tan(θ/4)).
    pub b: T,
}

/// Mode `Via { q, p }`: the arc through `q`. Completes a directed
/// anchor (tangent-at-anchor circle through `q` — determined) and a
/// bare POINT tip (three points); underdetermines a bare anchor.
#[derive(Clone, Copy, Debug)]
pub struct Via<T: Real, Tgt> {
    /// A point the arc passes through.
    pub q: Point2<T>,
    /// The authored endpoint (or `Start` to close).
    pub p: Tgt,
}

/// Mode `Center { c, winding, p }`: the arc about an authored centre.
/// `Center@Point` supplies the direction retroactively (exactly what
/// the carrier-bound entry did); `Center@Directed` is EXCLUDED — the bound direction
/// would have to value-match the derived tangent (§2c round 6).
#[derive(Clone, Copy, Debug)]
pub struct Center<T: Real, Tgt> {
    /// The carrier centre.
    pub c: Point2<T>,
    /// Travel sense about the centre (structural).
    pub winding: ArcSweep,
    /// The authored anchor/endpoint (or `Start` to close).
    pub p: Tgt,
}

/// **The circle about `c` through the tip, stretched by `factor` along
/// `along`, ending at `p`**: `ellipse_to`'s spec
/// ([`PartialPath::ellipse_to`](super::PartialPath::ellipse_to)). The
/// stretched circle is the ellipse about `c` whose size along `along` is
/// `factor` times its size across it, and which passes through the tip:
/// [`Center`]'s arc in the plane pulled back by `1/factor`.
///
/// `p` is the one redundant datum, as it is [`Center`]'s: it must lie on
/// that ellipse, and is checked and never moved. No fused fillet takes
/// this spec, whose carrier is neither a line nor a circle.
#[derive(Clone, Copy, Debug)]
pub struct Stretched<T: Real, Tgt> {
    /// The ellipse's centre.
    pub c: Point2<T>,
    /// The direction the circle is stretched along, of any length but
    /// zero: only its ratio is read.
    pub along: Vec2<T>,
    /// The ellipse's size along `along` over its size across it:
    /// positive, below 1 a squeeze.
    pub factor: T,
    /// Travel sense about the centre (structural).
    pub winding: ArcSweep,
    /// The authored endpoint (or [`Start`](super::Start) to close).
    pub p: Tgt,
}

/// Endpoint-free leg mode `Sweep { r, side, angle }` — the arc analog
/// of `line(len)`: tangent-departing, endpoint DERIVED (§2c round 8).
#[derive(Clone, Copy, Debug)]
pub struct Sweep<T> {
    /// The carrier radius.
    pub r: T,
    /// Which side of the departure tangent the centre sits on.
    pub side: ArcSide,
    /// The swept central angle, radians (definitely positive).
    pub angle: T,
}

/// Endpoint-free leg mode `ArcLen { r, side, len }`: as [`Sweep`], the
/// extent authored as an arc length (`angle = len / r`).
#[derive(Clone, Copy, Debug)]
pub struct ArcLen<T> {
    /// The carrier radius.
    pub r: T,
    /// Which side of the departure tangent the centre sits on.
    pub side: ArcSide,
    /// The arc length, meters (definitely positive).
    pub len: T,
}

/// Leg / fused-incoming mode `End { p }`: the one arc that leaves the tip
/// along its bound heading and ends at `p`, its end direction derived
/// ([`PartialPath::arc_to`](super::PartialPath::arc_to) from a directed
/// tip). As a fillet's incoming side it runs on along its circle past
/// `p`, which is a point of the side and not the corner.
#[derive(Clone, Copy, Debug)]
pub struct End<Tgt> {
    /// The authored endpoint (or [`Start`](super::Start) to close).
    pub p: Tgt,
}

// ------------------------------------------------------------------
// Pure derivations (each consumes binding bits + authored args only).
// ------------------------------------------------------------------

/// Gates a kernel length/radius definitely positive through the funnel.
pub(crate) fn gate_positive<T: Decide>(
    gate: Gate,
    value: T,
    band: Band,
    err: impl FnOnce(T) -> PathError<T>,
) -> Result<(), PathError<T>> {
    match decide(gate, Margin::of(value), band) {
        Ok(Sign::Positive) => Ok(()),
        Ok(_) => Err(err(value)),
        Err(source) => Err(PathError::escalated(source)),
    }
}

/// [`Radius`]'s derivation: the tangent circle at a directed point —
/// centre = p + side·r·n̂ (n̂ the left normal of the tangent), winding
/// from the side bit. The radius is gated definitely positive on the
/// fillet-radius predicate's sibling (`Gate::PathArcCenterRadius`, the
/// carrier-radius gate).
pub(crate) fn radius_carrier<T: Decide>(
    dp: DirectedPoint<T>,
    spec: Radius<T>,
    band: Band,
) -> Result<(Point2<T>, ArcSweep), PathError<T>> {
    gate_positive(Gate::PathArcCenterRadius, spec.r, band, |radius| {
        PathError::DegenerateArcCenter {
            radius: super::authored_length(radius),
        }
    })?;
    let n = dp.dir.quarter_turn().get();
    let centre = dp.at + n * (spec.side.sign::<T>() * spec.r);
    Ok((centre, spec.side.winding()))
}

/// [`Via`]'s directed-anchor derivation: the circle tangent to `dir` at
/// `at`, through `q` — centre on the normal at `at`, at the parameter
/// where the perpendicular bisector of (at, q) crosses it:
/// t = |q−at|² / (2·(q−at)·n̂). A `q` on the tangent line names no
/// circle (the chord-degenerate class) and refuses as the collinear
/// via ([`PathError::ArcViaCollinear`]); a `q` at `at` is the
/// degenerate chord.
pub(crate) fn via_carrier<T: Decide>(
    dp: DirectedPoint<T>,
    q: Point2<T>,
    band: Band,
) -> Result<(Point2<T>, ArcSweep), PathError<T>> {
    let d = q - dp.at;
    let chord = d.norm_squared().sqrt();
    gate_positive(Gate::PathArcChord, chord, band, |c| {
        PathError::DegenerateArcChord {
            chord: super::length(c),
        }
    })?;
    let n = dp.dir.quarter_turn().get();
    let across = d.dot(n);
    // The signed offset of q from the tangent LINE, meters — zero means
    // no tangent circle reaches q (the collinear class).
    let winding = match decide(Gate::PathArcViaOffset, Margin::of(across), band) {
        Ok(Sign::Zero) => {
            return Err(PathError::ArcViaCollinear {
                offset: super::length(across),
            });
        }
        Ok(Sign::Positive) => ArcSweep::Ccw,
        Ok(Sign::Negative) => ArcSweep::Cw,
        Err(source) => return Err(PathError::escalated(source)),
    };
    let t = d.norm_squared() / (T::from_f64(2.0) * across);
    let centre = dp.at + n * t;
    Ok((centre, winding))
}

/// The endpoint-free legs' shared derivation ([`Sweep`] / [`ArcLen`]):
/// carrier centre from the directed start (as [`radius_carrier`]), the
/// endpoint by rotating the start about it through the swept angle θ in
/// the side's travel sense, and the leg's arc — the authored radius,
/// gated positive, and Δθ = 4·atan(X) with X = tan(θ/4) of the
/// signed angle, the authored angle's own quarter-tangent. The swept
/// angle is gated definitely positive (`Gate::PathArcSweep`, on the arc
/// length `r·θ`) and definitely short of a full turn
/// (`Gate::PathArcSweepFull`, the turn rule at `r`), so 4·atan(tan(θ/4)) is
/// θ over the reals.
///
/// **The arc's endpoint facts are theorems** (the leg registers them):
/// the centre is the authored radius off the start along the unit
/// normal and the end is the start rotated about it through θ, so each
/// end is the centre plus the radius along its radial and the sweep
/// turns each end onto the other, over the reals at every value of the directed start and the
/// authored data.
pub struct TangentArcLeg<T: Real> {
    /// The derived endpoint.
    pub end: Point2<T>,
    /// The travel sense (from the side bit).
    pub winding: ArcSweep,
    /// The leg's arc: the derived centre, the authored radius and the
    /// signed sweep.
    pub arc: geom_core::Arc2<T>,
    /// The end tangent (departure rotated by the signed sweep).
    pub end_dir: UnitVec2<T>,
    /// The chord length, meters (the junction-lever cap).
    pub chord: T,
}

/// What the author wrote that fixes an endpoint-free leg's swept angle.
#[derive(Clone, Copy)]
pub(crate) enum SweepDatum<T: Real> {
    /// The swept angle itself.
    Angle(T),
    /// An arc length along a carrier of radius `r`: the angle is their
    /// quotient, which the kernel derives.
    ArcLength {
        /// The authored length.
        len: T,
        /// The authored radius.
        r: T,
    },
}

impl<T: Real> SweepDatum<T> {
    /// The swept angle.
    fn angle(self) -> T {
        match self {
            Self::Angle(angle) => angle,
            Self::ArcLength { len, r } => len / r,
        }
    }

    /// The datum as the author wrote it.
    fn authored(self) -> Told {
        match self {
            Self::Angle(angle) => super::authored_angle(angle),
            Self::ArcLength { len, .. } => super::authored_length(len),
        }
    }

    /// The angle the leg turns: the author's own where they wrote one,
    /// derived where they wrote a length.
    fn turn(self) -> Told {
        match self {
            Self::Angle(angle) => super::authored_angle(angle),
            Self::ArcLength { .. } => super::angle(self.angle()),
        }
    }
}

/// An endpoint-free leg's swept angle, from `datum`, on radius `r`,
/// gated: its arc length definitely positive (`Gate::PathArcSweep`, the span
/// from the start's angle at the radius) and definitely short of a full
/// turn (`Gate::PathArcSweepFull`, the turn rule at `r`).
pub(crate) fn sweep_gates<T: Decide>(
    r: T,
    datum: SweepDatum<T>,
    band: Band,
) -> Result<(), PathError<T>> {
    let angle = datum.angle();
    let sweep = Extent::forward(Gate::PathArcSweep, T::zero(), angle, InfSpeed::new(r), band)
        .map_err(|refused| match refused {
            NotForward::Undecided(e) => PathError::from(e),
            NotForward::Zero(_) | NotForward::Reversed(_) => PathError::DegenerateArcSpec {
                value: datum.authored(),
            },
        })?;
    let short = Period::angle()
        .strictly_partial(
            TurnRows::exact(Gate::PathArcSweepFull),
            sweep,
            Exact::new(r),
            band,
        )
        .map_err(|undecided| undecided.diag)?;
    if short {
        Ok(())
    } else {
        Err(PathError::ArcSweepNotShortOfFullTurn {
            angle: datum.turn(),
        })
    }
}

pub(crate) fn tangent_arc_leg<T: Decide>(
    dp: DirectedPoint<T>,
    r: T,
    side: ArcSide,
    datum: SweepDatum<T>,
    band: Band,
) -> Result<TangentArcLeg<T>, PathError<T>> {
    let angle = datum.angle();
    gate_positive(Gate::PathArcCenterRadius, r, band, |radius| {
        PathError::DegenerateArcCenter {
            radius: super::authored_length(radius),
        }
    })?;
    sweep_gates(r, datum, band)?;
    let sgn = side.sign::<T>();
    let n = dp.dir.quarter_turn().get();
    let centre = dp.at + n * (sgn * r);
    // Rotate (at − centre) about the centre by the SIGNED sweep.
    let signed = sgn * angle;
    let end = centre + super::rotated(dp.at - centre, signed);
    let four = T::from_f64(4.0);
    let end_dir = super::turned(dp.dir, signed);
    let chord = (end - dp.at).norm_squared().sqrt();
    Ok(TangentArcLeg {
        end,
        winding: side.winding(),
        arc: geom_core::Arc2 {
            centre,
            radius: r,
            sweep: four * (signed / four).tan().atan(),
        },
        end_dir,
        chord,
    })
}

/// Re-exported director construction so arrival builders normalize
/// components through the ONE shared door.
pub(crate) fn director<T: Decide>(dx: T, dy: T, tol: Tol) -> Result<UnitVec2<T>, PathError<T>> {
    unit_from_components(dx, dy, tol)
}
