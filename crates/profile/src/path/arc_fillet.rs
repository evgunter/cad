//! The PATHS algebra's **arc-carrier fillet boundary** (LIB-G2 §3b):
//! the one place the algebra derives a fillet corner from two carriers
//! at least one of which is circular, and the one place the lifted S8
//! selection ladder is called.
//!
//! # Why this file exists, and why it is allowlisted
//!
//! The builder door authors its corner; the algebra forbids that (a
//! corner exists only as the carrier intersection — PATHS-DESIGN §2),
//! so it must DERIVE the corner, and a ray×circle or circle×circle
//! carrier pair admits 0, 1 or 2 of them. Each derived corner is then
//! the ratified S2 construction's input, and each yields its own
//! surviving candidates, so the choice is over (corner, candidate)
//! PAIRS. Ranking pairs is [`crate::fillet_select::nearest_joint`],
//! which
//! reads the f64 diagnostic channel — a `Bounds` read. The module's
//! second selection is on the refusal side: an anchor-fit refusal whose
//! corner admitted two overrunning candidates is reported for the one
//! [`crate::fillet_select::nearest_candidate`] ranks first
//! (`map_refusal`), the same ladder on the same channel.
//!
//! This module therefore takes a compound `Decide + Bounds`: it
//! DECIDES (the carrier-meet and angular advance/reach gates) and reads
//! the selection channel, in that order. The justification is
//! [`crate::fillet_select`]'s, which is where the S8 rule has its one
//! home — restated here only because this file's allowlist line needs
//! a purpose-matched sentence of its own; the rule itself is the same
//! rule on the same channel: **a representation-level choice between
//! already-classified constructions, never a re-decision of geometry**
//! (M5 S8; the ruling's "plain deterministic selection rule, not a Q1
//! predicate" — no funnel entry, no escalation arm, no error). The
//! compound bound is confined here so that `path.rs` itself stays
//! bracket-free; ratified as LIB-G2's LB3 with the fence amended for
//! exactly this one allowlist line.
//!
//! # The squared-radius rule (LB4, a design rule and not an optimizer)
//!
//! Every derived corner is computed from **squared** radii
//! `R² = |anchor − centre|²` and never round-trips `√(R²)²`. That is not
//! a micro-optimization: on the rocker eye's circle×circle corner the
//! radius form lands the corner **one ulp low**
//! (`0.8660254037844385` against the authored `…86`), and the squared
//! form lands it bitwise, which is what lets a derived corner reproduce
//! an authored one exactly. The `sqrt`s that DO appear here feed
//! classification margins only (metre gates), never an emitted
//! coordinate.
//!
//! # Order of operations
//!
//! 1. derive the corners (0, 1 or 2), squared-radius forms, and keep the
//!    one alone where the path turns the way the step says, if it says one
//!    (`turning`): which that is follows from the pair and its senses,
//!    and nothing is measured for it;
//! 2. gate each corner: **advance** on the incoming side (ahead of its
//!    anchor) and **reach** on the arrival side (behind its anchor, where
//!    it has one: a side that ends at the fillet's tangent point asks for
//!    no reach) —
//!    the linear `Gate::PathCornerAdvance` gates generalized to the angular
//!    `Gate::PathCornerAdvanceArc` / `Gate::PathCornerReachArc`;
//! 3. run the ratified [`crate::sugar::arc_fillet_trims`] at every
//!    surviving corner,
//!    with exactly the arguments the builder door would have passed had
//!    the author written that corner by hand;
//! 4. flatten the survivors in corner-then-candidate order, pick with
//!    the lifted ladder, and refuse the pick where its run would not
//!    hold the incoming side's own point (`Gate::PathFilletRunFull`), or
//!    the arrival's (`Gate::FilletLegFit`).
//!
//! Step 3's argument identity is the whole bit-identity contract: a
//! migrated site feeds the SAME closed form the SAME numbers, so the
//! only thing that can move an ulp is step 1 — hence the squared-radius
//! rule.

use crate::gate::{Escalation, Gate};
use geom_core::k_stats::decide;
use geom_core::{
    Band, Bounds, Circles, Decide, Dimension, Ends, LengthOutOfFormat, Line2, Margin, Point2, Real,
    Sign, Tol, Told, Vec2,
};

use super::program::Overrun;
use super::verbs::{ArcSide, DirectedPoint, SideStart};
use super::{
    ArcData, AskedCorner, CornerReason, CornerRefusal, CornerWindow, HalfTurnRadius, LegFit,
    LeveredTurn, PathError, PathNoCornerReason, TurnLever, UnitVec2, angle, authored_length,
    length, linear_band, radius_lever, ratio, told_point,
};
use crate::fillet_select::{Pick, first_in_ladder, nearest_candidate, nearest_joint, rank};
use crate::structure::{
    CornerGate, Decision, DecisionValue, FilletDecision, Guide, StructureRefusal,
};
use crate::sugar::{
    ArcFilletCandidate, ArcFilletOutcome, ArcSweep, ArcTrimRefusal, AtAnchor, FilletLegAt,
    FilletLegShape, OverrunCandidate, OverrunLeg, UndecidedCandidate, arc_fillet_trims,
    signed_swept,
};
use crate::validate::FilletLegCarrier;

/// A fillet side's carrier, as the algebra binds it: a straight ray, or
/// a circle about a centre with a structural winding.
///
/// The circular spelling is what a `Center`-mode side binds; the radius is
/// never authored — it is `|anchor − centre|`, carried squared.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SideCarrier<T: Real> {
    /// The line through the side's anchor along this **unit** ray.
    Ray(UnitVec2<T>),
    /// The circle through the side's anchor about `centre`, swept
    /// `winding` (structural, as in the `Center` mode).
    Circle {
        /// The carrier circle's centre.
        centre: Point2<T>,
        /// Which way the path travels around it.
        winding: ArcSweep,
    },
}

/// One side of a derived fillet corner: the real on-path point that
/// anchors it (PATHS-DESIGN §2's "every side is anchored") plus the
/// carrier that anchor sits on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FilletSide<T: Real> {
    /// The side's anchoring on-path point.
    pub anchor: Point2<T>,
    /// Its carrier.
    pub carrier: SideCarrier<T>,
}

/// **A fillet's arrival side**, and where it ends.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ArrivalSide<T: Real> {
    /// A side that ends at its anchor, a written point of the path. Its
    /// corner lies behind the anchor, and no trim passes it.
    Ending(FilletSide<T>),
    /// A side that ends at its anchor, by way of a point written on it
    /// (`Arc::via`'s). The corner is fitted as an [`Ending`](Self::Ending)
    /// side's, and the run the picked fillet leaves has to hold the point.
    EndingBy(FilletSide<T>, Point2<T>),
    /// The straight side through a pose, which ends at the fillet's own
    /// tangent point (`Line::along`). The pose's point only fixes the line:
    /// no corner and no trim is held to it.
    Through(DirectedPoint<T>),
}

impl<T: Real> ArrivalSide<T> {
    /// The circular side that ends at `side`'s anchor, by way of `through`
    /// where one is written.
    pub(crate) fn on_circle(side: FilletSide<T>, through: Option<Point2<T>>) -> Self {
        match through {
            Some(q) => Self::EndingBy(side, q),
            None => Self::Ending(side),
        }
    }

    /// The side as its anchor and carrier.
    pub(crate) fn side(&self) -> FilletSide<T> {
        match self {
            Self::Ending(side) | Self::EndingBy(side, _) => *side,
            Self::Through(DirectedPoint { at, dir }) => FilletSide {
                anchor: *at,
                carrier: SideCarrier::Ray(*dir),
            },
        }
    }

    /// The end the fit at `corner` holds the side to, against `incoming`.
    ///
    /// A side with no end of its own is handed one that no trim reaches.
    /// The incoming side is then a circle of radius R through the corner,
    /// and a fillet of radius r centred at most R + r from its centre, so
    /// its foot on the line stands at most 2R + r from the corner. The end
    /// stands 2(R + r) from it, a radius past any foot.
    fn end_at(&self, corner: Point2<T>, incoming: &FilletSide<T>, radius: T) -> Point2<T> {
        match (self, incoming.carrier) {
            (Self::Through(DirectedPoint { dir, .. }), SideCarrier::Circle { centre, .. }) => {
                let past = (incoming.anchor - centre).norm_squared().sqrt() + radius;
                corner + dir.get() * (past + past)
            }
            _ => self.side().anchor,
        }
    }
}

/// A fillet's incoming side, with the tip its run leaves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct IncomingSide<T: Real> {
    /// Where the side starts.
    pub start: SideStart<T>,
    /// Its carrier.
    pub carrier: SideCarrier<T>,
}

impl<T: Real> IncomingSide<T> {
    /// The side as its anchor and carrier.
    pub(crate) fn side(&self) -> FilletSide<T> {
        FilletSide {
            anchor: self.start.anchor(),
            carrier: self.carrier,
        }
    }

