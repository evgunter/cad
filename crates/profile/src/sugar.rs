//! Constructor sugar: human-friendly arc forms lowered to bulges, and
//! the home every construction reads its arc's quarter-tangent from
//! ([`split_half_tan`]): a stored sweep is `4·atan(X)` of it, X
//! algebraic in the authored data (the crate README's profile-format
//! clause).
//!
//! Sugar may take direction hints ([`ArcSweep`]) or through-points, but
//! nothing beyond the computed bulge survives into the data.
//!
//! Sugar is *evaluation code*: total, comparison-free, no decisions —
//! with ONE documented exception: **the fillet constructor's gates**
//! ([`line_line_fillet_trims`] / [`arc_fillet_trims`]), reified
//! predicates through the k_stats funnel. The original (#101 review
//! MAJOR-1) is `Gate::FilletLegFit`, which refuses a radius whose tangent
//! points fall outside their legs, on the run's linear band; M5 S2's
//! arc-leg corners add `Gate::FilletLegReach` (the corner-side extent test,
//! on the exact-order band) and, against the run's linear band,
//! `Gate::FilletCornerArm`,
//! `Gate::FilletCornerTurn`, `Gate::FilletEnclosingCarrier` and the
//! `fillet_offset_*` carrier-intersection family. They are the one place sugar decides, and they decide only
//! *which construction the author asked for* — never a geometric
//! verdict about the finished loop, which stays
//! [`crate::Profile::validate`]'s. Everything else holds everywhere:
//! degenerate inputs (a through-point collinear-outside its chord, a
//! zero-radius center) produce well-defined poison or degenerate values
//! that [`crate::Profile::validate`] rejects with typed errors — the
//! sugar never guesses and never panics.

use crate::gate::{Escalation, Gate};
use geom_core::k_stats::{decide, decide_passing, decide_reported, prove};
use geom_core::scalar_map::resting_on;
use geom_core::{
    Band, BandError, Circles, Decide, Margin, MarginDiag, Point2, Real, Sign, Tol, UnitVec2, Vec2,
};

use crate::validate::{FilletLeg, NoCornerReason, OverrunLegs};

pub use geom_core::ArcSweep;

/// [`turn_side`] as a winding: a left turn rounds counter-clockwise.
/// `None` on a turn decided Zero, as [`turn_side`].
pub(crate) fn turn_sense(turn: Sign) -> Option<ArcSweep> {
    match turn {
        Sign::Positive => Some(ArcSweep::Ccw),
        Sign::Negative => Some(ArcSweep::Cw),
        Sign::Zero => None,
    }
}

/// A decided turn's side σ as the literal ±1 (`+1` left), or `None`
/// for a turn decided Zero, which has no side.
pub(crate) fn turn_side<T: Real>(turn: Sign) -> Option<T> {
    turn.nonzero().map(geom_core::NonzeroSign::unit)
}

/// The shape of one leg of a fillet corner
/// ([`arc_fillet_trims`]).
///
/// A circular leg is named by its **carrier** — the circle about
/// `center` through the corner, swept `sweep` in chain order — rather
/// than by a bulge, because a fillet trims its legs and a bulge
/// describes only the untrimmed chord (see `fillet_corner`'s docs). The
/// carrier is trim-invariant, so one value describes the leg on both
/// sides of any trim.
#[derive(Clone, Copy, Debug)]
pub enum FilletLegShape<T: Real> {
    /// A straight leg: the segment between the corner and the leg's far
    /// end (the chain head for the incoming leg, `next` for the
    /// outgoing one).
    Line,
    /// A circular leg on the carrier about `center` through the corner,
    /// running in the `sweep` sense in chain order.
    Arc {
        /// The carrier circle's center in sketch coordinates; the
        /// carrier's radius is |corner − center|.
        center: Point2<T>,
        /// Which way the leg winds about `center` in chain order.
        sweep: ArcSweep,
    },
}

/// One leg of a fillet corner as [`arc_fillet_trims`] takes it: its
/// shape, the on-path point that anchors it (the chain head for the
/// incoming leg, the arrival's anchor for the outgoing one), and a
/// straight leg's authored direction in chain order, where it has one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FilletLegAt<T: Real> {
    pub shape: FilletLegShape<T>,
    pub anchor: Point2<T>,
    pub ray: Option<Vec2<T>>,
}

/// The bulge of the arc from `a` to `b` passing through `via`.
///
/// By the inscribed-angle theorem the arc's included angle is
/// θ = 2·Δ, where Δ is the signed turn from chord `a`→`via` to chord
/// `via`→`b` (independent of where on the arc `via` sits); the bulge is
/// tan(θ/4) = tan(Δ/2), [`split_half_tan`] of the split
/// `(d₁ × d₂, d₁·d₂)` of hypotenuse `|d₁|·|d₂|` (fixed order, D9) — the
/// `Via` leg's own lowering. The cross term is spelled `d₁ × (b − a)`,
/// equal over the reals since `d₂ = (b − a) − d₁`: near a full turn
/// `d₁` and `d₂` are long and nearly opposed, and their own cross
/// product cancels to the short chord's scale, while the chord's does
/// not.
///
/// **Degenerate inputs, honestly:** `via` collinear between `a` and `b`
/// gives bulge 0 (the line segment the three points describe); `via`
/// collinear *outside* the chord gives an infinite or huge value whose
/// downstream geometry validation rejects; `via` coincident with `a` or
/// `b` makes one chord zero and the bulge `NaN`, which validation
/// rejects. Total, never a panic; the sugar does not decide (no
/// predicates in evaluation code).
///
/// **Session-box gap (deferred D4 ¶4 item — see the crate docs):** a
/// *near*-collinear-outside `via` produces a finite but astronomically
/// large bulge — a carrier of ~1e15 m radius that today validates if
/// the loop is simple. Until kernel-wide session-box enforcement
/// lands, callers own the sanity of through-points.
pub fn bulge_from_via<T: Real>(a: Point2<T>, via: Point2<T>, b: Point2<T>) -> T {
    let d1 = via - a;
    let d2 = b - via;
    split_half_tan(d1.perp_dot(b - a), d1.dot(d2), d1.norm() * d2.norm())
}

/// **An arc's quarter-tangent, from a chord split — the one home.** A
/// split is a pair `(across, along)` of hypotenuse `len`, read off the
/// authored data: a tangent arc's departure against its chord, the two
/// chords at a `Via` point, an arc's half-chord against its centre's
/// offset ([`centre_split`]), a fillet corner's two legs. Its value is
/// tan(½·atan2(across, along)) — the quarter-tangent X = tan(θ/4) of the
/// arc the first three describe, tan(φ/2) of a corner's turn φ —
/// spelled `across / (len + along)` where `along ≥ 0` and
/// `(len − along) / across` where it is negative, chosen with
/// [`Real::select_le_zero`]. The two are equal over the reals, and on
/// its own side each sum has terms of one sign: the first cancels only
/// near `along = −len` (an arc near a full turn), the second only near
/// `along = len` (a short arc). An enclosure of `along` that straddles
/// zero takes the hull of two accurate arms.
pub(crate) fn split_half_tan<T: Real>(across: T, along: T, len: T) -> T {
    (-along).select_le_zero(
        split_half_tan_near(across, along, len),
        (len - along) / across,
    )
}

/// [`split_half_tan`] of a split whose `across` lies on a decided side:
/// `sense` is that decision's sign, and `held`, `sense·across`, is positive
/// by it. The three lengths are read over `held`, so `across` is the
/// literal `sense`, and the chord's length is the root of `len_sq/held²`,
/// `len_sq` its square.
///
/// The value is [`split_half_tan`]'s over the reals. The spelling states
/// the decision: a root of `len_sq` alone is a magnitude in the split's own
/// components, and nothing in the form then says that it is `held` times a
/// length without them. At `f64` the two err alike.
pub(crate) fn split_half_tan_held<T: Real>(sense: ArcSweep, held: T, along: T, len_sq: T) -> T {
    let len = (len_sq / held.powi(2)).sqrt();
    // PROBE (never merged): mutants of this function alone.
    match crate::rv_mode::get() {
        11 => return split_half_tan(T::one(), along / held, len),
        12 => return split_half_tan(sense.sign(), along / held, (len_sq / held).sqrt()),
        13 => return split_half_tan(sense.sign(), along, len),
        14 => return split_half_tan_near(sense.sign(), along / held, len),
        15 => return (len - along / held) / sense.sign(),
        _ => {}
    }
    split_half_tan(sense.sign(), along / held, len)
}

/// [`split_half_tan`]'s first arm alone, for a construction whose split
/// stays clear of `along = −len`, where it cancels: an arc fillet's
/// centre split, whose arc sweeps under a half turn. A select is one
/// atom to the symbolic tier's plain walk, so a construction that never
/// needs the second arm keeps the algebraic form the tier reads through.
pub(crate) fn split_half_tan_near<T: Real>(across: T, along: T, len: T) -> T {
    across / (len + along)
}

/// The bulge of the arc from `a` to `b` about `center`, sweeping in the
/// `sweep` direction: [`quarter_tan_about`] on the carrier through `a`,
/// so the bulge is the quarter-tangent a `Center` leg stores its sweep
/// by. [`ArcSweep::Ccw`] means "the long way round if that is what the
/// author drew": past a half turn the centre is on the chord's other
/// side, and the same expression reads the major arc.
///
/// **The center is a hint, not stored data**: the stored segment is
/// chord + bulge, whose implied center is the perpendicular-bisector
/// point at the implied radius. If `b` does not lie on the circle
/// through `a` about `center`, the stored arc still runs `a`→`b`, with
/// the quarter-tangent the half-chord and the centre's offset from it
/// give at the radius `|a − center|`. Coincident endpoints or a center
/// coincident with `a` produce poison values (`NaN`, or a zero-length
/// chord) that `validate`'s segment pass rejects
/// (`DegenerateSegment`, `NearFullArc`); total, never a panic. Nothing
/// consumes an unvalidated loop, so the guard stands on the validation
/// boundary, not on a gate in front of this formula.
pub fn bulge_from_center<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    center: Point2<T>,
    sweep: ArcSweep,
) -> T {
    quarter_tan_about(a, b, center, (a - center).norm(), sweep.sign())
}

/// The line×line fillet's computed trim geometry — the output of
/// [`line_line_fillet_trims`], consumed by the PATHS algebra's lowering
/// (`crate::path`): one closed form, one door (LIB-U2 PR-1).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineFilletTrims<T: Real> {
    /// The incoming tangent point `corner − setback·d̂₁`, `d̂₁` the
    /// incoming leg's held unit director. Meaningful only
    /// when `fit_in` is `Positive` (an exact-fit side has `t1` at the
    /// head itself and emits no straight piece; a shorter leg never gets
    /// here — the fit gate refuses first).
    pub t1: Point2<T>,
    /// The outgoing tangent point `corner + setback·d̂₂` — always the
    /// fillet arc's end.
    pub t2: Point2<T>,
    /// The fillet arc's bulge tan(φ/4), by the quarter-angle identity on
    /// tan(φ/2) (see [`line_line_fillet_trims`]'s docs).
    pub bulge: T,
    /// The incoming leg's fit classification (`Gate::FilletLegFit`, the
    /// run's linear band): `Positive` emits the straight piece + declared
    /// joint, `Zero` suppresses both (a run validation would not keep).
    pub fit_in: Sign,
    /// The outgoing leg's fit classification, same rule.
    pub fit_out: Sign,
}

/// A refusal from [`line_line_fillet_trims`], carried at the scalar so
/// the helper itself needs no bracket read (Bounds scope rule): the
/// PATHS lowering maps it into `PathError` with scalar payloads (this
/// file is the ratified fillet-gate seam).
#[derive(Clone, Copy, Debug)]
pub(crate) enum TrimRefusal<T: Real> {
    /// A Negative `Gate::FilletLegFit` on at least one leg: the tangent
    /// setback exceeds that leg's extent. Both legs ride, in
    /// `[incoming, outgoing]` order.
    DoesNotFit {
        /// Which legs the setback overruns. The outgoing leg is
        /// classified whatever the incoming one answered, because the
        /// refusal's levers name every overrun leg; it is not called an
        /// overrun where its own classification escalated.
        overrun: OverrunLegs,
        /// The tangent setback from the corner, the same on both legs.
        setback: T,
        /// The legs' extents.
        lengths: [T; 2],
        /// The tangent points the trim would cut at.
        tangents: [Point2<T>; 2],
    },
    /// An in-band or poisoned fit margin (doubled-back corners and
    /// zero legs land here).
    Escalated(Escalation),
}

