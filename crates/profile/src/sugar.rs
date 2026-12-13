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
//! MAJOR-1) is `fillet_leg_fit`, which refuses a radius whose tangent
//! points fall outside their legs, on the run's linear band; M5 S2's
//! arc-leg corners add `fillet_leg_reach` (the corner-side extent test,
//! on the exact-order band) and, against the run's linear band,
//! `fillet_corner_arm`,
//! `fillet_corner_turn` and the `fillet_offset_*` carrier-intersection
//! family — the last of which, `fillet_offset_lever` (M8), decides not
//! whether the offset carriers meet but whether their meeting point is
//! conditioned well enough to place a tangent point within ε at all.
//! They are the one place sugar decides, and they decide only
//! *which construction the author asked for* — never a geometric
//! verdict about the finished loop, which stays
//! [`crate::Profile::validate`]'s. Everything else holds everywhere:
//! degenerate inputs (a through-point collinear-outside its chord, a
//! zero-radius center) produce well-defined poison or degenerate values
//! that [`crate::Profile::validate`] rejects with typed errors — the
//! sugar never guesses and never panics.

use crate::gate::{Escalation, Gate, decide, decide_passing, prove};
use geom_core::{
    Band, BandError, Circles, Decide, Margin, Point2, Real, Sign, Tol, UnitVec2, Vec2,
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
    /// The incoming leg's fit classification (`fillet_leg_fit`, the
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
    /// A Negative `fillet_leg_fit` on at least one leg: the tangent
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

/// What `fillet_leg_fit` passes: a run (`Positive`) or none (`Zero`).
/// A leg the setback overruns refuses, so an overrun in band is no size a
/// smaller tolerance keeps, and its ending offers none.
const RUN_PASSES: geom_core::SizedPass = geom_core::SizedPass::NonNegative;

/// The ratified line×line fillet closed form (#101 review MAJOR-1;
/// docs on the fillet constructor), extracted verbatim so the algebra
/// lowering and the builder door share one code path: with legs
/// v₁ = corner − head, v₂ = next − corner, computes tan(φ/2), the arc
/// bulge, the setback `σ·r·tan(φ/2)` (`sgn` the corner's decided turn
/// as the literal ±1, the sign of tan(φ/2) wherever that decision
/// holds, so no sign atom enters the setback), both `fillet_leg_fit` gates (on `band`, the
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
    pub centre_facts: crate::Held,
    /// The fillet arc's turn sense: the corner's decided turn
    /// (`fillet_corner_turn`), a left turn rounding counter-clockwise.
    pub sense: ArcSweep,
    /// The incoming leg's `fillet_leg_fit` classification: `Positive`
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
    /// At least one circular leg: the resolved legs (their carriers are
    /// what the door re-emits the trimmed piece along) and the surviving
    /// candidates in enumeration order — never empty.
    Arc {
        /// `[incoming, outgoing]`, resolved at the corner.
        legs: [Leg<T>; 2],
        /// The corner-side, fitting candidates, in construction order.
        survivors: Vec<ArcFilletCandidate<T>>,
    },
}