    /// **How far short of a full turn a trimmed run is**, in metres of
    /// arc: the run that ends `setback` before `corner`, on a circular
    /// side with a point of its own.
    ///
    /// The fit reads the run on from that point, so the whole run is the
    /// leg from the tip to the point and what the fit leaves past it.
    /// Where that is a full turn or more, going forward from the tip
    /// meets the run's end before the point, and the arc drawn to it
    /// would leave the point out. The corner alone does not say which: a
    /// corner just past the tip, trimmed back past it, leaves a run that
    /// holds the point.
    ///
    /// `None` on a ray, which does not come round, and on a side with no
    /// point of its own, whose anchor is the tip.
    fn run_short_of_full(&self, corner: Point2<T>, setback: T) -> Option<T> {
        let (SideCarrier::Circle { centre, winding }, Some(point)) =
            (self.carrier, self.start.ahead)
        else {
            return None;
        };
        let turn = winding.sign::<T>();
        let leg = swept_forward(self.start.tip, point, centre, turn);
        let radius = (point - centre).norm_squared().sqrt();
        let past = radius * signed_swept(about(point, centre), about(corner, centre), turn);
        Some(radius * (T::tau() - leg) - (past - setback))
    }
}

/// The resolved arc-carrier fillet: what the door emits, named rather
/// than returned as a wide tuple.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcFilletTrims<T: Real> {
    /// The tangent point on the incoming side.
    pub t1: Point2<T>,
    /// The tangent point on the arrival side.
    pub t2: Point2<T>,
    /// The fillet arc's bulge.
    pub bulge: T,
    /// The incoming side's `Gate::FilletLegFit` classification.
    pub fit_in: Sign,
    /// The arrival side's fit classification.
    pub fit_out: Sign,
    /// The fillet arc's own carrier.
    pub arc: ArcData<T>,
    /// What the offset construction proved of the centre
    /// ([`crate::sugar::ArcFilletCandidate::centre_held`]).
    pub centre_held: crate::Held,
    /// The fillet's turn sense, the corner's decided turn
    /// ([`crate::sugar::ArcFilletCandidate::sense`]).
    pub sense: ArcSweep,
}

impl<T: Real> ArcFilletTrims<T> {
    /// The fillet arc as this resolution built it, from `t1` to `t2`
    /// ([`super::fillet_arc`]). A side whose fit is Zero ends at its
    /// authored anchor rather than at its joint, so the arc's ends are
    /// on its circle only to that decision ([`super::fillet_held`]).
    pub(crate) fn fillet(&self) -> crate::BuiltArc<T> {
        let ends_at_joints = if self.fit_out == Sign::Positive {
            self.fit_in
        } else {
            self.fit_out
        };
        super::fillet_arc(
            self.arc,
            self.bulge,
            crate::Facts::minted(super::fillet_held(self.centre_held, ends_at_joints)),
        )
        .sensed(self.sense)
    }
}

impl<T: Real> SideCarrier<T> {
    /// The leg shape the ratified S2 construction takes for this
    /// carrier (the corner is supplied separately, as the builder door
    /// supplies its authored one).
    fn leg_shape(self) -> FilletLegShape<T> {
        match self {
            Self::Ray(_) => FilletLegShape::Line,
            Self::Circle { centre, winding } => FilletLegShape::Arc {
                center: centre,
                sweep: winding,
            },
        }
    }
}

impl<T: Real> SideCarrier<T> {
    /// A straight carrier's authored direction, in chain order.
    fn ray(self) -> Option<Vec2<T>> {
        match self {
            Self::Ray(dir) => Some(dir.get()),
            Self::Circle { .. } => None,
        }
    }

    /// The carrier's direction of travel at `p`, a point on it whose
    /// distance from a circle's centre a gate has decided
    /// ([`carrier_tangent`] is the reading that asks it).
    pub(super) fn tangent_at(self, p: Point2<T>) -> UnitVec2<T> {
        match self {
            Self::Ray(dir) => dir,
            Self::Circle { centre, winding } => UnitVec2::normalized(p - centre)
                .quarter_turn()
                .sensed(winding),
        }
    }
}

impl<T: Real> FilletSide<T> {
    /// The signed distance travelled along THIS side's carrier from
    /// `from` to `to`, in metres (an arc length `R·Δθ` on a circular
    /// carrier), together with the gate that classifies it:
    /// [`Gate::PathCornerAdvance`] on a straight carrier, `arc_gate` on a
    /// circular one.
    ///
    /// One helper serves both gates because "ahead of the anchor" and
    /// "behind the anchor" are the same signed quantity read in the two
    /// argument orders — which is exactly why [`signed_swept`], and not
    /// the forward-only `swept`, is the angular spelling: past-the-end
    /// must come out NEGATIVE rather than wrapping to nearly 2π.
    ///
    /// So a STRAIGHT side reports `Gate::PathCornerAdvance` for both
    /// windows while [`super::CornerWindow`] distinguishes them, and
    /// that is right: the gate names the MARGIN being classified,
    /// which is one margin computed one way, whereas the window names
    /// which side's anchor the corner fell outside. The two circular
    /// spellings differ only because the arc gates were new margins,
    /// not because the windows are different questions.
    fn travel(&self, from: Point2<T>, to: Point2<T>, arc_gate: Gate) -> (Gate, T) {
        match self.carrier {
            SideCarrier::Ray(u) => (
                Gate::PathCornerAdvance,
                geom_core::Line2 {
                    origin: from,
                    dir: u.get(),
                }
                .height(to),
            ),
            SideCarrier::Circle { centre, winding } => {
                let turn = winding.sign::<T>();
                let r = (self.anchor - centre).norm_squared().sqrt();
                (
                    arc_gate,
                    r * signed_swept(about(from, centre), about(to, centre), turn),
                )
            }
        }
    }
}

/// A carrier pair that admits no corner, named by which way it failed.
///
/// Only the PAIR-level conditions reach this: a corner the gates or the
/// construction refuse is a fact about that corner and rides the
/// envelope instead, with its point.
fn no_corner<T: Real>(reason: PathNoCornerReason<T>, radius: T) -> PathError<T> {
    PathError::NoCornerForFillet {
        reason,
        radius: authored_length(radius),
    }
}

/// An anchor-window gate's refusal: which window the corner falls
/// outside, or a margin the band could not classify.
enum GateRefusal {
    /// The corner is outside this window — a fact about the corner, so
    /// it becomes an envelope entry beside the corner point.
    Outside(CornerWindow),
    /// The margin escalated; nothing was decided about this corner.
    Escalated(Escalation),
}

/// A guided pass's refusal on a consumed decision, in the elaboration's
/// own error vocabulary.
fn structure<T: Real>(refusal: StructureRefusal) -> PathError<T> {
    PathError::Structure(refusal)
}

/// The corners of a **ray × circle** pair, in increasing ray parameter.
///
/// Squared-radius form, read by [`Line2::circle_heights`]: the
/// discriminant is `R² − offset²` with `powi(2)`, the offset the
/// centre's [`Line2::side`] — no `√(R²)²` anywhere on the path to a
/// coordinate. The metre gate `R − |offset|` is a classification
/// margin and is allowed its `sqrt`.
fn ray_circle<T: Decide>(
    origin: Point2<T>,
    u: Vec2<T>,
    centre: Point2<T>,
    r_sq: T,
    radius: T,
    band: Band,
) -> Result<[Point2<T>; 2], PathError<T>> {
    let ray = Line2 { origin, dir: u };
    let margin = r_sq.sqrt() - ray.distance(centre);
    match decide(Gate::PathCarrierMeet, Margin::of(margin), band) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero) => {
            return Err(no_corner(PathNoCornerReason::CarriersTangent, radius));
        }
        Ok(Sign::Negative) => {
            return Err(no_corner(PathNoCornerReason::CarriersDoNotMeet, radius));
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    Ok(ray.circle_heights(centre, r_sq).map(|t| ray.at(t)))
}