/// What `Gate::FilletLegFit` passes: a run (`Positive`) or none (`Zero`).
/// A leg the setback overruns refuses, so an overrun in band is no size a
/// smaller tolerance keeps, and its ending offers none.
const RUN_PASSES: geom_core::SizedPass = geom_core::SizedPass::NonNegative;

/// The ratified line×line fillet closed form (#101 review MAJOR-1;
/// docs on the fillet constructor), extracted verbatim so the algebra
/// lowering and the builder door share one code path: with legs
/// v₁ = corner − head, v₂ = next − corner, computes tan(φ/2), the arc
/// bulge, the setback `σ·r·tan(φ/2)` (`sgn` the corner's decided turn
/// as the literal ±1, the sign of tan(φ/2) wherever that decision
/// holds, so no sign atom enters the setback), both `Gate::FilletLegFit` gates (on `band`, the
/// run's linear band: a run validation would call degenerate is a Zero
/// fit, and none is built), and the tangent points. The turn and the
/// tangent points are read off `dirs`, the legs' unit directors as the
/// verbs hold them (`v̂₁`, `v̂₂` over the reals), not off the chords over
/// their lengths: each tangent point is the corner moved along its
/// leg's director, so it lies on that leg's ray by its algebra, and no
/// root enters the turn, the setback or a tangent point. The chords'
/// lengths are read by the fit gates alone.
///
/// # Errors
///
/// [`TrimRefusal`], mapped by each door — see its docs.
pub(crate) fn line_line_fillet_trims<T: Decide>(
    head: Point2<T>,
    corner: Point2<T>,
    next: Point2<T>,
    dirs: [UnitVec2<T>; 2],
    radius: T,
    sgn: T,
    band: Band,
) -> Result<LineFilletTrims<T>, TrimRefusal<T>> {
    let v1 = corner - head;
    let v2 = next - corner;
    let [d1, d2] = dirs.map(UnitVec2::get);
    // tan(φ/2) of the corner's turn φ, by the home's select over the
    // legs' unit directors (`|d₁||d₂| = 1`): its first arm cancels at a
    // hairpin.
    let half_tan = split_half_tan(d1.perp_dot(d2), d1.dot(d2), T::one());
    let bulge = half_tan / (T::one() + (T::one() + half_tan.powi(2)).sqrt());
    let setback = sgn * radius * half_tan;
    let len1 = v1.norm_squared().sqrt();
    let len2 = v2.norm_squared().sqrt();
    let fit = |len: T| {
        decide_passing(
            Gate::FilletLegFit,
            Margin::of(len - setback),
            band,
            RUN_PASSES,
        )
        .map(|read| read.sign)
        .map_err(TrimRefusal::Escalated)
    };
    let fit_in = fit(len1)?;
    let fit_out = fit(len2);
    let t1 = corner - d1 * setback;
    let t2 = corner + d2 * setback;
    if let Some(overrun) = OverrunLegs::of(
        fit_in == Sign::Negative,
        matches!(fit_out, Ok(Sign::Negative)),
    ) {
        return Err(TrimRefusal::DoesNotFit {
            overrun,
            setback,
            lengths: [len1, len2],
            tangents: [t1, t2],
        });
    }
    let fit_out = fit_out?;
    Ok(LineFilletTrims {
        t1,
        t2,
        bulge,
        fit_in,
        fit_out,
    })
}

/// One surviving branch of the arc-carrier offset construction: the
/// fillet arc it would emit, plus the classifications and the setback
/// pair the selection ladder reads.
///
/// Every field is at the SCALAR — the setbacks in particular, because
/// the S8 ladder compares their f64 diagnostic channel and the bracket
/// read belongs to the calling door (Bounds scope rule), not here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcFilletCandidate<T: Real> {
    /// The tangent point on the incoming leg.
    pub t1: Point2<T>,
    /// The tangent point on the outgoing leg.
    pub t2: Point2<T>,
    /// The fillet arc's bulge tan(θ/4).
    pub bulge: T,
    /// The fillet arc's own centre — the offset-carrier intersection
    /// this candidate IS: the algebra door stores the fillet arc on it,
    /// and the builder door ignores it.
    pub center: Point2<T>,
    /// Whether [`center`](Self::center) lies on both offset carriers by
    /// the intersection's algebra (the crossing branch,
    /// [`crate::Held::ByConstruction`]) or only to its decided-tangent
    /// classification ([`crate::Held::ByDecision`]); see [`OffsetCentres`].
    pub centre_held: crate::Held,
    /// The fillet arc's turn sense: the corner's decided turn
    /// (`Gate::FilletCornerTurn`), a left turn rounding counter-clockwise.
    pub sense: ArcSweep,
    /// The incoming leg's `Gate::FilletLegFit` classification: `Positive`
    /// emits the trimmed piece + constructed joint, `Zero` suppresses both.
    pub fit_in: Sign,
    /// The outgoing leg's fit classification, same rule.
    pub fit_out: Sign,
    /// The `[incoming, outgoing]` tangent setbacks from the corner, in
    /// meters (arc lengths `R·Δθ` on circular legs) —
    /// [`crate::fillet_select::nearest_candidate`]'s
    /// input once the door has read the diagnostic channel.
    pub setbacks: [T; 2],
}

/// What [`arc_fillet_trims`] resolved a corner into.
#[derive(Clone, Debug)]
pub(crate) enum ArcFilletOutcome<T: Real> {
    /// Both legs are straight: the ratified line×line closed form owns
    /// this corner (one door, one construction). The arm and turn gates
    /// have already fired, in that order — delegating is the LAST thing
    /// this helper does, exactly as the shipped constructor did.
    LineLine,
    /// At least one circular leg: the surviving candidates and the
    /// undecided ones in enumeration order — the two lists never both
    /// empty.
    Arc {
        /// The corner-side, fitting candidates, in construction order.
        survivors: Vec<ArcFilletCandidate<T>>,
        /// The corner-side candidates whose fit is undecided on a leg
        /// neither of whose fits is decided Negative, in construction
        /// order, each with its `[incoming, outgoing]` setbacks: the
        /// selection reads them beside the survivors, and one that it
        /// ranks first answers with its escalation.
        undecided: Vec<UndecidedCandidate<T>>,
    },
}

/// A corner-side candidate whose fit could not be classified: its
/// escalation, and the setbacks the selection ranks it by.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UndecidedCandidate<T: Real> {
    /// The fit gate's escalation.
    pub escalation: Escalation,
    /// The `[incoming, outgoing]` tangent setbacks from the corner.
    pub setbacks: [T; 2],
}

/// A refusal from [`arc_fillet_trims`], carried at the scalar so the
/// helper itself needs no bracket read (Bounds scope rule) — the
/// [`TrimRefusal`] pattern, one level up: the algebra's mapper
/// (`path::arc_fillet`) turns it into `PathError`, reading the margins
/// it reports; the remaining payload fields stay because they are the
/// CONSTRUCTION's diagnostics, not one caller's.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ArcTrimRefusal<T: Real> {
    /// `Gate::FilletCornerArm` not Positive: no length scale, so the
    /// corner's angle means nothing. Both arms ride so the door can name
    /// the shorter leg on its own channel.
    LegDegenerate {
        /// The incoming leg's lever arm. Construction diagnostic: the
        /// surviving door reads only `arm`.
        #[allow(dead_code)]
        leg_in_arm: T,
        /// The outgoing leg's lever arm (same status).
        #[allow(dead_code)]
        leg_out_arm: T,
        /// Their minimum — the gate's margin.
        arm: T,
    },
    /// `Gate::FilletCornerTurn` Zero: the legs' turn at the corner, levered
    /// by the shorter leg's arm, does not clear the band, so the side
    /// both carriers offset toward is undecided and the construction has
    /// no corner it can cut. This is the construction's statement, not a
    /// reading of the joint: the turn is taken at the corner's legs
    /// before any setback, and validation reads the stored joint by its
    /// own rule, so it does not name the corner tangent. The payload is
    /// the margin's two factors, so the door can say which a caller may
    /// move.
    TurnInBand {
        /// `dir_in × dir_out`: the sine of the turn.
        sin_turn: T,
        /// `dir_in · dir_out` — negative means the legs double back.
        align: T,
        /// The lever arm the turn was levered by.
        arm: T,
    },
    /// `Gate::FilletEnclosingCarrier` Zero: the requested radius is the
    /// leg's own carrier radius at tolerance, with the senses that put
    /// the fillet inside it — its signed offset radius ρ = R − σ·τ·r is
    /// within ε of zero. The fillet's centre is then the carrier's
    /// centre, the fillet's circle is the carrier itself, and no point
    /// of it is a tangent point rather than another. The lever is the
    /// radius, moved off the carrier radius; the margin decided is ρ.
    CoincidesWithLegCarrier {
        /// The leg whose carrier the fillet's circle is, or `None` when
        /// it is both legs' (the smaller carrier's numbers then ride).
        leg: Option<FilletLeg>,
        /// That leg's carrier radius R.
        carrier_radius: T,
        /// Its signed offset radius ρ = R − σ·τ·r, the margin decided.
        offset_radius: T,
    },
    /// `Gate::FilletEnclosingCarrier` Negative: the requested radius demands
    /// the **enclosing** tangency on this leg — its signed offset radius
    /// ρ = R − σ·τ·r is negative, which is exactly σ·τ = +1 with r > R.
    /// The only circle of radius `r` tangent to a radius-R carrier with
    /// those senses contains that carrier whole, and the corner is a
    /// point of the carrier, so the corner is strictly inside the blend
    /// circle: the arc cannot touch the corner it would round. That is
    /// not a fillet OF the corner, and `crates/profile/README.md`
    /// rules the class permanently unreachable — so the demand refuses
    /// here, before any candidate centre exists, rather than being ranked
    /// away downstream by whichever gate happens to catch it.
    EnclosesLegCarrier {
        /// The leg whose carrier the requested radius would swallow, or
        /// `None` when it swallows BOTH — which is the ordinary case: a
        /// ρ < 0 leg forces its partner to be one too unless the corner
        /// is degenerate (`review_s2`'s
        /// `an_enclosing_leg_forces_an_equally_enclosing_partner`).
        leg: Option<FilletLeg>,
        /// The TIGHTEST class bound: the smallest carrier radius among
        /// the swallowed legs. Above it the class is certain; it is a
        /// necessary bound on any fillet of this corner, never a
        /// sufficient one — see `largest_tangent_radius`.
        carrier_radius: T,
        /// The matching signed offset radius ρ = R − σ·τ·r (negative).
        offset_radius: T,
        /// **The existence bound**, when the corner's two circular
        /// carriers define one: the largest radius whose circle can be
        /// tangent to BOTH carriers at this corner, (R₁ + R₂ − d)/2 for
        /// centres d apart. It is what a recourse may honestly endorse,
        /// and it is never above `carrier_radius` (a shared corner puts
        /// d ≥ |R₁ − R₂|, so the half-sum is at most the smaller radius).
        ///
        /// `None` where the quantity is not defined at this gate: a
        /// straight partner, or a partner whose own ρ is positive. Both
        /// are the degenerate corners the pin above rules out, and there
        /// the class bound is all the site honestly has.
        largest_tangent_radius: Option<T>,
    },
    /// A Negative `Gate::FilletLegFit` on every corner-side candidate: the
    /// radius pushes a tangent point off the far end of a leg on each
    /// of them. EVERY such candidate is carried, in enumeration order,
    /// with both legs' numbers at the scalar; which one the refusal is
    /// about is the door's pick (`map_refusal` in `path::arc_fillet`,
    /// through [`crate::fillet_select::nearest_candidate`]) — the
    /// candidate nearest to fitting, read off the diagnostic channel,
    /// so that nothing here compares.
    DoesNotFit {
        /// The first overrunning corner-side candidate.
        first: OverrunCandidate<T>,
        /// The second, where the offset carriers admitted two centres
        /// and both overran.
        second: Option<OverrunCandidate<T>>,
        /// The `[incoming, outgoing]` legs' fillets that end exactly at
        /// their anchors, for the door to assign to the candidates.
        at_anchor: [AtAnchor<T>; 2],
        /// The same legs' fillets that end their exact run
        /// ([`Leg::exact_run`]) short of their anchors, toward the corner:
        /// the far edge of that leg's exact fit.
        exact_fit_edge: [AtAnchor<T>; 2],
        /// The corner's turn sense, which every candidate rounds it in.
        sense: ArcSweep,
    },
    /// The offset carriers admit no corner-side candidate at all.
    ///
    /// The authored radius is not repeated here: the algebra door names
    /// it once, on the envelope this reason becomes an entry of.
    NoCorner {
        /// Which way it failed.
        reason: NoCornerReason,
    },
    /// `Gate::FilletHalfTurn` not Positive: the fillet turns so nearly a
    /// half turn that its legs do not place it. Its centre is where the
    /// offset curves cross nearly tangentially, and there a rounding of
    /// either leg moves the arc's middle along its own normal by that
    /// rounding over `|u₁ + u₂| = 2·cos(sweep/2)` (u the unit directions
    /// from the centre to the joints): the two legs' roundings summed,
    /// `2·arm/|u₁ + u₂|`, past the run's rounding reach
    /// ([`Leg::toward_joint`], `least_turn`'s conditioning).
    NearHalfTurn {
        /// `|u₁ + u₂|`, the chord from the half turn, the margin's factor.
        chord: T,
        /// The run's rounding reach it was decided against, metres.
        reach: f64,
        /// The two levers the door names one of ([`HalfTurnRecourse`]).
        recourse: HalfTurnRecourse<T>,
    },
    /// An in-band or poisoned gate margin.
    Escalated(Escalation),
    /// No candidate survives, and one that overruns a leg has its other
    /// leg's fit in band: no candidate of this corner can be emitted, so
    /// the escalation answers only where no other corner of the pair
    /// builds.
    OverrunUndecided(Escalation),
    /// The band could not be formed, on the conditions
    /// [`Band::linear`] states.
    Band(BandError),
}