/// A refusal from [`arc_fillet_trims`], carried at the scalar so the
/// helper itself needs no bracket read (Bounds scope rule) — the
/// [`TrimRefusal`] pattern, one level up: the algebra's mapper
/// (`path::arc_fillet`) turns it into `PathError`, reading the margins
/// it reports; the remaining payload fields stay because they are the
/// CONSTRUCTION's diagnostics, not one caller's.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ArcTrimRefusal<T: Real> {
    /// `fillet_corner_arm` not Positive: no length scale, so the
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
    /// `fillet_corner_turn` Zero: the legs' turn at the corner, levered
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
    /// `fillet_offset_lever` not Positive: the leg's **offset radius**
    /// ρ = R − σ·τ·r — the lever the tangent point is recovered over —
    /// is shorter than the least lever the run's band can support, so
    /// the tangent point cannot be placed ALONG that carrier within ε.
    /// (It lies ON the carrier by construction; what a short lever costs
    /// is where along it, which surfaces as the emitted fillet's radius
    /// and tangency.) A corner and a tangent circle both exist; what does
    /// not exist is a *certifiable* tangent point (D4 ¶2).
    ///
    /// See [`ArcCarrier::offset_circles`] for the gate's derivation and
    /// for why only the outgoing leg can reach this arm.
    OffsetLeverTooShort {
        /// The leg whose offset lever is short.
        leg: FilletLeg,
        /// That leg's carrier radius R.
        carrier_radius: T,
        /// Its signed offset radius ρ = R − σ·τ·r — the lever itself.
        offset_radius: T,
        /// The least |ρ| the band supports at this corner's scale.
        least_lever: T,
        /// The gate's margin |ρ| − least_lever, meters.
        margin: T,
    },
    /// `fillet_enclosing_carrier` Negative: the requested radius demands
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
    /// A Negative `fillet_leg_fit` on every corner-side candidate: the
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
        /// The same legs' fillets that end `fit_reach` short of their
        /// anchors, toward the corner: the radius at which that leg's
        /// fit margin is `fit_reach`, the far edge of its exact fit.
        exact_fit_edge: [AtAnchor<T>; 2],
        /// How far past a boundary a lever's value still fits exactly
        /// ([`exact_fit_reach`]).
        fit_reach: T,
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
    /// An in-band or poisoned gate margin.
    Escalated(Escalation),
    /// The band could not be formed. Not ε alone: this arm carries
    /// [`Band::linear`]'s two, which need a near-`f64::MAX` ε or a
    /// subnormal one with a K near 1 — stated with their conditions at
    /// that constructor, and not restated here.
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
    /// The leg's carrier radius, `None` for a straight leg — the door
    /// turns it into a [`crate::FilletLegCarrier`].
    pub carrier_radius: Option<T>,
    /// The fit margin `extent − setback`, meters (the door divides by
    /// the carrier radius for the angular story). Negative on a leg
    /// that overran.
    pub margin: T,
    /// The tangent setback from the corner along the leg.
    pub setback: T,
    /// The leg's extent.
    pub leg_length: T,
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
    incoming: FilletLegShape<T>,
    head: Point2<T>,
    corner: Point2<T>,
    outgoing: FilletLegShape<T>,
    next: Point2<T>,
    radius: T,
    tol: Tol,
) -> Result<ArcFilletOutcome<T>, ArcTrimRefusal<T>> {
    let band = Band::linear(tol).map_err(ArcTrimRefusal::Band)?;
    let leg_in = Leg::at_corner(incoming, corner, head, FilletLeg::Incoming);
    let leg_out = Leg::at_corner(outgoing, corner, next, FilletLeg::Outgoing);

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
    // 2D extent door (`work/oneround/stored-reach-scalars-a-union-cannot-be-read-from.md`).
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
    // A Zero classification is r within the band of that leg's carrier
    // radius: the collapsed lever, which `fillet_offset_lever` refuses in
    // its own currency below, and not this gate's to claim.
    //
    // BOTH circular legs are classified, always — no early return on the
    // first Negative. The bound the refusal names has to be the TIGHTEST
    // one, and a first-hit return names whichever side the enumeration
    // reached first: on unequal carriers that is the wrong number, and a
    // recourse below it re-refuses with the same variant now naming the
    // other side. Classifying both also keeps the recorded sample
    // sequence a function of the corner's CLASS, as the pass below is.
    let mut swallowed: [Option<ArcCarrier<T>>; 2] = [None, None];
    for (slot, leg) in swallowed.iter_mut().zip([&leg_in, &leg_out]) {
        let Some(arc) = leg.arc else { continue };
        let rho = offset_radius(&arc, sgn, radius);
        if decide(Gate::FilletEnclosingCarrier, Margin::of(rho), band)
            .map_err(ArcTrimRefusal::Escalated)?
            == Sign::Negative
        {
            *slot = Some(arc);
        }
    }
    if let Some(refusal) = enclosing_refusal(swallowed, sgn, radius) {
        return Err(refusal);
    }

    // (3) the offset carriers' intersection — the candidate centers.
    let OffsetCentres {
        centres: centers,
        facts: centre_facts,
    } = match (leg_in.arc, leg_out.arc) {
        (None, None) => return Ok(ArcFilletOutcome::LineLine),
        (Some(arc), None) => leg_out.offset_line_circle(corner, sgn, radius, arc, band)?,
        (None, Some(arc)) => leg_in.offset_line_circle(corner, sgn, radius, arc, band)?,
        (Some(a), Some(b)) => a.offset_circles(b, sgn, radius, band)?,
    };

    // (4/5) the branch rule and the fit gate, one pass in candidate
    // order: a candidate survives when both tangent points lie *within*
    // their legs' corner-side extents — setback ≥ 0 (`fillet_leg_reach`,
    // the corner end; SIGNED on both leg kinds, so "past the corner"
    // really does classify Negative) and extent − setback ≥ 0
    // (`fillet_leg_fit`, the far end, generalized to arc lengths R·Δθ on
    // a circular leg).
    //
    // Four classifications per candidate, always all four — no
    // short-circuit, so the recorded sample sequence depends only on the
    // corner CLASS (how many candidates the carriers admit), not on the
    // numbers. That invariance is stated for the non-escalating path:
    // any one of the four `decide` calls may return Indeterminate, and
    // the `?` below aborts with that escalation, leaving the remaining
    // classifications of this candidate and every later candidate
    // unfired. This is deliberate — an escalation means the gate cannot
    // be classified at this scalar, and continuing would be deciding the
    // branch rule on a margin we just admitted we cannot read. The
    // escalation names which predicate stopped it.
    //
    // The bulge is computed per SURVIVOR rather than once for the pick:
    // it is pure evaluation (no gate, no sample), and it is the same
    // expression on the same inputs, so the emitted value is unchanged
    // bit for bit while the survivors become self-contained.
    let mut survivors: Vec<ArcFilletCandidate<T>> = Vec::with_capacity(centers.len());
    let mut overruns: [Option<OverrunCandidate<T>>; 2] = [None, None];
    for center in centers {
        let t1 = leg_in.tangent_point(center, sgn, radius);
        let t2 = leg_out.tangent_point(center, sgn, radius);
        let sb_in = leg_in.setback(t1, corner);
        let sb_out = leg_out.setback(t2, corner);
        let reach_in =
            prove(Gate::FilletLegReach, Margin::of(sb_in)).map_err(ArcTrimRefusal::Escalated)?;
        let reach_out =
            prove(Gate::FilletLegReach, Margin::of(sb_out)).map_err(ArcTrimRefusal::Escalated)?;
        let margin_in = leg_in.len - sb_in;
        let margin_out = leg_out.len - sb_out;
        let fit_in = decide_passing(Gate::FilletLegFit, Margin::of(margin_in), band, RUN_PASSES)
            .map_err(ArcTrimRefusal::Escalated)?;
        let fit_out = decide_passing(Gate::FilletLegFit, Margin::of(margin_out), band, RUN_PASSES)
            .map_err(ArcTrimRefusal::Escalated)?;
        let corner_side = reach_in != Sign::Negative && reach_out != Sign::Negative;
        let overrun = OverrunLegs::of(fit_in == Sign::Negative, fit_out == Sign::Negative);
        match (corner_side, overrun) {
            (true, None) => survivors.push(ArcFilletCandidate {
                t1,
                t2,
                bulge: {
                    // A fillet sweeps under a half turn: the home's
                    // first arm.
                    let (across, along) = centre_split(t1, t2, center, sgn);
                    split_half_tan_near(across, along, radius)
                },
                center,
                centre_facts,
                sense,
                fit_in,
                fit_out,
                setbacks: [sb_in, sb_out],
            }),
            (true, Some(overrun)) => {
                // This candidate rounds the corner the caller named, but the
                // radius pushes a tangent point off the far end of a leg:
                // the radius-does-not-fit situation.
                //
                // Attribution to the CORNER is sound because `corner_side`
                // is a real test (signed setback, review MAJOR-1): a
                // candidate rounding the OTHER intersection of the two
                // carriers has a tangent point past the corner, classifies
                // Negative, and never reaches this arm. So the numbers
                // carried are this candidate's own, for the corner the
                // author actually named.
                //
                // Which CANDIDATE the refusal is about is the door's pick (`path::arc_fillet::map_refusal`,
                // through `fillet_select::nearest_candidate`): every
                // corner-side overrun is carried out with both legs'
                // numbers, in enumeration order, so that this `T: Decide`
                // body compares nothing (Bounds scope rule) and gates
                // nothing new. The four classifications above ran for this
                // candidate whether or not it survives, so what is carried
                // never changes the recorded sample sequence; an escalation
                // in a later candidate's gates aborts through `?` and drops
                // the array with it.
                let leg_numbers = |leg: &Leg<T>, setback: T, margin: T| OverrunLeg {
                    carrier_radius: leg.arc.map(|a| a.radius),
                    margin,
                    setback,
                    leg_length: leg.len,
                };
                let candidate = OverrunCandidate {
                    legs: [
                        leg_numbers(&leg_in, sb_in, margin_in),
                        leg_numbers(&leg_out, sb_out, margin_out),
                    ],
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
            (false, _) => {}
        }
    }
    if survivors.is_empty() {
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
                // The same fillets, ended `fit_reach` short of each
                // anchor toward the corner. A leg no longer than the
                // reach has no such point on it, and the door reads
                // that off the leg's extent.
                let fit_reach = exact_fit_reach::<T>(band);
                let short_of = |leg: &Leg<T>| leg.point_at(corner, leg.len - fit_reach);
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
                    fit_reach,
                    sense,
                }
            }
            [None, _] => ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::NoCornerSideCandidate,
            },
        });
    }
    Ok(ArcFilletOutcome::Arc {
        legs: [leg_in, leg_out],
        survivors,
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
/// reduced into [−π, π) so that "more than half a turn forward" reads
/// as "backward", which is what a *setback* needs (review MAJOR-1).
///
/// The unsigned [`swept`] cannot express "behind the corner": a tangent
/// point one degree past the corner reads as a setback of 359°·R. With
/// that reading `fillet_leg_reach` could never classify Negative on an
/// arc leg, the `NoCornerSideCandidate` refusal was unreachable for
/// arc×arc, and an overrun refusal could render the wrap-around numbers
/// of the candidate rounding the OTHER carrier intersection while naming
/// the corner the author asked for.
///
/// # Why folding loses nothing
///
/// A fillet tangent point is never more than half a turn from the
/// corner. It lies on the ray from the leg's centre O through the
/// fillet centre P, so its angular offset from the corner is the
/// *unsigned* angle between `C − O` and `P − O`, which is in [0, π] —
/// the CLOSED interval, and the closed end is a real configuration
/// (the tangent point diametrically opposite the corner), not an
/// excluded limit. A genuine setback therefore always lies in the kept
/// half, however far the leg itself sweeps — a leg may legitimately
/// sweep more than π, and its extent still uses the unsigned [`swept`].
/// What the closed end costs the exactness argument below is stated
/// there rather than assumed away here.
///
/// # The raw difference is folded once, and why that is the whole point
///
/// The angular difference `(to − from)·turn` goes into
/// [`Real::reduce_periodic_centred`] directly. It is NOT reduced into
/// `[0, τ)` first and then folded: [`swept`]'s jump is at a difference
/// of zero, and zero is the value this helper exists to read — a
/// tangent point coincident with the corner, a derived corner
/// reproducing an anchor. Folding a quantity through a window whose
/// discontinuity sits on the interesting value and then folding again
/// is the shape that makes an interval enclosure of a hairline come
/// back a whole period wide (twice over, for two composed folds).
///
/// # The exact-fit structural zero, and the exact domain it holds on
///
/// An exact fit reads Zero at every ε because `extent − setback` is
/// bit-zero when the tangent point lands on the leg's far end. There both quantities are
/// `radius ·` an angle computed from the SAME difference `d`: the
/// extent takes `d.reduce_periodic(τ)` and the setback takes
/// `d.reduce_periodic_centred(τ)`. Both floors return zero, both
/// reductions are `d − 0`, and the margin is exactly `0` — **for every
/// `d` whose `fl(fl(d/τ) + ½)` is still below `1`**. That is the
/// condition to state, and it is NOT all of `[0, π)`:
///
/// - `fl(π/τ)` is exactly `0.5` (τ is `2·fl(π)`, and doubling is
///   exact), so at `d = π` the sum is exactly `1`, the floor is `1`,
///   and the centred window returns `d − τ`. The margin is `τ`.
/// - One float lower, `d = nextbelow(π) = 3.1415926535897927`,
///   `fl(d/τ)` rounds to `0.49999999999999994` and `+ ½` rounds
///   half-to-even back UP to exactly `1.0`. Same branch, margin `τ`.
///   Two floats lower, `3.1415926535897922`, the sum is
///   `0.9999999999999998` and the agreement holds.
///
/// So the domain is `[0, π)` **minus its top ulp** — the top TWO
/// floats of `[0, π]` diverge and every other one agrees — plus one
/// signed-zero caveat: at `d = −0.0` (reachable, `(+0.0)·turn` with a
/// clockwise `turn = −1`) the extent window returns `+0.0` and this one
/// returns `−0.0`. Those are equal in value and the margin is `0`, so
/// the gate classifies Zero either way; they are not bit-identical.
///
/// **None of this is a behaviour change and none of it is reachable as
/// a wrong answer.** The retired spelling folded the same expression
/// second and took the same branch at `nextbelow(π)`, so the values are
/// what they have always been; and the closed end of the ray argument
/// above is a tangent point diametrically opposite the corner, whose
/// setback is half the carrier's circumference — a configuration the
/// reach and fit gates classify long before exactness matters. The
/// point of writing the domain out is that "by construction" was
/// claimed for an interval it does not cover, and a knife-edge
/// guarantee stated one ulp too wide is not a guarantee. Correcting
/// the claim is the fix; adding an angle branch to evaluation code to
/// widen it would not be (Q1).
///
/// **No window here: the result's sign IS the branch.** It lies in
/// `[−π, π)`, and its readers read its sign:
/// - `fillet_leg_reach` (a Zero is corner-side);
/// - `fillet_leg_fit` (`extent − setback`, the `f64` identity above);
/// - the path corner gates `path_corner_advance_arc` /
///   `path_corner_reach_arc` (only Positive passes).
///
/// At `d = ±π` both fold to `−π`, so a point exactly half a turn ahead
/// reads behind. The verdict there is the branch's, and its soundness is
/// the configuration argument above: a tangent point diametrically
/// opposite the corner, which the reach and fit gates classify long
/// before.
///
/// Over the scalars:
/// - every evaluation replays this at its own scalar (editor-core's
///   profile lift), through
///   the coincidence door at `Sym<f64>` and the drive's symbolic leaf at
///   `Sym<Interval>`;
/// - at `Sym` a `floor` folds only on a zero-form argument (the exact
///   tie), and the fit gate's two floors, `⌊d/τ⌋` and `⌊d/τ + ½⌋`, are
///   different atoms, so the gate is decided numerically there;
/// - at `Interval` a `d` straddling `±π` spans both signs, and the gates
///   escalate or refuse on it.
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
    /// The leg's sense, as authored (for re-emitting the trimmed piece
    /// through `arc_to_center`).
    pub sweep: ArcSweep,
    /// The corner's angular coordinate on the carrier (radians).
    pub corner_angle: T,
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
            let d = (b.center - a.center).norm_squared().sqrt();
            let two = T::from_f64(2.0);
            // `min` rather than a comparison: which leg carries the
            // tighter bound is not a decision the construction takes,
            // and the two ρ order with their radii (both are Rᵢ − r).
            (
                None,
                (ra.min(rb), rhoa.min(rhob)),
                Some((ra + rb - d) / two),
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
/// `fillet_enclosing_carrier` gate classifies this value, so the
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
    /// Total: a zero-length straight leg or a corner-coincident arc
    /// center yields poison, which the constructor's arm gate refuses
    /// typed.
    fn at_corner(
        shape: FilletLegShape<T>,
        corner: Point2<T>,
        far: Point2<T>,
        side: FilletLeg,
    ) -> Self {
        match shape {
            FilletLegShape::Line => {
                let v = match side {
                    FilletLeg::Incoming => corner - far,
                    FilletLeg::Outgoing => far - corner,
                };
                let (dir, len) = v.direction_and_length();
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
                let corner_angle = to_corner.y.atan2(to_corner.x);
                let to_far = far - center;
                let far_angle = to_far.y.atan2(to_far.x);
                let len = radius
                    * match side {
                        FilletLeg::Incoming => swept(far_angle, corner_angle, turn),
                        FilletLeg::Outgoing => swept(corner_angle, far_angle, turn),
                    };
                Self {
                    dir,
                    arc: Some(ArcCarrier {
                        center,
                        radius,
                        sweep,
                        corner_angle,
                    }),
                    len,
                    // The curvature arm folded with the extent — the
                    // `dihedral_wedge` lever-arm rule (D4 ¶1).
                    arm: len.min(radius),
                    side,
                }
            }
        }
    }

    /// The exact tangent point of the radius-`radius` circle centered at
    /// `center` on this leg's carrier.
    ///
    /// # The spoke is measured, not assumed
    ///
    /// On a circular leg the tangent point is the fillet centre pushed
    /// out along its spoke `center − O` to the carrier radius. The
    /// spoke's length **ought** to be the offset radius ρ, and the
    /// obvious scale factor is therefore `R/ρ` — but that is an
    /// assumption about a computed point, and where it is false it is
    /// false by exactly the radial error of `center`, which the factor
    /// then multiplies by `R/|ρ|` and deposits off the carrier. That is
    /// the amplification [`ArcCarrier::offset_circles`]' gate exists to
    /// bound, and the M8 `review_s2` red (a 2.29e-9 residual) was one
    /// instance of it.
    ///
    /// So divide by the spoke's **measured** length instead, signed like
    /// ρ (a negative offset radius puts the tangent point on the far
    /// side, and that sign is geometry, not roundoff). The returned point
    /// then lies on the carrier BY CONSTRUCTION, to a relative ulp of R,
    /// for any `center` whatever.
    ///
    /// # The ρ < 0 flip is kept, and no door reaches it
    ///
    /// The antipodal flip is the ENCLOSING tangency's tangent point, and
    /// that class is refused before a candidate centre is ever computed
    /// (`arc_fillet_trims`' `fillet_enclosing_carrier` gate, per
    /// `crates/profile/README.md`), so no shipped door arrives
    /// here with a negative ρ. The general form stays because the sign
    /// rule is the closed form's, not a property of which corners the
    /// gates admit, and a form that silently mirrored the point would be
    /// wrong rather than merely unreachable. It is pinned directly, at
    /// `tangent_point_flips_across_the_centre_at_a_negative_offset_radius`.
    ///
    /// # Why this reduces the error rather than hiding it
    ///
    /// The worry the shape invites — that zeroing the residual the tests
    /// measure just moves the error somewhere unmeasured — does not
    /// survive being written down. Let P\* be the exact fillet centre and
    /// δ = P − P\*. The true tangent point is
    /// `t* = O + (P* − O)·(R/ρ)`, because `|P* − O| = ρ` **exactly** —
    /// that is what it means for P\* to be the solution.
    ///
    /// - Scaling by the nominal ρ gives `t = t* + δ·(R/ρ)`: the whole of
    ///   δ, magnified.
    /// - Scaling by the measured length gives `t = t* + δ_⊥·(R/ρ) +
    ///   O(δ²)`, where `δ_⊥` is δ's component *across* the spoke.
    ///
    /// The difference is δ's radial component, and that component is
    /// **identifiable**: we know the true spoke length independently (it
    /// is ρ), so every part of `|P − O| − ρ` is error and none of it is
    /// signal. Discarding it is a projection onto a constraint P\* is
    /// known to satisfy, and such a projection cannot increase the
    /// distance to P\*. So `|t − t*|` is never larger than before and is
    /// usually much smaller — strictly better, for both legs, on every
    /// input.
    ///
    /// What remains is `δ_⊥·(R/ρ)`: the spoke's *angular* error, which
    /// displaces the tangent point ALONG its carrier. That one is real,
    /// is not removable here, and is what a conditioning gate should be
    /// measured against — see [`ArcCarrier::offset_circles`].
    ///
    /// The residual claim this section makes is pinned, and by name
    /// (issue #667): `profile/tests/review_s2.rs`'s
    /// `an_ill_conditioned_corner_lands_its_tangent_point_on_the_carrier`
    /// asserts 8 ulps of the scene magnitude on the worst corner the
    /// `fillet_offset_lever` gate accepts — 5.3x above everything the
    /// measured-spoke form produced across 2.4M accepted corners, and 11x
    /// below what the nominal `R/ρ` form produced there, so restoring
    /// `R/ρ` fails it immediately.
    fn tangent_point(&self, center: Point2<T>, sgn: T, radius: T) -> Point2<T> {
        match self.arc {
            None => center - left_normal(self.dir) * (sgn * radius),
            Some(arc) => {
                let spoke = center - arc.center;
                let rho = offset_radius(&arc, sgn, radius);
                arc.center + spoke * (arc.radius / spoke.norm().copysign(rho))
            }
        }
    }

    /// The tangent point's setback from the corner, measured **along
    /// the leg** (meters; an arc length R·Δθ on a circular leg).
    /// **Positive on the corner side, negative past the corner** — on
    /// both leg kinds: a straight leg projects onto its travel
    /// direction, a circular one takes the signed sweep
    /// ([`signed_swept`], whose docs carry why the fold is both
    /// necessary and lossless here).
    fn setback(&self, tangent: Point2<T>, corner: Point2<T>) -> T {
        match self.arc {
            None => match self.side {
                FilletLeg::Incoming => geom_core::Line2 {
                    origin: tangent,
                    dir: self.dir,
                }
                .height(corner),
                FilletLeg::Outgoing => geom_core::Line2 {
                    origin: corner,
                    dir: self.dir,
                }
                .height(tangent),
            },
            Some(arc) => {
                let to_tangent = tangent - arc.center;
                let angle = to_tangent.y.atan2(to_tangent.x);
                arc.radius
                    * match self.side {
                        FilletLeg::Incoming => {
                            signed_swept(angle, arc.corner_angle, arc.sweep.sign::<T>())
                        }
                        FilletLeg::Outgoing => {
                            signed_swept(arc.corner_angle, angle, arc.sweep.sign::<T>())
                        }
                    }
            }
        }
    }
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
        // ρ's magnitude: the enclosing-class gate refuses only a
        // definite Negative, so a ρ in band of zero reaches here at
        // either sign, and the reading must be the same for both. `h`
        // is a side no gate decided.
        match decide(
            Gate::FilletOffsetLineCircle,
            Margin::of(rho.abs() - h.abs()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?
        {
            // powi(2)-discipline squares: ρ and h both straddle zero
            // in general (ci.yml's "interval-square powi(2) allowlist").
            Sign::Positive => {
                let half = offset.half_chord(arc.center, rho.powi(2));
                Ok(OffsetCentres::crossing(vec![
                    foot + self.dir * half,
                    foot - self.dir * half,
                ]))
            }
            // Decided tangent: the single candidate IS the foot — no
            // sqrt of a rounding-signed zero.
            Sign::Zero => Ok(OffsetCentres::tangent(foot)),
            Sign::Negative => Err(ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::OffsetCarriersDisjoint,
            }),
        }
    }
}

/// The conditioning constant of [`ArcCarrier::offset_circles`]' lever
/// gate, in units of `f64::EPSILON` — the ONE empirical number in it, and
/// the only thing in the gate that is not algebra.
///
/// The derivation it multiplies is in the gate's docs; what is measured is
/// the constant in front. Over **300 000+ accepted arc×arc corners across
/// nine sweeps**, the worst observed ratio of the actual defect to the
/// derived expression was **20.1·`f64::EPSILON`**:
///
/// | sweep | corners | worst |
/// |---|---|---|
/// | natural (`review_s2`'s draw) | 222 778 | 3.3 ulps |
/// | outgoing lever 1e-3..1e-1 | 36 450 | **17.0** |
/// | outgoing lever 1e-7..1e-3 | 1 656 | 14.0 |
/// | incoming lever 1e-3..1e-1 | 36 489 | 1.3 |
/// | incoming lever 1e-7..1e-3 | 1 707 | 0.9 |
/// | both levers short | 7 | 1.0 |
/// | scene and radii x1000 | 1 701 | 14.4 |
/// | scene and radii x1/1000 | 1 146 | **20.1** |
/// | gain: R₂/|ρ₂| to 2e5 | 169 | 3.9 |
///
/// The shipped constant is 128 — **6.4x the adversarial worst**. The
/// previous constant carried 3.7x; the extra margin is close to free here
/// because even at 128 the gate is 133x looser at ε = 1e-9 than the one it
/// replaces, so buying headroom costs almost no capability.
///
/// **The adversarial sweeps are the point.** The law this replaces fit its
/// natural draws well and was then refuted by four decades under adversarial
/// ones, so this one was attacked on every axis its derivation leans on:
/// both levers at once, scene magnitude up and down by 10³ (the ratio is
/// scale-invariant — 14.4 and 20.1 against 3.3 natural, no trend), and the
/// back-projection gain `R₂/|ρ₂|` pushed to 2e5. Nothing found a decade.
///
/// It is a machine-precision count, not a tolerance: ε enters the gate
/// through the band, so the affordable conditioning loosens at ε = 1e-6 and
/// tightens at ε = 1e-12 without this number moving.
///
/// **What goes red if this stops being true** (issue #667's Q6 — the
/// guard existed and this site did not name it):
/// `profile/tests/review_s2.rs`'s
/// `an_uncertifiable_tangent_point_refuses_instead_of_being_returned`
/// carries the ε-crossover this constant implies (≈ 2.53e-10) as a
/// literal, deliberately as a tripwire — moving 128 moves which corners
/// the gate accepts, and the row makes that a diff on a witness that
/// says WHICH corners rather than a silent capability change. It is a
/// guard on the constant, not on the table above: the 300 000-corner
/// sweeps are a one-shot adversarial search and nothing re-runs them.
const LEVER_ULPS: f64 = 128.0;

impl<T: Real> ArcCarrier<T> {
    /// The candidate centers where this carrier's offset circle meets
    /// `other`'s (0, 1 or 2, in fixed order).
    ///
    /// # The conditioning gate (`fillet_offset_lever`)
    ///
    /// The fillet centre P is placed by intersecting the two offset
    /// carriers, and the tangent points are then read off it. How
    /// accurately P can be placed is not gated by anything above:
    /// `fillet_corner_turn` gates whether a corner EXISTS, and the two
    /// clearances below gate whether the offset carriers MEET. Whether the
    /// meeting point supports a certifiable corner at ε is this gate.
    ///
    /// **Only `other`'s lever is gated, and the asymmetry is real** — a
    /// property of the closed form, not an oversight. Of the two offset
    /// circles, THIS one's radius is honoured by identity:
    /// `|P − self.center|² = along² + half²` with `half = √(ρ₁² − along²)`,
    /// so the two cancel exactly and P sits at `|ρ₁|` from `self.center`
    /// whatever `along` did — and because `half` moves to absorb `along`'s
    /// error, P slides ALONG circle 1 rather than off it. The other circle
    /// has no such identity: `|P − other.center|² = d² − 2·d·along + ρ₁²`,
    /// derivative `−d/|ρ₂|` in `along`.
    ///
    /// Measured, and the measurement is what settles it: dialling the
    /// INCOMING leg's lever down to 3.7e-4 leaves the worst defect at
    /// 1.3e-15 (0.9 ulps of the derived expression), while the same
    /// treatment of the OUTGOING leg reaches 1.8e-9. A symmetric gate
    /// would refuse a large region for no reason.
    ///
    /// **line×arc corners are not gated at all, and that is a known gap
    /// rather than a proof.** They never reach here — the call site is
    /// `(Some(a), Some(b)) => a.offset_circles(b, ..)`, so a straight leg
    /// routes to [`Leg::offset_line_circle`], which has the half-chord
    /// identity on BOTH sides (`h² + half² = ρ²`) and carries no lever
    /// gate. That identity does bound the OFF-CARRIER residual there
    /// (worst 1.3e-13 over 900 000 line×arc corners). It does not bound
    /// the defect this gate is about: over 762 686 natural corners at
    /// ε = 1e-12, **2 line×arc corners exceeded ε** (worst 3.9e-10)
    /// against **0** arc×arc ones. Whether `offset_line_circle` wants a
    /// gate of its own is open, and is tracked separately; nothing in
    /// this gate's retune moved it either way.
    ///
    /// **The derivation.** `along = (d² + ρ₁² − ρ₂²)/2d` is evaluated in a
    /// scalar of unit roundoff `u`, so its absolute error is
    /// `≲ u·(d² + ρ₁² + ρ₂²)/d`. Since [`Leg::tangent_point`] divides the
    /// spoke by its MEASURED length, P's radial error about `other.center`
    /// is discarded rather than amplified, and what survives is the
    /// spoke's ANGULAR error — the tangent point sliding along its own
    /// carrier, which shows up in the emitted fillet's radius and tangency
    /// rather than as an off-carrier residual. That is `R₂/|ρ₂|` times the
    /// component of P's error ACROSS the spoke, and that component is
    /// `δalong · half/|ρ₂|`, with the half-chord bounded by `|ρ₂|` itself:
    ///
    /// ```text
    ///   defect  ≈  (R₂/|ρ₂|) · (half/|ρ₂|) · u·(d² + ρ₁² + ρ₂²)
    ///           ≤  C · R₂ · scale² / (d·|ρ₂|),   scale² = d² + ρ₁² + ρ₂²
    /// ```
    ///
    /// One power of `|ρ₂|`, where the pre-M8 code had two — the second was
    /// the back-projection's, and it is gone.
    ///
    /// Requiring `defect ≤ ε` inverts to a **least lever**, which is what
    /// the gate classifies (and which is why the margin is a length, in
    /// the currency of ρ itself):
    ///
    /// ```text
    ///   |ρ₂|  ≥  C · R₂ · scale² / (d · ε)
    /// ```
    ///
    /// ε is read from the band, never written down — see [`LEVER_ULPS`]
    /// for C and the nine sweeps that fix it.
    ///
    /// **The representation floor is deliberately NOT in the gate.** The
    /// defect cannot fall below an ulp of the scene however benign the
    /// conditioning (`t − O` is a difference of O(1) points), so the fitted
    /// law carries a `+ scale` term. Gating on it would be wrong twice
    /// over: it is a representation limit rather than a conditioning one,
    /// so no choice of radius fixes it; and multiplied by C's safety factor
    /// it would refuse whole scenes outright at large coordinates. Its
    /// contribution to an accepted corner is at most `C·u·scale`, which is
    /// below ε for any scene the (deferred) session box would admit.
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
        let rho1 = offset_radius(&self, sgn, radius);
        let rho2 = offset_radius(&other, sgn, radius);
        // The offset circles' radii, as magnitudes: the enclosing-class
        // gate refuses only a definite Negative, so a ρ in band of zero
        // reaches here at either sign, and the clearances, the lever
        // and the tangent centre below must read the same for both.
        let (r1, r2) = (rho1.abs(), rho2.abs());
        let link = other.center - self.center;
        let dist_squared = link.norm_squared();
        let dist = dist_squared.sqrt();
        let offsets = Circles::new(dist, r1, r2);
        let external = decide(
            Gate::FilletOffsetCirclesExternal,
            Margin::of(offsets.reach()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        let internal = decide(
            Gate::FilletOffsetCirclesInternal,
            Margin::of(offsets.internal()),
            band,
        )
        .map_err(ArcTrimRefusal::Escalated)?;
        if external == Sign::Negative || internal == Sign::Negative {
            return Err(ArcTrimRefusal::NoCorner {
                reason: NoCornerReason::OffsetCarriersDisjoint,
            });
        }
        // The conditioning gate, after the clearances on purpose: "the
        // carriers do meet, and what I cannot do is place the tangent
        // point there" is the precise story, and a pair that never met
        // keeps its own (stronger) refusal unchanged.
        //
        // powi(2)-discipline squares: both ρ straddle zero in general
        // (ci.yml's "interval-square powi(2) allowlist"). No sqrt — the
        // law is linear in 1/|ρ₂|, so scale² is wanted as it stands.
        let scale_squared = dist_squared + rho1.powi(2) + rho2.powi(2);
        let least_lever = T::from_f64(LEVER_ULPS * f64::EPSILON) * other.radius * scale_squared
            / (dist * band.zero_width().at::<T>());
        // `other` is the OUTGOING leg at the one call site that reaches
        // here (`(Some(a), Some(b)) => a.offset_circles(b, ..)`, a being
        // the incoming leg's carrier), and the docs above say why the
        // exposed side is the second argument's rather than either.
        if decide(Gate::FilletOffsetLever, Margin::of(r2 - least_lever), band)
            .map_err(ArcTrimRefusal::Escalated)?
            != Sign::Positive
        {
            return Err(ArcTrimRefusal::OffsetLeverTooShort {
                leg: FilletLeg::Outgoing,
                carrier_radius: other.radius,
                offset_radius: rho2,
                least_lever,
                margin: r2 - least_lever,
            });
        }
        let along = (dist_squared + rho1.powi(2) - rho2.powi(2)) / (dist + dist);
        let base = self.center + link * (along / dist);
        if external == Sign::Zero || internal == Sign::Zero {
            // Decided tangent: the radical foot lies on the link, so its
            // radial projections onto the two offset circles are their
            // nearest points, and the centre is midway between them.
            let near = |centre: Point2<T>, offset: T| {
                let spoke = base - centre;
                centre + spoke * (offset / spoke.norm())
            };
            let (on_self, on_other) = (near(self.center, r1), near(other.center, r2));
            return Ok(OffsetCentres::tangent(on_self.mid(on_other)));
        }
        let half = (rho1.powi(2) - along.powi(2)).sqrt();
        let offset = left_normal(link) * (half / dist);
        Ok(OffsetCentres::crossing(vec![base + offset, base - offset]))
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
    facts: crate::Held,
}

impl<T: Real> OffsetCentres<T> {
    fn crossing(centres: Vec<Point2<T>>) -> Self {
        Self {
            centres,
            facts: crate::Held::ByConstruction,
        }
    }

    fn tangent(centre: Point2<T>) -> Self {
        Self {
            centres: vec![centre],
            facts: crate::Held::ByDecision,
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

    /// **An offset radius in band of zero reads the same at either
    /// sign** ([`Leg::offset_line_circle`]): the enclosing-class gate
    /// refuses only a definite Negative, so `ρ = ±δ` both reach the
    /// reading, with the offset line a part of ε from the circle's
    /// centre. The reading takes `|ρ|`, so the two classify alike.
    ///
    /// Red with the margin spelled `ρ − |h|`: at `ρ = −0.4·ε`,
    /// `h = 0.7·ε` it is `−1.1·ε`, past the band's zero, where
    /// `ρ = +0.4·ε` reads `−0.3·ε`, inside it.
    #[test]
    fn an_offset_radius_in_band_of_zero_reads_alike_at_either_sign() {
        let band = test_band();
        let eps = band.zero();
        let carrier = ArcCarrier {
            center: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: ArcSweep::Ccw,
            corner_angle: 0.0,
        };
        let leg = Leg {
            dir: Vec2::new(0.0, 1.0),
            arc: None,
            len: 1.0,
            arm: 1.0,
            side: FilletLeg::Incoming,
        };
        for (part, reach) in [(0.4, 0.7), (0.2, 0.9), (0.45, 0.5)] {
            let read = |sign: f64| {
                // ρ = R − r = sign·part·ε; the offset line `x = reach·ε`.
                let radius = 1.0 - sign * part * eps;
                let corner = Point2::new(radius + reach * eps, 0.0);
                let rho = offset_radius(&carrier, 1.0, radius);
                assert!(rho * sign > 0.0 && rho.abs() < eps, "ρ = {rho:e}");
                match leg.offset_line_circle(corner, 1.0, radius, carrier, band) {
                    Ok(found) => format!("{} centres", found.centres.len()),
                    Err(ArcTrimRefusal::Escalated(_)) => "escalated".to_owned(),
                    Err(ArcTrimRefusal::NoCorner { reason }) => format!("{reason:?}"),
                    Err(other) => format!("{other:?}"),
                }
            };
            assert_eq!(read(1.0), read(-1.0), "ρ = ±{part}·ε, h = {reach}·ε");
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

    /// [`Leg::tangent_point`]'s antipodal flip: the ENCLOSING tangency's
    /// tangent point, which no door reaches (the
    /// `fillet_enclosing_carrier` gate refuses the class first — see
    /// `crates/profile/README.md`), pinned here directly so the
    /// closed form stays honest about the sign it is defined for.
    ///
    /// A radius-2 blend circle centred at the carrier's own centre plus a
    /// nudge: with ρ = R − r = −1.5 the tangent point sits on the FAR
    /// side of the carrier from the spoke, at distance R from the centre,
    /// and the blend circle contains the carrier whole.
    #[test]
    fn tangent_point_flips_across_the_centre_at_a_negative_offset_radius() {
        let centre = Point2::new(0.3, -0.7);
        let carrier = ArcCarrier {
            center: centre,
            radius: 0.5,
            sweep: ArcSweep::Ccw,
            corner_angle: 0.0,
        };
        let leg = Leg {
            dir: Vec2::new(0.0, 1.0),
            arc: Some(carrier),
            len: 1.0,
            arm: 0.5,
            side: FilletLeg::Incoming,
        };
        let (sgn, radius) = (1.0, 2.0);
        assert!(
            offset_radius(&carrier, sgn, radius) < 0.0,
            "the row is the enclosing one"
        );
        // The blend centre sits |ρ| = 1.5 from the carrier centre, which
        // is what an enclosing candidate's offset intersection would
        // deliver.
        let blend = Point2::new(centre.x + 1.5, centre.y);
        let t = leg.tangent_point(blend, sgn, radius);
        // On the carrier, at radius R from its centre...
        let on_carrier = (t.x - centre.x).hypot(t.y - centre.y);
        assert!(
            (on_carrier - carrier.radius).abs() < 1e-15,
            "off carrier by {on_carrier}"
        );
        // ...on the far side of the centre from the blend circle...
        assert!(t.x < centre.x, "the flip did not cross the centre: {t:?}");
        // ...and at r from the blend centre, which is the tangency.
        let spoke = (t.x - blend.x).hypot(t.y - blend.y);
        assert!((spoke - radius).abs() < 1e-15, "|t - P| = {spoke}, not r");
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