/// The corners of a **circle × circle** pair, in fixed order (the
/// `+n` root first, `n` the left normal of `centre₁ → centre₂`).
///
/// THE squared-radius form (LB4): `k`, the midpoint and `h²` are built
/// from `d²`, `R₁²` and `R₂²` alone, so the only root taken on the way
/// to a coordinate is the final `√h²`. Three metre gates classify the
/// pair first — concentric, too far apart, one inside the other — and
/// each may legitimately spend a `sqrt`, being margins and not
/// coordinates: the last two are [`Circles`]' reach and internal
/// clearance. The corner is not [`Circles`]' placement, which reads the
/// radii themselves and so breaks LB4. A hairline-tangent pair that passes the gate and still
/// rounds `h²` below zero yields NaN coordinates: poison, which every
/// downstream `decide` refuses loudly (D4 ¶2), never a silent repair.
fn circle_circle<T: Decide>(
    c1: Point2<T>,
    r1_sq: T,
    c2: Point2<T>,
    r2_sq: T,
    radius: T,
    band: Band,
) -> Result<[Point2<T>; 2], PathError<T>> {
    let d = c2 - c1;
    let d_sq = d.norm_squared();
    let d_len = d_sq.sqrt();
    let carriers = Circles::new(d_len, r1_sq.sqrt(), r2_sq.sqrt());
    // Concentric carriers name no corner (identical ones name every
    // point of the circle, which is worse, not better).
    let gone = || PathNoCornerReason::CarriersDoNotMeet;
    let tangent = || PathNoCornerReason::CarriersTangent;
    for (margin, on_zero) in [
        // concentric: no transversal crossing at any radius pair
        (carriers.d(), gone()),
        // externally tangent / disjoint
        (carriers.reach(), tangent()),
        // internally tangent / one inside the other
        (carriers.internal(), tangent()),
    ] {
        match decide(Gate::PathCarrierMeet, Margin::of(margin), band) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero) => return Err(no_corner(on_zero, radius)),
            Ok(Sign::Negative) => return Err(no_corner(gone(), radius)),
            Err(source) => return Err(PathError::escalated(source)),
        }
    }
    let k = (d_sq + r1_sq - r2_sq) / (T::from_f64(2.0) * d_sq);
    let mid = c1 + d * k;
    let h = (r1_sq / d_sq - k.powi(2)).sqrt();
    let n = Vec2::new(-d.y, d.x);
    Ok([mid + n * h, mid - n * h])
}

/// The angular coordinate of `p` on the carrier about `centre`.
fn about<T: Real>(p: Point2<T>, centre: Point2<T>) -> T {
    let v = p - centre;
    // atan2: user — an angle the user states or reads
    v.y.atan2(v.x)
}

/// The angle swept from `p` forward to `q`, both on one circle about
/// `centre`, in (0, 2π).
///
/// It is twice `atan2(|q − p|²/2, u × v)`, `u` and `v` the spokes to
/// them: half of an angle in (0, 2π) is in (0, π), where that reading has
/// no cut, so a half turn is read as well as any other.
fn swept_forward<T: Real>(p: Point2<T>, q: Point2<T>, centre: Point2<T>, turn: T) -> T {
    let (u, v) = (p - centre, q - centre);
    let versine = (v - u).norm_squared() * T::from_f64(0.5);
    // atan2: user — an angle the user states or reads
    let half = versine.atan2(u.perp_dot(v) * turn);
    half + half
}

/// The **advance** gate: the corner must lie strictly ahead of the
/// incoming side's anchor along its carrier.
///
/// On a straight carrier this is the shipped linear rule (the ray
/// parameter in metres, `Gate::PathCornerAdvance`). On a circular one it is
/// the same statement in the carrier's own currency: the SIGNED swept
/// angle from the anchor to the corner, levered to metres by the
/// carrier radius — `Gate::PathCornerAdvanceArc`, a new funnel predicate
/// because it is a new margin, not a rescaling of the old one
/// ([`signed_swept`] is what makes "past the anchor" classify Negative
/// rather than wrapping to nearly 2π).
///
/// That reading is within half a turn of the anchor, so an anchor most
/// of the way round its circle reads a corner on the leg behind it as
/// ahead. Whether the run drawn to such a corner holds the anchor is
/// the trim's to say ([`IncomingSide::run_short_of_full`]).
fn advance_gate<T: Decide>(
    side: &FilletSide<T>,
    corner: Point2<T>,
    band: Band,
) -> Result<(), GateRefusal> {
    let (gate, margin) = side.travel(side.anchor, corner, Gate::PathCornerAdvanceArc);
    match decide(gate, Margin::of(margin), band) {
        Ok(Sign::Positive) => Ok(()),
        Ok(_) => Err(GateRefusal::Outside(CornerWindow::BehindIncomingRay)),
        Err(source) => Err(GateRefusal::Escalated(source)),
    }
}

/// The **reach** gate: the corner must lie strictly behind the arrival
/// side's anchor along that side's carrier — the arrival really did
/// come from the corner.
///
/// Straight: the shipped `Gate::PathCornerAdvance` on the negated ray
/// parameter. Circular: `Gate::PathCornerReachArc` on the signed swept
/// angle from the corner FORWARD to the anchor, levered to metres.
fn reach_gate<T: Decide>(
    side: &FilletSide<T>,
    corner: Point2<T>,
    band: Band,
) -> Result<(), GateRefusal> {
    let (gate, margin) = side.travel(corner, side.anchor, Gate::PathCornerReachArc);
    match decide(gate, Margin::of(margin), band) {
        Ok(Sign::Positive) => Ok(()),
        Ok(_) => Err(GateRefusal::Outside(CornerWindow::BehindArrivalAnchor)),
        Err(source) => Err(GateRefusal::Escalated(source)),
    }
}

/// Whether the run along `side` to its point `at` comes from `corner`
/// ([`reach_gate`]).
fn comes_from<T: Decide>(
    side: &FilletSide<T>,
    at: Point2<T>,
    corner: Point2<T>,
    band: Band,
) -> bool {
    reach_gate(
        &FilletSide {
            anchor: at,
            ..*side
        },
        corner,
        band,
    )
    .is_ok()
}

/// The entry of a corner whose run out would not hold the arrival's
/// through-point.
fn through_point_off<T: Real>(
    through: Point2<T>,
    trimmed: Option<LegFit>,
    radius_at_point: Option<Told>,
) -> CornerReason {
    CornerReason::ThroughPointOffRun {
        through: told_point(&through),
        trimmed,
        radius_at_point,
    }
}

/// A corner's gate outcome: which gate refused it, and how.
type Gated = Result<(), (CornerGate, GateRefusal)>;

/// **Which of `corners` the two sides admit**, one outcome each: those
/// ahead on the incoming side ([`advance_gate`]) and behind the arrival's
/// end ([`reach_gate`]), where it has one.
fn gate_corners<T: Decide>(
    incoming: &FilletSide<T>,
    arrival: &ArrivalSide<T>,
    corners: &[Point2<T>],
    band: Band,
) -> Vec<Gated> {
    corners
        .iter()
        .map(|&corner| {
            advance_gate(incoming, corner, band).map_err(|e| (CornerGate::RefusedAdvance, e))?;
            match arrival {
                ArrivalSide::Ending(side) | ArrivalSide::EndingBy(side, _) => {
                    reach_gate(side, corner, band).map_err(|e| (CornerGate::RefusedReach, e))
                }
                ArrivalSide::Through(_) => Ok(()),
            }
        })
        .collect()
}

/// **Which corner of a pair turns the path to `side`**, as its index in
/// [`derive`](fn@derive)'s list, which holds two that a gate told apart.
///
/// It is read off the pair's kind and its circles' senses alone. On a circle
/// of travel sense w (+1 counter-clockwise) the direction at a point whose
/// spoke is n is w·Jn, J the quarter turn to the left, and `u × Jn = u · n`.
///
/// - **A line and a circle.** `derive` lists the crossings along the line:
///   it goes in at the first (`u · n < 0`) and out at the second. So from the
///   line onto the circle the path turns by the sign of `u × w·Jn`, which
///   is −w at the first and +w at the second, and from the circle onto the
///   line the other way about.
/// - **Two circles.** The turn is by `w₁·Jn₁ × w₂·Jn₂ = w₁w₂ (n₁ × n₂)`.
///   The first listed stands to the left of the line from the first centre
///   to the second, where `n₁ × n₂ > 0`, and the second to its right.
fn turning<T: Real>(incoming: SideCarrier<T>, arrival: SideCarrier<T>, side: ArcSide) -> usize {
    let left_first = match (incoming, arrival) {
        (SideCarrier::Ray(_), SideCarrier::Circle { winding, .. }) => winding == ArcSweep::Cw,
        (SideCarrier::Circle { winding, .. }, SideCarrier::Ray(_)) => winding == ArcSweep::Ccw,
        (SideCarrier::Circle { winding: a, .. }, SideCarrier::Circle { winding: b, .. }) => a == b,
        // One corner, and the lines' own directions say its turn.
        (SideCarrier::Ray(_), SideCarrier::Ray(_)) => return 0,
    };
    usize::from(left_first != (side == ArcSide::Left))
}

/// The corners the two carriers admit, in each pair's fixed
/// enumeration order (never inferred from values — the pair's KIND
/// decides which closed form runs).
fn derive<T: Decide>(
    inc: &FilletSide<T>,
    arr: &FilletSide<T>,
    radius: T,
    band: Band,
) -> Result<Vec<Point2<T>>, PathError<T>> {
    match (inc.carrier, arr.carrier) {
        (SideCarrier::Ray(u), SideCarrier::Circle { centre, .. }) => ray_circle(
            inc.anchor,
            u.get(),
            centre,
            (arr.anchor - centre).norm_squared(),
            radius,
            band,
        )
        .map(Vec::from),
        (SideCarrier::Circle { centre, .. }, SideCarrier::Ray(u)) => ray_circle(
            arr.anchor,
            u.get(),
            centre,
            (inc.anchor - centre).norm_squared(),
            radius,
            band,
        )
        .map(Vec::from),
        (SideCarrier::Circle { centre: c1, .. }, SideCarrier::Circle { centre: c2, .. }) => {
            circle_circle(
                c1,
                (inc.anchor - c1).norm_squared(),
                c2,
                (arr.anchor - c2).norm_squared(),
                radius,
                band,
            )
            .map(Vec::from)
        }
        // Two straight carriers never reach this boundary: `path.rs`
        // owns that case through the ratified `line_line_fillet_trims`,
        // bracket-free. A backstop, not a path.
        (SideCarrier::Ray(_), SideCarrier::Ray(_)) => Err(PathError::UnderdeterminedLeg {
            site: "arc-carrier fillet boundary reached with two straight carriers",
        }),
    }
}

