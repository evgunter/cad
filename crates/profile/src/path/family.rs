//! **The §2c fused fillet family** — the surface half of the sealed
//! kernel (`verbs.rs`): `fillet_arc`, `arc_fillet`, `arc_fillet_arc`,
//! the arc-arrival builders, and the `arc_to(spec)` legs.
//!
//! Every verb here consumes only its incoming state's binding bits plus
//! its own authored arguments (the §2c axiom); the `Decide + Bounds`
//! obligation sits on the arc-involving verbs alone, which capture the
//! resolution machinery as a plain fn pointer
//! ([`verbs::ArcResolver`]) so the generic binders that later complete
//! an arrival never carry the bound.
//!
//! Admissibility is the STATE-KEYED trait matrix (§2c rounds 6–9): one
//! impl per admissible (state, mode) pair; an inadmissible pair is a
//! missing impl — unrepresentable, not refused. The full matrix:
//!
//! | mode | leg (`arc_to`) | fused incoming | arrival |
//! |---|---|---|---|
//! | `Bulge{p,b}` | Point | Point (both flavors) | — (no chord) |
//! | `Via{q,p}` | Point | Point (both flavors) | Directed anchor (director pending) |
//! | `Center{c,w,p}` | Point | Entry, Point (both flavors) | complete (resolves at the verb; interior `p` lands on a directed point; `p: Start` closes) |
//! | `Radius{r,side}` | — | Directed, and directed point — ARC EXTENSION (centre DERIVED from the tip's two binding bits; a plain point has no tangent to derive from, so the pair is a missing impl) | Directed anchor (binders pending) |
//! | `Sweep{r,side,angle}` | Directed | Directed | — |
//! | `ArcLen{r,side,len}` | Directed | Directed | — |
//! | `End{p}` | Directed | Directed (interior `p`) | — |
//!
//! # Examples (the §2c design conversation's own chains)
//!
//! **The fused entry, and the arrival that closes.** A lens: the entry
//! side rides one circle, one fillet rounds the tip, and the arrival
//! rides the other circle back to the entry — ONE authoring act,
//! because an arc and the fillet that trims it are one decision.
//!
//! ```
//! use geom_core::{Point2, Tol};
//! use profile::{ArcSweep, Center, Open, Start};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let p = Point2::new;
//! let tip = 0.75_f64.sqrt();
//! let lens = Open.arc_fillet_arc(
//!     Center { c: p(-0.5, 0.0), winding: ArcSweep::Ccw, p: p(0.0, -tip) },
//!     0.25,
//!     Center { c: p(0.5, 0.0), winding: ArcSweep::Ccw, p: Start },
//!     tol,
//! )?;
//! assert_eq!(lens.program.len(), 1);
//! # Ok(())
//! # }
//! ```
//!
//! **Line incoming, ARC arrival.** A quarter disc: a straight side, a
//! fillet, and the carrier that closes it. The arrival's `Center` mode
//! resolves at the verb, so `p: Start` closes there and then.
//!
//! ```
//! use geom_core::Tol;
//! use geom_core::Point2;
//! use profile::{ArcSweep, Center, Open, Start};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let p = Point2::new;
//! let quarter = Open.at(p(0.0, 2.0))
//!     .line_to(p(0.0, 0.0), tol)?
//!     .toward(1.0_f64, 0.0, tol)?
//!     .fillet_arc(0.5, Center { c: p(0.0, 0.0), winding: ArcSweep::Ccw, p: Start }, tol)?;
//! assert_eq!(quarter.loop_.vertices().len(), 4);
//! # Ok(())
//! # }
//! ```
//!
//! **Arc extension.** An interior `Center` arrival emits its run to
//! the authored anchor and lands on an ordinary directed point there —
//! position plus incoming tangent, uniform with every leg end. A
//! `Radius { r, side }` fused incoming DERIVES its carrier from those
//! two bits, so tangency at the tip holds by construction: its run is
//! a segment of its own, with a constructed joint at the tip, for
//! every `r` — the same `r` puts a second arc on the arrival circle.
//!
//! ```
//! use geom_core::Point2;
//! use geom_core::Tol;
//! use profile::{ArcSide, ArcSweep, Center, Open, Radius, Start};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let p = Point2::new;
//! let boss = Open.at(p(5.05, -1.6))
//!     .toward(2.1_f64, 0.8, tol)?
//!     // Onto the boss circle, blended.
//!     .fillet_arc(0.5, Center { c: p(7.0, 0.0), winding: ArcSweep::Ccw, p: p(8.5, 0.0) }, tol)?
//!     // Off it again: r = 1.5 and Left re-derive the centre (7, 0)
//!     // from the tip's own position and tangent, exactly.
//!     .arc_fillet(Radius { r: 1.5, side: ArcSide::Left }, 0.5, tol)?
//!     .at(p(4.05, 1.35), tol)?
//!     .toward(-4.1, 0.3, tol)?
//!     .line(1.0, tol)?
//!     .line_to(Start, tol)?;
//! assert!(boss.loop_.constructed_joints().len() >= 4);
//! # Ok(())
//! # }
//! ```
//!
//! **Ray extension, and the endpoint-free legs.** A bare `fillet(r)`
//! knows only the tangent ray its directed point defines, so after ANY
//! leg its incoming side IS that ray — here off a sharp `Sweep` arc
//! leg, whose endpoint the spec DERIVES rather than authors.
//!
//! ```
//! use geom_core::Tol;
//! use core::f64::consts::FRAC_PI_2;
//! use geom_core::Point2;
//! use profile::{ArcSide, Open, Start, Sweep};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let tol = Tol::witness();
//! let p = Point2::new;
//! let hook = Open.at(p(0.0, 0.0))
//!     .toward(1.0_f64, 0.0, tol)?
//!     .arc_to(Sweep { r: 1.0, side: ArcSide::Left, angle: FRAC_PI_2 }, tol)?
//!     .fillet(0.25, tol)?
//!     .at(p(0.0, 3.0), tol)?
//!     .toward(-1.0, 0.0, tol)?
//!     .line(1.0, tol)?
//!     .line_to(Start, tol)?;
//! assert_eq!(hook.loop_.vertices().len(), 5);
//! # Ok(())
//! # }
//! ```
//!
//! Every row is spelled by ONE verb name per site: `arc_to(spec)` is
//! the sharp arc leg from both the Point tip (`Bulge`/`Via`/`Center`,
//! [`PointLeg`]) and the Directed tip (`Sweep`/`ArcLen`/`End`,
//! [`DirectedLeg`]); the fused verbs take their incoming mode the
//! same way.

use geom_core::scalar_map::resting_on;
use geom_core::{Point2, Real, Sign, Tol};

use crate::gate::Gate;
use crate::structure::PieceRole;

use super::arc_fillet::{self, ArcCarrierScalar, carrier_tangent};
use super::program::{ArcData, ClosedLoop, PieceEmission, Step, Target};
use super::verbs::{self, ArcLen, Center, DirectedPoint, End, PendingArc, Radius, Sweep, Via};
use super::{
    Core, Curve, Drawn, Emitted, Flavor, HasAng, HasPos, Incoming, NoAng, NoPos, Open, PAIRED,
    PartialPath, PathError, Plain, SeamArrival, Start, TangentArcTarget, Tip, UnitVec2,
    WithIncoming, in_state, leg_end_tip, linear_band, seam_joint,
};

// ------------------------------------------------------------------
// Shared plumbing: `pub(super)` because the fused verbs here and the
// chain doors in `path.rs` drive the ONE construction.
// ------------------------------------------------------------------

/// Opens a fillet with a RAY incoming from a directed pose (no step
/// recorded — callers record their own verb).
pub(super) fn open_ray<T: geom_core::Decide>(
    core: &mut Core<T>,
    at: Point2<T>,
    dir: UnitVec2<T>,
    radius: T,
    tol: Tol,
) -> Result<(), PathError<T>> {
    open_pending_ray(
        core,
        verbs::PendingRay {
            origin: at,
            dir,
            radius,
            fused: false,
        },
        tol,
    )
}

/// Opens a fillet off `ray` (no step recorded).
fn open_pending_ray<T: geom_core::Decide>(
    core: &mut Core<T>,
    ray: verbs::PendingRay<T>,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    verbs::gate_positive(Gate::PathFilletRadius, ray.radius, band, |r| {
        PathError::NonpositiveFilletRadius {
            radius: super::authored_length(r),
        }
    })?;
    let bound_at = core.current_step()?;
    core.open_pending(verbs::Pending::Ray(ray), bound_at);
    Ok(())
}

/// Opens a fillet with an AUTHORED-ARC incoming (no step recorded).
pub(super) fn open_arc<T: ArcCarrierScalar>(
    core: &mut Core<T>,
    arc: PendingArc<T>,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    verbs::gate_positive(Gate::PathFilletRadius, arc.radius, band, |r| {
        PathError::NonpositiveFilletRadius {
            radius: super::authored_length(r),
        }
    })?;
    let bound_at = core.current_step()?;
    core.open_pending(verbs::Pending::Arc(arc), bound_at);
    Ok(())
}