/// One corner-side candidate whose trim overran a leg: both legs, at the
/// scalar, so the door can read which leg the deficit is on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OverrunCandidate<T: Real> {
    /// The `[incoming, outgoing]` legs' fit numbers.
    pub legs: [OverrunLeg<T>; 2],
    /// The candidate circle's centre.
    pub center: Point2<T>,
    /// Its `[incoming, outgoing]` tangent points.
    pub tangents: [Point2<T>; 2],
    /// Which branch of the offset construction it is on ([`branch`]).
    pub branch: T,
    /// Which legs the fit gate refused.
    pub overrun: OverrunLegs,
}

/// The fillet tangent to one leg's carrier exactly at that leg's
/// anchor, and to the other leg's carrier, on the corner's turn side.
///
/// Its centre is `P + r·m`, `m` the anchor's normal toward the turn,
/// and tangency to the other carrier is linear in `r` on both kinds (on
/// a circle the `r²` terms cancel), so `r` is a closed form: no search.
/// It is a fillet of the corner only where `r` and both offset radii
/// are positive and its centre is on the branch of the candidate the
/// door assigns it to; those are the door's reads, not this body's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AtAnchor<T: Real> {
    /// The radius `r`, meters.
    pub radius: T,
    /// Its centre's branch ([`branch`]).
    pub branch: T,
    /// The `[incoming, outgoing]` offset radii `R − σ·τ·r` at that
    /// radius (`None` on a straight leg).
    pub offsets: [Option<T>; 2],
}

/// One leg's fit numbers on an overrunning candidate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OverrunLeg<T: Real> {
    /// A circular leg's carrier radius and the angle at its centre the
    /// margin is taken over — the door's angular story; `None` for a
    /// straight leg.
    pub arc: Option<(T, T)>,
    /// The fit margin decided ([`Leg::fit`]), meters. Negative on a
    /// leg that overran.
    pub margin: T,
    /// The tangent setback from the corner along the leg.
    pub setback: T,
    /// The leg's extent.
    pub leg_length: T,
    /// How far past the leg's exact-fit boundary its anchor may lie and
    /// still fit exactly ([`Leg::exact_run`]).
    pub exact_run: T,
}