/// What the ratified construction's refusal at one derived corner
/// turns out to be ABOUT — which decides where it goes.
///
/// The construction runs per corner, but not everything it can refuse
/// is a fact about that corner: the carriers being tangent where they
/// cross, a leg with no length scale and a band that cannot classify
/// are all facts about the pair or about the run.
/// Those become the resolve's whole-pair refusal, which outranks the
/// envelope. What is left is a statement about this corner and becomes
/// an entry beside its point.
enum CornerOutcome<T: Real> {
    /// A statement about this corner: it becomes an envelope entry,
    /// beside the corner point.
    Reason(CornerReason),
    /// A half-turn entry ([`CornerReason::NearHalfTurn`]) that names a
    /// radius, and the reading of it.
    HalfTurn(CornerReason, f64),
    /// An anchor-fit entry, the candidate circle it reports, which a
    /// pass that draws records when the entry answers, and where it has
    /// a radius lever, its reading.
    Overrun(CornerReason, Overrun<T>, Option<LeverKey>),
    /// A refusal that names no corner — the pair's carriers touch, the
    /// turn at the derived corner is zero at tolerance, a leg has no
    /// length scale, or the band failed. First one wins, and it OUTRANKS
    /// the envelope: a fact about the pair answers before any fact
    /// about one of its corners does.
    Whole(PathError<T>),
}

/// A radius lever's two ends on the diagnostic channel: the pair picks its
/// lever by the boundary, and the radius that is told lies between them.
#[derive(Clone, Copy, Debug)]
struct LeverKey {
    boundary: f64,
    exact_fit_edge: f64,
}

/// A value's lower end on the diagnostic channel, where it certifies.
// sole-bounds: payload — a message's number, read by the refusal door below
fn least<T: Bounds>(x: T) -> Option<f64> {
    x.ends().map(Ends::lo)
}

/// Whether `x` certifies as positive.
// sole-bounds: selection — which radii a refusal offers; one that does not certify is not offered
fn is_positive<T: Bounds>(x: T) -> bool {
    least(x).is_some_and(|x| x > 0.0)
}

/// Whether a fit's margin certifies that the leg holds the fillet.
// sole-bounds: selection — as `is_positive`, for a margin that may be zero
fn fits<T: Bounds>(margin: T) -> bool {
    least(margin).is_some_and(|m| m >= 0.0)
}

/// Whether both certify and `x`'s lower end is under `y`'s.
// sole-bounds: selection — the order of two radii a refusal offers, on the diagnostic channel
fn is_below<T: Bounds>(x: T, y: T) -> bool {
    least(x).zip(least(y)).is_some_and(|(x, y)| x < y)
}

/// A radius lever before it is told: the largest radius that fits, and
/// the far edge of the radii that still end at the anchor
/// ([`radius_lever`]).
#[derive(Clone, Copy)]
struct RadiusWindow<T> {
    boundary: T,
    exact_fit_edge: T,
}