/// An arc arrival's authored circle: its centre, its travel sense, and
/// the point a `Via` arrival authored it through, which its stored run
/// carries to the door's read-back and no further.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArrivalCircle<T: Real> {
    pub(super) centre: Point2<T>,
    pub(super) winding: crate::sugar::ArcSweep,
    pub(super) through: Option<Point2<T>>,
}

/// Resolves the open fillet against an ARC ARRIVAL about `centre`,
/// anchored at `anchor` — the interior form (§2c dissolution): the
/// verb emits its WHOLE arrival side — the fillet arc, then the
/// carrier run to the authored anchor (the carrier is the verb's own
/// authored spec, so the emission is axiom-clean) — and the tip lands
/// as an ordinary directed point at the anchor (a HARD anchor,
/// uniform with line arrivals). `arrival_radius` is the authored
/// carrier radius where the arrival mode authors one; the run
/// stores it, and otherwise the distance from `centre` to `anchor`.
pub(super) fn resolve_arc_arrival<T: geom_core::Decide>(
    mut core: Core<T>,
    resolver: verbs::ArcResolver<T>,
    anchor: Point2<T>,
    circle: ArrivalCircle<T>,
    arrival_radius: Option<T>,
    tol: Tol,
) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
    let ArrivalCircle {
        centre,
        winding,
        through,
    } = circle;
    core.bound_arrival(arc_fillet::FilletSide {
        anchor,
        carrier: arc_fillet::SideCarrier::Circle { centre, winding },
    });
    let band = linear_band(tol)?;
    let dir = carrier_tangent(anchor, centre, winding, band)?;
    let (pending, bound_at) =
        core.take_pending("arc-carrier fillet arrival without an opened fillet")?;
    let trims = core.resolving(bound_at, false, |core| {
        let trims = core.fit_arc_fillet(
            resolver,
            bound_at,
            [
                pending.side(),
                arc_fillet::FilletSide {
                    anchor,
                    carrier: arc_fillet::SideCarrier::Circle { centre, winding },
                },
            ],
            pending.radius(),
            tol,
        )?;
        core.emit_fillet_in(&trims, &pending)?;
        // The carrier run to the anchor follows the fillet arc
        // tangentially by construction, so the arc's outgoing joint is
        // declared exactly when that run exists; on an exact fit the
        // fillet arc ends the side at the anchor itself and the
        // outgoing direction stays free.
        core.emit_fillet_arc(&trims, trims.fit_out == Sign::Positive, bound_at)?;
        Ok(trims)
    })?;
    let tip = if trims.fit_out == Sign::Positive {
        let head = core.head()?;
        let radius = arrival_radius.unwrap_or_else(|| (anchor - centre).norm());
        // `t2` is on the arrival circle by the resolution's projection,
        // and the anchor by the mode's construction of its centre.
        let arc = super::side_arc(
            head,
            anchor,
            centre,
            radius,
            winding,
            crate::Held::ByConstruction,
        )
        .through(through);
        core.push(
            anchor,
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(arc))),
            PieceRole::RunOut,
        )?;
        let chord = (anchor - head).norm_squared().sqrt();
        leg_end_tip(anchor, dir, radius.min(chord))
    } else {
        // Exact fit: the fillet arc IS the whole arrival side and ends
        // at the authored anchor (`sugar::arc_fillet_trims` lands a Zero
        // fit there). The tip's DIRECTION
        // comes from the ARRIVAL carrier's tangent at the arc's end
        // (the authored spec's own bits), while its lever arm is the
        // fillet arc's — the segment actually behind the tip. The two
        // circles are tangent there by construction, so the direction
        // agrees between them to the band.
        let head = core.head()?;
        core.not_drawn(
            PieceRole::RunOut,
            PieceEmission::on_side(head, arc_fillet::SideCarrier::Circle { centre, winding }),
        )?;
        let end_dir = carrier_tangent(head, centre, winding, band)?;
        let chord = (head - trims.t1).norm_squared().sqrt();
        leg_end_tip(head, end_dir, trims.arc.radius.min(chord))
    };
    Ok(in_state(core, tip))
}

/// Resolves the open fillet against the ARC ARRIVAL that CLOSES at the
/// entry (`p: Start`): the
/// entry vertex is KEPT as a genuine two-carrier junction, the arrival
/// carrier run (or the fillet arc itself, on an exact fit) becomes the
/// closing segment, and the seam junction check runs with both
/// directions known.
pub(super) fn resolve_arc_close<T: geom_core::Decide>(
    core: &mut Core<T>,
    resolver: verbs::ArcResolver<T>,
    circle: ArrivalCircle<T>,
    seam: SeamArrival,
    tol: Tol,
) -> Result<ClosedLoop<T>, PathError<T>> {
    let ArrivalCircle {
        centre,
        winding,
        through,
    } = circle;
    let start_pos = core.entry_target()?;
    core.bound_arrival(arc_fillet::FilletSide {
        anchor: start_pos,
        carrier: arc_fillet::SideCarrier::Circle { centre, winding },
    });
    let start_ang = core.start_ang.ok_or(PathError::UnderdeterminedLeg {
        site: "close before the entry direction is bound",
    })?;
    let band = linear_band(tol)?;
    // The arrival's END tangent is the carrier's tangent at the entry
    // point — the incoming half of the seam junction.
    let end_ang = carrier_tangent(start_pos, centre, winding, band)?;
    let (pending, bound_at) = core.take_pending("arc-carrier close without an opened fillet")?;
    let trims = core.resolving(bound_at, true, |core| {
        let trims = core.fit_arc_fillet(
            resolver,
            bound_at,
            [
                pending.side(),
                arc_fillet::FilletSide {
                    anchor: start_pos,
                    carrier: arc_fillet::SideCarrier::Circle { centre, winding },
                },
            ],
            pending.radius(),
            tol,
        )?;
        core.emit_fillet_in(&trims, &pending)?;
        Ok(trims)
    })?;
    let radius = (start_pos - centre).norm_squared().sqrt();
    if trims.fit_out == Sign::Positive {
        // The arrival still has carrier run left: the fillet arc is an
        // interior segment and the run itself closes the loop.
        core.resolving(bound_at, true, |core| {
            core.emit_fillet_arc(&trims, true, bound_at)
        })?;
        let head = core.head()?;
        let arc = super::side_arc(
            head,
            start_pos,
            centre,
            radius,
            winding,
            crate::Held::ByConstruction,
        )
        .through(through);
        core.close_leaving(
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(arc))),
            PieceRole::RunOut,
        )?;
        let chord = (start_pos - head).norm_squared().sqrt();
        seam_joint(
            core,
            seam,
            &Incoming::fresh(end_ang, radius.min(chord)),
            start_ang,
            tol,
        )?;
    } else {
        // Exact fit: the FILLET ARC is the whole arrival side and
        // closes the loop, ending on the entry vertex, the authored
        // anchor a Zero fit lands it on. It goes through the shared door like every
        // other fillet arc, so the close re-reads its STORED form too —
        // the seam junction check below reads the resolver's computed
        // carrier and says nothing about what was stored.
        let leaving = core.resolving(bound_at, true, |core| {
            let leaving = core.record_fillet_arc(trims.arc.radius, bound_at)?;
            core.close_leaving(
                Emitted::ArcLeg(Drawn::Curve(Curve::Arc(trims.fillet().decided()))),
                PieceRole::Arc,
            )?;
            core.not_drawn(
                PieceRole::RunOut,
                PieceEmission::on_side(
                    start_pos,
                    arc_fillet::SideCarrier::Circle { centre, winding },
                ),
            )?;
            Ok(leaving)
        })?;
        debug_assert_eq!(leaving, core.verts.len() - 1, "{PAIRED}");
        seam_joint(
            core,
            seam,
            &Incoming::fresh(end_ang, trims.arc.radius),
            start_ang,
            tol,
        )?;
    }
    core.clone().build(tol)
}

// ------------------------------------------------------------------
// The arrival matrix: spec types applied to an OPEN fillet.
// ------------------------------------------------------------------

/// The ARRIVAL half of `fillet_arc` / `arc_fillet_arc`: what the
/// arc-arrival spec resolves to. One impl per admissible arrival mode;
/// the `Out` type is the mode's own completion story (resolved tip,
/// closed loop, or a builder awaiting the binders the mode leaves
/// free). Sealed by the crate-private argument types.
pub trait ArrivalSpec<T: ArcCarrierScalar> {
    /// The state the arrival leaves the chain in.
    type Out;
    #[doc(hidden)]
    fn apply(core: Core<T>, spec: Self, tol: Tol) -> Self::Out;
    #[doc(hidden)]
    fn fail(err: PathError<T>) -> Self::Out;
    #[doc(hidden)]
    fn to_wire(&self) -> ArcData<T>;
}