/// The ratified arc-carrier fillet construction (M5 S2) — the
/// [`line_line_fillet_trims`] pattern, applied to the offset-carrier
/// corner.
///
/// **One consumer, `path::arc_fillet`'s lowering**, which calls this
/// ratified construction rather than carrying a second copy of it.
///
/// Runs the arm gate, the turn gate, the enclosing-class gate, the
/// offset-carrier intersection and
/// the per-candidate reach/fit pass, in exactly the shipped order and
/// with exactly the shipped `decide` sequence, and returns EVERY
/// surviving candidate rather than one pick. The selection is the
/// caller's: the algebra applies the S8 rule
/// ([`crate::fillet_select::nearest_joint`]) over the joint
/// corner×candidate space, which is why the survivors — not a winner —
/// are what crosses this seam.
///
/// `T: Decide` only: no bracket is read here, so the interval lane's
/// diagnostics stay at the doors (Bounds scope rule).
///
/// # Errors
///
/// [`ArcTrimRefusal`], mapped by each door — see its docs.
pub(crate) fn arc_fillet_trims<T: Decide>(
    [incoming, outgoing]: [FilletLegAt<T>; 2],
    corner: Point2<T>,
    radius: T,
    tol: Tol,
) -> Result<ArcFilletOutcome<T>, ArcTrimRefusal<T>> {
    let band = Band::linear(tol).map_err(ArcTrimRefusal::Band)?;
    let (head, next) = (incoming.anchor, outgoing.anchor);
    let leg_in = Leg::at_corner(incoming, corner, FilletLeg::Incoming);
    let leg_out = Leg::at_corner(outgoing, corner, FilletLeg::Outgoing);

    // (1) the lever arm: an angle is nothing without one (D4 ¶1).
    let arm = leg_in.arm.min(leg_out.arm);
    if decide(Gate::FilletCornerArm, Margin::of(arm), band).map_err(ArcTrimRefusal::Escalated)?
        != Sign::Positive
    {
        return Err(ArcTrimRefusal::LegDegenerate {
            leg_in_arm: leg_in.arm,
            leg_out_arm: leg_out.arm,
            arm,
        });
    }

    // (2) the corner's turn: its sign is the side both carriers offset
    // toward, so the offset construction never searches.
    // Unsourced lever: the shorter leg's arm at the corner, a record's stored length with no
    // 2D extent door (`work/lever/stored-reach-scalars-a-union-cannot-be-read-from.md`).
    let turn = Margin::levered(
        leg_in.dir.perp_dot(leg_out.dir),
        geom_core::Lever::unsourced(arm),
    );
    let decided = decide(Gate::FilletCornerTurn, turn, band).map_err(ArcTrimRefusal::Escalated)?;
    let Some((sgn, sense)) = turn_side::<T>(decided).zip(turn_sense(decided)) else {
        return Err(ArcTrimRefusal::TurnInBand {
            sin_turn: leg_in.dir.perp_dot(leg_out.dir),
            align: leg_in.dir.dot(leg_out.dir),
            arm,
        });
    };

    // (2b) the enclosing class, refused before it can be constructed.
    // With σ decided, each circular leg's signed offset radius
    // ρ = R − σ·τ·r is defined, and ρ < 0 says the requested radius
    // demands a blend circle that SWALLOWS that leg's carrier: the
    // corner lies on the carrier, so it lies strictly inside the blend
    // circle, and the arc cannot touch the corner it was asked to round
    // (`crates/profile/README.md`). No door serves that
    // construction, so the demand refuses here rather than downstream —
    // where the honest answer would arrive dressed as a disjoint-offset,
    // no-corner-side or anchor-fit refusal depending only on how far past
    // the bound the radius sits.
    //
    // A Zero classification is r at that leg's carrier radius, at
    // tolerance: the fillet's circle IS the carrier, its centre the
    // carrier's centre, and it refuses typed beside the enclosing
    // class. A ρ decided Positive is the only one that reaches the
    // construction, so nothing below reads its sign again.
    //
    // BOTH circular legs are classified, always — no early return on the
    // first Negative. The bound the refusal names has to be the TIGHTEST
    // one, and a first-hit return names whichever side the enumeration
    // reached first: on unequal carriers that is the wrong number, and a
    // recourse below it re-refuses with the same variant now naming the
    // other side. Classifying both also keeps the recorded sample
    // sequence a function of the corner's CLASS, as the pass below is.
    let mut swallowed: [Option<ArcCarrier<T>>; 2] = [None, None];
    let mut coincident: [Option<ArcCarrier<T>>; 2] = [None, None];
    for ((slot, same), leg) in swallowed
        .iter_mut()
        .zip(coincident.iter_mut())
        .zip([&leg_in, &leg_out])
    {
        let Some(arc) = leg.arc else { continue };
        let rho = offset_radius(&arc, sgn, radius);
        match decide(Gate::FilletEnclosingCarrier, Margin::of(rho), band)
            .map_err(ArcTrimRefusal::Escalated)?
        {
            Sign::Negative => *slot = Some(arc),
            Sign::Zero => *same = Some(arc),
            Sign::Positive => {}
        }
    }
    if let Some(refusal) = enclosing_refusal(swallowed, sgn, radius) {
        return Err(refusal);
    }
    if let Some(refusal) = coincident_refusal(coincident, sgn, radius) {
        return Err(refusal);
    }

    // (3) the offset carriers' intersection — the candidate centers.
    let OffsetCentres {
        centres: centers,
        held: centre_held,
    } = match (leg_in.arc, leg_out.arc) {
        (None, None) => return Ok(ArcFilletOutcome::LineLine),
        (Some(arc), None) => leg_out.offset_line_circle(corner, sgn, radius, arc, band)?,
        (None, Some(arc)) => leg_in.offset_line_circle(corner, sgn, radius, arc, band)?,
        (Some(a), Some(b)) => a.offset_circles(b, sgn, radius, band)?,
    };

    // (4/5) the branch rule and the fit gate, one pass in candidate
    // order: a candidate survives when both tangent points lie *within*
    // their legs' corner-side extents — on the corner's side
    // (`Gate::FilletLegReach`, SIGNED on both leg kinds, so "past the
    // corner" really does classify Negative) and short of the far end
    // (`Gate::FilletLegFit`). Reach reads the centre ([`Leg::reach`]). Fit
    // reads the centre, the legs' authored ends, the fillets tangent at
    // those ends and the offset curves' other crossing ([`Leg::fit`]),
    // never a joint's place along its leg.
    //
    // A centre whose reach is decided Negative on either leg rounds
    // nothing at this corner and is never emitted, so its fit is not
    // read; one whose fit is decided Negative on one leg is never
    // emitted either, and its other leg's escalation answers only where
    // nothing survives. One whose fit is otherwise undecided is handed
    // back with its setbacks, and the selection reads it beside the
    // survivors: it answers only where it would be the pick
    // ([`crate::fillet_select::first_in_ladder`]). A reach that cannot
    // be classified aborts, naming its predicate: such a centre may be
    // the corner's or not, and has no place in the ladder.
    //
    // The bulge is computed per SURVIVOR rather than once for the pick:
    // it is pure evaluation (no gate, no sample), and it is the same
    // expression on the same inputs, so the emitted value is unchanged
    // bit for bit while the survivors become self-contained.
    let mut survivors: Vec<ArcFilletCandidate<T>> = Vec::with_capacity(centers.len());
    let mut overruns: [Option<OverrunCandidate<T>>; 2] = [None, None];
    let mut undecided: Option<Escalation> = None;
    let mut pending: Vec<UndecidedCandidate<T>> = Vec::new();
    let mut half_turn: Option<ArcTrimRefusal<T>> = None;
    for (index, &center) in centers.iter().enumerate() {
        let t1 = leg_in.tangent_point(center, sgn, radius);
        let t2 = leg_out.tangent_point(center, sgn, radius);
        let reach_in = prove(
            Gate::FilletLegReach,
            Margin::of(leg_in.reach(center, corner)),
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        let reach_out = prove(
            Gate::FilletLegReach,
            Margin::of(leg_out.reach(center, corner)),
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        if reach_in == Sign::Negative || reach_out == Sign::Negative {
            continue;
        }
        // A crossing near a half turn places its centre by its lever on
        // the arc's own points, which no re-posing removes: decided like
        // the least turn's pole, against the run's rounding reach. A
        // decided tangency places one centre and reads no crossing; at a
        // small sweep the chord is near 2 and the margin is the reach.
        // Such a candidate yields nothing, and the corner refuses on it
        // only where no candidate survives.
        if centre_held == crate::Held::ByConstruction {
            let chord =
                (leg_in.toward_joint(center, sgn) + leg_out.toward_joint(center, sgn)).norm();
            let reach = tol.rounding_reach();
            let arm = geom_core::Lever::<T>::session_box().length();
            let reach_t = reach.at::<T>();
            let room = reach_t * chord - (arm + arm);
            if decide(
                Gate::FilletHalfTurn,
                Margin::sign_of(room),
                Band::enclosure_sign(),
            )
            .map_err(ArcTrimRefusal::Escalated)?
                != Sign::Positive
            {
                half_turn.get_or_insert(ArcTrimRefusal::NearHalfTurn {
                    chord,
                    reach: reach.get(),
                    recourse: HalfTurnRecourse::of(
                        &leg_in,
                        &leg_out,
                        corner,
                        decided,
                        sgn,
                        [head, next],
                        arm,
                        reach_t,
                        band,
                    ),
                });
                continue;
            }
        }
        let pose = FitPose {
            centre: center,
            other_crossing: match centre_held {
                crate::Held::ByConstruction => centers
                    .iter()
                    .copied()
                    .enumerate()
                    .find(|&(k, _)| k != index)
                    .map(|(_, far)| far),
                crate::Held::ByDecision => None,
            },
            span: (t1 - center).dot(t2 - center),
            turning: sgn * (t1 - center).perp_dot(t2 - center),
        };
        let mut at_in = leg_in.fit(pose, corner, head, &leg_out, sgn, radius);
        let mut at_out = leg_out.fit(pose, corner, next, &leg_in, sgn, radius);
        let fit = |at: &mut LegFitAt<T>| {
            decide_passing(Gate::FilletLegFit, Margin::of(at.margin), band, RUN_PASSES)
                .map(|read| {
                    // The landed centre is the fillet's only where the
                    // fit is Zero: it rests on that.
                    if read.sign == Sign::Zero {
                        at.landed = resting_on(&at.landed, read.margin);
                    }
                    read.sign
                })
                .map_err(ArcTrimRefusal::Escalated)
        };
        // An overrun decided on one leg is never emitted, so an
        // escalation on its other leg stops nothing a survivor builds;
        // where nothing survives, it is the answer.
        let (fit_in, fit_out) = match (fit(&mut at_in), fit(&mut at_out)) {
            (Ok(fit_in), Ok(fit_out)) => (fit_in, fit_out),
            (Ok(Sign::Negative), Err(ArcTrimRefusal::Escalated(escalation)))
            | (Err(ArcTrimRefusal::Escalated(escalation)), Ok(Sign::Negative)) => {
                undecided.get_or_insert(escalation);
                continue;
            }
            // Undecided with neither leg decided Negative: it may be
            // the fillet asked for, which only the selection can say.
            (Err(ArcTrimRefusal::Escalated(escalation)), _)
            | (_, Err(ArcTrimRefusal::Escalated(escalation))) => {
                pending.push(UndecidedCandidate {
                    escalation,
                    setbacks: [at_in.setback, at_out.setback],
                });
                continue;
            }
            (Err(refusal), _) | (_, Err(refusal)) => return Err(refusal),
        };
        let (sb_in, sb_out) = (at_in.setback, at_out.setback);
        let overrun = OverrunLegs::of(fit_in == Sign::Negative, fit_out == Sign::Negative);
        // A Zero fit leaves no run: the fillet emitted is the one tangent
        // at that leg's authored end, its other joint that centre's foot
        // on the other carrier ([`Leg::fit`]). Where both legs fit Zero,
        // both ends are the authored ones, each within ε of the landed
        // fillet's feet.
        let (emitted, t1, t2) = match (fit_in, fit_out) {
            (Sign::Zero, Sign::Zero) => (at_in.landed, head, next),
            (Sign::Zero, _) => (
                at_in.landed,
                head,
                leg_out.tangent_point(at_in.landed, sgn, radius),
            ),
            (_, Sign::Zero) => (
                at_out.landed,
                leg_in.tangent_point(at_out.landed, sgn, radius),
                next,
            ),
            _ => (center, t1, t2),
        };
        match overrun {
            None => survivors.push(ArcFilletCandidate {
                t1,
                t2,
                bulge: {
                    // A fillet sweeps under a half turn: the home's
                    // first arm.
                    let (across, along) = centre_split(t1, t2, emitted, sgn);
                    split_half_tan_near(across, along, radius)
                },
                center: emitted,
                centre_held,
                sense,
                fit_in,
                fit_out,
                setbacks: [sb_in, sb_out],
            }),
            Some(overrun) => {
                // This candidate rounds the corner the caller named, but the
                // radius pushes a tangent point off the far end of a leg:
                // the radius-does-not-fit situation.
                //
                // Attribution to the CORNER is sound because reach is a
                // real test: a candidate rounding the OTHER intersection of
                // the two carriers stands past the corner, classifies
                // Negative, and never reaches this arm. So the numbers
                // carried are this candidate's own, for the corner the
                // author actually named.
                //
                // Which CANDIDATE the refusal is about is the door's pick (`path::arc_fillet::map_refusal`,
                // through `fillet_select::nearest_candidate`): every
                // corner-side overrun is carried out with both legs'
                // numbers, in enumeration order, so that this `T: Decide`
                // body compares nothing (Bounds scope rule) and gates
                // nothing new; an escalation in a later candidate's gates
                // aborts through `?` and drops the array with it.
                let leg_numbers = |leg: &Leg<T>, at: LegFitAt<T>| OverrunLeg {
                    arc: at.arc,
                    margin: at.margin,
                    setback: at.setback,
                    leg_length: leg.len,
                    exact_run: leg.exact_run(band, sgn, radius),
                };
                let candidate = OverrunCandidate {
                    legs: [leg_numbers(&leg_in, at_in), leg_numbers(&leg_out, at_out)],
                    center,
                    tangents: [t1, t2],
                    branch: branch(&leg_in, &leg_out, center),
                    overrun,
                };
                // Two distinct circles, or a line and a circle, meet in at
                // most two points: that is why `offset_circles` and
                // `offset_line_circle` hand back at most two centres, and
                // why two slots are the honest size. The guarantee this site
                // rests on is the producers' ARITY (each hands back a `vec!`
                // of at most two centres); the geometry is why that arity is
                // the right one. A third overrun is a broken producer, not a
                // case, and is refused loudly.
                match overruns {
                    [None, _] => overruns[0] = Some(candidate),
                    [Some(_), None] => overruns[1] = Some(candidate),
                    [Some(_), Some(_)] => {
                        unreachable!("two offset carriers meet in at most two points")
                    }
                }
            }
        }
    }
    if survivors.is_empty() && !pending.is_empty() {
        return Ok(ArcFilletOutcome::Arc {
            survivors,
            undecided: pending,
        });
    }
    if survivors.is_empty() {
        if let Some(refusal) = half_turn {
            return Err(refusal);
        }
        if let Some(escalation) = undecided {
            return Err(ArcTrimRefusal::OverrunUndecided(escalation));
        }
        return Err(match overruns {
            [Some(first), second] => {
                let at_anchor = |leg: &Leg<T>, at, other: &Leg<T>, other_at| {
                    let (radius, centre) = leg.radius_at_anchor(at, other, other_at, sgn);
                    AtAnchor {
                        radius,
                        branch: branch(&leg_in, &leg_out, centre),
                        offsets: [&leg_in, &leg_out]
                            .map(|l| l.arc.map(|a| offset_radius(&a, sgn, radius))),
                    }
                };
                // The same fillets, ended each leg's exact run short of
                // its anchor toward the corner. A leg no longer than that
                // run has no such point on it, and the door reads that
                // off the leg's extent.
                let short_of =
                    |leg: &Leg<T>| leg.point_at(corner, leg.len - leg.exact_run(band, sgn, radius));
                ArcTrimRefusal::DoesNotFit {
                    first,
                    second,
                    at_anchor: [
                        at_anchor(&leg_in, head, &leg_out, next),
                        at_anchor(&leg_out, next, &leg_in, head),
                    ],
                    exact_fit_edge: [
                        at_anchor(&leg_in, short_of(&leg_in), &leg_out, next),
                        at_anchor(&leg_out, short_of(&leg_out), &leg_in, head),
                    ],
                    sense,
                }
            }
            [None, _] => ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::NoCornerSideCandidate,
            },
        });
    }
    Ok(ArcFilletOutcome::Arc {
        survivors,
        undecided: pending,
    })
}

// ------------------------------------------------------------------
// The arc-leg fillet's private machinery (M5 S2). Everything here is
// evaluation code except the `decide` calls, which are the documented
// exception named in the module docs.
// ------------------------------------------------------------------

/// The angle swept from `from` to `to` about a center, in the `turn`
/// sense (+1 counterclockwise, −1 clockwise), reduced into [0, 2π) —
/// the arc-leg analogue of "distance along the leg".
///
/// This is the right reduction for a leg's own **extent**, which is a
/// forward sweep by construction and may legitimately exceed π. It is
/// the WRONG reduction for a setback, which must be able to come out
/// negative — see [`signed_swept`].
///
/// **Its jump sits at a zero extent**, which is a real discontinuity of
/// the forward representative and not an artifact of the spelling: a
/// difference of zero is a leg that sweeps nothing or sweeps a whole
/// turn, and those are different extents. At interval type a box
/// straddling it therefore widens to the period, honestly. Nothing
/// reaches it: a zero-extent leg is refused upstream, and a signed
/// quantity — where a near-zero difference is the interesting case —
/// goes through [`signed_swept`], which folds the raw difference once
/// rather than composing on this reduction.
///
/// A carrier's raw run between two angles is
/// `geom_core::period::Period::run_from`'s, which decides its side at
/// `Decide`; this one is the sketch's own, at `Real`, with its sense.
fn swept<T: Real>(from: T, to: T, turn: T) -> T {
    ((to - from) * turn).reduce_periodic(T::tau())
}

/// The **signed** angle swept from `from` to `to` in the `turn` sense,
/// reduced into [−π, π): "more than half a turn forward" reads as
/// "backward", which a circular leg's angle to a fillet centre needs
/// ([`Leg::turned`]); a leg's own extent, which may exceed π, takes
/// [`swept`].
///
/// A fillet centre stands on the ray from the leg's centre through the
/// joint, so its angle from the corner is the unsigned angle between two
/// spokes, in [0, π]: the folded representative loses nothing for a
/// centre on the corner side, and one past the corner reads negative.
/// The raw difference is folded once, never through [`swept`]'s window,
/// whose jump sits at the zero this reading exists to resolve; at an
/// `Interval` a difference straddling ±π spans both signs and the fit
/// escalates or refuses on it.
pub(crate) fn signed_swept<T: Real>(from: T, to: T, turn: T) -> T {
    ((to - from) * turn).reduce_periodic_centred(T::tau())
}

/// The +90° rotation of `v` (its left normal).
fn left_normal<T: Real>(v: Vec2<T>) -> Vec2<T> {
    Vec2::new(-v.y, v.x)
}

/// A circular leg's carrier: the circle about `center` through the
/// corner, with the leg's own sweep sense.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcCarrier<T: Real> {
    /// The carrier circle's center.
    pub center: Point2<T>,
    /// Its radius, |corner − center|.
    pub radius: T,
    /// The leg's sense, as authored.
    pub sweep: ArcSweep,
    /// The corner's angular coordinate on the carrier (radians).
    pub corner_angle: T,
    /// The leg's extent along the carrier, an angle in [0, 2π) swept in
    /// the leg's sense from the corner to its far end.
    pub extent: T,
}

/// One leg of a fillet corner, resolved at the corner.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg<T: Real> {
    /// The path's unit travel direction **at the corner**.
    pub dir: Vec2<T>,
    /// The carrier, for a circular leg; `None` for a straight one.
    pub arc: Option<ArcCarrier<T>>,
    /// The leg's extent in meters (chord length, or arc length R·Δθ).
    pub len: T,
    /// The leg's lever arm: its extent, folded with its carrier radius
    /// (the curvature arm) for a circular leg.
    pub arm: T,
    /// Which side of the corner this leg is.
    pub side: FilletLeg,
}