/// An [`ArcTrimRefusal`] in the algebra's error vocabulary. The door
/// owns the bracket reads, exactly as `fillet_corner` does: the leg
/// diagnostics are `f64` enclosure lower bounds, for messages and never
/// for re-deciding.
///
/// Every read here is off the diagnostic channel and none is a
/// re-decision: the arm's is a BRANCH between two message sites — and
/// the anchor-fit arm's setback reads SELECT which overrunning
/// candidate the payload is about, and its radius, offset and branch
/// reads which of the legs' anchor radii belong to it. A value that
/// does not certify names no radius and no lever: the refusal says less.
/// That
/// selection is the class `nearest_joint` sits in one module over: the
/// alternatives are already-classified constructions of the value
/// channel, the ranking is the ladder `fillet_select` argues (its
/// dominance and tie arguments, and its standing as a selection rule
/// rather than a predicate), and what is selected is a payload the
/// caller reads — it never re-enters the computation, so nothing
/// downstream branches on it. The sole `T: Bounds` is the whole
/// obligation: this door decides nothing, which is why it does not
/// carry the module's `Decide` half. At a dual scalar the reads are
/// the value channel's bit for bit (D9), and a degraded tangent cannot
/// reach them; at an `Interval` scalar they are enclosure lower bounds
/// and the pick is that lane's own (see the arm).
// sole-bounds: selection — the refusal-payload door. Its reads are payload fields and a
// message-site branch, plus the anchor-fit arm's SELECTION of which overrunning candidate (through
// `fillet_select::nearest_candidate`, whose dominance and selection-rule arguments carry it) and
// which of its legs the payload is about — off the diagnostic channel, among constructions already
// classified on the value channel. What is selected is a payload that stops rather than a quantity
// re-entering the computation, so nothing downstream branches on it; the locally-constant clause is
// not what carries this site, the ladder's own argument is, and the site says so
fn map_refusal<T: Bounds>(
    refusal: ArcTrimRefusal<T>,
    corner: Point2<T>,
    radius: T,
) -> CornerOutcome<T> {
    match refusal {
        ArcTrimRefusal::Band(source) => CornerOutcome::Whole(PathError::Band(source)),
        ArcTrimRefusal::Escalated(source) => CornerOutcome::Whole(PathError::escalated(source)),
        ArcTrimRefusal::OverrunUndecided(source) => {
            CornerOutcome::Whole(PathError::escalated(source))
        }
        ArcTrimRefusal::LegDegenerate { arm, .. } => {
            CornerOutcome::Whole(PathError::UnderdeterminedLeg {
                site: if least(arm).is_some_and(|arm| arm <= 0.0) {
                    "arc-carrier fillet leg with no length scale"
                } else {
                    "arc-carrier fillet leg arm indeterminate"
                },
            })
        }
        // The corner's turn does not clear the band at the derived
        // corner: the side both carriers offset toward is undecided, a
        // statement the pair's channel carries, with both factors of
        // the levered margin and the corner it was taken at.
        ArcTrimRefusal::TurnInBand {
            sin_turn,
            align,
            arm,
        } => CornerOutcome::Whole(no_corner(
            PathNoCornerReason::TurnWithinTolerance {
                turn: LeveredTurn {
                    sin_turn: ratio(sin_turn),
                    align: ratio(align),
                    lever: length(arm),
                    lever_of: TurnLever::ShorterLeg,
                },
                corner: Some(corner),
            },
            radius,
        )),
        ArcTrimRefusal::NoCorner { reason, .. } => {
            CornerOutcome::Reason(CornerReason::NoTangentCircle(reason))
        }
        // The fillet's circle is a leg's carrier at tolerance: a fact
        // about THIS corner's turn side, like the enclosing class below
        // (the pair's other crossing turns the other way, where ρ is
        // R + r), so it is an entry and not an abort.
        ArcTrimRefusal::CoincidesWithLegCarrier {
            leg,
            carrier_radius,
            offset_radius,
        } => CornerOutcome::Reason(CornerReason::CoincidesWithLegCarrier {
            side: leg,
            carrier_radius: length(carrier_radius),
            offset_radius: length(offset_radius),
        }),
        // Near a half turn the crossing does not place the fillet: a fact
        // about this corner's own crossing, so an entry like the classes
        // beside it. The radius offered is the one that builds when
        // followed, read off the diagnostic channel: the touching radius
        // where it is positive and its fillet fits both legs, offered
        // within its touching window; else the larger clearing radius
        // that is positive and under the asked one.
        ArcTrimRefusal::NearHalfTurn {
            chord,
            reach,
            recourse,
        } => {
            let largest = recourse
                .touching
                .filter(|&r| is_positive(r) && recourse.touching_fits.iter().all(|&m| fits(m)));
            let named = match largest {
                Some(r) => Some((
                    r,
                    HalfTurnRadius::LargestThatFits(Told::at_most_within(
                        &r,
                        &(r - recourse.touching_window),
                        Dimension::Length,
                    )),
                )),
                None => recourse
                    .clearing
                    .iter()
                    .filter(|&&c| is_positive(c) && is_below(c, radius))
                    .fold(None, |best: Option<T>, &c| match best {
                        Some(b) if !is_below(b, c) => Some(b),
                        _ => Some(c),
                    })
                    .map(|c| {
                        let told = Told::at_most(&c, Dimension::Length);
                        (c, HalfTurnRadius::AtMost(told))
                    }),
            };
            let reading = named.as_ref().and_then(|&(r, _)| least(r));
            let reason = CornerReason::NearHalfTurn {
                chord: ratio(chord),
                reach: length(reach),
                radius: named.map(|(_, told)| told).filter(|_| reading.is_some()),
            };
            match reading {
                Some(r) => CornerOutcome::HalfTurn(reason, r),
                None => CornerOutcome::Reason(reason),
            }
        }
        // The enclosing class, refused in its own words. It is
        // deliberately NOT laundered into a "no corner" reason: the
        // corner exists and the author can see it — what does not
        // exist, at this radius and permanently, is a fillet OF it
        // (`crates/profile/README.md`). It does NOT abort the resolve: rho's sign is a fact
        // about THIS corner's turn side, and the pair's other crossing
        // turns the other way, where the same radius is an ordinary
        // tangency the author is entitled to. So it is an entry like any
        // other and surfaces exactly when no corner of the pair could be
        // served.
        ArcTrimRefusal::EnclosesLegCarrier {
            leg,
            carrier_radius,
            offset_radius,
            largest_tangent_radius,
            ..
        } => CornerOutcome::Reason(CornerReason::EnclosesLegCarrier {
            side: leg,
            carrier_radius: length(carrier_radius),
            offset_radius: length(offset_radius),
            largest_tangent_radius: largest_tangent_radius
                .map(|bound| Told::at_most(&bound, Dimension::Length)),
        }),
        // §3c: the anchor-fit refusal carries the CARRIER KIND, so
        // an arc side gets its angular story (`FilletLegCarrier::Arc`'s
        // `angular_margin`) instead of a bare linear setback that means
        // nothing on a circle.
        //
        // THE NEAREST FIT. The construction carries every corner-side
        // candidate whose trim overran, in enumeration order, and this
        // arm reports the one the author is nearest to fitting:
        // `nearest_candidate`'s ladder over the candidates'
        // `[incoming, outgoing]` setbacks — the one home of "the nearest
        // candidate at one corner", with its tie rules — with both of
        // its legs' numbers.
        //
        // A candidate tie cannot arise by geometry: at a two-candidate
        // corner one candidate is shallower on BOTH legs — the
        // componentwise dominance `nearest_candidate` documents, under
        // which its rung 1 always decides and its max/sum spellings
        // agree — so no row pins a candidate tie.
        //
        // THE RADIUS AT THE ANCHOR. Each leg's fillet that ends exactly
        // at its anchor is assigned to the candidate whose branch its
        // centre lies on; the bound is the smaller over the reported
        // candidate's overrun legs, and there is none where an overrun
        // leg's solution is not a fillet of this candidate (a radius
        // that is not positive and below the authored one, an offset
        // radius that is not positive, or the other branch). The
        // unassigned minimum over both legs names the other
        // candidate's bound on some corners. The far edge of the
        // radius's exact-fit window is the same form with the anchor
        // moved the leg's exact run toward the corner (`sugar::Leg::exact_run`),
        // read by the same rule; the sentence names a radius between
        // the two, where the binding leg's fillet ends at its anchor.
        //
        // Every read is an `f64` enclosure lower bound off the
        // diagnostic channel, exactly `nearest_joint`'s: a selection
        // among already-classified constructions, never a re-decision
        // of geometry. At an `Interval` scalar the lane reports the
        // candidate whose `lo()` setbacks the ladder ranks first — its
        // own deterministic pick, which can differ from the f64 lane's
        // only when the candidates' gap sits inside the enclosure
        // width, as `nearest_candidate` states for survivors.
        ArcTrimRefusal::DoesNotFit {
            first,
            second,
            at_anchor,
            exact_fit_edge,
            sense,
        } => {
            let candidates: Vec<OverrunCandidate<T>> =
                core::iter::once(first).chain(second).collect();
            let setbacks: Vec<[f64; 2]> = candidates
                .iter()
                .map(|c| c.legs.map(|leg| rank(leg.setback)))
                .collect();
            // `nearest_candidate` argues componentwise dominance for the
            // SURVIVORS of the corner-side extent gates; here it is asked of
            // the non-survivors. The class is the same (the enclosing arm
            // refuses before any candidate is derived), and dominance was
            // measured at every two-overrun corner of grid A (232/232), so
            // the citation is widened knowingly, not silently.
            let nearest = candidates[nearest_candidate(&setbacks)];
            let on_branch = |fit: &AtAnchor<T>| {
                is_positive(fit.radius)
                    && is_below(fit.radius, radius)
                    && fit.offsets.iter().flatten().all(|&rho| is_positive(rho))
                    // A candidate on the axis is the double root of a
                    // tangent offset pair, which is on both branches.
                    && least(fit.branch)
                        .zip(least(nearest.branch))
                        .is_some_and(|(at_anchor, reported)| at_anchor * reported >= 0.0)
            };
            // The exact-fit window's far edge is the same form with the
            // anchor moved the leg's exact run toward the corner, read by
            // the same rule, on a leg long enough to hold that point and
            // below the boundary.
            let lever = |k: usize| -> Option<RadiusWindow<T>> {
                let (exact, edge) = (&at_anchor[k], &exact_fit_edge[k]);
                (on_branch(exact)
                    && on_branch(edge)
                    && is_below(nearest.legs[k].exact_run, nearest.legs[k].leg_length)
                    && is_below(edge.radius, exact.radius))
                .then_some(RadiusWindow {
                    boundary: exact.radius,
                    exact_fit_edge: edge.radius,
                })
            };
            let radius_at_anchor = nearest
                .overrun
                .indices()
                .map(lever)
                // The binding leg's whole window: the smaller boundary,
                // with its own edge, so the named radius fits that leg
                // exactly (the other leg's margin is then larger).
                .try_fold(None, |least: Option<RadiusWindow<T>>, fit| {
                    fit.map(|r| {
                        Some(least.map_or(r, |least| {
                            if is_below(r.boundary, least.boundary) {
                                r
                            } else {
                                least
                            }
                        }))
                    })
                })
                .flatten();
            let leg = |leg: OverrunLeg<T>| {
                let carrier = match leg.arc {
                    Some((r, swept)) => FilletLegCarrier::Arc {
                        radius: length(r),
                        angular_margin: angle(swept),
                    },
                    None => FilletLegCarrier::Line,
                };
                LegFit::decided(
                    carrier,
                    leg.setback,
                    leg.leg_length,
                    leg.margin,
                    leg.exact_run,
                )
            };
            CornerOutcome::Overrun(
                CornerReason::AnchorOutsideTrimmedExtent {
                    legs: nearest.legs.map(leg),
                    overrun: nearest.overrun,
                    radius_at_anchor: radius_at_anchor
                        .map(|r| radius_lever(r.boundary, r.exact_fit_edge)),
                },
                Overrun::new(corner, nearest.center, radius, nearest.tangents, sense),
                radius_at_anchor.and_then(|r| {
                    Some(LeverKey {
                        boundary: least(r.boundary)?,
                        exact_fit_edge: least(r.exact_fit_edge)?,
                    })
                }),
            )
        }
    }
}

/// How far past the fillet's end the point `through` stands on the run that
/// `side` arrives by, in metres of arc: the setback `c` leaves of the
/// extent from the corner to it, and negative where that run does not hold
/// it.
///
/// Read from the end back, since the run holds the point where the stretch
/// from it to the end is no longer than the run: a point just short of the
/// run reads just below zero, where the forward sweep to it would read
/// nearly a turn.
fn run_past<T: Decide>(side: &FilletSide<T>, through: Point2<T>, c: &ArcFilletCandidate<T>) -> T {
    let SideCarrier::Circle { centre, winding } = side.carrier else {
        return T::zero();
    };
    let turn = winding.sign::<T>();
    let run = if c.fit_out == Sign::Positive {
        swept_forward(c.t2, side.anchor, centre, turn)
    } else {
        T::zero()
    };
    let radius = (side.anchor - centre).norm_squared().sqrt();
    radius * (run - swept_forward(through, side.anchor, centre, turn))
}

/// The presentation key: how far a derived corner sits from the two
/// bracketing anchors, summed, as an `f64` enclosure lower bound. An
/// arrival with no end brackets nothing, so its point is not read.
///
/// A sort key and nothing else. Ties break on enumeration order because
/// the sort is stable, so the ORDER is a function of the inputs (D9)
/// even though the key is read off the diagnostic channel; and the
/// entries the sort permutes carry the same payloads whatever order
/// they land in, so nothing downstream can branch on it.
// sole-bounds: payload — the corner-outcome PRESENTATION sort key: the two bracketing anchors'
// span, read as an `f64` enclosure lower bound off the diagnostic channel. A sort key and nothing
// else — the sort is stable, so the order is a function of the inputs (D9), and the permuted
// entries carry identical payloads, so nothing downstream branches on it
fn anchor_span<T: Bounds>(
    corner: Point2<T>,
    incoming: &FilletSide<T>,
    arrival: &ArrivalSide<T>,
) -> f64 {
    // A corner with no certified span is presented last.
    let reach = |anchor: Point2<T>| rank((corner - anchor).norm_squared().sqrt());
    let arrives = match arrival {
        ArrivalSide::Ending(side) | ArrivalSide::EndingBy(side, _) => reach(side.anchor),
        ArrivalSide::Through(_) => 0.0,
    };
    reach(incoming.anchor) + arrives
}