/// `Center { c, winding, p }` with an INTERIOR anchor: complete at the
/// verb (the anchor and the derived direction are one authored act —
/// the arrival's own carrier, so the verb emits its whole side) and
/// land on an ordinary directed point at `p`.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Center<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn apply(core: Core<T>, spec: Self, tol: Tol) -> Self::Out {
        resolve_arc_arrival(
            core,
            arc_fillet::resolve::<T>,
            spec.p,
            ArrivalCircle {
                centre: spec.c,
                winding: spec.winding,
                through: None,
            },
            None,
            tol,
        )
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Center {
            c: self.c,
            winding: self.winding,
            target: Target::Point(self.p),
        }
    }
}

/// `Center { c, winding, p: Start }`: the arc-arrival CLOSE (the
/// closing arrival): the entry vertex is KEPT as a genuine
/// two-carrier junction and the seam junction check runs there.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Center<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn apply(mut core: Core<T>, spec: Self, tol: Tol) -> Self::Out {
        let Start = spec.p;
        resolve_arc_close(
            &mut core,
            arc_fillet::resolve::<T>,
            ArrivalCircle {
                centre: spec.c,
                winding: spec.winding,
                through: None,
            },
            SeamArrival::Undeclared,
            tol,
        )
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Center {
            c: self.c,
            winding: self.winding,
            target: Target::Start,
        }
    }
}

/// `Center { c, winding, p: Start.arrives_tangent() }`: the closing
/// arrival with its seam joint DECLARED. The centre fixes the end
/// tangent, so the target CHECKS it.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Center<T, super::ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn apply(mut core: Core<T>, spec: Self, tol: Tol) -> Self::Out {
        resolve_arc_close(
            &mut core,
            arc_fillet::resolve::<T>,
            ArrivalCircle {
                centre: spec.c,
                winding: spec.winding,
                through: None,
            },
            SeamArrival::Checked,
            tol,
        )
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Center {
            c: self.c,
            winding: self.winding,
            target: Target::StartArriving,
        }
    }
}

/// `Radius { r, side }`: the centre is DERIVED from the arrival's own
/// directed anchor, so the mode leaves BOTH binders free — the builder
/// awaits `.at(p)` and a director, in either order.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Radius<T> {
    type Out = Result<RadiusArrival<T>, PathError<T>>;
    fn apply(core: Core<T>, spec: Self, _tol: Tol) -> Self::Out {
        Ok(RadiusArrival {
            core,
            spec,
            resolver: arc_fillet::resolve::<T>,
        })
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Radius {
            r: self.r,
            side: self.side,
        }
    }
}

/// `Via { q, p }` with an interior anchor: `q` completes the arrival's
/// DIRECTED anchor, so the anchor is the spec's own `p` and only the
/// director is left free.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Via<T, Point2<T>> {
    type Out = Result<ViaArrival<T>, PathError<T>>;
    fn apply(core: Core<T>, spec: Self, _tol: Tol) -> Self::Out {
        Ok(ViaArrival {
            core,
            q: spec.q,
            p: spec.p,
            resolver: arc_fillet::resolve::<T>,
        })
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Via {
            q: self.q,
            target: Target::Point(self.p),
        }
    }
}

/// `Via { q, p: Start }`: the via-completed CLOSE — anchor at the
/// entry, director pending, `q` picks the carrier.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Via<T, Start> {
    type Out = Result<ViaArrivalStart<T>, PathError<T>>;
    fn apply(core: Core<T>, spec: Self, _tol: Tol) -> Self::Out {
        Ok(ViaArrivalStart {
            core,
            q: spec.q,
            resolver: arc_fillet::resolve::<T>,
        })
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Via {
            q: self.q,
            target: Target::Start,
        }
    }
}

/// `Via { q, p: Start.arrives_tangent() }`: the via close whose end
/// direction the token SUPPLIES — `Start`'s own, so the carrier is the
/// circle through `q` tangent to it at the entry, and the close
/// completes at the verb with no director; the seam's joint is tangent
/// by construction.
impl<T: ArcCarrierScalar> ArrivalSpec<T> for Via<T, super::ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn apply(core: Core<T>, spec: Self, tol: Tol) -> Self::Out {
        let dir = core.start_ang.ok_or(PathError::UnderdeterminedLeg {
            site: "close before the entry direction is bound",
        })?;
        via_close(
            core,
            spec.q,
            dir,
            arc_fillet::resolve::<T>,
            SeamArrival::Supplied,
            tol,
        )
    }
    fn fail(err: PathError<T>) -> Self::Out {
        Err(err)
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Via {
            q: self.q,
            target: Target::StartArriving,
        }
    }
}

// ------------------------------------------------------------------
// Arrival builders (the binder halves the spec left free).
// ------------------------------------------------------------------
//
// EVERY STATE THAT HOLDS THE CORE ANSWERS `recorded()`. An arrival
// builder is reached by calling a verb, and that verb recorded its
// step before handing the builder back, so an author standing here
// has just recorded and wants the same door
// `PartialPath::recorded` gives them one state over. One accessor
// shape, borrowing the core's own vector, stated once here and
// pointed at from each. A state where the door were missing would
// make an author reach the recording a second way exactly where the
// count is hardest.

/// A `Radius` arrival awaiting both binders (either order). Its
/// director is the arc's END tangent at the anchor — the landed point's
/// incoming direction — and the departure there stays free.
#[derive(Clone, Debug)]
pub struct RadiusArrival<T: Real> {
    core: Core<T>,
    spec: Radius<T>,
    resolver: verbs::ArcResolver<T>,
}

impl<T: Real> RadiusArrival<T> {
    /// The chain's core, which a prefix's report reads.
    pub(super) fn core(&self) -> &Core<T> {
        &self.core
    }

    /// **The steps recorded so far, in program order** — the arrival's spec is bound and both binders are still free.
    ///
    /// The banner above this state's declaration says why every
    /// core-holding builder answers it; the claim is
    /// [`super::PartialPath::recorded`]'s, unchanged: the last
    /// element is the verb that was just called and its index is
    /// that verb's step number in the published program.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

/// A `Radius` arrival with its anchor bound, director pending: the
/// director is the arc's end tangent, and the departure stays free.
#[derive(Clone, Debug)]
pub struct RadiusArrivalAt<T: Real> {
    core: Core<T>,
    spec: Radius<T>,
    at: Point2<T>,
    resolver: verbs::ArcResolver<T>,
}

impl<T: Real> RadiusArrivalAt<T> {
    /// The chain's core, which a prefix's report reads.
    pub(super) fn core(&self) -> &Core<T> {
        &self.core
    }

    /// **The steps recorded so far, in program order** — the anchor this state bound is the last of them.
    ///
    /// The banner above this state's declaration says why every
    /// core-holding builder answers it; the claim is
    /// [`super::PartialPath::recorded`]'s, unchanged: the last
    /// element is the verb that was just called and its index is
    /// that verb's step number in the published program.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

/// A `Radius` arrival with its director — the arc's end tangent —
/// bound, anchor pending.
#[derive(Clone, Debug)]
pub struct RadiusArrivalDir<T: Real> {
    core: Core<T>,
    spec: Radius<T>,
    dir: UnitVec2<T>,
    resolver: verbs::ArcResolver<T>,
}

impl<T: Real> RadiusArrivalDir<T> {
    /// The chain's core, which a prefix's report reads.
    pub(super) fn core(&self) -> &Core<T> {
        &self.core
    }

    /// **The steps recorded so far, in program order** — the director this state bound is the last of them.
    ///
    /// The banner above this state's declaration says why every
    /// core-holding builder answers it; the claim is
    /// [`super::PartialPath::recorded`]'s, unchanged: the last
    /// element is the verb that was just called and its index is
    /// that verb's step number in the published program.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

/// Completes a Radius arrival: derive the centre from the directed
/// anchor + the spec, then resolve exactly as the Center form does.
fn radius_complete<T: geom_core::Decide>(
    core: Core<T>,
    spec: Radius<T>,
    at: Point2<T>,
    dir: UnitVec2<T>,
    resolver: verbs::ArcResolver<T>,
    tol: Tol,
) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
    let band = linear_band(tol)?;
    // The `Radius` arrival mode IS the radius-bearing one: its `r` is
    // the arrival spec's carrier-radius argument.
    let (centre, winding) = verbs::radius_carrier(DirectedPoint { at, dir }, spec, band)?;
    resolve_arc_arrival(
        core,
        resolver,
        at,
        ArrivalCircle {
            centre,
            winding,
            through: None,
        },
        Some(spec.r),
        tol,
    )
}

impl<T: geom_core::Decide> RadiusArrival<T> {
    /// The kernel behind the table's anchor-binding row (recording is
    /// the row's, not the kernel's).
    pub(super) fn at_kernel(mut self, step: Step<T>, p: Point2<T>) -> RadiusArrivalAt<T> {
        self.core.record(step);
        RadiusArrivalAt {
            core: self.core,
            spec: self.spec,
            at: p,
            resolver: self.resolver,
        }
    }

    /// The kernel behind the table's angle-first row (recording is the
    /// row's, not the kernel's).
    pub(super) fn angle_kernel(mut self, step: Step<T>, theta: T) -> RadiusArrivalDir<T> {
        self.core.record(step);
        RadiusArrivalDir {
            core: self.core,
            spec: self.spec,
            dir: UnitVec2::of_angle(theta),
            resolver: self.resolver,
        }
    }