/// The enclosing-class refusal for a corner whose `[incoming, outgoing]`
/// circular legs have just been classified — `Some(arc)` where that
/// leg's ρ came out Negative — or `None` when neither did.
///
/// # The two bounds, and which one a recourse may endorse
///
/// The **class bound** is the smallest swallowed carrier radius: at or
/// above it the requested circle certainly contains that carrier, so no
/// fillet of this corner exists there. It is necessary and not
/// sufficient, and endorsing radii below it would be the dead recourse
/// this refusal exists to avoid — on the review fixtures the class bound
/// sits 3.4x above the largest radius that actually rounds the corner.
///
/// The **existence bound** is what does exist: with both carriers
/// swallowed both legs turn the same way (σ·τ = +1 on each), so an
/// ordinary candidate has offset radii ρᵢ = Rᵢ − r, and the two offset
/// circles meet exactly while ρ₁ + ρ₂ ≥ d — that is r ≤ (R₁ + R₂ − d)/2,
/// the largest circle tangent to both carriers here. (The other
/// clearance, d ≥ |ρ₁ − ρ₂| = |R₁ − R₂|, is r-free and holds at any
/// shared corner.) A shared corner also puts d ≥ |R₁ − R₂|, which makes
/// this bound at most the smaller radius — so it is always the tighter
/// of the two, and it is the one the sentence endorses.
///
/// It is still a bound on TANGENCY, not on the whole construction: a
/// short anchored leg can require less, and says so in its own refusal.
/// The sentence claims exactly that much.
fn enclosing_refusal<T: Real>(
    swallowed: [Option<ArcCarrier<T>>; 2],
    sgn: T,
    radius: T,
) -> Option<ArcTrimRefusal<T>> {
    let bound = |arc: ArcCarrier<T>| (arc.radius, offset_radius(&arc, sgn, radius));
    let (leg, (carrier_radius, offset_radius), largest_tangent_radius) = match swallowed {
        [None, None] => return None,
        [Some(a), None] => (Some(FilletLeg::Incoming), bound(a), None),
        [None, Some(b)] => (Some(FilletLeg::Outgoing), bound(b), None),
        [Some(a), Some(b)] => {
            let ((ra, rhoa), (rb, rhob)) = (bound(a), bound(b));
            // `min` rather than a comparison: which leg carries the
            // tighter bound is not a decision the construction takes,
            // and the two ρ order with their radii (both are Rᵢ − r).
            (
                None,
                (ra.min(rb), rhoa.min(rhob)),
                // Both legs swallowed: σ·τ is +1 on each.
                Some(touching_radius(&a, 1, &b, 1)),
            )
        }
    };
    Some(ArcTrimRefusal::EnclosesLegCarrier {
        leg,
        carrier_radius,
        offset_radius,
        largest_tangent_radius,
    })
}

/// The coincident-carrier refusal for a corner whose `[incoming,
/// outgoing]` circular legs have just been classified — `Some(arc)`
/// where that leg's ρ came out Zero — or `None` when neither did.
fn coincident_refusal<T: Real>(
    coincident: [Option<ArcCarrier<T>>; 2],
    sgn: T,
    radius: T,
) -> Option<ArcTrimRefusal<T>> {
    let numbers = |arc: ArcCarrier<T>| (arc.radius, offset_radius(&arc, sgn, radius));
    let (leg, (carrier_radius, offset_radius)) = match coincident {
        [None, None] => return None,
        [Some(a), None] => (Some(FilletLeg::Incoming), numbers(a)),
        [None, Some(b)] => (Some(FilletLeg::Outgoing), numbers(b)),
        // The smaller carrier, as [`enclosing_refusal`] names the
        // tightest bound, by `min` rather than a comparison.
        [Some(a), Some(b)] => {
            let ((ra, rhoa), (rb, rhob)) = (numbers(a), numbers(b));
            (None, (ra.min(rb), rhoa.min(rhob)))
        }
    };
    Some(ArcTrimRefusal::CoincidesWithLegCarrier {
        leg,
        carrier_radius,
        offset_radius,
    })
}

/// A circular leg's **signed** offset radius ρ = R − σ·τ·r (the
/// construction section of [`arc_fillet_trims`]).
///
/// # The sign is a classification, and it is the one this construction
/// owns
///
/// ρ > 0 is the ordinary tangency; ρ < 0 is the ENCLOSING one — the
/// blend circle contains the leg's carrier, hence the corner. That class
/// is permanently refused (`crates/profile/README.md`), and this
/// function is where the refusal reads its verdict: `arc_fillet_trims`'
/// `Gate::FilletEnclosingCarrier` gate classifies this value, so the
/// construction's own ρ decides the class rather than a second
/// re-derivation kept in step with this one by hand. Everything below —
/// the offset intersections, the measured-spoke projection with its
/// signed flip — takes ρ as given and never re-decides it.
fn offset_radius<T: Real>(arc: &ArcCarrier<T>, sgn: T, radius: T) -> T {
    arc.radius - sgn * arc.sweep.sign::<T>() * radius
}

/// Which branch of a corner's offset construction a candidate centre
/// `o` is on, as a signed quantity: the side of the carriers' axis it
/// lies on — the centre line of two circles, or the line's direction
/// through a circle's centre — which a branch keeps as the radius
/// moves. Zero on a straight pair, which has one branch.
fn branch<T: Real>(leg_in: &Leg<T>, leg_out: &Leg<T>, o: Point2<T>) -> T {
    match (leg_in.arc, leg_out.arc) {
        (Some(a), Some(b)) => (b.center - a.center).perp_dot(o - a.center),
        (Some(a), None) => (o - a.center).dot(leg_out.dir),
        (None, Some(b)) => (o - b.center).dot(leg_in.dir),
        (None, None) => T::zero(),
    }
}

/// **The half-turn refusal's two levers**, read at the scalar for the
/// door to name the one that builds ([`ArcTrimRefusal::NearHalfTurn`]).
///
/// Each offset radius is linear in r, `ρ = R − σ·τ·r` (σ the corner's
/// turn), so both are closed forms:
///
/// - **the touching radius**, where the offset curves touch and the
///   decided-tangent arm builds: the largest radius that fits the
///   curves ([`touching_radius`]; line × arc, `|n·(O − C) − r| = ρ` at
///   `r = (n·(O − C) + σ·τ·R)/2`, n the line's normal toward the turn and
///   C the corner). It fits the corner where its fillet also fits the
///   legs, which `touching_fits` carries;
/// - **the clearing radius**, where the chord from the half turn is
///   twice its bound, `|u₁ + u₂| = 4·box/reach`. With `C` the sweep's
///   cosine there (`8·(box/reach)² − 1`): on line × arc `cos = σ·τ·(d₀ −
///   r)/ρ`, d₀ = `n·(O − C)`, so `r = (C·R − σ·τ·d₀)/(σ·τ·(C − 1))`; on
///   arc × arc `cos = σ·τ₁·σ·τ₂·(ρ₁² + ρ₂² − d²)/(2ρ₁ρ₂)`, a quadratic in
///   r, both roots carried. A radius at or below the larger root under
///   the asked one turns the fillet clear of the class with room.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HalfTurnRecourse<T: Real> {
    /// The touching radius, or `None` where the touch does not move
    /// with r.
    pub touching: Option<T>,
    /// The fillet at the touching radius, read as fitting: its fit
    /// margins `[incoming, outgoing]` ([`Leg::fit`], the distance
    /// reading a decided tangency takes).
    pub touching_fits: [T; 2],
    /// How far below the touching radius a typed-back value may lie and
    /// still read the offset curves as touching: a quarter of the
    /// band's coincidence threshold, the curves' clearance moving by at
    /// most twice the radius's change.
    pub touching_window: T,
    /// The clearing radii (a line × arc corner's one, twice).
    pub clearing: [T; 2],
}

impl<T: Real> HalfTurnRecourse<T> {
    #[allow(clippy::too_many_arguments)]
    fn of(
        leg_in: &Leg<T>,
        leg_out: &Leg<T>,
        corner: Point2<T>,
        decided: Sign,
        sgn: T,
        ends: [Point2<T>; 2],
        arm: T,
        reach: T,
        band: Band,
    ) -> Self {
        let turn = match decided {
            Sign::Positive => 1_i8,
            _ => -1,
        };
        let side = |arc: &ArcCarrier<T>| {
            turn * match arc.sweep {
                ArcSweep::Ccw => 1_i8,
                ArcSweep::Cw => -1,
            }
        };
        let two = T::from_f64(2.0);
        let ratio = arm / reach;
        let cosine = T::from_f64(8.0) * ratio.powi(2) - T::one();
        let (touching, centre, clearing) = match (leg_in.arc, leg_out.arc) {
            (None, None) => (None, corner, [T::zero(), T::zero()]),
            (Some(arc), None) | (None, Some(arc)) => {
                let line = if leg_in.arc.is_none() {
                    leg_in
                } else {
                    leg_out
                };
                let n = left_normal(line.dir) * T::integer(turn);
                let st = T::integer(side(&arc));
                let d0 = n.dot(arc.center - corner);
                let r = (d0 + st * arc.radius) / two;
                let clear = (cosine * arc.radius - st * d0) / (st * (cosine - T::one()));
                // The touching centre is O's foot on the offset line.
                (Some(r), arc.center + n * (r - d0), [clear, clear])
            }
            (Some(a), Some(b)) => {
                let (sa, sb) = (side(&a), side(&b));
                let r = touching_radius(&a, sa, &b, sb);
                let (u, d) = (b.center - a.center).direction_and_length();
                let (ra, rb) = (a.radius - T::integer(sa) * r, b.radius - T::integer(sb) * r);
                // Touching outside: the centre is ρ₁ along the link;
                // inside: on the link's line beyond the smaller circle.
                let centre = if sa == sb {
                    a.center + u * ra
                } else {
                    let (beyond_b, beyond_a) = (a.center + u * ra, b.center - u * rb);
                    let pick = rb - ra;
                    Point2::new(
                        pick.select_le_zero(beyond_b.x, beyond_a.x),
                        pick.select_le_zero(beyond_b.y, beyond_a.y),
                    )
                };
                let k = T::integer(sa * sb);
                let (s1, s2) = (T::integer(sa), T::integer(sb));
                let qa = two * k * (T::one() - cosine);
                let qb = -(two * k) * (s1 * a.radius + s2 * b.radius)
                    + two * cosine * (s1 * b.radius + s2 * a.radius);
                let qc = k * (a.radius.powi(2) + b.radius.powi(2) - d.powi(2))
                    - two * cosine * a.radius * b.radius;
                let root = (qb.powi(2) - T::from_f64(4.0) * qa * qc).sqrt();
                (
                    Some(r),
                    centre,
                    [(-qb - root) / (qa + qa), (-qb + root) / (qa + qa)],
                )
            }
        };
        let touching_fits = match touching {
            Some(r) => {
                let pose = FitPose {
                    centre,
                    other_crossing: None,
                    span: T::zero(),
                    turning: T::zero(),
                };
                [
                    leg_in.fit(pose, corner, ends[0], leg_out, sgn, r).margin,
                    leg_out.fit(pose, corner, ends[1], leg_in, sgn, r).margin,
                ]
            }
            None => [T::zero(), T::zero()],
        };
        Self {
            touching,
            touching_fits,
            touching_window: band.zero_width().times(geom_core::lit!(0.25)).at::<T>(),
            clearing,
        }
    }
}

/// **The radius at which two circular legs' offset circles touch**, the
/// largest that fits them, with `sa`, `sb` the legs' `σ·τ`: externally,
/// where `ρ₁ + ρ₂ = d`, when they are equal (the internal clearance is
/// then r-free); internally, where `|ρ₁ − ρ₂| = d`, at the larger root,
/// when they differ (the external clearance is then r-free).
fn touching_radius<T: Real>(a: &ArcCarrier<T>, sa: i8, b: &ArcCarrier<T>, sb: i8) -> T {
    let d = (b.center - a.center).norm();
    if sa == sb {
        (a.radius + b.radius - d) / T::integer(sa + sb)
    } else {
        let k = T::integer(sa - sb);
        ((a.radius - b.radius - d) / k).max((a.radius - b.radius + d) / k)
    }
}