/// Resolves an arc-carrier fillet end to end: derive the corners, gate
/// them, run the ratified construction at each survivor, and pick with
/// the lifted ladder (the module docs' four steps).
///
/// `departing` is the incoming side (its anchor is the ray origin / the
/// point the carrier was bound at), `arriving` the side the fillet lands
/// on. At least one of the two carries a circle; a straight pair is
/// `path.rs`'s own business and never arrives here.
///
/// # Errors
///
/// [`PathError`], in the order the answers outrank one another. A
/// refusal that names NO corner comes first — a pair with no crossing
/// or a tangency at one ([`PathError::NoCornerForFillet`]), a leg with
/// no length scale, a band failure — because it is
/// a fact about the pair. Otherwise
/// [`PathError::NoCornerOfPair`]: the corners that refused at the
/// answering stage, each with its own reason and point, the
/// construction's stage answering when any corner reached it and the
/// anchor windows' when none did; or the one corner whose fillet the
/// ladder picks, where its run would not hold the incoming side's own
/// point. An escalation ANYWHERE aborts
/// immediately: a joint space one of whose members cannot be
/// classified cannot be honestly ranked.
///
/// **A radius that a refusal names, for the corner that was asked for, is
/// one that builds there**: each is tried first, and one that refuses for a
/// reason of its own is not named.
// bounds: lb3 — LIB-G2's LB3 (ruled 2026-08-08), in this file's module docs
pub(crate) fn resolve<T: Decide + Bounds>(
    guide: &mut Guide<T>,
    step: usize,
    departing: IncomingSide<T>,
    arriving: ArrivalSide<T>,
    (radius, turns): (T, Option<ArcSide>),
    tol: Tol,
) -> Result<ArcFilletTrims<T>, PathError<T>> {
    let builds = |r: f64| {
        let round = (T::from_f64(r), turns);
        let guide = &mut Guide::recording();
        turns.is_none()
            || resolve_naming(guide, step, departing, arriving, round, &|_| false, tol).is_ok()
    };
    let round = (radius, turns);
    resolve_naming(guide, step, departing, arriving, round, &builds, tol)
}