    /// The kernel behind the table's components-first row (recording is
    /// the row's, not the kernel's).
    pub(super) fn toward_kernel(
        mut self,
        step: Step<T>,
        dx: T,
        dy: T,
        tol: Tol,
    ) -> Result<RadiusArrivalDir<T>, PathError<T>> {
        self.core.record(step);
        let dir = verbs::director(dx, dy, tol)?;
        Ok(RadiusArrivalDir {
            core: self.core,
            spec: self.spec,
            dir,
            resolver: self.resolver,
        })
    }
}

impl<T: geom_core::Decide> RadiusArrivalAt<T> {
    /// The kernel behind the table's arrival-completing row (recording
    /// is the row's, not the kernel's).
    pub(super) fn angle_kernel(
        mut self,
        step: Step<T>,
        theta: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(step);
        radius_complete(
            self.core,
            self.spec,
            self.at,
            UnitVec2::of_angle(theta),
            self.resolver,
            tol,
        )
    }

    /// The kernel behind the table's arrival-completing row (recording
    /// is the row's, not the kernel's).
    pub(super) fn toward_kernel(
        mut self,
        step: Step<T>,
        dx: T,
        dy: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(step);
        let dir = verbs::director(dx, dy, tol)?;
        radius_complete(self.core, self.spec, self.at, dir, self.resolver, tol)
    }
}

impl<T: geom_core::Decide> RadiusArrivalDir<T> {
    /// The kernel behind the table's arrival-completing row (recording
    /// is the row's, not the kernel's).
    pub(super) fn at_kernel(
        mut self,
        step: Step<T>,
        p: Point2<T>,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(step);
        radius_complete(self.core, self.spec, p, self.dir, self.resolver, tol)
    }
}

/// A `Via` arrival: anchor authored in the spec, director pending. The
/// director is the arc's end tangent at the anchor, and the departure
/// there stays free.
#[derive(Clone, Debug)]
pub struct ViaArrival<T: Real> {
    core: Core<T>,
    q: Point2<T>,
    p: Point2<T>,
    resolver: verbs::ArcResolver<T>,
}

impl<T: geom_core::Decide> ViaArrival<T> {
    /// The kernel behind the table's anchor-completing row (recording is
    /// the row's, not the kernel's).
    pub(super) fn angle_kernel(
        mut self,
        step: Step<T>,
        theta: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(step);
        via_complete(
            self.core,
            self.q,
            self.p,
            UnitVec2::of_angle(theta),
            self.resolver,
            tol,
        )
    }

    /// The kernel behind the table's anchor-completing row (recording is
    /// the row's, not the kernel's).
    pub(super) fn toward_kernel(
        mut self,
        step: Step<T>,
        dx: T,
        dy: T,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.record(step);
        let dir = verbs::director(dx, dy, tol)?;
        via_complete(self.core, self.q, self.p, dir, self.resolver, tol)
    }
}

impl<T: Real> ViaArrival<T> {
    /// The chain's core, which a prefix's report reads.
    pub(super) fn core(&self) -> &Core<T> {
        &self.core
    }

    /// **The steps recorded so far, in program order** — the arrival's anchor came with the spec, so the last step is the verb that opened it.
    ///
    /// The banner above this state's declaration says why every
    /// core-holding builder answers it; the claim is
    /// [`super::PartialPath::recorded`]'s, unchanged: the last
    /// element is the verb that was just called and its index is
    /// that verb's step number in the published program.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

/// Completes a Via arrival: the carrier is the circle tangent to the
/// bound direction at the anchor, through `q`.
fn via_complete<T: geom_core::Decide>(
    core: Core<T>,
    q: Point2<T>,
    p: Point2<T>,
    dir: UnitVec2<T>,
    resolver: verbs::ArcResolver<T>,
    tol: Tol,
) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
    let band = linear_band(tol)?;
    // A `Via` arrival authors its carrier from a through-point, so
    // nothing of it is a radius argument.
    let (centre, winding) = verbs::via_carrier(DirectedPoint { at: p, dir }, q, band)?;
    let circle = ArrivalCircle {
        centre,
        winding,
        through: Some(q),
    };
    resolve_arc_arrival(core, resolver, p, circle, None, tol)
}

/// A `Via` CLOSE: anchor at the entry, director pending. The director
/// is the arc's end tangent at `Start`, and the seam is classified
/// against `Start`'s own direction; the tangent close is
/// `Via { q, p: Start.arrives_tangent() }`, which takes that direction
/// from the token and closes at the verb.
#[derive(Clone, Debug)]
pub struct ViaArrivalStart<T: Real> {
    core: Core<T>,
    q: Point2<T>,
    resolver: verbs::ArcResolver<T>,
}

impl<T: Real> ViaArrivalStart<T> {
    /// The chain's core, which a prefix's report reads.
    pub(super) fn core(&self) -> &Core<T> {
        &self.core
    }

    /// **The steps recorded so far, in program order** — the closing arrival's spec is bound and the director is still free.
    ///
    /// The banner above this state's declaration says why every
    /// core-holding builder answers it; the claim is
    /// [`super::PartialPath::recorded`]'s, unchanged: the last
    /// element is the verb that was just called and its index is
    /// that verb's step number in the published program.
    #[must_use]
    pub fn recorded(&self) -> &[Step<T>] {
        &self.core.program
    }
}

impl<T: geom_core::Decide> ViaArrivalStart<T> {
    /// The kernel behind the table's Via-close row (recording is the
    /// row's, not the kernel's).
    pub(super) fn angle_kernel(
        mut self,
        step: Step<T>,
        theta: T,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        self.core.record(step);
        via_close(
            self.core,
            self.q,
            UnitVec2::of_angle(theta),
            self.resolver,
            SeamArrival::Undeclared,
            tol,
        )
    }