/// **How far a recourse's value may lie past its exact boundary and
/// still fit exactly**: half the band's coincidence threshold. The fit
/// gate reads a run on that band, and a margin inside it is a Zero fit
/// (`RUN_PASSES`): the fillet ends at the anchor, with no sliver of the
/// leg between them. A value whose margin lies in `[0, reach]` is
/// therefore the fillet that ends exactly at the anchor, at this
/// tolerance; the float of the exact boundary itself can land on the
/// overrun side, which the window's fitting side keeps it off.
pub(crate) fn exact_fit_reach<T: Real>(band: Band) -> T {
    band.zero_width().times(geom_core::lit!(0.5)).at::<T>()
}

impl<T: Real> Leg<T> {
    /// The point of this leg at `setback` from `corner` along it,
    /// toward its far end (meters; an arc length on a circular leg) —
    /// the inverse of [`Self::setback`].
    fn point_at(&self, corner: Point2<T>, setback: T) -> Point2<T> {
        match (self.arc, self.side) {
            (None, FilletLeg::Incoming) => corner - self.dir * setback,
            (None, FilletLeg::Outgoing) => corner + self.dir * setback,
            (Some(arc), side) => {
                let turned = arc.sweep.sign::<T>() * setback / arc.radius;
                let angle = match side {
                    FilletLeg::Incoming => arc.corner_angle - turned,
                    FilletLeg::Outgoing => arc.corner_angle + turned,
                };
                let (sin, cos) = angle.sin_cos();
                arc.center + Vec2::new(cos, sin) * arc.radius
            }
        }
    }

    /// **The unit direction from a fillet centre `center` to its joint
    /// on this leg**, on the turn side `sgn`: the leg's normal away from
    /// the turn on a straight leg; on a circular one the spoke through
    /// the centre, outward where the fillet lies inside the carrier
    /// (`σ·τ` positive) and inward where it lies outside.
    fn toward_joint(&self, center: Point2<T>, sgn: T) -> Vec2<T> {
        match self.arc {
            None => left_normal(self.dir) * (-sgn),
            Some(arc) => {
                let spoke = center - arc.center;
                spoke * (sgn * arc.sweep.sign::<T>() / spoke.norm())
            }
        }
    }

    /// **How far a run on this leg may lie past its exact-fit boundary
    /// and still fit exactly**: [`exact_fit_reach`] in fit margin, read
    /// as a run. The fit margin grows by at most `ρ/R` per unit of run
    /// (ρ the offset radius on a circular leg, 1 on a straight one;
    /// [`Self::fit`]): under a quarter turn by `s` times that, s ≤ 1 the
    /// sweep's sine, which this leaves out. So a run within
    /// `reach·R/max(R, ρ)` has a margin within the reach, and errs toward
    /// the anchor by up to 1/s.
    fn exact_run(&self, band: Band, sgn: T, radius: T) -> T {
        let reach = exact_fit_reach::<T>(band);
        match self.arc {
            None => reach,
            Some(arc) => reach * arc.radius / arc.radius.max(offset_radius(&arc, sgn, radius)),
        }
    }

    /// The fillet tangent to this leg's carrier exactly at its anchor
    /// `at` and to `other`'s carrier (anchored at `other_at`), on the
    /// `sgn` turn side: its radius and its centre ([`AtAnchor`]).
    fn radius_at_anchor(
        &self,
        at: Point2<T>,
        other: &Self,
        other_at: Point2<T>,
        sgn: T,
    ) -> (T, Point2<T>) {
        let dir = match self.arc {
            None => self.dir,
            Some(arc) => left_normal(at - arc.center) * (arc.sweep.sign::<T>() / arc.radius),
        };
        let m = left_normal(dir) * sgn;
        let radius = match other.arc {
            // σ·n₂·(P + r·m − A₂) = r.
            None => {
                let n2 = left_normal(other.dir);
                sgn * n2.dot(at - other_at) / (T::one() - sgn * n2.dot(m))
            }
            // |P + r·m − c₂| = R₂ − σ·τ₂·r.
            Some(arc) => {
                let w = at - arc.center;
                let half = w.dot(m) + sgn * arc.sweep.sign::<T>() * arc.radius;
                (arc.radius.powi(2) - w.norm_squared()) / (half + half)
            }
        };
        (radius, at + m * radius)
    }

    /// Resolves `shape` into the leg between `corner` and `far` (the
    /// chain head for the incoming side, `next` for the outgoing one).
    ///
    /// A straight leg whose direction was authored (`ray`, unit, in
    /// chain order) runs along it, its extent the far end's height
    /// along it from the corner; otherwise its direction is the chord's.
    /// The corner and a near anchor are close points of the scene, so a
    /// direction re-derived from them carries the scene's rounding over
    /// their distance.
    ///
    /// Total: a zero-length straight leg or a corner-coincident arc
    /// center yields poison, which the constructor's arm gate refuses
    /// typed.
    fn at_corner(leg: FilletLegAt<T>, corner: Point2<T>, side: FilletLeg) -> Self {
        let FilletLegAt {
            shape,
            anchor: far,
            ray,
        } = leg;
        match shape {
            FilletLegShape::Line => {
                let v = match side {
                    FilletLeg::Incoming => corner - far,
                    FilletLeg::Outgoing => far - corner,
                };
                let (dir, len) = match ray {
                    Some(dir) => (dir, v.dot(dir)),
                    None => v.direction_and_length(),
                };
                Self {
                    dir,
                    arc: None,
                    len,
                    arm: len,
                    side,
                }
            }
            FilletLegShape::Arc { center, sweep } => {
                let turn = sweep.sign::<T>();
                let to_corner = corner - center;
                let radius = to_corner.norm_squared().sqrt();
                // The tangent at the corner: τ·(C − O)⟂ / R.
                let dir = left_normal(to_corner) * (turn / radius);
                // atan2: user — an angle the user states or reads
                let corner_angle = to_corner.y.atan2(to_corner.x);
                let to_far = far - center;
                // atan2: user — an angle the user states or reads
                let far_angle = to_far.y.atan2(to_far.x);
                let extent = match side {
                    FilletLeg::Incoming => swept(far_angle, corner_angle, turn),
                    FilletLeg::Outgoing => swept(corner_angle, far_angle, turn),
                };
                let len = radius * extent;
                Self {
                    dir,
                    arc: Some(ArcCarrier {
                        center,
                        radius,
                        sweep,
                        corner_angle,
                        extent,
                    }),
                    len,
                    // The curvature arm folded with the extent — the
                    // `geom_brep::WedgeRead::Wedge` lever-arm rule (D4 ¶1).
                    arm: len.min(radius),
                    side,
                }
            }
        }
    }

    /// The exact tangent point of the radius-`radius` circle centered at
    /// `center` on this leg's carrier.
    ///
    ///
    /// On a circular leg it is the centre pushed out along its spoke
    /// `center − O` to the carrier, dividing by the spoke's MEASURED
    /// length signed like ρ, so the point lies on the carrier to a
    /// relative rounding of R for any `center`, and P's radial error is
    /// discarded rather than multiplied by `R/|ρ|`. What stays is P's
    /// error across the spoke times `R/|ρ|`: the joint slides along its
    /// carrier, which is why no verdict reads the joint's place along a
    /// circular leg ([`Self::reach`], [`Self::fit`] read the centre).
    /// ρ is decided positive before any centre is placed, so the spoke
    /// points from O toward the joint.
    fn tangent_point(&self, center: Point2<T>, sgn: T, radius: T) -> Point2<T> {
        match self.arc {
            None => center - left_normal(self.dir) * (sgn * radius),
            Some(arc) => {
                let spoke = center - arc.center;
                arc.center + spoke * (arc.radius / spoke.norm())
            }
        }
    }

    /// On a straight leg, `q`'s height along the leg from the corner,
    /// positive on the corner side and negative past it.
    fn setback(&self, q: Point2<T>, corner: Point2<T>) -> T {
        match self.side {
            FilletLeg::Incoming => geom_core::Line2 {
                origin: q,
                dir: self.dir,
            }
            .height(corner),
            FilletLeg::Outgoing => geom_core::Line2 {
                origin: corner,
                dir: self.dir,
            }
            .height(q),
        }
    }

    /// The signed angle swept at a circular leg's centre from the corner
    /// to the spoke through `q`, positive on the corner side
    /// ([`signed_swept`]).
    fn turned(arc: ArcCarrier<T>, side: FilletLeg, q: Point2<T>) -> T {
        let spoke = q - arc.center;
        // atan2: user — an angle the user states or reads
        let at = spoke.y.atan2(spoke.x);
        let turn = arc.sweep.sign::<T>();
        match side {
            FilletLeg::Incoming => signed_swept(at, arc.corner_angle, turn),
            FilletLeg::Outgoing => signed_swept(arc.corner_angle, at, turn),
        }
    }
}

impl<T: Real> Leg<T> {
    /// **Which side of the corner the fillet touches this leg on**, as
    /// a margin positive on the corner side (`Gate::FilletLegReach`).
    ///
    /// On a straight leg it is the centre's projection on the leg from
    /// the corner, which is the tangent point's setback. On a circular
    /// leg it is the signed distance of the centre `center`
    /// from the line through the leg's centre O and the corner, positive
    /// where the centre stands on the leg's corner side: the tangent
    /// point lies on the ray from O through the centre, so this is the
    /// sign of its setback, read without the joint.
    fn reach(&self, center: Point2<T>, corner: Point2<T>) -> T {
        match self.arc {
            None => self.setback(center, corner),
            Some(arc) => {
                let across = (corner - arc.center).perp_dot(center - arc.center) / arc.radius;
                let turn = arc.sweep.sign::<T>();
                match self.side {
                    FilletLeg::Incoming => -turn * across,
                    FilletLeg::Outgoing => turn * across,
                }
            }
        }
    }

    /// **How the fillet of `pose` fits on this leg**, whose authored end
    /// is `end`: the joint's setback from the corner along the leg
    /// (meters, told and not decided), the fit margin `Gate::FilletLegFit`
    /// decides, the angle at a circular leg's centre from the joint to
    /// the end (told), and the centre of the fillet that ends exactly at
    /// `end` ([`Self::landed`]).
    ///
    /// The margin is how far the fillet's arc would move if the fillet
    /// ended exactly at the leg's end, positive where the leg runs on
    /// past the joint:
    ///
    /// - **the distance between the centres**, the landed one P_A and
    ///   the candidate's P, signed by the run: `len − setback` on a
    ///   straight leg, the chord `2ρ·sin(Δθ/2)` of the offset circle on a
    ///   circular one (Δθ the angle at the leg's centre from P to the
    ///   end). It is the reading from a quarter turn up, on a decided
    ///   tangency, and wherever P_A is nearer the offset curves' other
    ///   crossing P′ than P: the landed fillet then stands about P′, and
    ///   the arc moves by at least `|P_A − P|`;
    /// - **the landed fillet's clearance from `other`'s offset curve**
    ///   ([`Self::clearance`]), where the sweep is under a quarter turn
    ///   and P_A is nearer P than P′. It reads no crossing and no place
    ///   along either curve, and is zero at P and again at P′, which is
    ///   why its domain stops halfway. P_A moves along this leg's offset
    ///   curve by `ρ/R` per unit of run (1 on a straight leg), and the
    ///   clearance grows by `s` times that (s the sweep's sine, oriented
    ///   by [`FitPose::turning`]), so a margin within the band is a run
    ///   within `K·ε·R/(ρ·s)`.
    ///
    /// The pick by the sweep, on [`FitPose::span`], is a choice and not a
    /// decision: the two readings agree to first order at a quarter turn.
    /// The pick by the nearer crossing switches between readings that do
    /// not agree there, and is a decision about which fillet the landing
    /// would be: at the halfway point the distance reads half the
    /// crossings' distance apart, which the crossing's decision put past
    /// the band.
    ///
    /// A margin within ε is a Zero fit: the fillet emitted is the
    /// landed one, tangent at `end` ([`arc_fillet_trims`]). A margin in
    /// the band refuses, and one past it builds at P.
    fn fit(
        &self,
        pose: FitPose<T>,
        corner: Point2<T>,
        end: Point2<T>,
        other: &Self,
        sgn: T,
        radius: T,
    ) -> LegFitAt<T> {
        let center = pose.centre;
        let landed = self.landed(end, sgn, radius);
        let (setback, between, arc) = match self.arc {
            None => {
                let setback = self.setback(center, corner);
                (setback, self.len - setback, None)
            }
            Some(arc) => {
                let theta = Self::turned(arc, self.side, center);
                let angle = arc.extent - theta;
                let rho = offset_radius(&arc, sgn, radius);
                let chord = (rho + rho) * (angle * T::from_f64(0.5)).sin();
                (arc.radius * theta, chord, Some((arc.radius, angle)))
            }
        };
        let margin = match pose.other_crossing {
            None => between,
            Some(far) => {
                let height = other.clearance(landed, corner, sgn, radius);
                let clearance = pose.turning.select_le_zero(-height, height);
                // Nearer P than P′: the clearance; nearer P′: the landed
                // fillet stands about P′, and the distance reads.
                let nearer = (landed - center).norm() - (landed - far).norm();
                let small_sweep = nearer.select_le_zero(clearance, between);
                pose.span.select_le_zero(between, small_sweep)
            }
        };
        LegFitAt {
            setback,
            margin,
            arc,
            landed,
        }
    }