/// [`resolve`], a refusal naming only the radii that `builds` holds for.
// bounds: lb3 — LIB-G2's LB3 (ruled 2026-08-08), in this file's module docs
fn resolve_naming<T: Decide + Bounds>(
    guide: &mut Guide<T>,
    step: usize,
    departing: IncomingSide<T>,
    arriving: ArrivalSide<T>,
    (radius, turns): (T, Option<ArcSide>),
    builds: &dyn Fn(f64) -> bool,
    tol: Tol,
) -> Result<ArcFilletTrims<T>, PathError<T>> {
    let (incoming, arrival) = (departing.side(), arriving.side());
    let consumed = guide.consume().map_err(structure)?;
    let band = linear_band(tol)?;
    // Two ENTRY channels and one whole-pair slot; each entry channel is
    // a LIST rather than a first-one-wins pick.
    //
    // A corner the GATES discard is the weaker story — the author's
    // anchors simply do not bracket it, and the other root is usually
    // the one they meant. A corner that PASSED the gates and then
    // failed to admit a tangent circle is the real answer, so the
    // construction's list answers when it is non-empty. The two lists
    // are never merged, because the spec's acceptance row asks for a
    // ONE-entry envelope where only one crossing sits in the windows:
    // the unbracketed corner's "you did not bracket me" beside the
    // answer is noise, not attribution. Within the answering channel
    // nothing is picked: every corner that refused there is an entry,
    // with its own reason and its own point.
    // Each with its radius lever's key, where it has one.
    let mut build_entries: Vec<(CornerRefusal<T>, Option<LeverKey>)> = Vec::new();
    // The candidate circles the anchor-fit entries among them report.
    let mut overruns: Vec<Overrun<T>> = Vec::new();
    let mut gate_entries: Vec<CornerRefusal<T>> = Vec::new();
    // The refusals that name NO corner. First one wins, and one
    // OUTRANKS both entry lists — see the terminal choice below.
    let mut whole_refused: Option<PathError<T>> = None;
    // (1/2) derive, then gate — advance on the incoming side, reach on
    // the arrival side. A rejected corner is remembered, not returned:
    // the OTHER root may be the author's corner.
    //
    // Under guidance the gates still RUN — re-verifying them at this
    // scalar is the whole point — but their answers are compared, never
    // adopted: the corner list the joint space is built from is the
    // recorded one either way, so a lane that disagrees reports the
    // disagreement instead of quietly elaborating a different corner
    // set. An escalation names the corner it could not classify rather
    // than surfacing as a bare band refusal.
    let mut kept: Vec<Point2<T>> = Vec::new();
    let mut gates: Vec<CornerGate> = Vec::new();
    // Deriving the corners is where the joint space comes from, so a
    // scalar that cannot classify the carrier meet has no survivor list
    // for the recorded index to address. Under guidance that is named
    // as the joint space going unconfirmed rather than surfacing as a
    // bare band refusal about `Gate::PathCarrierMeet`.
    let corners = derive(&incoming, &arrival, radius, band).map_err(|e| match (&consumed, &e) {
        (Some((fillet, _)), PathError::Escalated { gate, source, .. }) => {
            structure(StructureRefusal::indeterminate(
                Decision::JointSpace { fillet: *fillet },
                *gate,
                *source,
            ))
        }
        _ => e,
    })?;
    // The corner that was asked for is the pair's only one from here on, so
    // nothing below ranks it against the other.
    let mut corners = corners;
    let asked = match turns {
        None => None,
        Some(turns) => {
            let k = turning(incoming.carrier, arrival.carrier, turns);
            let (Some(&corner), Some(&other)) = (corners.get(k), corners.get(1 - k)) else {
                return Err(PathError::UnderdeterminedLeg {
                    site: "a corner asked for of a pair that does not cross twice",
                });
            };
            corners = vec![corner];
            Some(AskedCorner { turns, other })
        }
    };
    let gated = gate_corners(&incoming, &arriving, &corners, band);
    for (ci, (corner, outcome)) in corners.into_iter().zip(gated).enumerate() {
        let found = match &outcome {
            Ok(()) => CornerGate::Admitted,
            Err((g, _)) => *g,
        };
        let admit = match &consumed {
            // Unguided: this pass's own answer IS the decision.
            None => found == CornerGate::Admitted,
            Some((fillet, decision)) => {
                let site = Decision::CornerGate {
                    fillet: *fillet,
                    corner: ci,
                };
                // A record with no entry for this corner is not about
                // this program: the carrier pair enumerated a different
                // number of corners than the elaboration did.
                let Some(&recorded) = decision.corners.get(ci) else {
                    return Err(structure(StructureRefusal::flipped(
                        site,
                        DecisionValue::Count(decision.corners.len()),
                        DecisionValue::Count(ci + 1),
                    )));
                };
                match &outcome {
                    // The escalation NAMES the gate it stopped at
                    // rather than surfacing as a bare band refusal: a
                    // driver bisecting the parameter box needs to know
                    // which decision went unconfirmed.
                    Err((_, GateRefusal::Escalated(source))) => {
                        return Err(structure(StructureRefusal::escalated(site, *source)));
                    }
                    _ if found != recorded => {
                        return Err(structure(StructureRefusal::flipped(
                            site,
                            DecisionValue::Gate(recorded),
                            DecisionValue::Gate(found),
                        )));
                    }
                    _ => {}
                }
                recorded == CornerGate::Admitted
            }
        };
        gates.push(found);
        match (admit, outcome) {
            (true, _) => kept.push(corner),
            // An escalation is fatal here exactly as before: a joint
            // space one of whose members cannot be classified cannot be
            // honestly ranked. (A guided pass never reaches this arm —
            // it has already refused above, naming the corner.)
            (false, Err((_, GateRefusal::Escalated(source)))) => {
                return Err(PathError::escalated(source));
            }
            (false, Err((_, GateRefusal::Outside(window)))) => gate_entries.push(CornerRefusal {
                at: corner,
                reason: CornerReason::OutsideAnchors(window),
            }),
            (false, Ok(())) => {}
        }
    }
    // (3) the ratified construction at each surviving corner, fed
    // exactly the arguments the builder door would have taken.
    let legs = |from, to| {
        [(incoming.carrier, from), (arrival.carrier, to)].map(|(carrier, anchor)| FilletLegAt {
            shape: carrier.leg_shape(),
            anchor,
            ray: carrier.ray(),
        })
    };
    let lever_builds = |key: &LeverKey| builds(key.boundary) && builds(key.exact_fit_edge);
    // The lever of the trim that would end at an arrival's through-point,
    // which a radius that the end alone admits can still pass.
    let at_the_through_point = |corner| {
        let ArrivalSide::EndingBy(_, through) = arriving else {
            return None;
        };
        let refit = arc_fillet_trims(legs(incoming.anchor, through), corner, radius, tol);
        match refit.map_err(|e| map_refusal(e, corner, radius)) {
            Err(CornerOutcome::Overrun(reason, _, Some(key))) if lever_builds(&key) => {
                Some((reason.radius_lever()?.clone(), key))
            }
            _ => None,
        }
    };
    let mut joints: Vec<ArcFilletCandidate<T>> = Vec::new();
    // Each joint's own corner.
    let mut joint_corners: Vec<Point2<T>> = Vec::new();
    // The corner-side candidates whose fit was undecided, in corner
    // order: they stand in the selection beside the survivors.
    let mut undecided: Vec<UndecidedCandidate<T>> = Vec::new();
    for corner in kept {
        let outcome = arc_fillet_trims(
            legs(incoming.anchor, arriving.end_at(corner, &incoming, radius)),
            corner,
            radius,
            tol,
        );
        match outcome {
            Ok(ArcFilletOutcome::Arc {
                survivors,
                undecided: pending,
            }) => {
                // A guided pass that cannot classify a fit has not
                // reached the sign it is to compare.
                if let (Some((fillet, _)), Some(first)) = (&consumed, pending.first()) {
                    return Err(structure(StructureRefusal::escalated(
                        Decision::FilletConstruction { fillet: *fillet },
                        first.escalation,
                    )));
                }
                undecided.extend(pending);
                for c in survivors {
                    joints.push(c);
                    joint_corners.push(corner);
                }
            }
            Ok(ArcFilletOutcome::LineLine) => {
                return Err(PathError::UnderdeterminedLeg {
                    site: "arc-carrier fillet resolved to a straight pair",
                });
            }
            Err(ArcTrimRefusal::Escalated(source)) => {
                // The fit signs are produced INSIDE this construction,
                // so a guided pass that cannot get through it has not
                // reached a sign to compare — it names the resolution
                // whose construction went unconfirmed, and the payload
                // carries the predicate that could not be classified.
                return Err(match &consumed {
                    Some((fillet, _)) => structure(StructureRefusal::escalated(
                        Decision::FilletConstruction { fillet: *fillet },
                        source,
                    )),
                    None => PathError::escalated(source),
                });
            }
            Err(refusal) => match map_refusal(refusal, corner, radius) {
                CornerOutcome::Reason(reason) => {
                    build_entries.push((CornerRefusal { at: corner, reason }, None));
                }
                CornerOutcome::HalfTurn(mut reason, r) => {
                    if let CornerReason::NearHalfTurn { radius: named, .. } = &mut reason
                        && !builds(r)
                    {
                        *named = None;
                    }
                    build_entries.push((CornerRefusal { at: corner, reason }, None));
                }
                CornerOutcome::Overrun(mut reason, overrun, mut radius_key) => {
                    if radius_key.as_ref().is_some_and(|key| !lever_builds(key))
                        && let CornerReason::AnchorOutsideTrimmedExtent {
                            radius_at_anchor, ..
                        } = &mut reason
                    {
                        (*radius_at_anchor, radius_key) = at_the_through_point(corner).unzip();
                        // No radius fits past a point that the run to the
                        // corner does not hold.
                        if let ArrivalSide::EndingBy(side, through) = arriving
                            && radius_key.is_none()
                            && !comes_from(&side, through, corner, band)
                        {
                            reason = through_point_off(through, None, None);
                        }
                    }
                    // A corner that no trim is what refuses draws none.
                    if matches!(reason, CornerReason::AnchorOutsideTrimmedExtent { .. }) {
                        overruns.push(overrun);
                    }
                    build_entries.push((CornerRefusal { at: corner, reason }, radius_key));
                }
                CornerOutcome::Whole(e) => {
                    if whole_refused.is_none() {
                        whole_refused = Some(e);
                    }
                }
            },
        }
    }
    // (4) the lifted ladder over the flattened joint space. A call asks
    // for the fillet the ladder ranks first, over every corner-side
    // candidate whose fit was read and not decided Negative: one whose
    // fit is undecided answers with its escalation where it ranks first,
    // and behind a survivor it decides nothing.
    if !undecided.is_empty()
        && let Pick::Undecided(k) = first_in_ladder(&joints, &undecided)
    {
        return Err(PathError::escalated(undecided[k].escalation));
    }
    if joints.is_empty() {
        // A whole-pair refusal OUTRANKS the envelope, as it did before
        // the envelope existed. It is a fact about the pair — the turn
        // at a derived corner is zero at tolerance, a leg has no length
        // scale, the band could not classify — so a per-corner sentence
        // beside it, or instead of it, would be a smaller and weaker
        // claim about a situation the whole pair is in. Nothing is
        // discarded silently: the refusal reported is the strongest
        // true statement available, and the entries it outranks are
        // statements about corners of a pair that has already been
        // refused as a pair.
        if let Some(whole) = whole_refused {
            return Err(whole);
        }
        let mut entries = if build_entries.is_empty() {
            gate_entries
                .into_iter()
                .map(|entry| (entry, None))
                .collect()
        } else {
            if !overruns.is_empty()
                && let Some(drawing) = guide.drawn()
            {
                drawing.overran(step, overruns);
            }
            build_entries
        };
        if !entries.is_empty() {
            // Presentation order: the sum of the distances from the
            // corner to the two bracketing anchors, ascending, ties in
            // enumeration order (the sort is stable). A bracket read of
            // a quantity nothing decides on — the entries and their
            // payloads are the same set whatever order they are in, and
            // no caller branches on the order — so this is the module's
            // ratified diagnostic channel and not a re-decision.
            entries.sort_by(|a, b| {
                anchor_span(a.0.at, &incoming, &arriving)
                    .total_cmp(&anchor_span(b.0.at, &incoming, &arriving))
            });
            // The pair's radius lever is the anchor-fit corner's with
            // the largest boundary, the first of equals: at or below it
            // the fillet clears that corner's anchors. The same channel
            // as the order above: a selection among payloads.
            let radius_lever_of = entries
                .iter()
                .enumerate()
                .filter_map(|(k, (_, key))| key.map(|key| (k, key.boundary)))
                .fold(None, |best: Option<(usize, f64)>, next| match best {
                    Some(best) if best.1 >= next.1 => Some(best),
                    _ => Some(next),
                })
                .map(|(k, _)| k);
            return Err(PathError::NoCornerOfPair {
                radius: authored_length(radius),
                corners: entries.into_iter().map(|(entry, _)| entry).collect(),
                radius_lever_of,
                asked,
            });
        }
        return Err(no_corner(PathNoCornerReason::CarriersDoNotMeet, radius));
    }
    //
    // A guided pass does not run the ladder AT ALL. That is not
    // caution about agreement, it is the ladder's own contract: within
    // a hairline lens the survivors' setback gap can sit inside the
    // diagnostic channel's enclosure width, and two lanes may then
    // legally rank them differently — both picks being valid fillets of
    // the authored legs. Re-running the rule at a second scalar is
    // therefore a second CHOICE, not a check, so the guided pass takes
    // the recorded index and verifies only that the joint space it
    // indexes into still has the shape the index was written against.
    let (picked, fit_in, fit_out) = match &consumed {
        None => {
            // The ladder over the survivors alone: every undecided
            // candidate ranks behind them (above).
            let picked = nearest_joint(&joints);
            (picked, joints[picked].fit_in, joints[picked].fit_out)
        }
        Some((fillet, decision)) => {
            // The index is only meaningful against a joint space of the
            // shape it was written for, so the shape is what gets
            // verified — and a differing shape refuses BEFORE the index
            // is used, never gets clamped into range.
            if joints.len() != decision.survivors || decision.candidate >= joints.len() {
                return Err(structure(StructureRefusal::flipped(
                    Decision::JointSpace { fillet: *fillet },
                    DecisionValue::Count(decision.survivors),
                    DecisionValue::Count(joints.len()),
                )));
            }
            // WHY THE INDEX IS SOUND, which is not the reason the
            // ladder's own docs give. The recorded index addresses a
            // position in the flattened (corner, candidate) list, so it
            // means what it meant only if THIS pass built the same list
            // in the same order. That holds because the list is
            // produced by one formula from one corner list: `derive`
            // enumerates corners by the carrier pair's KIND (never by
            // value), the gate outcomes are consumed from the record so
            // the kept set is the recorded one by construction, and
            // `arc_fillet_trims` appends survivors per corner in its
            // own fixed order. The `survivors` comparison above is what
            // guards that chain — it is the one observable that a
            // differing corner list or a differing per-corner survivor
            // count would move — which is why it is checked BEFORE the
            // index is used rather than beside it.
            let picked = decision.candidate;
            for (site, recorded, found) in [
                (
                    Decision::FitIn { fillet: *fillet },
                    decision.fit_in,
                    joints[picked].fit_in,
                ),
                (
                    Decision::FitOut { fillet: *fillet },
                    decision.fit_out,
                    joints[picked].fit_out,
                ),
            ] {
                if recorded != found {
                    return Err(structure(StructureRefusal::flipped(
                        site,
                        DecisionValue::Sign(recorded),
                        DecisionValue::Sign(found),
                    )));
                }
            }
            // The RECORDED fits are what the emission branches read:
            // a fit sign decides whether a straight piece and its
            // constructed joint exist at all, so adopting this lane's
            // answer would be selecting structure at the lane.
            (picked, decision.fit_in, decision.fit_out)
        }
    };
    let c = joints[picked];
    let corner_refused = |reason, radius_lever_of| PathError::NoCornerOfPair {
        radius: authored_length(radius),
        corners: vec![CornerRefusal {
            at: joint_corners[picked],
            reason,
        }],
        radius_lever_of,
        asked,
    };
    // A guided pass compares the sign the record's fillet was drawn on.
    let holds = |gate, margin, passing: &[Sign], refusal: &dyn Fn() -> PathError<T>| {
        let site = consumed
            .as_ref()
            .map(|(fillet, _)| Decision::FilletConstruction { fillet: *fillet });
        match (decide(gate, Margin::of(margin), band), site) {
            (Ok(sign), _) if passing.contains(&sign) => Ok(()),
            (Ok(found), Some(site)) => Err(structure(StructureRefusal::flipped(
                site,
                DecisionValue::Sign(Sign::Positive),
                DecisionValue::Sign(found),
            ))),
            (Err(source), Some(site)) => Err(structure(StructureRefusal::escalated(site, source))),
            (Ok(_), None) => Err(refusal()),
            (Err(source), None) => Err(PathError::escalated(source)),
        }
    };
    // The picked fillet's run has to hold its side's own point. One that
    // does not refuses, and no other joint answers for it: a fillet at the
    // carriers' other crossing in its place would be a different loop.
    if let Some(margin) = departing.run_short_of_full(joint_corners[picked], c.setbacks[0]) {
        let short = || corner_refused(CornerReason::PointOffTrimmedRun, None);
        holds(Gate::PathFilletRunFull, margin, &[Sign::Positive], &short)?;
    }
    // So has the arrival's run its own.
    if let ArrivalSide::EndingBy(side, through) = arriving {
        let margin = run_past(&side, through, &c);
        let passed = || {
            let corner = joint_corners[picked];
            let off = |trimmed, named: Option<Told>| {
                let lever = named.as_ref().map(|_| 0);
                corner_refused(through_point_off(through, trimmed, named), lever)
            };
            if !comes_from(&side, through, corner, band) {
                return off(None, None);
            }
            let refit = arc_fillet_trims(legs(incoming.anchor, through), corner, radius, tol);
            match refit.map_err(|e| map_refusal(e, corner, radius)) {
                Err(CornerOutcome::Overrun(
                    CornerReason::AnchorOutsideTrimmedExtent {
                        legs: [_, arrives],
                        radius_at_anchor,
                        ..
                    },
                    overrun,
                    key,
                )) => {
                    if let Some(drawing) = guide.drawn() {
                        drawing.overran(step, vec![overrun]);
                    }
                    let named = radius_at_anchor.filter(|_| key.as_ref().is_some_and(lever_builds));
                    off(Some(arrives), named)
                }
                Err(CornerOutcome::Whole(e)) => e,
                // The end comes before the point going on from the corner,
                // so the corner stands between the two.
                Ok(_)
                | Err(
                    CornerOutcome::Overrun(..)
                    | CornerOutcome::Reason(_)
                    | CornerOutcome::HalfTurn(..),
                ) => off(None, None),
            }
        };
        holds(
            Gate::FilletLegFit,
            margin,
            &[Sign::Positive, Sign::Zero],
            &passed,
        )?;
    }
    guide.record(FilletDecision {
        corners: gates,
        survivors: joints.len(),
        candidate: picked,
        fit_in,
        fit_out,
    });
    Ok(ArcFilletTrims {
        t1: c.t1,
        t2: c.t2,
        bulge: c.bulge,
        fit_in,
        fit_out,
        arc: ArcData {
            center: c.center,
            radius,
        },
        centre_held: c.centre_held,
        sense: c.sense,
    })
}