    /// The kernel behind the table's Via-close row (recording is the
    /// row's, not the kernel's).
    pub(super) fn toward_kernel(
        mut self,
        step: Step<T>,
        dx: T,
        dy: T,
        tol: Tol,
    ) -> Result<ClosedLoop<T>, PathError<T>> {
        self.core.record(step);
        let dir = verbs::director(dx, dy, tol)?;
        via_close(
            self.core,
            self.q,
            dir,
            self.resolver,
            SeamArrival::Undeclared,
            tol,
        )
    }
}

fn via_close<T: geom_core::Decide>(
    mut core: Core<T>,
    q: Point2<T>,
    dir: UnitVec2<T>,
    resolver: verbs::ArcResolver<T>,
    seam: SeamArrival,
    tol: Tol,
) -> Result<ClosedLoop<T>, PathError<T>> {
    let start_pos = core.entry_target()?;
    let band = linear_band(tol)?;
    let (centre, winding) = verbs::via_carrier(DirectedPoint { at: start_pos, dir }, q, band)?;
    resolve_arc_close(
        &mut core,
        resolver,
        ArrivalCircle {
            centre,
            winding,
            through: Some(q),
        },
        seam,
        tol,
    )
}

// ------------------------------------------------------------------
// The incoming matrix: fused specs keyed by the consumed state.
// ------------------------------------------------------------------

/// An arc spec leaving a DIRECTED tip along its bound heading, its
/// endpoint DERIVED (the endpoint-free pair — the arc analogs of
/// `line(len)`): a sharp leg, and a fused verb's incoming side
/// ([`DirectedIncoming`]).
pub trait TangentIncoming<T: ArcCarrierScalar> {
    #[doc(hidden)]
    fn leg(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<verbs::TangentArcLeg<T>, PathError<T>>;
    #[doc(hidden)]
    fn to_wire(&self) -> ArcData<T>;
}

impl<T: ArcCarrierScalar> TangentIncoming<T> for Sweep<T> {
    fn leg(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<verbs::TangentArcLeg<T>, PathError<T>> {
        verbs::tangent_arc_leg(
            dp,
            self.r,
            self.side,
            verbs::SweepDatum::Angle(self.angle),
            linear_band(tol)?,
        )
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Sweep {
            r: self.r,
            side: self.side,
            angle: self.angle,
        }
    }
}

impl<T: ArcCarrierScalar> TangentIncoming<T> for ArcLen<T> {
    fn leg(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<verbs::TangentArcLeg<T>, PathError<T>> {
        verbs::tangent_arc_leg(
            dp,
            self.r,
            self.side,
            verbs::SweepDatum::ArcLength {
                len: self.len,
                r: self.r,
            },
            linear_band(tol)?,
        )
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::ArcLen {
            r: self.r,
            side: self.side,
            len: self.len,
        }
    }
}

/// **A fused verb's incoming side off a bound heading**: the carrier
/// that leaves the tip along it, and the point of the side the fillet
/// may not trim.
#[doc(hidden)]
pub enum BoundSide<T: Real> {
    /// The circle about `centre` of the mode's own `radius`.
    Arc {
        anchor: Point2<T>,
        centre: Point2<T>,
        winding: crate::sugar::ArcSweep,
        radius: T,
        /// Whether `anchor` is ahead of the tip, rather than the tip.
        ahead: bool,
    },
    /// The heading's own ray, `anchor` ahead of the tip on it.
    Ray { anchor: Point2<T>, dir: UnitVec2<T> },
}

/// Opens a fillet of `radius` off `side`.
fn open_bound_side<T: ArcCarrierScalar>(
    core: &mut Core<T>,
    side: BoundSide<T>,
    radius: T,
    tol: Tol,
) -> Result<(), PathError<T>> {
    match side {
        BoundSide::Arc {
            anchor,
            centre,
            winding,
            radius: circle_radius,
            ahead,
        } => open_arc(
            core,
            PendingArc {
                anchor,
                centre,
                winding,
                radius,
                resolver: arc_fillet::resolve::<T>,
                circle_radius,
                // The centre is the radius off the tip along its normal.
                head_on_circle: crate::Held::ByConstruction,
                through: None,
                ahead,
            },
            tol,
        ),
        BoundSide::Ray { anchor, dir } => open_pending_ray(
            core,
            verbs::PendingRay {
                origin: anchor,
                dir,
                radius,
                fused: true,
            },
            tol,
        ),
    }
}

/// **A fused verb's INCOMING spec from a DIRECTED tip**: the modes that
/// leave along the bound heading, each deriving its side from the tip
/// and that heading alone.
///
/// - `Sweep` and `ArcLen` anchor the side at the endpoint they derive.
/// - [`End`] anchors it at its authored `p`, on the carrier `arc_to` of
///   the same spec draws: the arc, or the straight segment where `p` is
///   ahead on the heading's line.
/// - [`Radius`] fixes the carrier alone, so the side is anchored at the
///   tip. After `.tangent()` it extends the last leg along an arc.
pub trait DirectedIncoming<T: ArcCarrierScalar> {
    #[doc(hidden)]
    fn side(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<BoundSide<T>, PathError<T>>;
    #[doc(hidden)]
    fn to_wire(&self) -> ArcData<T>;
}

/// An endpoint-free leg as a fused side, anchored at its derived end.
fn derived_leg_side<T: ArcCarrierScalar, S: TangentIncoming<T>>(
    spec: &S,
    dp: DirectedPoint<T>,
    tol: Tol,
) -> Result<BoundSide<T>, PathError<T>> {
    let leg = spec.leg(dp, tol)?;
    Ok(BoundSide::Arc {
        anchor: leg.end,
        centre: leg.arc.centre,
        winding: leg.winding,
        radius: leg.arc.radius,
        ahead: true,
    })
}

impl<T: ArcCarrierScalar> DirectedIncoming<T> for Sweep<T> {
    fn side(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<BoundSide<T>, PathError<T>> {
        derived_leg_side(self, dp, tol)
    }
    fn to_wire(&self) -> ArcData<T> {
        TangentIncoming::to_wire(self)
    }
}

impl<T: ArcCarrierScalar> DirectedIncoming<T> for ArcLen<T> {
    fn side(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<BoundSide<T>, PathError<T>> {
        derived_leg_side(self, dp, tol)
    }
    fn to_wire(&self) -> ArcData<T> {
        TangentIncoming::to_wire(self)
    }
}

impl<T: ArcCarrierScalar> DirectedIncoming<T> for End<Point2<T>> {
    fn side(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<BoundSide<T>, PathError<T>> {
        let g = super::tangent_arc_geom(dp.at, dp.dir, self.p, tol)?;
        Ok(match g.leg {
            Ok(built) => BoundSide::Arc {
                anchor: self.p,
                centre: built.arc.centre,
                winding: built.sense.ok_or(PathError::UnderdeterminedLeg {
                    site: "a tangent arc that states no turn sense",
                })?,
                radius: built.arc.radius,
                ahead: true,
            },
            // `p` is on the heading's line to tolerance, and the side is
            // that line only while it is: its anchor is `p`'s foot on it,
            // and both rest on that Zero.
            Err(on_line) => {
                let u = dp.dir.get();
                BoundSide::Ray {
                    anchor: resting_on(&(dp.at + u * u.dot(self.p - dp.at)), on_line),
                    dir: resting_on(&dp.dir, on_line),
                }
            }
        })
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::End {
            target: Target::Point(self.p),
        }
    }
}

impl<T: ArcCarrierScalar> DirectedIncoming<T> for Radius<T> {
    fn side(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<BoundSide<T>, PathError<T>> {
        let (centre, winding) = verbs::radius_carrier(dp, *self, linear_band(tol)?)?;
        Ok(BoundSide::Arc {
            anchor: dp.at,
            centre,
            winding,
            radius: self.r,
            ahead: false,
        })
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Radius {
            r: self.r,
            side: self.side,
        }
    }
}

/// A fused verb's INCOMING spec from a POINT tip (bare anchor): the
/// endpoint-full modes, whose authored `p` is the incoming side's
/// anchor; the derived start tangent is junction-checked on a leg-end
/// tip exactly as the sharp arc legs check theirs.
pub trait PointIncoming<T: ArcCarrierScalar> {
    #[doc(hidden)]
    fn carrier(&self, at: Point2<T>, tol: Tol) -> Result<PointCarrier<T>, PathError<T>>;
    #[doc(hidden)]
    fn to_wire(&self) -> ArcData<T>;
}

/// Whether an incoming's carrier passes through the tip by its mode's
/// algebra: a `Bulge` or `Via` carrier is derived from the chord, so
/// both ends are on it, and a `Radius`, `Sweep`, `ArcLen` or `End`
/// carrier is centred the radius off the tip along its normal; a `Center` carrier
/// is the authored centre, on which the tip lies only to the door's
/// `Gate::PathArcCenterEquidistant` decision.
fn head_on_circle<T: Real>(wire: &ArcData<T>) -> crate::Held {
    match wire {
        ArcData::Bulge { .. }
        | ArcData::Via { .. }
        | ArcData::Radius { .. }
        | ArcData::Sweep { .. }
        | ArcData::ArcLen { .. }
        | ArcData::End { .. } => crate::Held::ByConstruction,
        ArcData::Center { .. } => crate::Held::ByDecision,
    }
}

/// The authored point an incoming's carrier passes through that its
/// stored run does not keep: a `Via` mode's `q`.
fn through_point<T: Real>(wire: &ArcData<T>) -> Option<Point2<T>> {
    match wire {
        ArcData::Via { q, .. } => Some(*q),
        ArcData::Bulge { .. }
        | ArcData::Radius { .. }
        | ArcData::Sweep { .. }
        | ArcData::ArcLen { .. }
        | ArcData::End { .. }
        | ArcData::Center { .. } => None,
    }
}

/// A point-mode incoming's derived pieces: (centre, winding, start
/// tangent, anchor).
type PointCarrier<T> = (Point2<T>, crate::sugar::ArcSweep, UnitVec2<T>, Point2<T>);

/// The shared Bulge-shaped derivation: carrier from chord + bulge (the
/// existing closed form), winding from the bulge's sign, start tangent
/// from [`super::chord_tangents`]. `told` is the bulge's role in a
/// refusal: the author's own, or derived from a through-point.
fn bulge_carrier<T: geom_core::Decide>(
    at: Point2<T>,
    p: Point2<T>,
    b: T,
    told: fn(T) -> geom_core::Told,
    tol: Tol,
) -> Result<(Point2<T>, crate::sugar::ArcSweep, UnitVec2<T>), PathError<T>> {
    let band = linear_band(tol)?;
    // The bulge's sign IS the travel sense, so the classification that
    // gates it degenerate also decides the winding — one funnel row.
    let winding =
        match geom_core::k_stats::decide(Gate::PathArcBulge, geom_core::Margin::of(b), band) {
            Ok(geom_core::Sign::Positive) => crate::sugar::ArcSweep::Ccw,
            Ok(geom_core::Sign::Negative) => crate::sugar::ArcSweep::Cw,
            Ok(geom_core::Sign::Zero) => {
                return Err(PathError::DegenerateArcSpec { value: told(b) });
            }
            Err(source) => return Err(PathError::escalated(source)),
        };
    let arc = crate::lower_arc(at, p, b, winding);
    let (start, _) = super::chord_tangents(p - at, arc.sweep);
    Ok((arc.centre, winding, start))
}

impl<T: ArcCarrierScalar> PointIncoming<T> for verbs::Bulge<T, Point2<T>> {
    fn carrier(&self, at: Point2<T>, tol: Tol) -> Result<PointCarrier<T>, PathError<T>> {
        let band = linear_band(tol)?;
        let chord = (self.p - at).norm_squared().sqrt();
        verbs::gate_positive(Gate::PathArcChord, chord, band, |c| {
            PathError::DegenerateArcChord {
                chord: super::length(c),
            }
        })?;
        let (c, w, start) = bulge_carrier(at, self.p, self.b, super::authored_ratio, tol)?;
        Ok((c, w, start, self.p))
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Bulge {
            target: Target::Point(self.p),
            b: self.b,
        }
    }
}

impl<T: ArcCarrierScalar> PointIncoming<T> for Via<T, Point2<T>> {
    fn carrier(&self, at: Point2<T>, tol: Tol) -> Result<PointCarrier<T>, PathError<T>> {
        let band = linear_band(tol)?;
        let chord_v = self.p - at;
        let chord = chord_v.norm_squared().sqrt();
        verbs::gate_positive(Gate::PathArcChord, chord, band, |c| {
            PathError::DegenerateArcChord {
                chord: super::length(c),
            }
        })?;
        // The collinear gate, then the existing closed form — the sharp
        // `Via` leg mode's own derivation, verbatim.
        let offset = geom_core::Line2 {
            origin: at,
            dir: chord_v,
        }
        .side(self.q);
        // The side of the chord `q` lies on is the turn sense, read off
        // the authored points rather than the computed bulge's sign: the
        // arc on the other side shares the carrier.
        let winding = match geom_core::k_stats::decide(
            Gate::PathArcViaOffset,
            geom_core::Margin::of(offset),
            band,
        ) {
            Ok(geom_core::Sign::Zero) => {
                return Err(PathError::ArcViaCollinear {
                    offset: super::length(offset),
                });
            }
            Ok(geom_core::Sign::Positive) => crate::sugar::ArcSweep::Cw,
            Ok(geom_core::Sign::Negative) => crate::sugar::ArcSweep::Ccw,
            Err(source) => return Err(PathError::escalated(source)),
        };
        let b = crate::bulge_from_via(at, self.q, self.p);
        let (c, _, start) = bulge_carrier(at, self.p, b, super::ratio, tol)?;
        Ok((c, winding, start, self.p))
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Via {
            q: self.q,
            target: Target::Point(self.p),
        }
    }
}

impl<T: ArcCarrierScalar> PointIncoming<T> for Center<T, Point2<T>> {
    fn carrier(&self, at: Point2<T>, tol: Tol) -> Result<PointCarrier<T>, PathError<T>> {
        let band = linear_band(tol)?;
        // The sharp `Center` leg mode's gates: both radii definitely
        // positive, equidistance definitely zero, chord non-degenerate.
        let r_tip = (at - self.c).norm_squared().sqrt();
        let r_end = (self.p - self.c).norm_squared().sqrt();
        for radius in [r_tip, r_end] {
            verbs::gate_positive(Gate::PathArcCenterRadius, radius, band, |r| {
                PathError::DegenerateArcCenter {
                    radius: super::length(r),
                }
            })?;
        }
        match geom_core::k_stats::decide(
            Gate::PathArcCenterEquidistant,
            geom_core::Margin::of(r_tip - r_end),
            band,
        ) {
            Ok(geom_core::Sign::Zero) => {}
            Ok(_) => {
                return Err(PathError::ArcCenterNotEquidistant {
                    tip_radius: super::length(r_tip),
                    end_radius: super::length(r_end),
                });
            }
            Err(source) => return Err(PathError::escalated(source)),
        }
        let chord = (self.p - at).norm_squared().sqrt();
        verbs::gate_positive(Gate::PathArcChord, chord, band, |c| {
            PathError::DegenerateArcChord {
                chord: super::length(c),
            }
        })?;
        let theta = super::center_sweep(at, self.p, self.c, r_tip, self.winding);
        let (start, _) = super::chord_tangents(self.p - at, theta);
        // The AUTHORED centre is the carrier (never the re-derived one).
        Ok((self.c, self.winding, start, self.p))
    }
    fn to_wire(&self) -> ArcData<T> {
        ArcData::Center {
            c: self.c,
            winding: self.winding,
            target: Target::Point(self.p),
        }
    }
}

/// A fused verb's INCOMING spec from a DIRECTED POINT (leg end): the
/// endpoint-full modes exactly as from any point tip, PLUS
/// `Radius { r, side }` — **arc extension**, the arc analog of ray
/// extension: the carrier is DERIVED from the tip's two binding bits
/// (centre = at + side·r·n̂(tangent)), so tangency at the tip holds by
/// construction and nothing is value-matched, and the incoming side's
/// anchor is the tip itself. The incoming run is emitted from the tip
/// as a segment of its own, with a constructed tangency there, whatever
/// carrier the arriving leg had: an `r` equal to the incoming radius
/// puts two arcs on one circle, which §4 item 4 admits.
///
/// `Center` here stays the anchored mode (its derived START tangent is
/// junction-checked against the incoming): restating the tip's own
/// carrier through an authored centre would land in the junction
/// check's tangent band and refuse — a tangency the chain means is
/// CONSTRUCTED (`Radius`), never value-matched (§2c round 6).
pub trait LegEndIncoming<T: ArcCarrierScalar> {
    #[doc(hidden)]
    fn incoming(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<FusedIncoming<T>, PathError<T>>;
    #[doc(hidden)]
    fn to_wire(&self, tol: Tol) -> ArcData<T>;
}

/// What a directed-point fused incoming resolves to (see
/// [`LegEndIncoming`]).
#[doc(hidden)]
pub enum FusedIncoming<T: Real> {
    /// An endpoint-full mode's authored side: carrier + derived start
    /// tangent + authored anchor (junction-checked at the tip).
    Anchored(PointCarrier<T>),
    /// Arc extension: the side derived from the tip and its tangent,
    /// anchored at the tip.
    FromTip(BoundSide<T>),
}

impl<T: ArcCarrierScalar> LegEndIncoming<T> for verbs::Bulge<T, Point2<T>> {
    fn incoming(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<FusedIncoming<T>, PathError<T>> {
        Ok(FusedIncoming::Anchored(PointIncoming::carrier(
            self, dp.at, tol,
        )?))
    }
    fn to_wire(&self, _tol: Tol) -> ArcData<T> {
        PointIncoming::to_wire(self)
    }
}

impl<T: ArcCarrierScalar> LegEndIncoming<T> for Via<T, Point2<T>> {
    fn incoming(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<FusedIncoming<T>, PathError<T>> {
        Ok(FusedIncoming::Anchored(PointIncoming::carrier(
            self, dp.at, tol,
        )?))
    }
    fn to_wire(&self, _tol: Tol) -> ArcData<T> {
        PointIncoming::to_wire(self)
    }
}

impl<T: ArcCarrierScalar> LegEndIncoming<T> for Center<T, Point2<T>> {
    fn incoming(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<FusedIncoming<T>, PathError<T>> {
        Ok(FusedIncoming::Anchored(PointIncoming::carrier(
            self, dp.at, tol,
        )?))
    }
    fn to_wire(&self, _tol: Tol) -> ArcData<T> {
        PointIncoming::to_wire(self)
    }
}

impl<T: ArcCarrierScalar> LegEndIncoming<T> for Radius<T> {
    fn incoming(&self, dp: DirectedPoint<T>, tol: Tol) -> Result<FusedIncoming<T>, PathError<T>> {
        Ok(FusedIncoming::FromTip(DirectedIncoming::side(
            self, dp, tol,
        )?))
    }
    fn to_wire(&self, _tol: Tol) -> ArcData<T> {
        DirectedIncoming::to_wire(self)
    }
}

// ------------------------------------------------------------------
// The fused verbs, per consumed state.
// ------------------------------------------------------------------

impl Open {
    /// The kernel behind the table's entry fused-arc row: the row
    /// records the step, the kernel constructs the side.
    pub(super) fn arc_fillet_kernel<T: ArcCarrierScalar>(
        self,
        step: Step<T>,
        spec: Center<T, Point2<T>>,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        let mut core = Core::empty();
        core.record(step);
        entry_arc_open(&mut core, &spec, radius, tol)?;
        Ok(in_state(
            core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// The kernel behind the table's entry fused-arc/arc-arrival row:
    /// the row records the step, the kernel constructs the side.
    pub(super) fn arc_fillet_arc_kernel<T: ArcCarrierScalar, S2: ArrivalSpec<T>>(
        self,
        step: Step<T>,
        spec: Center<T, Point2<T>>,
        radius: T,
        spec2: S2,
        tol: Tol,
    ) -> S2::Out {
        let mut core = Core::empty();
        core.record(step);
        if let Err(e) = entry_arc_open(&mut core, &spec, radius, tol) {
            return S2::fail(e);
        }
        S2::apply(core, spec2, tol)
    }
}

/// The entry fused verbs' shared incoming half: seed the chain at the
/// spec's anchor, bind the entry direction to the carrier tangent
/// there, open the arc-incoming fillet.
fn entry_arc_open<T: ArcCarrierScalar>(
    core: &mut Core<T>,
    spec: &Center<T, Point2<T>>,
    radius: T,
    tol: Tol,
) -> Result<(), PathError<T>> {
    let band = linear_band(tol)?;
    let dir = carrier_tangent(spec.p, spec.c, spec.winding, band)?;
    core.seed(spec.p);
    core.start_ang = Some(dir);
    open_arc(
        core,
        PendingArc {
            anchor: spec.p,
            centre: spec.c,
            winding: spec.winding,
            radius,
            resolver: arc_fillet::resolve::<T>,
            circle_radius: (spec.p - spec.c).norm(),
            // The chain is seeded at the anchor itself.
            head_on_circle: crate::Held::ByConstruction,
            through: None,
            ahead: false,
        },
        tol,
    )
}

impl<T: ArcCarrierScalar, F: Flavor> PartialPath<T, HasPos<F>, HasAng> {
    /// The kernel behind the table's line-incoming/arc-arrival row
    /// (recording is the row's, not the kernel's).
    pub(super) fn fillet_arc_kernel<S: ArrivalSpec<T>>(
        mut self,
        radius: T,
        spec: S,
        tol: Tol,
    ) -> S::Out {
        let (at, ang) = match self.dep() {
            Ok(v) => v,
            Err(e) => return S::fail(e),
        };
        if let Err(e) = open_ray(&mut self.core, at, ang, radius, tol) {
            return S::fail(e);
        }
        S::apply(self.core, spec, tol)
    }

    /// The kernel behind the table's tangent-departing fused row
    /// (recording is the row's, not the kernel's).
    pub(super) fn arc_fillet_kernel<S: DirectedIncoming<T>>(
        mut self,
        spec: S,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        self.tangent_arc_open(&spec, radius, tol)?;
        Ok(in_state(
            self.core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// The kernel behind the table's tangent-departing fused/arrival
    /// row (recording is the row's, not the kernel's).
    pub(super) fn arc_fillet_arc_kernel<Si: DirectedIncoming<T>, S2: ArrivalSpec<T>>(
        mut self,
        spec: Si,
        radius: T,
        spec2: S2,
        tol: Tol,
    ) -> S2::Out {
        if let Err(e) = self.tangent_arc_open(&spec, radius, tol) {
            return S2::fail(e);
        }
        S2::apply(self.core, spec2, tol)
    }

    /// The tangent-departing fused incoming: derive the side and open its
    /// fillet. The director that bound the heading read the junction at
    /// the tip, or constructed it, so nothing is checked there again.
    /// Nothing is emitted here — the
    /// trimmed run is the resolution's emission, from the chain's head.
    fn tangent_arc_open<S: DirectedIncoming<T>>(
        &mut self,
        spec: &S,
        radius: T,
        tol: Tol,
    ) -> Result<(), PathError<T>> {
        self.core.arc_leaves_no_bound_arrival()?;
        let (at, ang) = self.dep()?;
        let side = spec.side(DirectedPoint { at, dir: ang }, tol)?;
        open_bound_side(&mut self.core, side, radius, tol)
    }

    /// The kernel behind the table's endpoint-free sharp-leg row
    /// (recording is the row's, not the kernel's).
    pub(super) fn arc_to_kernel<S: TangentIncoming<T>>(
        mut self,
        spec: S,
        tol: Tol,
    ) -> Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>> {
        self.core.arc_leaves_no_bound_arrival()?;
        let (at, ang) = self.dep()?;
        let leg = spec.leg(DirectedPoint { at, dir: ang }, tol)?;
        // The centre is the start moved `σ·r` along the departure's left
        // normal and the end is the start turned through the sweep, so
        // each end's radial is its tangent turned
        // ([`crate::radial_from_tangent`]).
        self.core.push(
            leg.end,
            Emitted::ArcLeg(Drawn::Curve(Curve::Arc(
                crate::BuiltArc::new(
                    leg.arc,
                    crate::Facts::Registered {
                        radials: [ang, leg.end_dir]
                            .map(|u| crate::radial_from_tangent(u, leg.winding)),
                    },
                )
                .sensed(leg.winding),
            ))),
            PieceRole::Leg,
        )?;
        let arm = leg.arc.radius.min(leg.chord);
        Ok(in_state(self.core, leg_end_tip(leg.end, leg.end_dir, arm)))
    }
}

impl<T: ArcCarrierScalar> PartialPath<T, HasPos<Plain>, NoAng> {
    /// The kernel behind the table's plain-point fused row (recording
    /// is the row's, not the kernel's).
    pub(super) fn arc_fillet_kernel<S: PointIncoming<T>>(
        mut self,
        spec: S,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        self.point_arc_open(&spec, radius, tol)?;
        Ok(in_state(
            self.core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// The kernel behind the table's plain-point fused/arrival row
    /// (recording is the row's, not the kernel's).
    pub(super) fn arc_fillet_arc_kernel<Si: PointIncoming<T>, S2: ArrivalSpec<T>>(
        mut self,
        spec: Si,
        radius: T,
        spec2: S2,
        tol: Tol,
    ) -> S2::Out {
        if let Err(e) = self.point_arc_open(&spec, radius, tol) {
            return S2::fail(e);
        }
        S2::apply(self.core, spec2, tol)
    }

    fn point_arc_open<S: PointIncoming<T>>(
        &mut self,
        spec: &S,
        radius: T,
        tol: Tol,
    ) -> Result<(), PathError<T>> {
        // A plain point is a fillet's open arrival anchor after
        // `fillet(r).at(p)`: an incoming arc authored from it would
        // claim that arrival a second time, as an `arc_to` leg would.
        super::order::arc_leg_leaves_no_open_fillet(
            self.core.pending.is_some(),
            super::order::site::ARC_FILLET,
        )?;
        let pos = self.tip.pos.as_ref().ok_or(PathError::UnderdeterminedLeg {
            site: "fused arc incoming on a tip without a position",
        })?;
        let at = pos.at;
        let (centre, winding, start, anchor) = spec.carrier(at, tol)?;
        // A Plain point carries no incoming tangent, so there is no
        // junction to check here — the directed-point flavor runs it in
        // `leg_end_arc_open`. What a Plain tip CAN be is the entry
        // (`Open.at(p)`), whose departure direction is bound now.
        if self.core.start_ang.is_none() {
            self.core.start_ang = Some(start);
        }
        open_arc(
            &mut self.core,
            PendingArc {
                anchor,
                centre,
                winding,
                radius,
                resolver: arc_fillet::resolve::<T>,
                circle_radius: (anchor - centre).norm(),
                head_on_circle: head_on_circle(&spec.to_wire()),
                through: through_point(&spec.to_wire()),
                ahead: true,
            },
            tol,
        )
    }
}

impl<T: ArcCarrierScalar> PartialPath<T, HasPos<WithIncoming>, NoAng> {
    /// The kernel behind the table's ray-extension fillet row (recording
    /// is the row's, not the kernel's).
    pub(super) fn fillet_kernel(
        mut self,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        self.ray_extend(radius, tol)?;
        Ok(in_state(
            self.core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// The kernel behind the table's leg-end ray-extension/arrival row
    /// (recording is the row's, not the kernel's).
    pub(super) fn fillet_arc_kernel<S: ArrivalSpec<T>>(
        mut self,
        radius: T,
        spec: S,
        tol: Tol,
    ) -> S::Out {
        if let Err(e) = self.ray_extend(radius, tol) {
            return S::fail(e);
        }
        S::apply(self.core, spec, tol)
    }

    /// The shared ray-extension opening: inherit the incoming end
    /// tangent, declare the (constructed) tangency at the leg end, and
    /// open the ray-incoming fillet there — `.tangent().fillet(r)`'s
    /// exact emissions, in one verb.
    fn ray_extend(&mut self, radius: T, tol: Tol) -> Result<(), PathError<T>> {
        let pos = self.tip.pos.as_ref().ok_or(PathError::UnderdeterminedLeg {
            site: "ray extension on a tip without a position",
        })?;
        let at = pos.at;
        let inc = pos.incoming.ok_or(PathError::UnderdeterminedLeg {
            site: "ray extension on a tip without incoming data",
        })?;
        self.core.construct_last();
        open_ray(&mut self.core, at, inc.ang, radius, tol)
    }

    /// The kernel behind the table's leg-end fused row (recording is
    /// the row's, not the kernel's).
    pub(super) fn arc_fillet_kernel<S: LegEndIncoming<T>>(
        mut self,
        spec: S,
        radius: T,
        tol: Tol,
    ) -> Result<PartialPath<T, NoPos, NoAng>, PathError<T>> {
        self.leg_end_arc_open(&spec, radius, tol)?;
        Ok(in_state(
            self.core,
            Tip {
                pos: None,
                ang: None,
            },
        ))
    }

    /// The kernel behind the table's leg-end fused/arrival row
    /// (recording is the row's, not the kernel's).
    pub(super) fn arc_fillet_arc_kernel<Si: LegEndIncoming<T>, S2: ArrivalSpec<T>>(
        mut self,
        spec: Si,
        radius: T,
        spec2: S2,
        tol: Tol,
    ) -> S2::Out {
        if let Err(e) = self.leg_end_arc_open(&spec, radius, tol) {
            return S2::fail(e);
        }
        S2::apply(self.core, spec2, tol)
    }

    /// The directed-point fused opening: an anchored mode is
    /// junction-checked at the tip and opens exactly as from a plain
    /// point; `Radius` derives its carrier from the tip's binding bits
    /// and opens its run as a segment of its own, the joint at the tip
    /// constructed exactly as ray extension constructs its origin.
    fn leg_end_arc_open<S: LegEndIncoming<T>>(
        &mut self,
        spec: &S,
        radius: T,
        tol: Tol,
    ) -> Result<(), PathError<T>> {
        let pos = self.tip.pos.as_ref().ok_or(PathError::UnderdeterminedLeg {
            site: "fused arc incoming on a tip without a position",
        })?;
        let at = pos.at;
        let inc = pos.incoming.ok_or(PathError::UnderdeterminedLeg {
            site: "fused arc incoming on a leg end without incoming data",
        })?;
        // No `start_ang` seeding here, deliberately: a WithIncoming tip
        // exists only downstream of a leg, and every leg's chain bound
        // its entry direction before emitting — the Plain entry path
        // (`point_arc_open`) is where seeding lives.
        match spec.incoming(DirectedPoint { at, dir: inc.ang }, tol)? {
            FusedIncoming::Anchored((centre, winding, start, anchor)) => {
                self.core.pend_junction(&inc, start, tol)?;
                open_arc(
                    &mut self.core,
                    PendingArc {
                        anchor,
                        centre,
                        winding,
                        radius,
                        resolver: arc_fillet::resolve::<T>,
                        circle_radius: (anchor - centre).norm(),
                        head_on_circle: head_on_circle(&spec.to_wire(tol)),
                        through: through_point(&spec.to_wire(tol)),
                        ahead: true,
                    },
                    tol,
                )
            }
            FusedIncoming::FromTip(side) => {
                // The run is a segment of its own on a carrier derived
                // from the tip's two bits, so the joint at the tip is
                // a tangency by construction, whatever `r` is.
                self.core.construct_last();
                open_bound_side(&mut self.core, side, radius, tol)
            }
        }
    }
}

// ------------------------------------------------------------------
// The SHARP arc leg from a POINT tip: `arc_to(spec)` over the
// endpoint-full modes (§2c rounds 5–9; PATHS-DESIGN §2 "Legs").
// ------------------------------------------------------------------

/// The sharp arc leg's spec from a POINT tip — the endpoint-full modes
/// (`Bulge{p, b}`, `Via{q, p}`, `Center{c, winding, p}`), each carrying
/// its own target because the endpoint-free modes made `p` non-uniform
/// (§2c round 8). `Out` is the mode's own completion: a directed point
/// for an interior target, the closed loop for [`Start`].
///
/// Admissibility is the state-keyed matrix: the endpoint-FREE pair
/// (`Sweep`/`ArcLen`) and `End` have no impl here — from a bare point
/// there is no heading to leave along, so each is unrepresentable
/// rather than refused. They reach `arc_to` from the Directed tip
/// instead ([`DirectedLeg`]).
/// SEALED, on the same rule as the lattice markers: the admissible
/// (state, mode) pairs ARE the matrix, so a foreign impl would mint a
/// row the doctrine does not have. The impls below are the whole
/// implementor set.
pub trait PointLeg<T: geom_core::Decide, F: Flavor>: super::sealed::Sealed {
    /// The state the leg leaves the chain in.
    type Out;
    #[doc(hidden)]
    fn leg_from(path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out;
}

impl<T, Tgt> super::sealed::Sealed for verbs::Bulge<T, Tgt> {}
impl<T: Real, Tgt> super::sealed::Sealed for Via<T, Tgt> {}
impl<T: Real, Tgt> super::sealed::Sealed for Center<T, Tgt> {}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for verbs::Bulge<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Bulge {
            target: Target::Point(spec.p),
            b: spec.b,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO)?;
        let leg = path.arc_bulge(spec.p, spec.b)?;
        path.arc_to_point(spec.p, leg, tol)
    }
}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for verbs::Bulge<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Bulge {
            target: Target::Start,
            b: spec.b,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_bulge(path.core.start_target(super::order::Closer::Arc)?, spec.b)?;
        path.arc_to_start(leg, SeamArrival::Undeclared, tol)
    }
}

/// The SHARP arc seam with its arrival DECLARED. The bulge fixes the
/// arc's end tangent, so nothing is overdetermined: the spec constructs
/// and the target checks, exactly as on `tangent_arc_to`.
impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for verbs::Bulge<T, super::ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Bulge {
            target: Target::StartArriving,
            b: spec.b,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_bulge(path.core.start_target(super::order::Closer::Arc)?, spec.b)?;
        path.arc_to_start(leg, SeamArrival::Checked, tol)
    }
}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Via<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Via {
            q: spec.q,
            target: Target::Point(spec.p),
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO)?;
        let leg = path.arc_via(spec.q, spec.p, tol)?;
        path.arc_to_point(spec.p, leg, tol)
    }
}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Via<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Via {
            q: spec.q,
            target: Target::Start,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_via(
            spec.q,
            path.core.start_target(super::order::Closer::Arc)?,
            tol,
        )?;
        path.arc_to_start(leg, SeamArrival::Undeclared, tol)
    }
}

/// The `Via` arc seam with its arrival DECLARED: the through-point
/// fixes the end tangent, and the target checks it.
impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Via<T, super::ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Via {
            q: spec.q,
            target: Target::StartArriving,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_via(
            spec.q,
            path.core.start_target(super::order::Closer::Arc)?,
            tol,
        )?;
        path.arc_to_start(leg, SeamArrival::Checked, tol)
    }
}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Center<T, Point2<T>> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Center {
            c: spec.c,
            winding: spec.winding,
            target: Target::Point(spec.p),
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO)?;
        let leg = path.arc_center(spec.c, spec.p, spec.winding, tol)?;
        path.arc_to_point(spec.p, leg, tol)
    }
}

impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Center<T, Start> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Center {
            c: spec.c,
            winding: spec.winding,
            target: Target::Start,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_center(
            spec.c,
            path.core.start_target(super::order::Closer::Arc)?,
            spec.winding,
            tol,
        )?;
        path.arc_to_start(leg, SeamArrival::Undeclared, tol)
    }
}

/// The `Center` arc seam with its arrival DECLARED: the centre fixes
/// the end tangent, and the target checks it.
impl<T: geom_core::Decide, F: Flavor> PointLeg<T, F> for Center<T, super::ArrivesTangent> {
    type Out = Result<ClosedLoop<T>, PathError<T>>;
    fn leg_from(mut path: PartialPath<T, HasPos<F>, NoAng>, spec: Self, tol: Tol) -> Self::Out {
        path.core.record(Step::ArcTo(ArcData::Center {
            c: spec.c,
            winding: spec.winding,
            target: Target::StartArriving,
        }));
        path.arc_leg_from_the_tip(super::order::site::ARC_TO_START)?;
        let leg = path.arc_center(
            spec.c,
            path.core.start_target(super::order::Closer::Arc)?,
            spec.winding,
            tol,
        )?;
        path.arc_to_start(leg, SeamArrival::Checked, tol)
    }
}

// ------------------------------------------------------------------
// The arc leg from a DIRECTED tip: `arc_to(spec)` over the modes that
// leave along the bound heading (PATHS-DESIGN §2 "Legs").
// ------------------------------------------------------------------

/// **An arc leg's spec from a DIRECTED tip**: `Sweep` and `ArcLen`,
/// whose endpoint is derived, and [`End`], whose shape is. `Out` is
/// where the spec leaves the chain: a directed point, or the closed loop
/// for an `End` at [`Start`]. Sealed, as [`PointLeg`] is.
pub trait DirectedLeg<T: ArcCarrierScalar, F: Flavor>: super::sealed::Sealed {
    /// The state the leg leaves the chain in.
    type Out;
    #[doc(hidden)]
    fn to_wire(&self) -> ArcData<T>;
    /// Draws the leg. Its caller has recorded the step.
    #[doc(hidden)]
    fn leg_from(path: PartialPath<T, HasPos<F>, HasAng>, spec: Self, tol: Tol) -> Self::Out;
}

impl<T> super::sealed::Sealed for Sweep<T> {}
impl<T> super::sealed::Sealed for ArcLen<T> {}
impl<Tgt> super::sealed::Sealed for End<Tgt> {}

impl<T: ArcCarrierScalar, F: Flavor> DirectedLeg<T, F> for Sweep<T> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn to_wire(&self) -> ArcData<T> {
        TangentIncoming::to_wire(self)
    }
    fn leg_from(path: PartialPath<T, HasPos<F>, HasAng>, spec: Self, tol: Tol) -> Self::Out {
        path.arc_to_kernel(spec, tol)
    }
}

impl<T: ArcCarrierScalar, F: Flavor> DirectedLeg<T, F> for ArcLen<T> {
    type Out = Result<PartialPath<T, HasPos<WithIncoming>, NoAng>, PathError<T>>;
    fn to_wire(&self) -> ArcData<T> {
        TangentIncoming::to_wire(self)
    }
    fn leg_from(path: PartialPath<T, HasPos<F>, HasAng>, spec: Self, tol: Tol) -> Self::Out {
        path.arc_to_kernel(spec, tol)
    }
}

impl<T: ArcCarrierScalar, F: Flavor, Tgt: TangentArcTarget<T, F>> DirectedLeg<T, F> for End<Tgt> {
    type Out = Tgt::Out;
    fn to_wire(&self) -> ArcData<T> {
        ArcData::End {
            target: self.p.to_wire(),
        }
    }
    fn leg_from(path: PartialPath<T, HasPos<F>, HasAng>, spec: Self, tol: Tol) -> Self::Out {
        Tgt::tangent_arc_from(path, spec.p, tol)
    }
}