    /// **The centre of the fillet tangent to this leg at `end`**, on the
    /// turn side `sgn`: `O + ρ·(end − O)/R` on a circular leg (ρ its
    /// offset radius), `end + n·r` on a straight one, `n` the leg's
    /// normal toward the turn. On this leg's offset curve by
    /// construction.
    fn landed(&self, end: Point2<T>, sgn: T, radius: T) -> Point2<T> {
        match self.arc {
            None => end + left_normal(self.dir) * (sgn * radius),
            Some(arc) => {
                arc.center + (end - arc.center) * (offset_radius(&arc, sgn, radius) / arc.radius)
            }
        }
    }

    /// **`q`'s height over this leg's offset curve**, toward the turn
    /// side: zero on the curve, positive on the side the fillet's centre
    /// moves to as the other leg's end runs past its joint.
    /// `n·(q − corner) − r` on a straight leg, `n` its normal toward the
    /// turn; `σ·τ·(ρ − |q − O|)` on a circular one, whose fillet side is
    /// toward O where `σ·τ` is positive. Read as a difference of
    /// distances of the scene's own size: no crossing enters it.
    fn clearance(&self, q: Point2<T>, corner: Point2<T>, sgn: T, radius: T) -> T {
        match self.arc {
            None => (left_normal(self.dir) * sgn).dot(q - corner) - radius,
            Some(arc) => {
                sgn * arc.sweep.sign::<T>()
                    * (offset_radius(&arc, sgn, radius) - (q - arc.center).norm())
            }
        }
    }
}

/// One leg's fit, as [`Leg::fit`] reads it off the fillet's centre.
#[derive(Clone, Copy, Debug)]
struct LegFitAt<T: Real> {
    /// The joint's setback from the corner along the leg, meters.
    setback: T,
    /// The margin `Gate::FilletLegFit` decides, meters.
    margin: T,
    /// A circular leg's carrier radius and the angle at its centre from
    /// the joint to the leg's end.
    arc: Option<(T, T)>,
    /// The centre of the fillet that ends exactly at the leg's end
    /// ([`Leg::landed`]).
    landed: Point2<T>,
}

/// What a candidate tells its legs' fit readings ([`Leg::fit`]).
#[derive(Clone, Copy, Debug)]
struct FitPose<T: Real> {
    /// The candidate's centre P.
    centre: Point2<T>,
    /// The offset curves' other crossing P′ where P is a crossing, or
    /// `None` on a decided tangency, whose one centre stands on the line
    /// of centres and whose clearance grows with the run squared and
    /// carries no side.
    other_crossing: Option<Point2<T>>,
    /// `(t₁ − P)·(t₂ − P)`, r² times the cosine of the fillet's sweep.
    span: T,
    /// `σ·(t₁ − P) × (t₂ − P)`, r² times the sweep's sine in the turn's
    /// sense: the sign the clearance grows by as a leg's end runs past
    /// this candidate's joint.
    turning: T,
}

// The two offset-carrier intersections live as inherent methods on the
// types they belong to, and NOT as free functions, for a discipline
// reason worth stating: their scalar parameter carries decision
// capability (`Decide + Bounds`) on top of the scalar bound, and the
// evaluation-code tripwire greps `crates/*/src` for a scalar type
// parameter widened in place, while clippy's `multiple_bound_locations`
// rejects splitting one function's bounds across the parameter list and
// a `where` clause. An impl block whose scalar bound is the plain one,
// with the decision capability declared on the method, satisfies both —
// and it is the same shape the raw builder's own gated methods use.