// ------------------------------------------------------------------
// The carrier-aware binder family (§3a; LB6 for the closing arrival).
//
// These doors live HERE, not in `path.rs`, for the reason the module
// docs give: resolving an arc-carrier fillet reaches the lifted ladder,
// the ladder reads the S8 diagnostic channel, and a `Bounds` bound
// propagates to every caller. Confining the family to this file is what
// keeps `path.rs` itself bracket-free.
// ------------------------------------------------------------------

/// The carrier's unit tangent at `p`, in the travel sense `winding`
/// names — the DERIVED direction a `Center`-mode binding puts in
/// the angle slot. Written as `Leg::at_corner` writes it (τ·(P−O)⟂/R),
/// so the two doors agree at the bit.
///
/// The radius is gated definitely positive on the same funnel predicate
/// the `Center` leg mode uses: an anchor at the centre names no tangent.
///
/// **Finiteness before sign.** `|P − O|` past `Vec2::norm`'s
/// ~1e154 overflow band is ∞, which is maximally DEFINITE to the
/// classifier: deciding the sign first answers `Positive` and the
/// `turn / radius` scale below is `±0`, so the stored ray is the zero
/// vector. An anchor at `(1e200, 0)` about the origin returned
/// a tangent `(-0, 0)` before this question went
/// first — an angle asserted over a ray of nothing.
///
/// **Underflow before sign, too**, and it is the silent end. `|P − O|`
/// below `Vec2::norm`'s ~1e-162 underflow band squares to zero, so
/// the radius is EXACTLY zero and the classifier answers `Zero`
/// definitely — at which point the refusal is
/// [`PathError::DegenerateArcCenter`] carrying `radius: 0`, whose
/// sentence says the authored centre is within tolerance of an
/// endpoint. It is not: an anchor `1e-200` from the centre is a
/// perfectly good displacement naming a perfectly good tangent, and no
/// tolerance recovers a norm the format lost, because the squared norm
/// is zero at every ε. That is a different fact about the input and
/// gets [`PathError::UnderflowedDirection`].
/// [`geom_core::is_underflowed_length`] is asked against the largest
/// `|component|` of `v` ([`Vec2::norm_witness`]), which is the pairing
/// that predicate's contract requires, and it is asked SECOND because
/// an overflowed or poisoned radius makes its two ratios non-finite for
/// an unrelated reason.
///
/// **Point-scalar gates.** Both ask through the value channel, and at
/// `T = Interval` neither bites: an overflowed enclosure answers finite,
/// and a norm whose lower end underflowed still ENCLOSES the true
/// length, so the underflow ratio is an unbounded enclosure rather than
/// poison and the question answers `false`. Both gates bite at `f64` and
/// `Probe` and wave an enclosure through to the sign decision below.
///
/// **K consequence.** Both refusals precede the funnel, so such an
/// anchor contributes no `Gate::PathArcCenterRadius` sample; the one the
/// overflowed anchor used to contribute was a `+∞` margin recorded as a
/// definite `Positive`, and the one the underflowed anchor used to
/// contribute was an exact `0` recorded as a definite `Zero`.
pub(crate) fn carrier_tangent<T: Decide>(
    p: Point2<T>,
    centre: Point2<T>,
    winding: ArcSweep,
    band: Band,
) -> Result<UnitVec2<T>, PathError<T>> {
    let v = p - centre;
    let radius = v.checked_length().map_err(|e| match e {
        LengthOutOfFormat::NonFinite => PathError::NonFiniteDirection {
            dx: ratio(v.x),
            dy: ratio(v.y),
        },
        LengthOutOfFormat::Underflowed => PathError::UnderflowedDirection {
            dx: ratio(v.x),
            dy: ratio(v.y),
        },
    })?;
    match decide(Gate::PathArcCenterRadius, Margin::of(radius), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(PathError::DegenerateArcCenter {
                radius: length(radius),
            });
        }
        Err(source) => return Err(PathError::escalated(source)),
    }
    Ok(SideCarrier::Circle { centre, winding }.tangent_at(p))
}

/// The scalar obligation the arc-carrier arrival binders impose, NAMED.
///
/// The interior arc arrival and the closing one both run the S8 selection
/// ladder, so they are `Decide + Bounds` honestly — the compound bound
/// this file is allowlisted for. The replay driver
/// ([`super::program::replay`]) must be able to call them, so its own
/// signature inherits the obligation; naming it here keeps the compound
/// bound CONFINED to this file, which is exactly what the confinement
/// exists for ("so path.rs itself stays bracket-free"). The driver reads
/// no bracket of its own: it propagates this obligation and nothing more.
// bounds: lb3 — LIB-G2's LB3 (ruled 2026-08-08), in this file's module docs: the alias the profile
// lanes name (rostered: KNOWN GAP 3)
pub trait ArcCarrierScalar: Decide + Bounds {}

// bounds: lb3 — LIB-G2's LB3 (ruled 2026-08-08), in this file's module docs
impl<T: Decide + Bounds> ArcCarrierScalar for T {}