impl<T: Real> Leg<T> {
    /// The candidate centers where THIS (straight) leg's offset line
    /// meets the other leg's offset circle `arc` (0, 1 or 2, in fixed
    /// order).
    fn offset_line_circle(
        &self,
        corner: Point2<T>,
        sgn: T,
        radius: T,
        arc: ArcCarrier<T>,
        band: Band,
    ) -> Result<OffsetCentres<T>, ArcTrimRefusal<T>>
    where
        T: Decide,
    {
        let normal = left_normal(self.dir);
        let offset = geom_core::Line2 {
            origin: corner + normal * (sgn * radius),
            dir: self.dir,
        };
        let rho = offset_radius(&arc, sgn, radius);
        // The centre's side of the offset line and the half-chord are
        // `Line2`'s readings. The candidates stand on the centre's foot
        // `C − n̂·h`, which keeps an axis-aligned corner exact (the
        // `path_differential` line-by-arc row), where `origin + dir·t`
        // at `Line2::circle_heights` would round it off by an ulp.
        let h = offset.side(arc.center);
        let foot = arc.center - normal * h;
        // ρ is decided positive (`Gate::FilletEnclosingCarrier`); `h` is a
        // side no gate decided.
        let depth = decide_reported(
            Gate::FilletOffsetLineCircle,
            Margin::of(rho - h.abs()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        match depth.sign {
            // powi(2)-discipline squares: ρ and h both straddle zero
            // in general (ci.yml's "interval-square powi(2) allowlist").
            Sign::Positive => {
                let half = offset.half_chord(arc.center, rho.powi(2));
                Ok(OffsetCentres::crossing([
                    foot + self.dir * half,
                    foot - self.dir * half,
                ]))
            }
            // Decided tangent: the single candidate IS the foot — no
            // sqrt of a rounding-signed zero.
            Sign::Zero => Ok(OffsetCentres::tangent(foot, depth.margin)),
            Sign::Negative => Err(ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::OffsetCarriersDisjoint,
            }),
        }
    }
}

impl<T: Real> ArcCarrier<T> {
    /// The candidate centers where this carrier's offset circle meets
    /// `other`'s (0, 1 or 2, in fixed order), each offset radius ρ
    /// already decided positive by the caller.
    ///
    /// The clearances decide whether the offset circles meet; the
    /// centres are then placed by [`Circles`]: the radical foot and the
    /// half-chord are products of those same clearances, so each is
    /// read to a relative rounding of its own size, and a centre lies
    /// within a few roundings of the scene's magnitude of both offset
    /// circles whatever their radii, a short ρ included.
    fn offset_circles(
        self,
        other: ArcCarrier<T>,
        sgn: T,
        radius: T,
        band: Band,
    ) -> Result<OffsetCentres<T>, ArcTrimRefusal<T>>
    where
        T: Decide,
    {
        let r1 = offset_radius(&self, sgn, radius);
        let r2 = offset_radius(&other, sgn, radius);
        let dist = (other.center - self.center).norm_squared().sqrt();
        let placed = Circles::new(dist, r1, r2).at(self.center, other.center);
        let offsets = placed.pair();
        let external = decide_reported(
            Gate::FilletOffsetCirclesExternal,
            Margin::of(offsets.reach()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        let internal = decide_reported(
            Gate::FilletOffsetCirclesInternal,
            Margin::of(offsets.internal()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        if external.sign == Sign::Negative || internal.sign == Sign::Negative {
            return Err(ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::OffsetCarriersDisjoint,
            });
        }
        let tangency = [external, internal]
            .into_iter()
            .find(|gap| gap.sign == Sign::Zero);
        if let Some(tangency) = tangency {
            // Decided tangent: the radical foot lies on the link, so its
            // radial projections onto the two offset circles are their
            // nearest points, and the centre is midway between them.
            let foot = placed.foot();
            let near = |centre: Point2<T>, offset: T| {
                let spoke = foot - centre;
                centre + spoke * (offset / spoke.norm())
            };
            let (on_self, on_other) = (near(self.center, r1), near(other.center, r2));
            return Ok(OffsetCentres::tangent(
                on_self.mid(on_other),
                tangency.margin,
            ));
        }
        Ok(OffsetCentres::crossing(placed.crossings()))
    }
}

/// The candidate centres an offset-carrier intersection hands back (0,
/// 1 or 2, in fixed order), with what its algebra proves of them.
///
/// **A crossing proves its centres** ([`crate::Held::ByConstruction`]): on
/// the line×circle branch the centre is the foot on the offset line
/// moved `√(ρ² − h²)` along it, and on the circle×circle branch it is
/// `along` down the link and `√(ρ₁² − along²)` across it, so it lies on
/// both offset carriers over the reals wherever the decided-positive
/// radicand is, and each tangent point — the centre's foot on its leg's
/// carrier — is the fillet radius from it. **A decided tangency proves
/// nothing**: the one candidate is the point the offset carriers would
/// touch at — the foot on the offset line, or the point on the link
/// midway between the two offset circles — which is on them only to the
/// `fillet_offset_*` classification that called them tangent
/// ([`crate::Held::ByDecision`]). Its distances from the two offset
/// carriers sum to their gap `g`, so the fillet's two rims carry `g`
/// between them: the midpoint puts `g/2` on each rim, the foot puts `g`
/// on the circle's and nothing on the line's. Where the carriers are
/// separated by `g`, no centre lies nearer both, and that sum is the
/// floor. Where they overlap by `g`, they really cross at two points
/// that carry no rim error, but those sit about `√(g·ρ)` off the
/// link, where their place is ill-conditioned in `g`. The decision
/// says tangent, so one candidate is returned, and on that side `g` is
/// a bound on its rims rather than the least they could be.
struct OffsetCentres<T: Real> {
    centres: Vec<Point2<T>>,
    held: crate::Held,
}

impl<T: Decide> OffsetCentres<T> {
    fn crossing(centres: [Point2<T>; 2]) -> Self {
        Self {
            centres: centres.to_vec(),
            held: crate::Held::ByConstruction,
        }
    }

    /// The one centre of offset carriers tangent where `zero` holds.
    fn tangent(centre: Point2<T>, zero: MarginDiag) -> Self {
        Self {
            centres: vec![resting_on(&centre, zero)],
            held: crate::Held::ByDecision,
        }
    }
}

/// **An arc about a known centre's split**: for the arc from `a` to `b`
/// about `centre`, turning in the sense `sgn` (±1), `(σ·h, σ·p)` — `h`
/// the half-chord, `p` the centre's signed offset from the chord's
/// midpoint along its left normal. With both ends on the carrier of
/// radius `r` (`r² = p² + h²`), half the included angle θ has
/// `sin = h/r` and `cos = σ·p/r`, so the split's hypotenuse is `r` and
/// [`split_half_tan`] of it is tan(θ/4); the sense picks θ in (0, 2π)
/// or (−2π, 0), and past a half turn `σ·p` is negative. Algebraic in
/// its inputs: no angle is read off an endpoint.
pub(crate) fn centre_split<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    centre: Point2<T>,
    sgn: T,
) -> (T, T) {
    let chord = b - a;
    let len = chord.norm();
    let offset = (centre - a.mid(b)).dot(Vec2::new(-chord.y, chord.x)) / len;
    (sgn * (len * T::from_f64(0.5)), sgn * offset)
}

/// **The quarter-tangent of an arc about a known centre**: X =
/// tan(Δθ/4) of the arc from `a` to `b` about `centre` on the carrier
/// of `radius`, turning in the sense `sgn` (±1) — [`split_half_tan`] of
/// [`centre_split`], read accurately from a short arc to a near full
/// turn. Ends off the carrier give the quarter-tangent the same
/// expression reads off them; what that proves is the caller's to say.
pub(crate) fn quarter_tan_about<T: Real>(
    a: Point2<T>,
    b: Point2<T>,
    centre: Point2<T>,
    radius: T,
    sgn: T,
) -> T {
    let (across, along) = centre_split(a, b, centre, sgn);
    split_half_tan(across, along, radius)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// The witness tolerance's linear band, the one the path's doors read.
    fn test_band() -> Band {
        Band::linear(Tol::witness()).expect("the witness tolerance has a band")
    }

    /// **A circular leg's angle to a centre is signed about the
    /// corner** ([`Leg::turned`]): a centre a hair past the corner reads
    /// a small negative angle on either side, not nearly a whole turn.
    #[test]
    fn a_legs_angle_to_a_centre_is_signed_about_the_corner() {
        let arc = ArcCarrier {
            center: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: ArcSweep::Ccw,
            corner_angle: 0.0,
            extent: 1.0,
        };
        let past = |side: FilletLeg, a: f64| Leg::turned(arc, side, Point2::new(a.cos(), a.sin()));
        // Counter-clockwise: the incoming leg arrives from below the
        // corner, the outgoing one leaves above it.
        assert!((past(FilletLeg::Incoming, 1e-9) + 1e-9).abs() < 1e-18);
        assert!((past(FilletLeg::Outgoing, -1e-9) + 1e-9).abs() < 1e-18);
        assert!((past(FilletLeg::Outgoing, 0.3) - 0.3).abs() < 1e-15);
    }

    /// **A split read over its held length errs no more than the split read
    /// as it stands** ([`split_half_tan_held`]), at `f64`: the held length
    /// from the chord's own size down to `10⁻¹⁴` of it, on either side, the
    /// target ahead (a short arc) and behind (an arc near a full turn, where
    /// `len + along` cancels), chords from a millimetre to a kilometre. Each
    /// is within 4 ulps of the enclosure of the split's exact value. Red with
    /// [`split_half_tan_near`] in the place of the choice of arms.
    #[test]
    fn a_split_over_its_held_length_is_read_as_well_as_the_split() {
        use geom_core::{Interval, test_support::RawEnds as _};
        for ratio in (0..=140).map(|k| 10f64.powf(-0.1 * f64::from(k))) {
            for (size, ahead) in [1e-3, 0.7, 1.0, 37.0, 1e3]
                .into_iter()
                .flat_map(|size| [(size, 1.0), (size, -1.0)])
            {
                let held = size * ratio;
                let along = ahead * size * (1.0 - ratio * ratio).max(0.0).sqrt();
                let len_sq = along * along + held * held;
                for sense in [ArcSweep::Ccw, ArcSweep::Cw] {
                    let sgn: f64 = sense.sign();
                    let x = split_half_tan_held(sense, held, along, len_sq);
                    let k = Interval::from_f64;
                    let truth = split_half_tan(k(sgn * held), k(along), k(len_sq).sqrt());
                    let slack = 4.0 * f64::EPSILON * x.abs();
                    assert!(
                        truth.lo() - slack <= x && x <= truth.hi() + slack,
                        "ratio {ratio:e}, size {size}, ahead {ahead}: {x:e} against {truth:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn bulge_from_via_quarter_circle() {
        // Unit-circle quarter arc (1,0) → (0,1) through the apex.
        let b = bulge_from_via(
            Point2::new(1.0, 0.0),
            Point2::new(
                core::f64::consts::FRAC_1_SQRT_2,
                core::f64::consts::FRAC_1_SQRT_2,
            ),
            Point2::new(0.0, 1.0),
        );
        assert!((b - (core::f64::consts::FRAC_PI_8).tan()).abs() < 1e-15);
    }

    /// [`quarter_tan_about`] on both sides of a half turn, in both
    /// senses, against `tan(θ/4)`: past π the centre's signed offset
    /// changes side and the one expression reads the major arc.
    #[test]
    fn quarter_tan_about_reads_both_sides_of_a_half_turn() {
        let radius = 1.5;
        let center = Point2::new(-0.25, 0.75);
        let on = |deg: f64| {
            let (s, c) = f64::to_radians(deg).sin_cos();
            Point2::new(center.x + radius * c, center.y + radius * s)
        };
        // θ swept from t1 to t2 in the `sgn` sense; the pairs straddle π
        // so the centre is on both sides of the chord.
        for &theta in &[60.0, 179.0, 181.0, 270.0, 359.0] {
            for &sgn in &[1.0, -1.0] {
                let start = 17.0;
                let t1 = on(start);
                let t2 = on(start + sgn * theta);
                let b = quarter_tan_about(t1, t2, center, radius, sgn);
                let want = sgn * f64::tan(f64::to_radians(theta) / 4.0);
                // Relative: tan(θ/4) blows up as θ → 2π (229 at 359°).
                assert!(
                    (b - want).abs() <= 1e-11 * want.abs().max(1.0),
                    "theta {theta} sgn {sgn}: bulge {b} vs tan(theta/4) {want}"
                );
                // Above π, exactly, |X| exceeds tan(π/4) = 1.
                assert_eq!(
                    b.abs() > 1.0,
                    theta > 180.0,
                    "theta {theta}: |bulge| {} on the wrong side of 1",
                    b.abs()
                );
            }
        }
    }

    /// **Which half-angle quotient a line×line fillet reads, on each
    /// side of a quarter turn.** Over the legs' unit directors, under a
    /// quarter turn the stored bulge is the one `across / (1 + along)`
    /// gives, bit for bit; past it, the one `(1 − along) / across` gives,
    /// in both senses. Each
    /// corner is one where the two spellings round apart, so a switch
    /// moved anywhere in (42°, 141°) is red here. At a hairpin the
    /// setback is `r·tan(φ/2)` of an `atan2` turn to 1e-9.
    #[test]
    fn a_line_fillet_reads_the_quotient_its_side_of_a_quarter_turn_names() {
        let (corner, v1) = (Point2::new(0.0, 0.0), Vec2::new(7.0, 3.0));
        let head = corner - v1;
        let bulge_of = |h: f64| h / (1.0 + (1.0 + h * h).sqrt());
        // (next − corner, whether the turn is past a quarter): 75.5°,
        // 80.8°, −41.6°, −49.8° under; 109.5°, 119.9°, −141.5°, −146.9°
        // past.
        for (v2, past) in [
            ((-2.0, 13.0), false),
            ((-1.0, 4.0), false),
            ((3.0, -1.0), false),
            ((2.0, -1.0), false),
            ((-12.0, 13.0), true),
            ((-12.0, 9.0), true),
            ((-7.0, -13.0), true),
            ((-6.0, -9.0), true),
        ] {
            let v2 = Vec2::new(v2.0, v2.1);
            let (d1, d2) = (
                UnitVec2::normalized(v1).get(),
                UnitVec2::normalized(v2).get(),
            );
            let (across, along) = (d1.perp_dot(d2), d1.dot(d2));
            let first = bulge_of(across / (1.0 + along));
            let second = bulge_of((1.0 - along) / across);
            assert_ne!(
                first.to_bits(),
                second.to_bits(),
                "{v2:?}: the two quotients agree to the bit, so this corner pins nothing"
            );
            let sgn = v1.perp_dot(v2).signum();
            let trims = line_line_fillet_trims(
                head,
                corner,
                corner + v2,
                [UnitVec2::normalized(v1), UnitVec2::normalized(v2)],
                0.5,
                sgn,
                test_band(),
            )
            .unwrap_or_else(|e| panic!("{v2:?}: the fillet refused: {e:?}"));
            let want = if past { second } else { first };
            assert_eq!(
                trims.bulge.to_bits(),
                want.to_bits(),
                "{v2:?}: the bulge {} is not the {} quotient's {want}",
                trims.bulge,
                if past { "second" } else { "first" }
            );
        }
        // A hairpin, about 1.2e-5 rad short of a half turn, where the
        // first quotient alone is off by about 1.5e-6 relative.
        let (v2, radius) = (Vec2::new(-7.0, -2.9999), 1e-6);
        let sgn = v1.perp_dot(v2).signum();
        let trims = line_line_fillet_trims(
            head,
            corner,
            corner + v2,
            [UnitVec2::normalized(v1), UnitVec2::normalized(v2)],
            radius,
            sgn,
            test_band(),
        )
        .unwrap_or_else(|e| panic!("the hairpin refused: {e:?}"));
        let half_tan = (v1.perp_dot(v2).atan2(v1.dot(v2)) * 0.5).tan().abs();
        let setback = (trims.t2 - corner).norm() / radius;
        assert!(
            ((setback - half_tan) / half_tan).abs() <= 1e-9,
            "the hairpin sets back {setback}·r where the atan2 turn gives {half_tan}·r"
        );
    }

    /// **A circular leg's tangent point reads no sign off ρ**
    /// ([`Leg::tangent_point`]): for one blend centre, the point stored
    /// at an offset radius a part of ε above zero and the one stored a
    /// part of ε below are the same bits, the carrier's point along the
    /// spoke; ρ's sign is the enclosing gate's "not Negative".
    ///
    /// Red with the spoke's length signed like ρ (`copysign(ρ)`): the
    /// point below zero lands across the carrier's centre.
    #[test]
    fn a_tangent_point_is_the_same_at_either_sign_of_an_offset_radius_in_band() {
        let eps = test_band().zero();
        let centre = Point2::new(0.3, -0.7);
        let carrier = ArcCarrier {
            center: centre,
            radius: 0.5,
            sweep: ArcSweep::Ccw,
            corner_angle: 0.0,
            extent: 1.0,
        };
        let leg = Leg {
            dir: Vec2::new(0.0, 1.0),
            arc: Some(carrier),
            len: 1.0,
            arm: 0.5,
            side: FilletLeg::Incoming,
        };
        let blend = Point2::new(centre.x + 0.25 * eps, centre.y + 0.1 * eps);
        let at = |sign: f64| {
            let radius = carrier.radius - sign * 0.25 * eps;
            let rho = offset_radius(&carrier, 1.0, radius);
            assert!(rho * sign > 0.0 && rho.abs() < eps, "ρ = {rho:e}");
            let t = leg.tangent_point(blend, 1.0, radius);
            [t.x.to_bits(), t.y.to_bits()]
        };
        assert_eq!(at(1.0), at(-1.0), "the stored point moved with ρ's sign");
        let t = leg.tangent_point(blend, 1.0, carrier.radius);
        assert!(t.x > centre.x, "the point is along the spoke: {t:?}");
    }

    #[test]
    fn bulge_from_via_is_via_position_independent() {
        // The inscribed-angle theorem: any via on the arc gives the
        // same bulge. Points on the unit circle at 10° and 80°.
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Point2::new(c, s)
        };
        let b1 = bulge_from_via(Point2::new(1.0, 0.0), at(10.0), Point2::new(0.0, 1.0));
        let b2 = bulge_from_via(Point2::new(1.0, 0.0), at(80.0), Point2::new(0.0, 1.0));
        assert!((b1 - b2).abs() < 1e-14);
    }

    #[test]
    fn bulge_from_via_semicircle_and_sign() {
        // Through the lower apex: a counterclockwise semicircle,
        // bulge +1.
        let b = bulge_from_via(
            Point2::new(0.0, 0.0),
            Point2::new(1.0, -1.0),
            Point2::new(2.0, 0.0),
        );
        assert!((b - 1.0).abs() < 1e-15);
        // Mirrored via: clockwise, bulge −1.
        let b = bulge_from_via(
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(2.0, 0.0),
        );
        assert!((b + 1.0).abs() < 1e-15);
    }

    #[test]
    fn bulge_from_via_degenerate_inputs_are_total() {
        // Collinear between: a line.
        assert_eq!(
            bulge_from_via(
                Point2::new(0.0, 0.0),
                Point2::new(1.0, 0.0),
                Point2::new(2.0, 0.0)
            ),
            0.0
        );
        // Collinear outside: tan(±π/2) — huge, for validation to
        // reject; never a panic.
        let b = bulge_from_via(
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(2.0, 0.0),
        );
        assert!(b.abs() > 1e12);
    }

    #[test]
    fn bulge_from_center_quarter_arcs_both_ways() {
        let b = bulge_from_center(
            Point2::new(1.0, 0.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.0, 0.0),
            ArcSweep::Ccw,
        );
        assert!((b - core::f64::consts::FRAC_PI_8.tan()).abs() < 1e-15);
        // Clockwise from (1,0) to (0,1) is the long way round:
        // θ = −3π/2, bulge = tan(−3π/8).
        let b = bulge_from_center(
            Point2::new(1.0, 0.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.0, 0.0),
            ArcSweep::Cw,
        );
        assert!((b - (-3.0 * core::f64::consts::FRAC_PI_8).tan()).abs() < 1e-12);
    }
}
