//! `replace_face_offset` — the face-replacement primitive: one face's
//! surface becomes its certified offset, and the face's own boundary is
//! re-described against the moved chart.
//!
//! The **offset** of a surface `S` at signed distance `d` is the normal
//! pushforward `S_d(u, v) = S(u, v) + d·n(u, v)`
//! (`geom_brep::offset_surface`'s definition). At THIS door `d` is
//! along the chart normal AT THE FACES BEING MOVED, which is the stored
//! normal for every kind but a cone below its apex, where the face's
//! own normal is the stored field negated. The door turns `d` onto the
//! mint's convention at its entrance, by the chart's nappe
//! ([`crate::offset_nappe::group_nappe`]), and everything downstream —
//! the mint, the parameter shift, the transport and the apex-window
//! gate — reads that one turned number. The face's `sense` bit takes no
//! part: the offset is a statement about the SURFACE, not about which
//! side of it carries material.
//!
//! **So the door takes construction state, not a finished body.** Its
//! argument is stated against a chart alone, and a door of that kind
//! takes a [`Body`], tier 2 in and tier 2 out; a door whose argument
//! means something about material takes an [`crate::AtRestBody`]
//! (`crates/topo/README.md`, "Shell and offset surgery"). Its result
//! becomes finished only through [`crate::AtRestBody::validate`]: on an
//! inside-out body the chart moves as it would on any other, and the
//! result refuses there as the operand would, `NegativeVolume`.
//!
//! # What moves and what does not
//!
//! **The neighbours' surfaces are untouched.** Only the named face's
//! surface is replaced; every other face keeps the chart it had.
//!
//! **This door is one chart of the general simultaneous door**
//! ([`crate::offset_surfaces_together`]), and its body is that door's:
//! every chart named is minted first, an edge is planned against the
//! moved surfaces on both of its sides, and a corner is solved against
//! every surface meeting it as moved. What follows is stated for one
//! moved chart; where a second moved chart is the edge's other side,
//! the edge is transported where both sides' offset actions agree on it
//! (a G1 pair holding the move, two coplanar charts moved alike) and is
//! otherwise the section of the two MOVED surfaces through C5.
//!
//! **What the move does to an edge depends on the neighbour.** An edge
//! between the moved surface and a held one is their SECTION
//! ([`crate::offset_derive`]): the C5 arm's closed form, or for a plane
//! against a spline wall the wall's exact row or the march's certified
//! branch, nearest the old edge and running with it. Rigid transport
//! (the carrier lanes below) is the section only where the held surface
//! is carried onto itself by the move — a plane cap moved along its
//! normal beside a wall that contains it — and the door transports
//! there and nowhere else between distinct surfaces. An edge derived as
//! a section is stated as the two surfaces' `Intersection`, its sketch
//! record dropped: it is not a curve the sketch drew. A moved spline
//! chart's iso image is extracted instead, as a row of its fit, where
//! both of its sides move with the fit: a seam the chart shares with
//! itself (a wrap among them), or a neighbour that holds the move along
//! the row (below).
//!
//! **A moved corner is solved, not transported.** Where every held
//! surface around a corner holds the move, the transports put it where
//! it is. Anywhere else it is a root: of the moved surface along each
//! untouched edge meeting the corner, of each held surface along each
//! moved edge — the corner slides along a slanted seam rather than
//! along the moved surface's normal — and every candidate must agree
//! with every other ([`ReplaceFaceError::VertexDisagreement`]). A
//! surface grazing the edge, or meeting it nowhere near the corner,
//! refuses by the root's own verdict
//! ([`ReplaceFaceError::CornerSection`]). Along a spline carrier, an
//! end within ε of the surface is the root
//! ([`ReplaceFaceError::ReanchorPastCarrierEnd`] past ε). An edge on a
//! closed spline is stated on the whole loop, before the move and after
//! it, so its corner goes on along the loop past the edge's old end, and
//! has no end to run off.
//!
//! **A corner every wall of which is a plane has one place** and no
//! candidates (`planar_corner`): it is moved from where it stands by what
//! its walls are asked to move, along the held edge that ends there or by
//! the planes' one solve. An edge between two planes then runs on the
//! section of the two where that passes both its corners to ε, and from corner
//! to corner where it does not (`between_its_corners`). Between near-parallel
//! walls each root along an edge is off by a rounding, or by a wall's
//! stand-off, over their sine, so the roots part where the corner is one point.
//! Where the planes give no one point (four that no longer concur), the roots
//! are read, and refuse.
//!
//! **Along a held spline edge the corner travels.** It goes the way the
//! height over the old plane changes toward the moved one, to the first
//! root met that way (`offset_derive::Travel`), so a place where another
//! branch of the same section meets the moved plane is never taken for
//! it. Where two planes move at a corner no edge there is held, and it
//! travels the same way along the curve that their common line sweeps on
//! the held surface (`offset_derive::common_line_shift`). Along a derived
//! spline section the root is the one nearest the corner so found. Any
//! other corner is sought from the section's end
//! at it, the section running with the old edge. A surface the section's
//! lane does not root contributes no root. A spline or fitted
//! surface is never the one rooted, so a moved fitted face's corner
//! stands on the other surfaces' roots along its sections; a moved
//! surface that no root at its corner lies on refuses the corner by
//! name ([`ReplaceFaceError::CornerSection`]).
//!
//! What must then be re-derived is everything the replaced chart
//! carries:
//!
//! - the face's boundary edges' carriers and descriptions,
//! - the points of the vertices those edges end at,
//! - the parameter range of every edge that ends at one of those
//!   vertices without lying on the face's boundary — its carrier is
//!   unchanged, because the surfaces holding it did not move; only
//!   where the edge stops did.
//!
//! That parameter is the root the corner was solved by, or, at a
//! transported corner, read per carrier kind: an analytic carrier's
//! closed-form inverse anchored at the endpoint's old parameter
//! (`Curve3::param_near` — line, circle, ellipse, spiric), and a spline
//! carrier's one foot from the same anchor (`geom::one_foot`)
//! (`geom_brep::SplineFoot::carrier_foot`, read off
//! [`crate::AtRestPolicy::spline_foot`]). What refuses is
//! [`ReplaceFaceError::VertexDisagreement`] (the point the read names
//! is not the corner), [`ReplaceFaceError::ReanchorPastCarrierEnd`] (the
//! corner lies past the carrier's end),
//! [`ReplaceFaceError::ReanchorInconclusive`] (the foot proved no enclosure, or was not admitted)
//! and [`ReplaceFaceError::NurbsLaneUnsupported`] (the scalar holds no
//! spline foot, no section lane for a spline edge's section or root, or
//! no march for a section of two curved walls that has no closed form).
//!
//! # The carrier lanes
//!
//! An edge on the boundary lies ON the replaced surface, so the offset
//! ACTS on its carrier. That action is closed-form per (surface kind,
//! carrier kind) and this module states it once, in [`transport_curve`]:
//!
//! - **Plane** — a rigid translation by `d·normal`; every carrier kind
//!   transports, and the translation is exact.
//! - **Cylinder** — a rigid translation of a chart LINE (or a spline
//!   lying along one) by `d·radial`, and a radius update for a coaxial
//!   circle.
//! - **Cone** — `geom_brep::ConeOffset`'s action, read rather than
//!   re-derived: a generator translates by the action's own pointwise
//!   displacement, and a parallel re-mints at the shifted `v` about the
//!   action's own SLID apex. The mint and this door therefore cannot
//!   drift; they are one derivation with three faces.
//! - **Sphere** — the homothety of ratio `(R + d)/R` about the centre.
//! - **Torus** — a tube-radius update, either on a meridian (tube)
//!   circle or on a parallel.
//! - **NURBS** (the `Approx` mint's operand) — a translation by `d·n₀`,
//!   `n₀` the chart normal at the domain midpoint. This lane is exact
//!   only where the chart normal is constant; elsewhere it costs
//!   `d·|n − n₀|`, which is the quantity the run's band classifies at
//!   `set_edge_curve`. The door does not pre-empt that classification —
//!   the certified gate is the honest meter, and a face whose budget is
//!   spent refuses there by name.
//!
//! **On the mirror nappe the cone's action is not the per-point chart
//! normal, and that is the mint's contract rather than this door's
//! choice.** The pushforward follows the CONTINUOUS EXTENSION of the
//! opening nappe's normal field, which is what makes the action a pure
//! parameter shift; following the per-point normal would split the
//! double cone. So a `v < 0` face's surface moves `−d` along its own
//! chart normal — which is why this door turns the caller's number
//! before the mint sees it, from the chart's own decided nappe. What it
//! REFUSES is a chart with no nappe to turn onto: a face whose corners
//! reach its apex, or a chart whose faces do not all lie on one side of
//! it ([`ReplaceFaceError::NappeStraddles`]).
//!
//! **The translating lanes accept a spline carrier**, not only a line:
//! a translated control net is exact structure, so a `Curve3::Nurbs`
//! on a plane, a cylinder ruling, a cone generator or a fitted chart
//! transports with everything else.
//!
//! An iso image on a moved spline chart whose sides both move with the
//! fit — a seam the chart shares with itself, or a distinct neighbour
//! that holds the move along the row (`offset_derive::holds_the_move`)
//! — takes a different, exact route: its carrier is the FIT's own
//! boundary row at the image's own fixed parameter
//! (`geom_brep::nurbs_iso`), which lands the carrier in the fit's spline
//! space — the degree AND the refined interior knots — by construction
//! rather than by elevating and refining the old carrier into it. Any
//! other iso image on the fit is its section with the neighbour.
//!
//! # Where it refuses
//!
//! The C5 table is the boundary: an intrinsic description whose pair
//! `(new kind, neighbour kind)` has no route arm cannot be re-stated,
//! and the door refuses naming the pair rather than storing a
//! description nothing can certify. A pair that routes is then asked
//! about its POSE (`geom_brep::route_pose`): the arms are
//! configuration-scoped, and an offset can carry the moved surface out
//! of the configuration its arm serves, so the door refuses that pose
//! by the arm's own grounds rather than admitting it on the kind pair's.
//! A wedge cap through a cone's apex, moved off it, cuts a hyperbola,
//! and the edge takes its exact arc (`offset_derive::section_components`);
//! an edge derived as a line of the pair through the apex, whose own span
//! reads the conic, refuses (`SectionVerdict::OpenConic`). A served pose
//! whose section the door does not derive, has no branch near the edge
//! or is a tangency there refuses by the section's own verdict
//! ([`ReplaceFaceError::EdgeSection`]), and an edge still scaffolded
//! that the move tilts against a distinct neighbour refuses by name
//! ([`ReplaceFaceError::DeclaredEdgeTilted`]).
//! A fitted face routes as its fit: a row of its fit whose sides both
//! move with it is extracted from the new fit, its other edges with a
//! distinct surface are their sections (a plane's derived, any other
//! kind refusing by its pair), and every other edge of it refuses by
//! name ([`ReplaceFaceError::FittedBoundaryUnsupported`] lists them).
//!
//! # The apex window
//!
//! Offsetting a cone shifts its `v` parameterization by `d·cot α`
//! (`geom_brep::offset`'s derivation). A face bounded on the opening
//! nappe by `v ≥ v_min` therefore lands on `v ≥ v_min + d·cot α`, and a
//! window that crosses zero images the MIRROR nappe — geometry the
//! offset mint is right to produce and this door must not silently call
//! a face's offset. The margined predicate `ReplaceFaceRead::ApexWindow` decides
//! `inf(v-window) + d·cot α` before anything is minted — and its mirror
//! `−(sup(v-window) + d·cot α)` on the OTHER nappe, which is not an
//! extra case but the same statement: revolve aims every cone's chart
//! axis at `+a₃`, so a downward-opening cone sweeps `v < 0` and its
//! window's near end is its supremum. WHICH nappe that is comes from
//! [`crate::offset_nappe::face_nappe`], the one home the door itself
//! reads to turn `d`; the window says only whether that nappe's near
//! end has cleared the apex, and one that has not — because it
//! straddles, touches, or carries a face of the other nappe — refuses
//! on the same variant.
//!
//! **That shift is where a TRANSPORTED rim lands, and a derived one need
//! not.** A rim that is a section with a held surface stays on that
//! surface while the apex slides, so once the boundary is derived the
//! window is read again, off the moved cone and the carriers the face
//! now has, and its near end must still clear the moved apex — the same
//! predicate and the same refusal, stated on the base chart.
//!
//! **A boundary can clear the apex and wind round it.** Then the apex is
//! inside the face with no corner there, which no window shows. A moved
//! plane does it as well as a moved cone. So every offset door asks, on the
//! body it made, whether a cone face it touched holds its apex inside it
//! (`tips_outside`), and refuses [`ReplaceFaceError::ApexInsideFace`].
//!
//! # Discipline
//!
//! Every decision — the mint, the refusals, the whole boundary plan —
//! runs read-only against the incoming body. Mutation then runs on a
//! clone in the attach layer's order (surface, then edge descriptions),
//! the clone is validated once at
//! tier 2 — closed, every edge certified on its charts — and only a
//! clone that passes is adopted. The body is untouched on every `Err`.
//! Tier 2 does not read orientation, nor where a face's loops stand to each
//! other: a move that carries a face through its neighbours, inverting the
//! body, is adopted, and so is one that carries a wall whole past a hole of
//! the faces beside it. The at-rest validator refuses either on the rings
//! the move left outside the face
//! ([`crate::ValidationError::RingOutsideOuter`];
//! `crates/sweep/tests/a_move_through_a_neighbour_inverts_the_body.rs`).

use std::collections::BTreeMap;
use std::sync::Arc;

use geom::SurfaceKind;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, Nappe, SurfacePair};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    Kept, Pick, ask_found, decide, decide_bound_reaching, decide_reported, steer_at,
};
use geom_core::ladder::{
    Answering, Climb, Kept as KeptReading, Refusal, Rung, climb, climb_any_found, decided,
};
use geom_core::scalar_map::resting_on;
use geom_core::solved::Reach;
use geom_core::{
    Band, BandError, COINCIDENCE_RECOURSE, Decide, Indeterminate, KERNEL_DEFECT_ENDING,
    KERNEL_OR_FILE_DEFECT_ENDING, MOVE_RECOURSE, Margin, MarginDiag, NOT_YET_ENDING, Point3, Real,
    Sign, Tol, Vec3, WorkAllowance, WorkNeed,
};

use crate::attach::{Rechart, Redescription};
use crate::body::Body;
use crate::chart_groups::ChartGroups;
use crate::entity::{EdgeKey, EntityId, FaceKey, GeomRef, SolidKey, VertexKey};
use crate::euler::EulerOpError;
use crate::geometry::{SurfaceKey, SurfaceMiss, SurfaceSlot};
use crate::live::{dangling_link, linked, proven};
use crate::moved_cells::MovedCells;
use crate::offset_derive::{SectionMarches, Sought, Travel, WallSlot};
use crate::validate::ValidationError;

geom_core::decisions! {
    /// What a face replaced by its offset reads of itself and its
    /// neighbours.
    pub enum ReplaceFaceRead {
        /// A moved circle keeps a radius.
        MovedRadius,
        /// A torus edge's axis is along or across the torus's.
        TorusCarrierAxis,
        /// Which nappe an apex moves along.
        ApexNappe,
        /// An apex stays off a face's window.
        ApexWindow,
        /// Two solutions of one corner agree.
        VertexAgreement,
        /// Some gap of several is past ε, asked of them together.
        GapPast,
        /// The corners that two solids have at one point land as one.
        CornersTouch,
        /// An edge has an image under both its sides' moves, and they are
        /// alike.
        CarriedAlike,
        /// Two moved faces meet at an angle.
        MovedEdgeDihedral,
        /// A pair's whole section is much wider than the edge that asks.
        WholeSectionWidth,
        /// A moved edge stays inside its reading.
        MovedEdgeInRegion,
        /// A moved edge's corner is inside its reading.
        MovedCornerInRegion,
        /// A moved edge's ends keep their order along its section.
        MovedEdgeRun,
        /// An arc of a moved loop faces more nearly as an old edge's middle
        /// did than the rest of the loop does.
        MovedArcSide,
        /// A face's corners go round an area, before the move.
        FaceWidth,
        /// The moved corners go round it the same way.
        MovedFaceWidth,
        /// A side of a face runs the way it ran before the move.
        MovedSideRun,
        /// Two surfaces cross at a corner on them alone.
        CornerNode,
        /// Which way an edge runs along the fit's row.
        IsoRowRunsAgainst,
    }
}

/// **Why a moved edge's place is not read soundly**
/// ([`ReplaceFaceError::MovedEdgeOffRegion`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovedEdgeCause {
    /// `ReplaceFaceRead::MovedEdgeDihedral` decided the two surfaces tangent at
    /// the old edge: the section slides without bound
    /// (`replace_face::moved_region`).
    TangentDihedral,
    /// `ReplaceFaceRead::MovedEdgeInRegion` decided the edge the section became
    /// outside the ball its poses were read across
    /// (`replace_face::inside_its_reading`).
    OffItsReading,
    /// The edge's walls meet in a loop that was read only in part, and one of
    /// the edge's corners is not on that part, or the edge is on two pieces of
    /// it.
    CutOpen,
}

/// **What two corners passing each other says of the body**
/// ([`ReplaceFaceError::MovedCornersPass`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PassCause<T> {
    /// A face beside the edge is left no width: the walls on either side
    /// of it meet across it.
    UsedUp(UsedUp<T>),
    /// No face reads so, and one of the corners is on a round wall's seam,
    /// which stays at its own angle as the walls move.
    Seam,
    /// Neither reads so.
    Unnamed,
}

/// **A face that a move leaves no width** ([`PassCause::UsedUp`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UsedUp<T> {
    /// The face.
    pub face: FaceKey,
    /// Its surface's kind.
    pub kind: geom::SurfaceKind,
    /// How wide it was where the corners pass: the straight distance
    /// across it, square to the side it runs along from there.
    pub width: T,
    /// Whether the edge that ran out ends on a round wall's seam: the seam
    /// may be what made the face so narrow there.
    pub at_a_seam: bool,
}

impl<T> UsedUp<T> {
    /// What helps beside a smaller move: nothing, or a turn of the wall whose
    /// seam ends there.
    pub(crate) fn or_turn(&self) -> &'static str {
        if self.at_a_seam {
            ", or, where a round wall's seam is what makes the face so narrow, turn that wall so \
             that the seam stands clear"
        } else {
            ""
        }
    }
}

impl<T: Real> core::fmt::Display for UsedUp<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the {} face, {} across,",
            self.kind.adjective(),
            geom_core::prose::computed(&self.width, geom_core::Dimension::Length)
        )
    }
}

/// Typed refusal of the face-replacement door. Scalar payloads echo the
/// classified quantity's ingredients — data, not a decision (the offset
/// door's echo convention, one layer up).
#[derive(Clone, Debug)]
pub enum ReplaceFaceError<T: Real> {
    /// The run's tolerance admits no linear band, so no margined
    /// predicate on the face-replacement doors has a verdict to give.
    /// [`replace_faces_offset`] derives its band at the door from the
    /// tolerance witness alone; this is that derivation's refusal. An
    /// admitted run reaches it at an ε within a factor K of `f64::MAX`.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    Band {
        /// The band constructor's typed refusal.
        error: BandError,
    },
    /// `face`, a key the caller handed over, does not resolve in the
    /// body. A key the body's own records hold that does not resolve is
    /// a torn body, and the door panics naming the record (D2 row 4).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    StaleFace {
        /// The unresolvable face.
        face: FaceKey,
    },
    /// **The face is a support that a blend was made against.** The
    /// blend's band is described by the surface this face wears (C7), and
    /// it does not follow the face: its ball would roll on a plane that is
    /// gone. Moving the blend with its support changes the blend, which
    /// no operation does yet. A face moved with every band it supports
    /// does not refuse here.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    BlendSupport {
        /// The face the door was to move.
        face: FaceKey,
        /// The blend's face, which stays.
        band: FaceKey,
    },
    /// The analytic offset mint refused: the radius floor, the torus
    /// ring convention, non-closure, or an escalation.
    ///
    /// Standing ([`Self::refusal`]): a radius past the range
    /// (`OffsetError::RadiusBeyondRange`, unbounded or no number) is a
    /// limit (DESIGN `[sizes]` Q6); otherwise a payload that mixes
    /// classes: aborts until it is split.
    Offset {
        /// The face whose surface refused.
        face: FaceKey,
        /// The geometry door's typed refusal, verbatim.
        error: geom_brep::OffsetError<T>,
    },
    /// The approximating-surface fit refused: the regularity or
    /// collapse meter, a rational operand, the refinement budget, or a
    /// certificate limb.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    Fit {
        /// The face whose fit refused.
        face: FaceKey,
        /// The fit door's typed refusal, verbatim.
        error: geom_brep::OffsetFitError,
    },
    /// The face carries a NURBS surface and the mint was handed no
    /// fit door, so the offset cannot be minted at all. Not a pass —
    /// the same posture tier 3 takes on an unre-derivable certificate.
    ///
    /// Where `Some` comes from, and what its absence means:
    /// [`crate::AtRestPolicy::offset_fit_lane`].
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    ApproxLaneUnsupported {
        /// The face whose kind needs the (`f64`-only) fit door.
        face: FaceKey,
        /// The scalar the mint ran at ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// **The operand's surface key is SHARED within its solid.** Another
    /// face of the same solid carries the same surface, so replacing the
    /// named faces would re-point their boundary's descriptions at the
    /// fresh key while the sharer keeps the old chart — a seam between
    /// them would name one face's surface and lie on the other's.
    /// Replacing a solid's wearers of a chart is a whole-group
    /// operation: name every one.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    SharedSurfaceKey {
        /// The face the door was called on.
        face: FaceKey,
        /// A face of the same solid carrying the same surface key.
        other: FaceKey,
    },
    /// No face was named.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    EmptyGroup,
    /// The named faces do not all carry ONE chart, so there is no
    /// single surface to offset.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    GroupChartsDiffer {
        /// The first named face.
        face: FaceKey,
        /// The first face carrying a different surface.
        other: FaceKey,
    },
    /// The face's surface is still pending, which has no locus to
    /// offset.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    PendingSurface {
        /// The pending face.
        face: FaceKey,
    },
    /// **The apex-window predicate.** The face's `v`-window, shifted by
    /// the cone offset's `d·cot α`, reaches or crosses the apex: the
    /// minted cone's nappe attribution flips inside the window, so the
    /// mint is not this face's offset.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    ApexWindow {
        /// The face whose window crosses.
        face: FaceKey,
        /// The window's infimum, in meters of slant from the base's apex.
        v_min: T,
        /// The window's supremum.
        v_max: T,
        /// How far the offset moves the window along its slant, `d·cot α`
        /// ([`geom_brep::ConeOffset::slide`]).
        slide: T,
    },
    /// **The nappe predicate** (`OffsetNappeRead::Nappe`, at
    /// [`crate::offset_nappe`]). Either this cone face's own corners do
    /// not all stand strictly on one side of its apex, or the faces of
    /// one chart do not agree on a nappe — in both readings there is no
    /// single side for the offset's sign to be turned onto. Refused
    /// rather than guessed, at both offset doors.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    NappeStraddles {
        /// The face with no nappe, or the first group member that
        /// disagreed.
        face: FaceKey,
        /// That face's least corner station, echoed as data.
        station_min: T,
        /// Its greatest.
        station_max: T,
        /// Which of the two readings it is.
        what: &'static str,
    },
    /// The face carries a cone but has no boundary carrier to read a
    /// `v`-window off. Refusing is the only honest answer: inventing a
    /// window would decide the apex predicate on made-up data.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    ApexWindowUnknown {
        /// The cone-faced face with no derivable window.
        face: FaceKey,
    },
    /// **The move puts a cone's tip inside the cone's own face**
    /// ([`tips_outside`]): the face runs on around its apex, where no corner
    /// of the moved boundary stands. A cone face holds its apex only as a
    /// vertex (`docs/DESIGN.md` `[topology.tiers]`), and the offset adds
    /// none.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    ApexInsideFace {
        /// The cone face.
        face: FaceKey,
    },
    /// **The C5 boundary.** An intrinsic description's pair — the moved
    /// surface's kind against the neighbour's — has no route arm, so
    /// the edge cannot be re-stated as an intersection of the two.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    NeighborPairUnroutable {
        /// The edge that cannot be re-described.
        edge: EdgeKey,
        /// The replaced face's new surface kind. A fitted face names
        /// [`SurfaceKind::Approx`] here and routed as its fit's kind,
        /// [`SurfaceKind::Nurbs`], which the message says.
        kind: SurfaceKind,
        /// The untouched neighbour's kind, read as `kind` is.
        other_kind: SurfaceKind,
    },
    /// **The moved edge's place is not read soundly** ([`moved_region`],
    /// [`inside_its_reading`]), for the cause given.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedEdgeOffRegion {
        /// The edge.
        edge: EdgeKey,
        /// Which reading refused it.
        cause: MovedEdgeCause,
    },
    /// **A moved edge runs into another edge of a face it bounds**, at a
    /// point no corner joins them ([`moved_edges_apart`]): the face's
    /// boundary crosses or touches itself there, and the region the move
    /// asks for has a corner, or a loop, that the operand's does not.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedEdgesMeet {
        /// The face both edges bound.
        face: FaceKey,
        /// The moved edge.
        edge: EdgeKey,
        /// The edge it runs into.
        other: EdgeKey,
    },
    /// **Two faces of the moved body cross away from what joins them**,
    /// though every edge of both stands apart ([`crate::faces_moved_apart`]): a
    /// wall that moves out past the place where two holes cross has two
    /// rims that stand apart, and the holes cross behind them.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedFacesMeet {
        /// One of them, a face that moved where one did.
        face: FaceKey,
        /// The other.
        other: FaceKey,
    },
    /// **Whether two faces of the moved body cross was not read**, and a rim
    /// of one passed a rim of the other on the wall that moved, or is not shown
    /// not to have ([`crate::faces_moved_apart`]): the two cross behind the
    /// wall there. One of them is a spline, or the clearance engine does not
    /// decide the pair.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedFacesUnread {
        /// One of them, a face that moved where one did.
        face: FaceKey,
        /// The other.
        other: FaceKey,
    },
    /// Whether a moved edge runs into another edge of a face it bounds
    /// was not read to an answer ([`moved_edges_apart`]).
    ///
    /// Standing ([`Self::refusal`]): its cause's
    /// ([`geom_brep::curve_pair::MeetUnread::refusal`]).
    MovedEdgesUnread {
        /// The face both edges bound.
        face: FaceKey,
        /// The moved edge.
        edge: EdgeKey,
        /// The edge it was read against.
        other: EdgeKey,
        /// Why the reading did not finish.
        why: geom_brep::curve_pair::MeetUnread,
    },
    /// **A moved edge runs into itself** ([`moved_edges_apart`]): the wall
    /// that it bounds turned about more tightly than the move leaves room
    /// for, or stood as near itself across a neck, and the edge's own two
    /// stretches there cross or touch on the flat face at its end.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedEdgeMeetsItself {
        /// The wall the edge bounds, across it from the flat face.
        wall: FaceKey,
        /// The flat face whose boundary meets itself.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
    },
    /// Whether a moved edge runs into itself was not decided
    /// ([`moved_edges_apart`]).
    ///
    /// Standing ([`Self::refusal`]): its ending's: the margin that left it
    /// open, or, where the reading did not finish, the smaller offset alone.
    MovedEdgeItselfUnread {
        /// The wall the edge bounds, across it from the flat face.
        wall: FaceKey,
        /// The flat face whose boundary it is part of.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// Why it was not decided.
        why: crate::SelfMeetingUnread,
    },
    /// **A moved edge's two corners pass each other along the curve it
    /// moves onto** ([`corners_in_order`], which every offset door asks):
    /// one reached or passed the other. Either the walls at the edge's two
    /// ends move in past each other, and a face between them is left no
    /// width, or a corner slides along the edge with a wall's own seam.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    MovedCornersPass {
        /// The edge between them.
        edge: EdgeKey,
        /// What it says of the body ([`pass_cause`]).
        cause: PassCause<T>,
    },
    /// **A cut of a round wall, a seam or a ruling that parts two of its
    /// faces, was not laid again on the moved wall**
    /// ([`crate::cuts`]).
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    CutNotLaid {
        /// The face it was to be laid on.
        face: FaceKey,
        /// Why.
        why: crate::cuts::CutTrouble,
    },
    /// **The C5 boundary, asked about the POSE.** The pair has a route
    /// arm, but that arm is configuration-scoped and the moved surface
    /// stands against its untouched neighbour in a pose the arm does
    /// not serve — an offset wedge cap no longer through a cone's apex
    /// or a torus's axis, say — so the edge cannot be re-stated as an
    /// intersection of the two either.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    NeighborPoseUnroutable {
        /// The edge that cannot be re-described.
        edge: EdgeKey,
        /// The replaced face's new surface kind.
        kind: SurfaceKind,
        /// The untouched neighbour's kind.
        other_kind: SurfaceKind,
        /// Why the pose is not served: the arm's own refusal text
        /// where it gave one (a general-rung routing, an operand guard
        /// that fired before the pose was classified), and
        /// `route_pose`'s statement where the arm's refusal carries no
        /// text (unequal cylinder radii).
        why: &'static str,
    },
    /// **An edge with no region to read its pose over.** The C5 gate and
    /// the section arms lever the moved pair's pose over the edge's
    /// cover ([`crate::cover::edge_cover`], or the moved carrier's over
    /// its span, [`crate::cover::arc_cover`]), and the edge has none: on
    /// these paths a control net carrying poison, a datum or an end
    /// vertex that is not a finite number.
    ///
    /// Standing ([`Self::refusal`]): its cause's
    /// ([`crate::cover::EdgeUncovered::refusal`]), a stored-data fault
    /// (row 4) on these paths: aborts.
    EdgeUncovered {
        /// The edge whose region was read.
        edge: EdgeKey,
        /// Why it has no cover.
        source: crate::cover::EdgeUncovered,
    },
    /// **The fitted face's boundary this door does not carry.** A moved
    /// fitted face keeps a row of its fit whose sides both move with it,
    /// and an edge with a distinct surface as their section. It
    /// refuses, named per edge with what the edge presented:
    /// - a curve on its fit that does not run along its fitted rows:
    ///   one that is no line of its chart, or a line along a seam the
    ///   face shares with itself that holds neither parameter fixed;
    /// - a curve still under construction (a scaffold edge);
    /// - a seam the face shares with itself that is not described on
    ///   its own chart.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    FittedBoundaryUnsupported {
        /// The edge the fitted chart cannot carry.
        edge: EdgeKey,
        /// What the edge presented, in the door's own words.
        what: &'static str,
    },
    /// The pair routes, but this door does not mint a carrier for the
    /// (surface kind, carrier kind) combination the edge presents. A
    /// scope statement, not a geometric verdict: the combination is
    /// named so the unit that needs it knows what to build.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    CarrierLaneUnsupported {
        /// The edge whose carrier this door cannot transport.
        edge: EdgeKey,
        /// What the door could not do, in its own words.
        what: &'static str,
    },
    /// **A circle beside the face collapses under the move**: the
    /// edge's moved radius (`ReplaceFaceRead::MovedRadius`, the sum its image
    /// would store) is decided not positive at this distance, so the
    /// moved edge has no circle to be. The lane exists; the distance
    /// takes the edge past where it shrinks to a point.
    ///
    /// Standing ([`Self::refusal`]): a limit, row 1(b), ending on its
    /// own lever, the distance.
    MovedCircleCollapses {
        /// The edge whose circle collapses.
        edge: EdgeKey,
        /// The distance the face was moved by, in meters.
        distance: T,
    },
    /// **A circle beside the face grows past the representation under
    /// the move**: the edge's moved radius is decided positive and is no
    /// size ([`geom_core::Size`]'s mint), the sum past what the
    /// representation carries.
    ///
    /// Standing ([`Self::refusal`]): a limit, row 1(b), ending on its
    /// own lever, the distance.
    MovedCircleBeyondRange {
        /// The edge whose circle is past the range.
        edge: EdgeKey,
        /// The distance the face was moved by, in meters.
        distance: T,
        /// The mint's refusal.
        refusal: geom_core::SizeRefusal,
    },
    /// The fitted chart's boundary-row extraction refused: an interior
    /// iso parameter, an escalated coincidence, or a row the spline
    /// layer would not build.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    IsoRow {
        /// The edge whose row could not be extracted.
        edge: EdgeKey,
        /// The extraction door's typed refusal, verbatim.
        error: geom_brep::IsoRowError<T>,
    },
    /// Two boundary edges meeting at one vertex transport it to
    /// definitely different points: the re-derivation is not coherent,
    /// so no point is written.
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    VertexDisagreement {
        /// The vertex the edges disagree about.
        vertex: VertexKey,
        /// The measured gap between the two transported points, in
        /// meters.
        gap: T,
    },
    /// **A moved corner lies past what the representation carries**:
    /// its solved points are finite, and the distance between two of them
    /// is not (`ReplaceFaceRead::VertexAgreement` reads a gap past the range), so
    /// whether they are one point is no question the band can answer. A
    /// gap of no number from a point of no number still escalates.
    ///
    /// Standing ([`Self::refusal`]): a limit (DESIGN `[sizes]` Q6: an
    /// over-range offset), beside `MovedCircleBeyondRange`.
    VertexBeyondRange {
        /// The vertex whose solved points are past the range apart.
        vertex: VertexKey,
    },
    /// **An edge between the moved surface and a held one has no
    /// section this door can state**: the C5 arm or the spline-wall
    /// march refused, the section has no branch near the edge, or it
    /// is a tangency there. The edge is that section wherever the held
    /// surface is not carried onto itself by the move, so nothing else
    /// stands in for it.
    ///
    /// Or, at the axial door, both surfaces moved, and how far their one
    /// section starts from a cone's apex is in band
    /// (`SectionError::ApexStandOff`). That is a reading of the pair, over
    /// all of the edges between them.
    ///
    /// Standing ([`Self::refusal`]): a closed-form section's size refusal
    /// (`SectionError::Size`) takes its own standing, a limit past the
    /// range (DESIGN `[sizes]` Q6) and an abort at zero or below; an apex
    /// in band is kept by its margin;
    /// otherwise a payload that mixes classes: aborts until it is split.
    EdgeSection {
        /// The edge whose section was refused. Where one section is read
        /// for a pair, an edge that stands for the pair: read alone it may
        /// be decided.
        edge: EdgeKey,
        /// The replaced face's new surface kind.
        kind: SurfaceKind,
        /// The held neighbour's kind.
        other_kind: SurfaceKind,
        /// The section's own verdict.
        verdict: crate::offset_derive::SectionVerdict,
    },
    /// **A moved corner is not a root of the moved surface along an
    /// edge meeting it** (or of a held surface along a moved edge): the
    /// surface grazes the edge's carrier, does not meet it near the
    /// corner, or meets it where this door solves no root.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    CornerSection {
        /// The corner.
        vertex: VertexKey,
        /// The edge the root was sought along.
        edge: EdgeKey,
        /// The root's own verdict.
        verdict: crate::offset_derive::CornerVerdict<T>,
    },
    /// **A scaffolded edge between two distinct surfaces that the move
    /// tilts.** The edge is still under construction — its sketch
    /// record IS its description — and the held neighbour is not carried
    /// onto itself by the move, so the moved edge is a section the
    /// record does not describe and there is no other description to
    /// state it by. Unreachable at rest, where tier 3's transience
    /// fence refuses a scaffold.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    DeclaredEdgeTilted {
        /// The scaffolded edge.
        edge: EdgeKey,
    },
    /// **A moved edge the pair it lies on under-determined reads its
    /// two moved faces at a corner at one station and smoothly at its
    /// neighbour**, re-asked the must-carry rule after the move: the
    /// two bracket an in-band point the schedule did not sample, so the
    /// edge is certifiable as neither (D2's mixed edge).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    MixedEdge {
        /// The moved edge.
        edge: EdgeKey,
        /// The readings that disagree.
        stations: geom_brep::MixedStations,
    },
    /// **A moved vertex ran past the end of a spline carrier.** Newton's
    /// foot on an untouched edge from the endpoint's old parameter is
    /// stopped by the domain clamp at the carrier's end, `gap` from the
    /// moved point; or a corner's root along a spline carrier — an
    /// untouched edge's, or a derived plane × fit section's, whose
    /// domain ends at the fit's window — lies past the carrier's near
    /// end, `gap` from the surface. This door re-anchors an
    /// endpoint on the carrier the edge has and does not extend one, so
    /// an outward offset meets this wherever the carrier ends at the
    /// moved face — a lofted wall's seam, whose carrier ends where its
    /// patch does, a carrier minted only as long as its edge, and a
    /// section of a fit no wider than its face.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    ReanchorPastCarrierEnd {
        /// The edge whose carrier ends short of the moved vertex.
        edge: EdgeKey,
        /// The distance from the moved point to the carrier's end, in
        /// meters.
        gap: T,
    },
    /// **The offset collapses an edge.** An edge beside the moved face
    /// ends at a moved vertex, and the re-anchored end reaches or passes
    /// the edge's other end — an inward move as deep as the wall beside it
    /// is tall, say. The attach door's span check
    /// decides it on a line or a spline
    /// ([`geom_brep::CertifyError::StatedInterval`], or
    /// [`geom_brep::CertifyError::IntervalNotForward`] on a span in band),
    /// and a spline carrier's clamp at its far end decides a move past it;
    /// either way it is the move's length, not a span the kernel minted
    /// wrong. On a closed spline each end is followed round the loop from
    /// where it stood, so ends in the wrong order say the same, and are
    /// refused here before the attach door. Another periodic carrier's
    /// non-forward span may be a turn chosen wrongly, so it stays the
    /// attach door's [`ReplaceFaceError::Op`], which that door refuses
    /// typed.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    ReanchorCollapse {
        /// The edge the move collapses or reverses.
        edge: EdgeKey,
        /// The offset distance, as given.
        offset: T,
    },
    /// **A sketch line beside the face is restated between two ends
    /// that are not decided apart** ([`geom_brep::ChordRefusal::NotApart`]):
    /// the move carries one end of an edge drawn from a sketch line onto
    /// its other end, or leaves their distance undecided at the
    /// scalar's width, so the line re-authored in its sketch plane has
    /// no direction ([`geom_brep::SketchLine::through`]).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    DeclaredLineCollapses {
        /// The edge whose sketch line collapses.
        edge: EdgeKey,
    },
    /// **A sketch line beside the face is restated between two ends
    /// farther apart than a length holds**
    /// ([`geom_brep::ChordRefusal::Unbounded`]): a moved end is not
    /// finite, or the chord's difference overflows.
    ///
    /// Standing ([`Self::refusal`]): a limit, row 1(b), ending on its
    /// own lever, the distance.
    DeclaredLineBeyondRange {
        /// The edge whose sketch line is past the range.
        edge: EdgeKey,
    },
    /// A spline carrier's foot of the moved endpoint, searched from its
    /// old parameter, proved no enclosure or was not admitted
    /// ([`geom::one_foot`]). No foot is offered in its place.
    ///
    /// Standing ([`Self::refusal`]): row 1(b), a reading that did not settle: kept as unsettled.
    ReanchorInconclusive {
        /// The edge whose carrier the foot was sought on.
        edge: EdgeKey,
        /// The foot's own refusal, verbatim.
        error: geom::one_foot::FootUnsettled,
    },
    /// An edge ending at a moved vertex rides a spline carrier, and the
    /// scalar the door ran at holds no spline foot to read its foot
    /// point with ([`crate::AtRestPolicy::spline_foot`] answers `None`),
    /// a spline edge's section or root needs the section lane, or a moved
    /// edge's section is one only the general rung's march carries
    /// ([`crate::AtRestPolicy::ssi_lane`]), and the scalar does not hold
    /// it. A fact about the scalar, not the body.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    NurbsLaneUnsupported {
        /// The edge whose carrier needs the lane.
        edge: EdgeKey,
        /// The scalar the door ran at ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// **The simultaneous door's scope gate**: a face it was asked to
    /// move is not a plane. Its corner solve is three plane equations,
    /// and a curved face has no such equation;
    /// [`crate::offset_surfaces_together`] roots those corners.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherNonPlanar {
        /// The face that is not a plane.
        face: FaceKey,
        /// What it carries instead.
        kind: SurfaceKind,
    },
    /// **The simultaneous door's other scope gate**: a face of the body
    /// was not in the moving set. Every corner's answer depends on all
    /// the planes meeting it, so a set the door was not told about in
    /// full is a set it cannot solve against.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherPartialSet {
        /// A face of the body that no chart move named.
        face: FaceKey,
    },
    /// **A corner the simultaneous door cannot solve.** Either fewer
    /// than three distinct planes meet there, or every triple of them
    /// is singular, or — the valence-past-3 shape — the planes do not
    /// concur after the offset, so no point satisfies them all. Refused
    /// here, by name, rather than solved on a subset for tier 3 to find
    /// the corner off one of its own planes.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherCorner {
        /// The vertex.
        vertex: VertexKey,
        /// How many distinct planes meet there.
        planes: usize,
        /// Which of the shapes above it is.
        what: &'static str,
    },
    /// **The simultaneous door: two chart moves disagree about one
    /// face**, or one chart's faces do not all wear the same surface.
    ///
    /// Raised by BOTH simultaneous doors, which is why its Display
    /// names the OPERATION rather than one of them: a message that said
    /// `offset_planes_together` under a body of revolution would send a
    /// reader to the wrong file.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherChartMixed {
        /// The face whose surface differs.
        face: FaceKey,
        /// The chart's first face, whose surface it should have worn.
        other: FaceKey,
    },
    /// **The simultaneous door: a face was named by more than one chart
    /// move**, so its offset is two different numbers.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherFaceRepeated {
        /// The face named twice.
        face: FaceKey,
    },
    /// **The simultaneous door: an edge's re-derived geometry
    /// disagrees with a moved surface or carrier by `gap`.** Distinct
    /// from [`ReplaceFaceError::VertexDisagreement`], which is the
    /// per-face door's finding about one corner's candidates. This one
    /// is the axial door's verification net over every edge it
    /// re-derives, and TWO meters raise it — one about an endpoint, one
    /// about the carrier itself. (The planar door runs an edge through
    /// its two corners, so it has none to disagree.)
    ///
    /// - `OffsetAxialRead::EdgeAgreement` (`param_on`):
    ///   a moved endpoint, solved independently, read onto the minted
    ///   carrier; `gap` is the endpoint's distance off it. Two solves
    ///   agreeing is the claim; this is it failing.
    /// - `OffsetAxialRead::EdgeOnSurface` (the axial door): the minted
    ///   carrier's own MIDPOINT metered against each of the two moved
    ///   surfaces the edge separates; `gap` is the midpoint's residual
    ///   to the surface that refused. No endpoint pair is compared at
    ///   this meter at all — the carrier itself stands off a surface
    ///   it claims to lie in. (The sphere lune's pre-RIMCAP refusal
    ///   was this meter, on the axis edge between its two moved caps —
    ///   the site an earlier draft of this doc misdescribed as an
    ///   endpoint disagreement.)
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    TogetherEdgeDisagreement {
        /// The edge whose re-derived geometry failed verification.
        edge: EdgeKey,
        /// The disagreement the raising meter measured, in meters.
        gap: T,
    },
    /// **The axial door's kind gate**: a face wears a surface that is
    /// not a plane, cylinder, cone, sphere or TORUS. The axial reduction
    /// reads each surface as a line or a circle in the meridian
    /// half-plane, and a NURBS or a fitted chart is neither — such
    /// bodies take [`crate::offset_surfaces_together`] instead.
    ///
    /// A coaxial torus IS one of the kinds: its meridian is the circle
    /// centred `(R, h_c)`, the sphere's circle centred `(0, h_c)` with
    /// one more number. An off-axis torus refuses at the axis gate
    /// below, not here.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    TogetherAxialUnsupported {
        /// The face.
        face: FaceKey,
        /// What it carries.
        kind: SurfaceKind,
    },
    /// **The axial door's axis gate**: a face's surface is one of the
    /// door's kinds but is not a surface of revolution about the body's
    /// axis — a cylinder skew to it, a sphere or torus centred off it, a
    /// plane cutting it obliquely. The meridian reduction has no coordinates
    /// for such a corner, so it refuses rather than solving in a frame
    /// the geometry does not live in.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherNotAxial {
        /// The face.
        face: FaceKey,
        /// Which shape it is.
        what: &'static str,
    },
    /// **A curved corner the axial door cannot solve.** Fewer than two
    /// profile constraints and not an axis pole; a pair too tangent to
    /// resolve the corner against its own edge chords; surfaces that do
    /// not concur after the offset; or an azimuth more than one plane
    /// through the axis over-determines. Refused rather than solved on
    /// a subset: a corner placed off one of its own surfaces is a wrong
    /// body no tier catches.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    TogetherAxialCorner {
        /// The vertex.
        vertex: VertexKey,
        /// How many distinct surfaces meet there.
        surfaces: usize,
        /// Which of the shapes above it is.
        what: &'static str,
    },
    /// **An edge the axial door cannot re-derive.** Its carrier kind,
    /// or its chart's offset map, is outside the closed forms this door
    /// carries — a mapped description on a chart whose motion is a
    /// radius change, a circular edge whose plane is not normal to the
    /// axis, a carrier that is neither a line nor a circle.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    TogetherAxialEdge {
        /// The edge.
        edge: EdgeKey,
        /// Which shape it is.
        what: &'static str,
    },
    /// **An offset that changes the body's topology where no corner or
    /// edge reads it.** Two moved planes parallel to the axis that share
    /// no edge meet in a line parallel to it, and the offset carries
    /// that line into another region of a coaxial curved wall — across
    /// one of the radii at which a line parallel to the axis touches the
    /// wall's surface, as the fat klein elbow's caps come to meet inside
    /// its grown tube. The true offset gains an edge along that line and
    /// a second region on each plane, while every corner and edge still
    /// solves locally; refused rather than built with the operand's
    /// topology, which is a strict subset of the offset.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    TogetherAxialMeetingLine {
        /// A face of each of the two planes.
        caps: [FaceKey; 2],
        /// A face of the wall the line crosses.
        wall: FaceKey,
        /// The moved line's distance from the axis less the wall's
        /// boundary radius it crossed (or reads in band against), in
        /// meters, for every wall kind alike: positive where the line
        /// stands farther from the axis than that radius. A cylinder or a
        /// sphere centred on the axis has one boundary radius, its own; a
        /// torus has two, `R − r` and `R + r`, and a line that crossed
        /// both names the one nearer it.
        clearance: T,
    },
    /// **An edge the axial door carries along an open conic that does not
    /// certify.** A cone wall's section with a plane parallel to the axis
    /// that stands off the moved apex is a hyperbola, minted as a
    /// rational-quadratic NURBS arc (`geom_brep`'s C1) between the moved
    /// corners. It rests where the plane×cone section states the bounds
    /// that retire its uniqueness tube (C2), or where that tube
    /// certifies; an arc whose pose states none
    /// (`geom_brep::intersect::Unstated`: its stretch at the apex's
    /// height, the overlap not clear of its tube, no section point
    /// certified beside it, or a box too wide for any of these) and whose
    /// tube refuses is refused here, read off the re-chart's refusal of
    /// that edge (`EulerOpError::DescriptionUncertified` with the tube's
    /// refusal).
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    TogetherConicArc {
        /// The edge.
        edge: EdgeKey,
        /// The conic.
        conic: geom_brep::OpenConic,
    },
    /// A margined predicate escalated: the margin landed in the
    /// ambiguity band or was poisoned (escalate-never-guess, D4 ¶3). No
    /// offset door takes a declaration, so its ending offers the
    /// geometry lever alone ([`COINCIDENCE_RECOURSE`]).
    ///
    /// Standing ([`Self::refusal`]): row 1(b), a precision limit: kept by its margin.
    Escalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// An attach-layer door refused the planned mutation.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    Op {
        /// The edge the attach door refused; absent for the re-chart,
        /// whose refusal names the edges itself.
        edge: Option<EdgeKey>,
        /// The attach layer's typed refusal.
        error: EulerOpError,
    },
    /// The join the public offset doors end with
    /// ([`Body::join_edges`](crate::construction::Construct::join_edges)) refused on the offset body. The body is
    /// untouched.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    Join {
        /// Why the join refused.
        refusal: crate::JoinRefusal,
    },
    /// The re-described clone is not a closed solid (tier 2), so it is
    /// discarded and the body is untouched.
    ///
    /// The doors do not gate their operand at tier 2, so an operand
    /// carrying scaffolding — which public Euler operators can leave —
    /// reaches this, on a solid the call moved or one it did not. On a
    /// closed operand it is a kernel defect. A tier-1 finding is one
    /// always: under debug assertions it panics naming the door
    /// ([`crate::construction::Surgery::close_gated`]) instead of arriving here, and
    /// with them off it arrives here ahead of the tier-2 findings.
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    ResultNotClosed {
        /// The validator's report.
        errors: Vec<ValidationError>,
    },
}

/// **What of a body a refused move may have turned on that taking a straight
/// cut off would change** ([`crate::cuts::refused_on`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum MayTurnOn {
    /// Either of these edges: two that meet, or one that is off its wall.
    Edges([EdgeKey; 2]),
    /// This corner, which has no one place on the moved walls.
    Corner(VertexKey),
    /// A corner of this edge, which is not found between them.
    EndsOf(EdgeKey),
    /// Nothing that a cut is part of: with every cut off the move would refuse
    /// alike.
    NoCut,
}

impl<T: Real> ReplaceFaceError<T> {
    /// **Whether a straight cut may be what refused**, and where to look for
    /// it. A refusal decides it here, beside its own definition: one that says
    /// [`MayTurnOn::NoCut`] ends the search for a cut to take off.
    pub(crate) fn may_turn_on(&self) -> MayTurnOn {
        use crate::offset_derive::SectionVerdict;
        match *self {
            Self::MovedEdgesMeet { edge, other, .. } => MayTurnOn::Edges([edge, other]),
            Self::CornerSection { vertex, .. } | Self::VertexDisagreement { vertex, .. } => {
                MayTurnOn::Corner(vertex)
            }
            Self::MovedCornersPass { edge, cause } => match cause {
                // A face with no width left may be the sliver between a seam
                // and what stands beside it, and its short edge then ends at
                // the seam.
                PassCause::Seam | PassCause::Unnamed | PassCause::UsedUp(_) => {
                    MayTurnOn::EndsOf(edge)
                }
            },
            // A seam from another edge's corner, which moves as that edge does
            // and not as the wall under the seam.
            Self::TogetherEdgeDisagreement { edge, .. } => MayTurnOn::Edges([edge, edge]),
            Self::MovedEdgeOffRegion { edge, cause } => match cause {
                MovedEdgeCause::OffItsReading | MovedEdgeCause::CutOpen => MayTurnOn::EndsOf(edge),
                MovedEdgeCause::TangentDihedral => MayTurnOn::NoCut,
            },
            Self::EdgeSection {
                edge, ref verdict, ..
            } => match verdict {
                SectionVerdict::NoBranch => MayTurnOn::EndsOf(edge),
                SectionVerdict::Closed(_)
                | SectionVerdict::Ssi(_)
                | SectionVerdict::FromMiddle(_)
                | SectionVerdict::BranchesTied
                | SectionVerdict::BranchesPart
                | SectionVerdict::Carry(_)
                | SectionVerdict::BranchUnfound
                | SectionVerdict::Tangent
                | SectionVerdict::Corner { .. }
                | SectionVerdict::Value(_)
                | SectionVerdict::Unclassified { .. }
                | SectionVerdict::Unsupported { .. }
                | SectionVerdict::OpenConic { .. } => MayTurnOn::NoCut,
            },
            Self::Band { .. }
            | Self::StaleFace { .. }
            | Self::BlendSupport { .. }
            | Self::Offset { .. }
            | Self::Fit { .. }
            | Self::ApproxLaneUnsupported { .. }
            | Self::SharedSurfaceKey { .. }
            | Self::EmptyGroup
            | Self::GroupChartsDiffer { .. }
            | Self::PendingSurface { .. }
            | Self::ApexWindow { .. }
            | Self::NappeStraddles { .. }
            | Self::ApexWindowUnknown { .. }
            | Self::ApexInsideFace { .. }
            | Self::NeighborPairUnroutable { .. }
            | Self::MovedFacesMeet { .. }
            | Self::MovedFacesUnread { .. }
            | Self::MovedEdgesUnread { .. }
            | Self::MovedEdgeMeetsItself { .. }
            | Self::MovedEdgeItselfUnread { .. }
            | Self::CutNotLaid { .. }
            | Self::NeighborPoseUnroutable { .. }
            | Self::EdgeUncovered { .. }
            | Self::FittedBoundaryUnsupported { .. }
            | Self::CarrierLaneUnsupported { .. }
            | Self::MovedCircleCollapses { .. }
            | Self::MovedCircleBeyondRange { .. }
            | Self::IsoRow { .. }
            | Self::VertexBeyondRange { .. }
            | Self::DeclaredEdgeTilted { .. }
            | Self::MixedEdge { .. }
            | Self::ReanchorPastCarrierEnd { .. }
            | Self::ReanchorCollapse { .. }
            | Self::DeclaredLineCollapses { .. }
            | Self::DeclaredLineBeyondRange { .. }
            | Self::ReanchorInconclusive { .. }
            | Self::NurbsLaneUnsupported { .. }
            | Self::TogetherNonPlanar { .. }
            | Self::TogetherPartialSet { .. }
            | Self::TogetherCorner { .. }
            | Self::TogetherChartMixed { .. }
            | Self::TogetherFaceRepeated { .. }
            | Self::TogetherAxialUnsupported { .. }
            | Self::TogetherNotAxial { .. }
            | Self::TogetherAxialCorner { .. }
            | Self::TogetherAxialEdge { .. }
            | Self::TogetherAxialMeetingLine { .. }
            | Self::TogetherConicArc { .. }
            | Self::Escalated { .. }
            | Self::Op { .. }
            | Self::Join { .. }
            | Self::ResultNotClosed { .. } => MayTurnOn::NoCut,
        }
    }
}

/// The lever of a wall that the offset carries into itself.
const SMALLER_OFFSET: &str = "use a smaller offset";

impl<T: Real> ReplaceFaceError<T> {
    /// **The cap this refusal reached**, or `None` where more work is
    /// not what it lacks: what a caller reads to allow more and ask
    /// again.
    #[must_use]
    pub fn capped(&self) -> Option<geom_core::descent::Capped> {
        match self.refusal() {
            Ok(geom_core::ladder::Refusal::Capped(capped)) => Some(capped),
            _ => None,
        }
    }

    /// [`Self::refusal`], for a row outside this crate that pins a refusal's standing.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    #[doc(hidden)]
    #[allow(clippy::missing_errors_doc)] // as `refusal`
    pub fn standing_for_tests(
        &self,
    ) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        self.refusal()
    }

    /// **This refusal's standing** ([`geom_core::ladder::Refusal`]), each
    /// variant's `[failure.taxonomy]` row as its doc states it:
    /// [`Escalated`](Self::Escalated), row 1(b), is kept by its margin and
    /// [`ReanchorInconclusive`](Self::ReanchorInconclusive) as unsettled;
    /// [`EdgeUncovered`](Self::EdgeUncovered) by its cause
    /// ([`crate::cover::EdgeUncovered::refusal`]); the unbuilt lanes, row 2 (`*Unsupported`, the C5 boundary's
    /// `*Unroutable`), are limits; an invalid input (1(a)), a kernel or
    /// stored-data fault (4) and a payload that mixes classes (`Offset`,
    /// `Fit`, `IsoRow`, the sections, `Op`,
    /// `Join`) abort until split, but for an over-range offset (DESIGN
    /// `[sizes]` Q6): a corner past the range
    /// ([`VertexBeyondRange`](Self::VertexBeyondRange)), an offset radius
    /// past it, and a section's size refusal, which takes its own
    /// standing; and but for a fit that reached a cap
    /// ([`geom_brep::OffsetFitError::capped`]). Exhaustive with no catch-all arm, so an
    /// added variant states its standing here before it compiles.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for an invalid input, a kernel or
    /// stored-data fault and a payload that mixes classes.
    pub(crate) fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self {
            Self::Escalated { source } => Ok(geom_core::ladder::Refusal::Margin(*source)),
            Self::EdgeUncovered { source, .. } => source.refusal(),
            Self::MovedEdgesUnread { why, .. } => why.refusal(),
            Self::MovedEdgeItselfUnread { why, .. } => {
                // reads-at: at_rest — it is tier 3's reading of a body at rest, asked early
                crate::validate::moved_onto_itself_end(why, SMALLER_OFFSET)
                    .standing(geom_brep::recourse::Reading::AtRest)
            }
            Self::ReanchorInconclusive { .. } => Ok(geom_core::ladder::Refusal::Unsettled),
            Self::ApproxLaneUnsupported { .. }
            | Self::BlendSupport { .. }
            | Self::NeighborPairUnroutable { .. }
            | Self::NeighborPoseUnroutable { .. }
            | Self::MovedEdgeOffRegion { .. }
            | Self::MovedEdgesMeet { .. }
            | Self::MovedFacesMeet { .. }
            | Self::MovedFacesUnread { .. }
            | Self::ApexInsideFace { .. }
            | Self::MovedEdgeMeetsItself { .. }
            | Self::MovedCornersPass { .. }
            | Self::CutNotLaid { .. }
            | Self::FittedBoundaryUnsupported { .. }
            | Self::CarrierLaneUnsupported { .. }
            | Self::MovedCircleCollapses { .. }
            | Self::MovedCircleBeyondRange { .. }
            | Self::DeclaredLineBeyondRange { .. }
            | Self::VertexBeyondRange { .. }
            | Self::NurbsLaneUnsupported { .. }
            | Self::TogetherAxialUnsupported { .. }
            | Self::TogetherAxialMeetingLine { .. } => Ok(geom_core::ladder::Refusal::Limit),
            // A section stands by its own verdict, an edge's and the one that
            // a corner goes along alike.
            Self::EdgeSection { verdict, .. } => verdict.refusal(),
            Self::CornerSection {
                verdict: crate::offset_derive::CornerVerdict::PathUnread { why },
                ..
            } => why.refusal(),
            // Still open when the pieces of its walk ran out.
            Self::CornerSection {
                verdict: crate::offset_derive::CornerVerdict::ReturnUnread { .. },
                ..
            } => Ok(geom_core::ladder::Refusal::Unsettled),
            // An over-range offset is a limit (DESIGN `[sizes]` Q6): the
            // offset's radius past the range takes the inner refusal's
            // own standing. Every other offset refusal mixes classes and
            // aborts below.
            Self::Offset {
                error:
                    geom_brep::OffsetError::RadiusBeyondRange {
                        refusal:
                            geom_core::SizeRefusal::Unbounded { .. } | geom_core::SizeRefusal::NaN,
                        ..
                    },
                ..
            } => Ok(geom_core::ladder::Refusal::Limit),
            // A corner whose root reads in the band is a margin question:
            // a tighter ε decides it.
            Self::CornerSection {
                verdict: crate::offset_derive::CornerVerdict::Undecided { source },
                ..
            } => Ok(geom_core::ladder::Refusal::Margin(*source)),
            // A fit whose cap was reached is that cap; every other fit
            // refusal mixes classes and aborts below.
            Self::Fit { error, .. } => match error.capped() {
                Some(capped) => Ok(geom_core::ladder::Refusal::Capped(capped)),
                None => Err(geom_core::ladder::Aborts),
            },
            Self::Band { .. }
            | Self::StaleFace { .. }
            | Self::SharedSurfaceKey { .. }
            | Self::EmptyGroup
            | Self::GroupChartsDiffer { .. }
            | Self::PendingSurface { .. }
            | Self::ApexWindow { .. }
            | Self::NappeStraddles { .. }
            | Self::ApexWindowUnknown { .. }
            | Self::DeclaredEdgeTilted { .. }
            | Self::MixedEdge { .. }
            | Self::ReanchorPastCarrierEnd { .. }
            | Self::ReanchorCollapse { .. }
            | Self::DeclaredLineCollapses { .. }
            | Self::TogetherNonPlanar { .. }
            | Self::TogetherPartialSet { .. }
            | Self::TogetherCorner { .. }
            | Self::TogetherChartMixed { .. }
            | Self::TogetherFaceRepeated { .. }
            | Self::TogetherNotAxial { .. }
            | Self::TogetherAxialCorner { .. }
            | Self::VertexDisagreement { .. }
            | Self::TogetherEdgeDisagreement { .. }
            | Self::ResultNotClosed { .. }
            | Self::Offset { .. }
            | Self::IsoRow { .. }
            | Self::CornerSection { .. }
            | Self::TogetherAxialEdge { .. }
            | Self::TogetherConicArc { .. }
            | Self::Op { .. }
            | Self::Join { .. } => Err(geom_core::ladder::Aborts),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            // The carrier's own repairs (set a positive ε; raise ε or
            // K) are addressed to a caller choosing a band's
            // thresholds; a caller here holds a valid tolerance whose
            // derived band failed anyway, and a less extreme ε forms
            // a band at any admitted K.
            Self::Band { .. } => write!(
                f,
                "the run's tolerance is too extreme for the ambiguity band above it to form. \
                 Recourse: run at a less extreme tolerance"
            ),
            Self::StaleFace { .. } => write!(
                f,
                "the face to offset is not in the body. Recourse: name a face of this body"
            ),
            // Each door's refusal names what it is about itself.
            Self::Offset { error, .. } => write!(f, "{error}"),
            // The fit door's meter ends at a build at every door that
            // reads the replacement's refusal.
            Self::Fit { error, .. } => {
                // reads-at: build — the fit door's meter ends at a build at every door that reads
                // the replacement
                write!(f, "{}", read_at(error, geom_brep::recourse::at_build(at)))
            }
            // The row is read off the face's own fitted surface: a row
            // that is not valid structure is the kernel's
            // (`IsoRowError::Structure`, which its holders end).
            Self::IsoRow {
                error: error @ geom_brep::IsoRowError::Structure { .. },
                ..
            } => write!(f, "{error}. {KERNEL_DEFECT_ENDING}"),
            Self::IsoRow { error, .. } => write!(f, "{error}"),
            Self::ApproxLaneUnsupported { scalar, .. } => write!(
                f,
                "the face is a spline surface, whose offset is fitted, and the {scalar} scalar \
                 this run uses cannot fit one; only {holders} can. Recourse: offset the face at \
                 {holders}",
                holders = geom_brep::ScalarList(geom_brep::OFFSET_FIT_DOOR_HOLDERS),
            ),
            Self::SharedSurfaceKey { .. } => write!(
                f,
                "the face shares its surface with another face of the same solid, and the \
                 faces on one surface move together. Recourse: offset every face on that \
                 surface at once"
            ),
            Self::EmptyGroup => write!(
                f,
                "no face was named, so there is nothing to offset. Recourse: name a face"
            ),
            Self::GroupChartsDiffer { .. } => write!(
                f,
                "the faces named to offset together lie on different surfaces, and one offset \
                 moves one surface. Recourse: name only faces that share a surface"
            ),
            Self::PendingSurface { .. } => write!(
                f,
                "the face has no surface described yet, so there is nothing to offset. \
                 {KERNEL_OR_FILE_DEFECT_ENDING}"
            ),
            Self::BlendSupport { band, .. } => write!(
                f,
                "the blend at face {band} was made against the face, and an offset does not \
                 move the blend with it. Recourse: offset the face first, then blend"
            ),
            Self::ApexWindow { slide, .. } => write!(
                f,
                "an offset that shifts the cone face {slide} along its slant carries part \
                 of it to or past the cone's apex, where it is no longer this face's offset. \
                 Recourse: use a smaller offset",
                slide = geom_core::prose::computed(slide, geom_core::Dimension::Length)
            ),
            Self::NappeStraddles {
                station_min,
                station_max,
                what,
                ..
            } => write!(
                f,
                "{what}; the corners run from {station_min} to {station_max} about the \
                 cone's apex. {NOT_YET_ENDING}",
                station_min = geom_core::prose::computed(station_min, geom_core::Dimension::Length),
                station_max = geom_core::prose::computed(station_max, geom_core::Dimension::Length)
            ),
            Self::ApexWindowUnknown { .. } => write!(
                f,
                "the cone face has no boundary curve to read its extent from, so whether an \
                 offset reaches the apex cannot be decided. {KERNEL_OR_FILE_DEFECT_ENDING}"
            ),
            Self::NeighborPairUnroutable {
                kind, other_kind, ..
            } => {
                // A fitted surface routes as its fit, a spline: say so,
                // since the arm that refused is the spline one.
                let as_fit = |k: SurfaceKind| match k {
                    SurfaceKind::Approx => " (met as its spline fit)",
                    _ => "",
                };
                write!(
                    f,
                    "the offset {} face{} would meet a {} neighbour{} along a curve the kernel \
                     cannot describe yet, so the edge between them cannot follow. \
                     {NOT_YET_ENDING}",
                    kind.adjective(),
                    as_fit(*kind),
                    other_kind.adjective(),
                    as_fit(*other_kind),
                )
            }
            Self::MovedEdgeOffRegion { cause, .. } => write!(
                f,
                "an edge of the offset face cannot be placed soundly: {}. {NOT_YET_ENDING}",
                match cause {
                    MovedEdgeCause::TangentDihedral => {
                        "the two surfaces stand tangent at the old edge, so the section slides \
                         without bound"
                    }
                    MovedEdgeCause::OffItsReading => {
                        "the moved edge left the region its section was read over"
                    }
                    MovedEdgeCause::CutOpen => {
                        "the two surfaces meet there in a loop that was not followed whole, \
                         and the part of it that was followed does not run from one end of the \
                         edge to the other"
                    }
                }
            ),
            Self::MovedEdgesMeet { .. } => f.write_str(
                "the move carries an edge of a face into another edge of that face, where the \
                 two share no corner, and the offset adds none. Recourse: use a smaller offset, \
                 or, where one of them is a round wall's seam, turn that wall so that the seam \
                 stands clear of the other",
            ),
            Self::MovedFacesMeet { .. } => f.write_str(
                "the move carries two faces of the body into each other, away from every edge \
                 that joins them, and the offset adds none there. Recourse: use a smaller offset, or offset the \
                 wall before the features that cross are cut",
            ),
            Self::MovedFacesUnread { .. } => f.write_str(
                "the move carries the edge of one face over the edge of another on the wall that \
                 they share, or too near it to tell, so the two would cross behind the wall. \
                 Recourse: use a smaller offset, or offset the wall before the two are cut",
            ),
            Self::ApexInsideFace { .. } => write!(
                f,
                "the move puts the tip of a cone inside the cone's own face, where no corner \
                 stands, and the offset adds none. Recourse: {SMALLER_OFFSET}"
            ),
            Self::MovedEdgeMeetsItself { .. } => write!(
                f,
                "the move carries an edge of a wall into itself: the wall turns too tightly, or \
                 passes too near itself, for an offset this large. Recourse: {SMALLER_OFFSET}",
            ),
            Self::MovedEdgeItselfUnread { why, .. } => write!(
                f,
                "whether the move carries an edge of a wall into itself{}{}",
                crate::validate::self_meeting_words(why),
                match at {
                    Some(at) => format!(
                        ". {}",
                        crate::validate::moved_onto_itself_end(why, SMALLER_OFFSET).render(at)
                    ),
                    None => String::new(),
                }
            ),
            Self::MovedEdgesUnread { why, .. } => write!(
                f,
                "whether the move carries an edge of a face into another edge of that face \
                 could not be decided: {}{}",
                crate::validate::meeting_words(*why),
                match at {
                    Some(at) => format!(". {}", crate::validate::meeting_end(*why).render(at)),
                    None => String::new(),
                }
            ),
            Self::CutNotLaid { why, .. } => why.write(f, "smaller or larger offset"),
            Self::MovedCornersPass {
                cause: PassCause::UsedUp(face),
                ..
            } => write!(
                f,
                "the move leaves {face} no width: the faces on either side of it meet across \
                 it. Recourse: use a smaller offset{}",
                face.or_turn()
            ),
            Self::MovedCornersPass { cause, .. } => {
                f.write_str(
                    "the move carries two corners of a face past each other along the edge \
                     between them. Recourse: use a smaller offset",
                )?;
                match cause {
                    PassCause::Seam => f.write_str(
                        ", or turn a round wall so that its seam stands farther from the other \
                         corner",
                    ),
                    PassCause::UsedUp(_) | PassCause::Unnamed => Ok(()),
                }
            }
            Self::NeighborPoseUnroutable {
                kind, other_kind, ..
            } => write!(
                f,
                "the offset {} face would stand against a {} neighbour in a position whose \
                 meeting curve the kernel cannot describe yet, so the edge between them cannot \
                 follow. {NOT_YET_ENDING}",
                kind.adjective(),
                other_kind.adjective()
            ),
            Self::EdgeUncovered { source, .. } => write!(
                f,
                "an edge of the offset face has no region the kernel can read its position \
                 over ({source}), so it cannot follow the face. {}",
                if source.refusal().is_ok() {
                    NOT_YET_ENDING
                } else {
                    KERNEL_OR_FILE_DEFECT_ENDING
                }
            ),
            Self::FittedBoundaryUnsupported { what, .. } => write!(
                f,
                "an edge of the fitted face is {what}, which the face cannot carry through the \
                 move. {NOT_YET_ENDING}"
            ),
            Self::MovedCircleCollapses { distance, .. } => write!(
                f,
                "a circular edge beside the face shrinks to a point or past it when the face \
                 moves {distance}, so the moved edge has no circle to be. Recourse: use a \
                 smaller offset",
                distance = geom_core::prose::computed(distance, geom_core::Dimension::Length)
            ),
            Self::MovedCircleBeyondRange { refusal, .. } => write!(
                f,
                "a circular edge beside the face grows past what a length can hold under the \
                 move (its radius's {refusal}), so the moved edge has no circle to be. \
                 Recourse: use a smaller offset"
            ),
            Self::CarrierLaneUnsupported { what, .. } => write!(
                f,
                "an edge of the body cannot follow the offset: {what}. {NOT_YET_ENDING}"
            ),
            Self::VertexBeyondRange { .. } => f.write_str(
                "a corner of the face moves past what a coordinate can hold: its solved points \
                 are past the range apart, so the corner has no one place to go. Recourse: use a \
                 smaller offset",
            ),
            Self::VertexDisagreement { gap, .. } => write!(
                f,
                "two edges move one corner of the face to points {gap} apart, so the \
                 corner has no one place to go. {NOT_YET_ENDING}",
                gap = geom_core::prose::computed(gap, geom_core::Dimension::Length)
            ),
            Self::EdgeSection {
                kind,
                other_kind,
                verdict:
                    crate::offset_derive::SectionVerdict::Closed(geom_brep::SectionError::ApexStandOff(
                        diag,
                    )),
                ..
            } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    format!(
                        "how near its apex all the {} face's edges with the {} one start",
                        other_kind.adjective(),
                        kind.adjective()
                    ),
                    at.map(|at| geom_brep::intersect::APEX_STAND_OFF
                        .recourse(geom_brep::recourse::RefusedArm::Undecided(diag), at)),
                )
            ),
            Self::EdgeSection {
                kind,
                other_kind,
                verdict,
                ..
            } => write!(
                f,
                "the offset {} face meets a {} neighbour along a curve the kernel cannot \
                 state: {}. {NOT_YET_ENDING}",
                kind.adjective(),
                other_kind.adjective(),
                read_at(verdict, at)
            ),
            Self::CornerSection {
                verdict: verdict @ crate::offset_derive::CornerVerdict::NoRoot,
                ..
            } => write!(
                f,
                "a corner of the face has no place on an edge beside it: {verdict}. Recourse: \
                 use a smaller offset, or turn a round wall so that its seam stands clear of \
                 the corner"
            ),
            Self::CornerSection {
                verdict: verdict @ crate::offset_derive::CornerVerdict::ComesBack { .. },
                ..
            } => write!(
                f,
                "a corner of the face has no place on an edge beside it: {verdict}. Recourse: \
                 use a smaller offset"
            ),
            Self::CornerSection {
                verdict:
                    verdict @ (crate::offset_derive::CornerVerdict::PathUnread { .. }
                    | crate::offset_derive::CornerVerdict::ReturnUnread { .. }),
                ..
            } => write!(
                f,
                "where a corner of the face goes was not settled: {verdict}. Recourse: use a \
                 smaller offset"
            ),
            Self::CornerSection { verdict, .. } => write!(
                f,
                "a corner of the face has no place on an edge beside it: {verdict}. \
                 {NOT_YET_ENDING}"
            ),
            Self::DeclaredEdgeTilted { .. } => write!(
                f,
                "an edge still under construction lies between the face and a neighbour the \
                 offset tilts it against, so the moved edge is no longer the curve its sketch \
                 drew. {NOT_YET_ENDING}"
            ),
            Self::MixedEdge { stations, .. } => {
                write!(
                    f,
                    "along an edge the offset moves, {stations}. {}",
                    stations.ending(MOVE_RECOURSE, geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
                )
            }
            Self::ReanchorPastCarrierEnd { gap, .. } => write!(
                f,
                "a corner of the face moves {gap} past the end of the curve of an edge \
                 beside it, and the offset does not lengthen that curve. {NOT_YET_ENDING}",
                gap = geom_core::prose::computed(gap, geom_core::Dimension::Length)
            ),
            Self::ReanchorCollapse { offset, .. } => write!(
                f,
                "an offset of {offset} moves a corner of the face to or past the far end of \
                 an edge at it, which would leave that edge no length. Recourse: use an \
                 offset shorter than that edge",
                offset = geom_core::prose::computed(offset, geom_core::Dimension::Length)
            ),
            Self::DeclaredLineCollapses { .. } => write!(
                f,
                "the move brings the two ends of a straight edge beside the face together, or \
                 leaves their distance undecided at this width, so that edge has no direction \
                 to be redrawn along. Recourse: move the face by less than that edge is long"
            ),
            Self::DeclaredLineBeyondRange { .. } => write!(
                f,
                "the move carries a straight edge beside the face farther than a length can \
                 hold, so the redrawn edge has no direction. Recourse: use a smaller offset"
            ),
            Self::ReanchorInconclusive { .. } => write!(
                f,
                "a moved corner of the face could not be placed on the curve of an edge beside \
                 it. {NOT_YET_ENDING}"
            ),
            Self::NurbsLaneUnsupported { scalar, .. } => write!(
                f,
                "an edge beside the face is, or moves onto, a spline, and the {scalar} scalar \
                 this run uses cannot trace one or place a moved corner on one. Recourse: \
                 offset the body at f64"
            ),
            Self::TogetherAxialUnsupported { kind, .. } => write!(
                f,
                "a face of this body of revolution lies on a {} surface, whose offset has no \
                 profile curve to move. {NOT_YET_ENDING}",
                kind.adjective()
            ),
            Self::TogetherNotAxial { what, .. } => write!(
                f,
                "a face is {what}, so it does not turn about the body's axis and its corners \
                 cannot be moved in profile. {NOT_YET_ENDING}"
            ),
            Self::TogetherAxialCorner { surfaces, what, .. } => write!(
                f,
                "a corner where {surfaces} moved surfaces meet has no offset point: {what}. \
                 {NOT_YET_ENDING}"
            ),
            Self::TogetherAxialEdge { what, .. } => write!(
                f,
                "an edge of the body cannot follow the offset: {what}. {NOT_YET_ENDING}"
            ),
            Self::TogetherAxialMeetingLine { .. } => write!(
                f,
                "the offset carries the line where two flat faces meet across a curved face, \
                 which gives the body a new edge and splits those faces, and this offset keeps \
                 the body's faces and edges. Recourse: choose an offset that \
                 leaves that line on the side of the curved face it started on"
            ),
            Self::TogetherConicArc { conic, .. } => write!(
                f,
                "an edge of the body would follow the offset along {}, where the moved flat \
                 face cuts the cone off its axis, and neither the section's bounds nor the \
                 uniqueness tube certify that arc there. {NOT_YET_ENDING}",
                conic.named()
            ),
            Self::Escalated { source } => write!(
                f,
                "{}",
                source.undecided(
                    "whether the offset face and its edges land where they should",
                    source.ending(COINCIDENCE_RECOURSE),
                )
            ),
            Self::Op {
                edge: Some(_),
                error,
            } => {
                write!(
                    f,
                    "an edge beside the moved face could not be rebuilt: {}",
                    read_at(error, at)
                )
            }
            Self::Op { edge: None, error } => write!(
                f,
                "the moved faces could not be put onto their offset surface: {}",
                read_at(error, at)
            ),
            Self::Join { refusal } => write!(f, "offsetting the face: {}", read_at(refusal, at)),
            Self::TogetherChartMixed { .. } => write!(
                f,
                "a move names faces that do not lie on one surface, and a move moves one \
                 surface. Recourse: give each surface's faces a move of their own"
            ),
            Self::TogetherFaceRepeated { .. } => write!(
                f,
                "a face is named by more than one move, so its offset would be two numbers. \
                 Recourse: name each face in one move"
            ),
            Self::TogetherEdgeDisagreement { gap, .. } => write!(
                f,
                "an edge's new curve is {gap} out of agreement with the moved faces: a \
                 solved endpoint stands off its curve, or the curve's midpoint stands off a moved \
                 surface. {NOT_YET_ENDING}",
                gap = geom_core::prose::computed(gap, geom_core::Dimension::Length)
            ),
            Self::TogetherNonPlanar { kind, .. } => write!(
                f,
                "a face to move lies on a {} surface, and moving the corners together needs \
                 every face to be flat. {NOT_YET_ENDING}",
                kind.adjective()
            ),
            Self::TogetherPartialSet { .. } => write!(
                f,
                "a face of the body is in no move, and each corner's new place depends on \
                 every face meeting it. Recourse: name every face, with an offset of zero for \
                 a face that stays"
            ),
            Self::TogetherCorner { planes, what, .. } => write!(
                f,
                "a corner where {planes} planes meet has no offset point: {what}. \
                 {NOT_YET_ENDING}"
            ),
            Self::ResultNotClosed { errors } => write!(
                f,
                "the offset body is not a closed solid ({}), so it is discarded. Recourse: \
                 offset a closed solid; one that reaches this is a kernel defect, so report it",
                error_count(errors.len())
            ),
        }
    }
}

geom_brep::ended_by_write!([T: Real] ReplaceFaceError<T>);

impl<T: Real> std::error::Error for ReplaceFaceError<T> {}

/// "1 error", "3 errors": a validator report's size, as a refusal says it.
pub(crate) fn error_count(n: usize) -> String {
    if n == 1 {
        "1 error".to_owned()
    } else {
        format!("{n} errors")
    }
}

// ---------------------------------------------------------------------
// The transport lanes
// ---------------------------------------------------------------------

/// The offset's action on one curve that lies on `old`, at the curve's
/// own parameterization: the transported carrier, plus the translation
/// vector when the action WAS a rigid translation (a `MappedCurve`'s
/// placement composes with that and with nothing else).
///
/// `mid` is the curve's mid-parameter point, which is what selects the
/// ruling/nappe on the kinds whose chart normal varies with position.
type Transported<T> = Option<Image<T>>;

/// A transported carrier, and the translation that it is where it is one
/// ([`Transported`]).
type Image<T> = (Curve3<T>, Option<Vec3<T>>);

/// **A moved circle's radius, decided before it is minted**
/// (`ReplaceFaceRead::MovedRadius`, the size itself in metres): the pose question
/// first, [`Unmoved::Collapses`] where the sum is decided not positive
/// and the escalation in band or on poison; then the size's own mint
/// ([`geom_core::Size::new`]), whose one refusal past a positive verdict
/// is a sum past what the representation carries ([`Unmoved::Beyond`]).
///
/// The surface's floor (`geom::RadiusMint::Offset`) decides the moved
/// surface's radius. A circle's is the stored circle's own radius
/// moved, a different sum, so it is decided as the sum it is.
pub(crate) fn moved_radius<T: Decide>(size: T, band: Band) -> Result<geom_core::Size<T>, Unmoved> {
    match decide(ReplaceFaceRead::MovedRadius, Margin::of(size), band)
        .map_err(Escalation::erased)?
    {
        Sign::Positive => geom_core::Size::new(size).map_err(Unmoved::Beyond),
        Sign::Zero | Sign::Negative => Err(Unmoved::Collapses),
    }
}

/// **Why a curve on the moved face has no image here**, where the lane
/// that carries it exists: its moved circle collapses (decided not
/// positive at this distance) or runs past the representation, or a row
/// it reads escalated.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Unmoved {
    /// A row escalated, in band or on poison.
    Escalated(Indeterminate),
    /// The moved circle's radius is decided not positive.
    Collapses,
    /// The moved circle's radius, decided positive, is no size: past what
    /// the representation carries.
    Beyond(geom_core::SizeRefusal),
}

impl From<Indeterminate> for Unmoved {
    fn from(source: Indeterminate) -> Self {
        Self::Escalated(source)
    }
}

impl Unmoved {
    /// The door's refusal for an `edge` moved by `distance`.
    pub(crate) fn refused<T: Decide>(self, edge: EdgeKey, distance: T) -> ReplaceFaceError<T> {
        match self {
            Self::Escalated(source) => ReplaceFaceError::Escalated { source },
            Self::Collapses => ReplaceFaceError::MovedCircleCollapses { edge, distance },
            Self::Beyond(refusal) => ReplaceFaceError::MovedCircleBeyondRange {
                edge,
                distance,
                refusal,
            },
        }
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn transport_curve<T: Decide>(
    old: &Surface<T>,
    nappe: Nappe,
    d: T,
    curve: &Curve3<T>,
    mid: Point3<T>,
    band: Band,
) -> Result<Transported<T>, Unmoved> {
    Ok(match old {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            let delta = normal * d;
            Some((translate_curve(curve, delta), Some(delta)))
        }
        Surface::Cylinder {
            frame: carrier_frame,
            ..
        } => {
            let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis());
            match curve {
                Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
                    let radial = (mid - origin).reject_from(axis).normalize();
                    let delta = radial * d;
                    Some((translate_curve(curve, delta), Some(delta)))
                }
                Curve3::Circle(circle) => {
                    let radius = moved_radius(circle.radius() + d, band)?;
                    Some((Curve3::Circle(circle.concentric(radius)), None))
                }
                // Neither an ellipse nor a spiric lies on a cylinder.
                Curve3::Ellipse(..) | Curve3::Spiric { .. } => None,
            }
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            // ONE derivation, read from `geom_brep`: the apex slide,
            // the parameter shift and the pointwise displacement are
            // three faces of the mint's own action, and this door reads
            // all three rather than re-deriving any (the drift that
            // costs is a second copy, not a second call).
            let action = geom_brep::ConeOffset::new(*cone, d);
            let (sin_a, cos_a) = slope.sin_cos();
            match curve {
                // A chart line is a generator, and the action's
                // displacement is constant along one (the azimuth does
                // not vary), so the transport is rigid.
                Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
                    let delta = action.displacement(nappe, mid);
                    Some((translate_curve(curve, delta), Some(delta)))
                }
                // A parallel: its slant from the apex moves by the
                // action's own slide, and the circle moves with the
                // action's own APEX and that slide along the axis, a
                // translation of its placement.
                Curve3::Circle(circle_k) => {
                    let up = (circle_k.frame().origin() - cone.held_point()).dot(axis.get());
                    let v_new = cone.slant_from_apex(up / cos_a) + action.slide();
                    // A magnitude, decided positive as every arm's is:
                    // a parallel moved onto the apex collapses as one
                    // moved onto a cylinder's axis does.
                    let radius = moved_radius((v_new * sin_a).abs(), band)?;
                    let by = (action.apex() - apex) + axis.get() * (action.slide() * cos_a);
                    Some((
                        Curve3::Circle(circle_k.translated(by).concentric(radius)),
                        None,
                    ))
                }
                // Neither an ellipse nor a spiric lies on a cone.
                Curve3::Ellipse(..) | Curve3::Spiric { .. } => None,
            }
        }
        // The sphere's offset IS the homothety of ratio `(R + d)/R`
        // about the centre, so every curve on it transports by that one
        // map — no per-kind case analysis, only per-kind arithmetic.
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let k = (radius.get() + d) / radius.get();
            let moved = match curve {
                Curve3::Circle(circle) => Some(moved_radius(circle.radius() * k, band)?),
                _ => None,
            };
            homothety(curve, center, k, moved).map(|c| (c, None))
        }
        Surface::Torus {
            frame: carrier_frame,
            ring,
            ..
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            match curve {
                Curve3::Circle(conic_k) => {
                    let (c, ca) = (conic_k.frame().origin(), conic_k.axis());
                    let radius = conic_k.radius();
                    // Meridian or parallel is a question about the STORED
                    // circle's frame against the torus'; the margin is the
                    // sine/cosine split at the half-turn, and a carrier
                    // whose axis sits between the two is not a curve either
                    // arm describes.
                    let along = ca.dot(axis);
                    let parallel = matches!(
                        decide(
                            ReplaceFaceRead::TorusCarrierAxis,
                            Margin::of(along.abs() - T::from_f64(0.5)),
                            band,
                        )
                        .map_err(Escalation::erased)?,
                        Sign::Positive
                    );
                    if parallel {
                        // A parallel: recover `v` from the stored circle
                        // (`radius = R + r·cos v`, axial offset
                        // `h = r·sin v`) and move it by the tube's
                        // normal `d·(cos v, sin v)`: the stored radius
                        // and height plus their displacements, not
                        // `R + (r + d)·cos v`, which re-adds `R` to its
                        // own rounding (`moved_radius_rows`'s near-axis
                        // parallel reads the difference).
                        let h = (c - center).dot(axis);
                        let cos_v = (radius - major_radius) / minor_radius;
                        let sin_v = h / minor_radius;
                        let moved = moved_radius(radius + d * cos_v, band)?;
                        Some((
                            Curve3::Circle(
                                conic_k.translated(axis * (d * sin_v)).concentric(moved),
                            ),
                            None,
                        ))
                    } else {
                        // A meridian (tube) circle: the tube centre is
                        // fixed and the radius moves with the minor.
                        let moved = moved_radius(minor_radius + d, band)?;
                        Some((Curve3::Circle(conic_k.concentric(moved)), None))
                    }
                }
                _ => None,
            }
        }
        // The fitted lane: the chart normal at the domain midpoint is
        // the one direction this door has, and the cost of using it is
        // `d·|n − n₀|` — classified downstream by the certified gate,
        // never assumed away here.
        Surface::Nurbs(n) => match mid_domain_normal(n) {
            None => None,
            Some(n0) => {
                let delta = n0 * d;
                Some((translate_curve(curve, delta), Some(delta)))
            }
        },
        // The offset door mints no spheroid and no spindle sheet, so no
        // edge is moved with one.
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Approx(_) => None,
    })
}

/// The chart normal at the centre of a NURBS surface's own domain: a
/// sample point the read chose, entered as the constant it is (a held
/// midpoint would only widen the parameter at an enclosure scalar).
fn mid_domain_normal<T: Decide>(s: &NurbsSurface<T>) -> Option<Vec3<T>> {
    let (u0, u1) = s.knots_u_f64_interim().domain();
    let (v0, v1) = s.knots_v_f64_interim().domain();
    // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place:
    //   mid_domain_normal: the domain's centre, a sample point where the chart normal is read
    let jet = s.ders(
        T::from_f64(geom::mid_param(u0, u1)),
        T::from_f64(geom::mid_param(v0, v1)),
    );
    let n = jet.du.cross(jet.dv).normalize();
    (!n.x.is_poison() && !n.y.is_poison() && !n.z.is_poison()).then_some(n)
}

/// `curve` translated by `delta` — exact on every carrier kind (a
/// translation acts on the stored anchor and leaves every frame,
/// radius and weight alone).
pub(crate) fn translate_curve<T: Real>(curve: &Curve3<T>, delta: Vec3<T>) -> Curve3<T> {
    match curve {
        Curve3::Line(geom::Line { origin, dir }) => Curve3::line(*origin + delta, *dir),
        Curve3::Circle(c) => Curve3::Circle(c.placed(|f| f.translated(delta))),
        Curve3::Ellipse(e) => Curve3::Ellipse(e.translated(delta)),
        Curve3::Spiric {
            frame: carrier_frame,
            ring,
            offset,
        } => Curve3::Spiric {
            frame: carrier_frame.with_origin(carrier_frame.origin() + delta),
            ring: *ring,
            offset: *offset,
        },
        // A translation is affine: the net's image, knots and weights
        // as they are held.
        Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.map_points(|p| p + delta))),
        Curve3::Periodic(n) => Curve3::Periodic(Arc::new(n.map_points(|p| p + delta))),
    }
}

/// `curve` under the homothety of ratio `k` about `c` — the sphere
/// offset's own map. A circle's image is the circle's own
/// ([`geom::Circle::homothety`]), its placement carried and its radius
/// the one the caller decided ([`moved_radius`]); it has none where that
/// is `None`.
fn homothety<T: Real>(
    curve: &Curve3<T>,
    c: Point3<T>,
    k: T,
    moved: Option<geom_core::Size<T>>,
) -> Option<Curve3<T>> {
    let map = |p: Point3<T>| c + (p - c) * k;
    Some(match curve {
        Curve3::Circle(circle) => Curve3::Circle(circle.homothety(c, k, moved?)),
        // A homothety is affine: the net's image, knots and weights as
        // they are held.
        Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.map_points(map))),
        Curve3::Periodic(n) => Curve3::Periodic(Arc::new(n.map_points(map))),
        // A line, an ellipse or a spiric does not lie on a sphere, so
        // a carrier of any of those kinds is not a curve this map was
        // derived for.
        Curve3::Line(_) | Curve3::Ellipse(..) | Curve3::Spiric { .. } => return None,
    })
}

// ---------------------------------------------------------------------
// The door
// ---------------------------------------------------------------------

/// One boundary edge's whole re-derivation, decided before anything is
/// written.
pub(crate) struct EdgePlan<T: Real> {
    pub(crate) edge: EdgeKey,
    pub(crate) spec: EdgeCurveSpec<T>,
    start: VertexKey,
    end: VertexKey,
    /// Where a transport put the edge's two ends; `None` for a derived
    /// section, whose ends are its corners' and whose parameters are
    /// read there.
    ends: Option<(Point3<T>, Point3<T>)>,
    /// The Zero a transported edge's neighbour held the move on
    /// (`offset_derive::holds_the_move`).
    hold: Option<MarginDiag>,
    /// The surface keys on the edge's two sides, the moved chart's
    /// standing for the surface it moves to.
    sides: [SurfaceKey; 2],
    /// A section refused: raised once the corners are solved, which name
    /// a move that runs past an edge's end more precisely than the
    /// section that then has no branch.
    /// A second reading's refusal waits likewise until every edge's corners
    /// are asked for their order ([`over_a_wider_ball`]).
    pub(crate) refused: Option<ReplaceFaceError<T>>,
    /// The `(plane, cone)` a derived line or open conic's arc is the
    /// section of: read again over the edge's own span once its ends are
    /// ([`pair_over_its_span`]).
    plane_cone: Option<(Surface<T>, Surface<T>)>,
    /// The ball a derived section's poses were read across: the edge it
    /// became must lie inside it once its ends are read
    /// ([`inside_its_reading`]).
    read_over: Option<geom_brep::ExtentBall<T>>,
    /// How far its carrier runs.
    follows: Follows,
    /// How far the old edge's points were carried before their feet were read
    /// on the section ([`crate::offset_derive::centre_moved`]).
    by: Vec3<T>,
}

/// **How far an edge's planned carrier follows the curve that it is on.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Follows {
    /// The edge's own span: a carrier moved with it, or a closed form.
    TheEdge,
    /// On past the edge (`Sectioned::over`): a marched section's component, or
    /// an open conic's arc over the region.
    Past,
    /// On past the edge, along part of a loop that the ball it was read over
    /// cut open. The part does not hold every point of the loop.
    PartOfLoop,
}

/// Replaces `face`'s surface with its certified offset at signed
/// distance `d` and re-describes the face's boundary against the moved
/// chart (module docs).
///
/// `d` is along the chart's normal AT THIS FACE. On a cone's mirror
/// nappe that is the negation of the stored `v > 0` field the mint
/// moves along, and the door turns it (`crate::offset_nappe`) before
/// anything is minted.
///
/// The run's ε arrives as the [`Tol`] witness alone, and the door
/// derives the run's linear band from it once, so one call classifies
/// at one ε by construction. The analytic kinds mint in closed form
/// and read the band only for their margined decisions (the mint's
/// radius floor and torus ring convention, this door's apex window and
/// nappe); the NURBS lane hands the witness
/// to the fit door (`geom_brep::approx_offset_surface`), which fits to
/// the run's ε_precision and meters at the band it derives from the
/// same witness. The boundary re-derivation reads the same band.
///
/// `allowance` is what the call lets a fit's refinement spend
/// ([`WorkAllowance`]). It moves nothing in a body that comes back.
///
/// The body is **untouched on every `Err`**: the mint, the refusals and
/// the whole boundary plan are decided read-only, the mutation runs on
/// a clone, and the clone is adopted only after it validates at tier 2
/// (closure and certification, not orientation: module docs,
/// "Discipline").
///
/// The door **ends with the join** (`docs/DESIGN.md`, maximal edges):
/// the moved body is joined on the clone before it is adopted, and the
/// joins are returned ([`OffsetOutcome`]).
///
/// # Errors
///
/// [`ReplaceFaceError`] — [`ReplaceFaceError::Band`] when the run's
/// tolerance forms no linear band, the offset door's own refusals, the
/// fit door's, the apex-window predicate, the C5 routing boundary, the
/// carrier lanes' scope, a re-derivation the attach layer's
/// certification rejects, and a clone that does not validate.
// pcurve-posture: Transfers — the one-face spelling of `replace_faces_offset`, on its terms
// tier1: survives — a pipeline of asserting operators: the one-face spelling of
// `replace_faces_offset`, which it calls
pub fn replace_face_offset<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Result<OffsetOutcome, ReplaceFaceError<T>> {
    replace_faces_offset(body, &[face], d, tol, allowance)
}

/// [`replace_face_offset`] for a CHART: every face carrying one surface
/// key, replaced together.
///
/// A surface can be worn by more than one face — an extrusion of a
/// two-arc circle parts its wall into two faces over one cylinder,
/// `step-import`'s adoption shares keys outright — and such a chart cannot be replaced one face
/// at a time: the fresh key would leave the sharer on the old surface
/// while their shared seam named the new one, and a `Seam` description
/// requires ONE surface on both sides, so there is no re-description
/// that repairs it afterwards. That is what
/// [`ReplaceFaceError::SharedSurfaceKey`] refuses, and this door is the
/// capability the refusal points at: name the whole group, and the
/// chart moves as one.
///
/// **The whole group is the solid's.** What the door protects is that
/// no edge joins a re-keyed wearer to one left on the old key. Every
/// edge lies in one shell and so in one solid, so a wearer on another
/// solid shares no edge with the group and keeps the old chart: a
/// chart is body-wide, and the group is its wearers within the solids
/// `faces` lie on.
///
/// `faces` must be exactly those wearers — not a subset (the refusal
/// above) and not a mixture of charts
/// ([`ReplaceFaceError::GroupChartsDiffer`]).
///
/// The door **ends with the join** (`docs/DESIGN.md`, maximal edges):
/// the moved body is joined on the clone before it is adopted, and the
/// joins are returned ([`OffsetOutcome`]).
///
/// # Errors
///
/// [`ReplaceFaceError`] — [`replace_face_offset`]'s, plus the group
/// gates.
// pcurve-posture: Transfers — drops the rows of every edge ending at a vertex it moves, and
// re-charts through `set_face_surfaces_describing`, on that entry's terms
// tier1: survives — a pipeline of asserting operators: runs `replace_faces_offset_staged`, whose
// asserting door works on a staging clone that `join_edges` finishes before it is adopted
pub fn replace_faces_offset<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    faces: &[FaceKey],
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Result<OffsetOutcome, ReplaceFaceError<T>> {
    let source = crate::SourceGeometry::of(body);
    let moved = replace_faces_offset_staged(body, faces, d, tol, allowance, Then::Done)?;
    Ok(OffsetOutcome::of(source, moved))
}

/// **Each boundary edge's planned verdict** for moving one non-cone
/// `face` by `d`: the door's own mint and `plan_edge`, one entry per
/// edge in the door's order, each `Ok(None)` where the edge plans,
/// `Ok(Some(refusal))` where its section refusal is deferred to the
/// corners, and `Err` where planning it refuses outright. The door
/// stops at the first `Err` and raises a deferred refusal only once the
/// corners are solved, so a row about one edge's own verdict reads it
/// here rather than behind whichever edge answers first.
///
/// # Panics
///
/// On a cone face (its nappe and apex window are the door's, not
/// this hook's), a stale face, or an offset that does not mint.
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[doc(hidden)]
#[allow(clippy::type_complexity)]
pub fn offset_edge_plans_for_tests<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(
    EdgeKey,
    Result<Option<ReplaceFaceError<T>>, ReplaceFaceError<T>>,
)> {
    planned_edges(body, face, d, tol, allowance)
        .into_iter()
        .map(|(edge, plan)| (edge, plan.map(|p| p.refused)))
        .collect()
}

/// **Each boundary edge's planned curve** for moving one non-cone
/// `face` by `d` — [`offset_edge_plans_for_tests`]'s plans, read for
/// the description and carrier each edge would be stored with rather
/// than for its verdict.
///
/// # Panics
///
/// As [`offset_edge_plans_for_tests`].
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[doc(hidden)]
#[allow(clippy::type_complexity)]
pub fn offset_edge_specs_for_tests<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(EdgeKey, Result<EdgeCurveSpec<T>, ReplaceFaceError<T>>)> {
    planned_edges(body, face, d, tol, allowance)
        .into_iter()
        .map(|(edge, plan)| (edge, plan.map(|p| p.spec)))
        .collect()
}

/// **Each boundary edge's planned verdict** for moving the non-cone
/// charts `moves` together, each its faces and its distance: the
/// simultaneous door's mint and `plan_edge` over every chart's boundary,
/// one entry per edge in the door's order, read as
/// [`offset_edge_plans_for_tests`] reads one face's. A row about one
/// edge of a solid moved whole reads it here rather than behind
/// whichever edge or corner the door answers first.
///
/// # Panics
///
/// As [`offset_edge_plans_for_tests`], for any chart of `moves`.
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[doc(hidden)]
#[allow(clippy::type_complexity)]
pub fn offset_charts_edge_plans_for_tests<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    moves: &[(&[FaceKey], T)],
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(
    EdgeKey,
    Result<Option<ReplaceFaceError<T>>, ReplaceFaceError<T>>,
)> {
    planned_charts(body, moves, tol, allowance)
        .into_iter()
        .map(|(edge, plan)| (edge, plan.map(|p| p.refused)))
        .collect()
}

#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[allow(clippy::type_complexity)]
fn planned_edges<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(EdgeKey, Result<EdgePlan<T>, ReplaceFaceError<T>>)> {
    planned_charts(body, &[(&[face], d)], tol, allowance)
}

#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[allow(clippy::panic, clippy::expect_used, clippy::type_complexity)]
fn planned_charts<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    moves: &[(&[FaceKey], T)],
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(EdgeKey, Result<EdgePlan<T>, ReplaceFaceError<T>>)> {
    let band = Band::linear(tol).expect("the witness band");
    let charts: Vec<MovedChart<'_, T>> = moves
        .iter()
        .map(|&(faces, d)| {
            let face = faces[0];
            let view = body.proven_face(face);
            let old_key = view.record().surface;
            let old_surface = view.surface().expect("the face is described").clone();
            assert!(
                !matches!(old_surface, Surface::Cone(_)),
                "a cone's nappe and apex window are the door's"
            );
            let (new_slot, _) = mint_offset(
                face,
                &old_surface,
                d,
                band,
                tol,
                allowance,
                <T as crate::props::AtRestPolicy>::offset_fit_lane(),
            )
            .unwrap_or_else(|e| panic!("the offset mints: {e}"));
            MovedChart {
                faces,
                old_key,
                shift: apex_shift(&old_surface, d),
                old_surface,
                new_slot,
                nappe: Nappe::Opening,
                d,
            }
        })
        .collect();
    // The doors' gates, which this hook does not run: a moved chart's
    // slot is found by its `old_key` ([`chart_slots`]), so two moves on one
    // key would leave the second unread. The public doors refuse them
    // as `TogetherFaceRepeated` (one face named twice) or
    // `SharedSurfaceKey` (two faces of one surface split across moves).
    for (i, chart) in charts.iter().enumerate() {
        assert!(
            charts[..i].iter().all(|c| c.old_key != chart.old_key),
            "two moves on one surface key, which the public doors refuse \
             (TogetherFaceRepeated for one face named twice, SharedSurfaceKey for two faces of one surface split across moves)"
        );
    }
    let boundary = charts_boundary(body, &charts);
    let walls = wall_charts::<T>(body, charts.len());
    let slots = chart_slots(&charts);
    let pairs = pair_sections(body, &boundary, (&charts, &slots));
    boundary
        .into_iter()
        .map(|edge| {
            let plan = plan_edge(
                body,
                edge,
                (&charts, &slots),
                band,
                tol,
                (
                    crate::offset_derive::section_marches(&pairs),
                    walls.as_ref(),
                ),
                ReadOver::about_the_edge(LongLoops::WholeFirst),
            );
            (edge, plan)
        })
        .collect()
}

/// **The lever each derived spline section hands its corners' roots**
/// for moving one non-cone `face` by `d`: every boundary edge the move
/// derives, once, with its planned carrier and the arm the spline lane
/// reads off the span [`incident_edges`] gives it ([`corner_arm`]). An
/// analytic carrier's root reads no such arm: it is levered at the
/// span's reach from each point its sine is read at
/// ([`crate::offset_derive::analytic_root`]).
///
/// # Panics
///
/// As [`offset_edge_plans_for_tests`], and where an edge's plan refuses.
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
#[doc(hidden)]
#[allow(clippy::panic, clippy::expect_used)]
pub fn offset_corner_arms_for_tests<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
) -> Vec<(EdgeKey, Curve3<T>, T)> {
    let band = Band::linear(tol).expect("the witness band");
    let view = body.proven_face(face);
    let old_key = view.record().surface;
    let old_surface = view.surface().expect("the face is described").clone();
    let (new_slot, _) = mint_offset(
        face,
        &old_surface,
        d,
        band,
        tol,
        allowance,
        <T as crate::props::AtRestPolicy>::offset_fit_lane(),
    )
    .unwrap_or_else(|e| panic!("the offset mints: {e}"));
    let faces = [face];
    let chart = MovedChart {
        faces: &faces,
        old_key,
        shift: apex_shift(&old_surface, d),
        old_surface,
        new_slot,
        nappe: Nappe::Opening,
        d,
    };
    let boundary = group_boundary(body, &faces);
    let walls = wall_charts::<T>(body, 1);
    let charts = core::slice::from_ref(&chart);
    let slots = chart_slots(charts);
    let pairs = pair_sections(body, &boundary, (charts, &slots));
    let plans: Vec<EdgePlan<T>> = boundary
        .iter()
        .map(|&edge| {
            plan_edge(
                body,
                edge,
                (charts, &slots),
                band,
                tol,
                (
                    crate::offset_derive::section_marches(&pairs),
                    walls.as_ref(),
                ),
                ReadOver::about_the_edge(LongLoops::WholeFirst),
            )
            .unwrap_or_else(|e| panic!("{edge:?} plans: {e}"))
        })
        .collect();
    let mut keys: Vec<VertexKey> = Vec::new();
    for plan in &plans {
        for v in [plan.start, plan.end] {
            if !keys.contains(&v) {
                keys.push(v);
            }
        }
    }
    let mut out: Vec<(EdgeKey, Curve3<T>, T)> = Vec::new();
    for group in group_by_point(body, keys) {
        let old_point = body.resolve_vertex_point(group[0], crate::live::Proven);
        let incident = incident_edges(body, &plans, &boundary, &group, old_point)
            .unwrap_or_else(|e| panic!("the corner's edges read: {e}"));
        for inc in incident.into_iter().filter(|i| i.made.derived()) {
            if !out.iter().any(|(e, ..)| *e == inc.edge) {
                let arm = corner_arm(&inc.carrier, inc.span.0, inc.span.1).length();
                out.push((inc.edge, inc.carrier, arm));
            }
        }
    }
    out
}

/// What a public offset door did to the body's topology: the joins it
/// ended with ([`Body::join_edges`](crate::construction::Construct::join_edges), `docs/DESIGN.md`, maximal edges),
/// in the order made, each killed `vertex` and `gone` edge held by
/// `kept`. Empty where the moved body held no joinable vertex.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OffsetOutcome {
    /// The joins, in the order made.
    pub joins: Vec<crate::EdgeJoin>,
    /// The least work factor at which the door would have moved the body
    /// ([`WorkNeed`]).
    pub need: WorkNeed,
    /// What each cell of the moved body, as the joins found it, is of the
    /// body before ([`MovedCells`]): the identity but where the move
    /// parted a round wall anew.
    pub moved: MovedCells,
    /// The moved body's geometry before the door wrote
    /// ([`crate::SourceGeometry`]): a record lands unread only on images
    /// that hold it. Empty on an outcome no door made, and every record
    /// is then read.
    source: crate::SourceGeometry,
}

impl OffsetOutcome {
    /// The outcome of a door that wrote over `source` and `moved` the
    /// body.
    pub(crate) fn of(source: crate::SourceGeometry, moved: StagedMove) -> Self {
        let StagedMove { joins, need, moved } = moved;
        Self {
            joins,
            need,
            moved,
            source,
        }
    }

    /// `records`, the moved body's before the door, carried onto
    /// `result`, the body after it, through [`Self::lineage`]
    /// ([`crate::ContactRecords::carried_through`], at `band` through `region`).
    ///
    /// # Errors
    ///
    /// As [`crate::ContactRecords::carried_through`].
    pub fn carry_contacts<T: crate::props::AtRestPolicy>(
        &self,
        records: &crate::ContactRecords,
        result: &Body<T>,
        band: Band,
        region: Option<T::RegionLane>,
    ) -> Result<crate::ContactRecords, crate::CarryRefusal> {
        records.carried_through(0, &self.lineage(), result, band, region)
    }

    /// **What the door made of each cell** (D1): what [`Self::moved`]
    /// says, which is every cell under its own key where it is the
    /// identity, read through the joins. It writes new geometry under kept keys,
    /// so the lineage carries the body's geometry from before it wrote
    /// ([`crate::Lineage::from_source`]).
    #[must_use]
    pub fn lineage(&self) -> crate::Lineage {
        self.moved
            .state(crate::Lineage::new())
            .from_source(self.source.clone())
            .through_joins(&self.joins)
    }
}

/// **What a staged offset hands back beside the body it moved.**
#[derive(Debug)]
pub(crate) struct StagedMove {
    /// The joins it ended with, in the order made.
    pub(crate) joins: Vec<crate::EdgeJoin>,
    /// What its questions needed together.
    pub(crate) need: WorkNeed,
    /// What each cell of the moved body is of the body before it, as it was
    /// before the joins.
    pub(crate) moved: MovedCells,
}

impl StagedMove {
    /// A move that **asked no question the work factor reaches**, which
    /// the caller claims by calling this: a door that comes to ask one
    /// joins its need instead ([`WorkNeed::and`]). `moved` is what each cell
    /// was.
    pub(crate) fn asking_nothing_of_the_factor(
        joins: Vec<crate::EdgeJoin>,
        moved: MovedCells,
    ) -> Self {
        Self {
            joins,
            need: WorkNeed::ONE,
            moved,
        }
    }
}

/// **What comes after a staged move**, said by whoever asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Then {
    /// Nothing: the body is the caller's own, as a public door hands it back.
    Done,
    /// [`crate::cuts`] lays the cuts that it took off again on what comes
    /// back, and adopts that in its turn.
    CutsAreLaid,
    /// A shell builds on what comes back: it keys its names by the moved
    /// body's cells, so it joins later, and how its walls stand is its own
    /// question
    /// (`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`).
    Shell,
}

/// **`staged` becomes `body`: the one place where an offset door's move is
/// adopted.** A body that is [`Then::Done`] is joined first, and its faces are
/// read against each other ([`crate::faces_moved_apart`]), so no route to a
/// public door leaves the reading out. `cells` is what each cell of `staged`
/// is of `body`, and `within` the vertices that the door may join.
///
/// # Errors
///
/// [`ReplaceFaceError::Join`], and [`ReplaceFaceError::MovedFacesMeet`] and
/// [`ReplaceFaceError::MovedFacesUnread`], which name faces of `body`. `body` is then as it was.
pub(crate) fn adopt_moved<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (mut staged, cells): (Body<T>, &crate::MovedCells),
    then: Then,
    tol: Tol,
    within: &dyn Fn(VertexKey) -> bool,
) -> Result<Vec<crate::EdgeJoin>, ReplaceFaceError<T>> {
    use crate::faces_moved_apart::HowFacesMeet;
    let joins = match then {
        Then::Done => {
            let joins = staged_join(&mut staged, tol, within)?;
            let band = Band::linear(tol).map_err(|error| ReplaceFaceError::Band { error })?;
            T::offset_faces_apart(body, &staged, cells, band, tol).map_err(|found| {
                let [face, other] = found.faces.map(|f| cells.face(f));
                match found.how {
                    HowFacesMeet::PassedUnread => {
                        ReplaceFaceError::MovedFacesUnread { face, other }
                    }
                    _ => ReplaceFaceError::MovedFacesMeet { face, other },
                }
            })?;
            joins
        }
        Then::CutsAreLaid | Then::Shell => Vec::new(),
    };
    body.adopt(staged);
    Ok(joins)
}

/// The join an offset door ends with, on its staged
/// body before it is adopted, over the vertices `within` holds: the
/// door's own scope, so a vertex of an entity the call does not write
/// is neither joined nor read ([`Body::join_edges_within`](crate::construction::Construct::join_edges_within)). The
/// staging is the door's, so a refusal discards the half-joined clone
/// with it.
pub(crate) fn staged_join<T: Decide + crate::props::AtRestPolicy>(
    staged: &mut Body<T>,
    tol: Tol,
    within: &dyn Fn(crate::VertexKey) -> bool,
) -> Result<Vec<crate::EdgeJoin>, ReplaceFaceError<T>> {
    let band = Band::linear(tol).map_err(|error| ReplaceFaceError::Band { error })?;
    staged
        .join_edges_within(band, tol, within)
        .map_err(|refusal| ReplaceFaceError::Join {
            refusal: crate::JoinRefusal::of(&refusal),
        })
}

/// [`replace_faces_offset`], ending as `then` says.
pub(crate) fn replace_faces_offset_staged<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    faces: &[FaceKey],
    d: T,
    tol: Tol,
    allowance: WorkAllowance,
    then: Then,
) -> Result<StagedMove, ReplaceFaceError<T>> {
    // The one band every decision classifies at, derived from the same
    // witness the fit door reads.
    let band = Band::linear(tol).map_err(|error| ReplaceFaceError::Band { error })?;
    offset_charts_staged(body, &[(faces, d)], band, tol, allowance, then)
}

/// One chart the door moves, resolved and minted before anything is
/// written.
pub(crate) struct MovedChart<'a, T: Real> {
    /// Its wearers.
    faces: &'a [FaceKey],
    old_key: SurfaceKey,
    old_surface: Surface<T>,
    /// The slot the chart moves onto, with its certificate where it is
    /// an approximating one ([`MovedChart::new_surface`] is its surface).
    new_slot: crate::geometry::Described<T>,
    nappe: Nappe,
    /// The offset in the mint's convention: the caller's number turned
    /// by the chart's nappe.
    d: T,
    /// The cone's parameter shift ([`apex_shift`]); zero on every other kind.
    shift: T,
}

impl<T: Real> MovedChart<'_, T> {
    /// The surface the chart moves onto.
    fn new_surface(&self) -> &Surface<T> {
        self.new_slot.surface()
    }

    /// The same chart, worn by `faces`.
    fn worn_by<'b>(&self, faces: &'b [FaceKey]) -> MovedChart<'b, T> {
        MovedChart {
            faces,
            old_key: self.old_key,
            old_surface: self.old_surface.clone(),
            new_slot: self.new_slot.clone(),
            nappe: self.nappe,
            d: self.d,
            shift: self.shift,
        }
    }
}

/// **The operation's wall slots** ([`crate::offset_derive::WallCharts`]):
/// one per moved chart and one per surface of `body`, where the scalar
/// has a section lane to mint into them; `None` at any other scalar.
fn wall_charts<'s, T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    moved: usize,
) -> Option<crate::offset_derive::WallCharts<'s>> {
    T::section_lane().map(|_| {
        crate::offset_derive::WallCharts::new(moved, body.described_surfaces().map(|(key, _)| key))
    })
}

/// The moved chart wearing `key`, if one does.
fn moved_of<'c, 'a, T: Real>(
    charts: &'c [MovedChart<'a, T>],
    key: SurfaceKey,
) -> Option<&'c MovedChart<'a, T>> {
    charts.iter().find(|c| c.old_key == key)
}

/// Each moved chart's slot among the operation's charts, by the key it
/// wears, built once per call. The first chart on a key keeps it, as `find` would; the
/// doors refuse two moves on one key before this is built.
type ChartSlots = BTreeMap<SurfaceKey, usize>;

fn chart_slots<T: Real>(charts: &[MovedChart<'_, T>]) -> ChartSlots {
    let mut slots = ChartSlots::new();
    for (slot, chart) in charts.iter().enumerate() {
        slots.entry(chart.old_key).or_insert(slot);
    }
    slots
}

/// The surface `key` names, as the operation leaves it.
fn as_moved<'s, T: Real>(
    body: &'s Body<T>,
    (charts, slots): (&'s [MovedChart<'_, T>], &ChartSlots),
    key: SurfaceKey,
) -> Option<&'s Surface<T>> {
    let chart = slots.get(&key).and_then(|&slot| charts.get(slot));
    chart.map_or_else(|| body.get_surface(key).ok(), |c| Some(c.new_surface()))
}

/// **The operation's slots for the sections its edges march**
/// ([`crate::offset_derive::PairSections`]): each `boundary` edge's pair,
/// where both its surfaces as moved are analytic.
fn pair_sections<T: Decide>(
    body: &Body<T>,
    boundary: &[EdgeKey],
    (charts, slots): (&[MovedChart<'_, T>], &ChartSlots),
) -> crate::offset_derive::PairSections<T> {
    let analytic = |key| as_moved(body, (charts, slots), key).is_some_and(geom_brep::is_analytic);
    crate::offset_derive::PairSections::new(boundary.iter().filter_map(|&edge| {
        let sides = edge_side_keys(body, edge, body.proven_edge(edge).record());
        (sides[0] != sides[1] && sides.into_iter().all(analytic)).then_some(sides)
    }))
}

/// Every moved chart's boundary edges, each once, in chart order and
/// then each group's own walk order ([`group_boundary`]): the edges the
/// door plans.
fn charts_boundary<T: Decide>(body: &Body<T>, charts: &[MovedChart<'_, T>]) -> Vec<EdgeKey> {
    let mut boundary: Vec<EdgeKey> = Vec::new();
    let mut planned = std::collections::BTreeSet::new();
    for chart in charts {
        for edge in group_boundary(body, chart.faces) {
            if planned.insert(edge) {
                boundary.push(edge);
            }
        }
    }
    boundary
}

/// The translation that the move of `charts` gives `line`, a straight cut on
/// the chart `key` through the point `at`: `None` where it moves no straight
/// line of that chart by one.
fn carried<T: Decide>(
    charts: &[MovedChart<'_, T>],
    key: SurfaceKey,
    line: &geom::Line<T>,
    at: Point3<T>,
    band: Band,
) -> Option<Vec3<T>> {
    let Some(chart) = moved_of(charts, key) else {
        return Some(Vec3::zero());
    };
    line_carried(&chart.old_surface, (chart.nappe, chart.d), line, at, band)
}

/// The translation that offsetting `old` by `d`, on `nappe` and as its mint
/// takes it, gives `line`, a straight line on it through the point `at`:
/// `None` where it moves none by one.
pub(crate) fn line_carried<T: Decide>(
    old: &Surface<T>,
    (nappe, d): (Nappe, T),
    line: &geom::Line<T>,
    at: Point3<T>,
    band: Band,
) -> Option<Vec3<T>> {
    let line = Curve3::Line(*line);
    transport_curve(old, nappe, d, &line, at, band)
        .ok()
        .flatten()?
        .1
}

/// **The offset door's one body**: every chart `moves` names — its
/// wearers and its signed distance — moved AT ONCE, every new surface
/// minted before any edge is planned. An edge between a moved chart and
/// a held one, or between two moved charts, is planned against the
/// moved surfaces on both sides ([`plan_edge`]), and every moved corner
/// is solved against every surface meeting it as moved
/// ([`solve_corners`]). One move is [`replace_faces_offset`]; every
/// chart of a solid is [`crate::offset_surfaces_together`].
pub(crate) fn offset_charts_staged<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    moves: &[(&[FaceKey], T)],
    band: Band,
    tol: Tol,
    allowance: WorkAllowance,
    then: Then,
) -> Result<StagedMove, ReplaceFaceError<T>> {
    // ---- Decide: the groups. ----
    if moves.is_empty() {
        return Err(ReplaceFaceError::EmptyGroup);
    }
    let mut solids: Vec<SolidKey> = Vec::new();
    for &(faces, _) in moves {
        let Some(&face) = faces.first() else {
            return Err(ReplaceFaceError::EmptyGroup);
        };
        let old_key = body
            .get_face(face)
            .ok_or(ReplaceFaceError::StaleFace { face })?
            .surface;
        for &member in &faces[1..] {
            let data = body
                .get_face(member)
                .ok_or(ReplaceFaceError::StaleFace { face: member })?;
            if data.surface != old_key {
                return Err(ReplaceFaceError::GroupChartsDiffer {
                    face,
                    other: member,
                });
            }
        }
        // The group must be the WHOLE group within its solids: a wearer
        // left behind there could share an edge with a re-keyed one.
        // Every member resolved above; its `shell` is a link of its record.
        for &member in faces {
            let shell = proven(&body.faces, member, EntityId::Face).shell;
            let solid = linked(
                &body.shells,
                shell,
                EntityId::Shell,
                EntityId::Face(member),
                "shell",
            )
            .solid;
            if !solids.contains(&solid) {
                solids.push(solid);
            }
        }
    }
    let scope = crate::offset_together::Scope::of_solids(body, &solids).faces_in_scope();
    let all: Vec<FaceKey> = moves
        .iter()
        .flat_map(|(faces, _)| *faces)
        .copied()
        .collect();
    supports_no_blend(body, &all)?;
    let groups = ChartGroups::within(body, scope).unwrap_or_else(|face| {
        unreachable!("{face:?}, walked out of its solid's shells, resolved in that walk")
    });
    let mut charts: Vec<MovedChart<'_, T>> = Vec::with_capacity(moves.len());
    let mut need = WorkNeed::ONE;
    for &(faces, d) in moves {
        let face = faces[0];
        let view = body.proven_face(face);
        let old_key = view.record().surface;
        if let Some(&other) = groups.of(old_key).iter().find(|k| !faces.contains(k)) {
            return Err(ReplaceFaceError::SharedSurfaceKey { face, other });
        }
        let old_surface = view
            .surface()
            .map_err(|_| ReplaceFaceError::PendingSurface { face })?
            .clone();
        // Below this line `d` is the mint's own convention, not the door's.
        let (nappe, d) = crate::offset_nappe::as_minted(body, faces, d, band)?;
        let nappe = nappe.unwrap_or(Nappe::Opening);
        let (new_slot, fit_need) = mint_offset(
            face,
            &old_surface,
            d,
            band,
            tol,
            allowance,
            <T as crate::props::AtRestPolicy>::offset_fit_lane(),
        )?;
        need = need.and(fit_need);

        // ---- Decide: the apex window (cones only). ----
        let shift = apex_shift(&old_surface, d);
        if let Surface::Cone(cone) = old_surface {
            let slide = geom_brep::ConeOffset::new(cone, d).slide();
            let (v_min, v_max) = group_cone_v_window(body, faces, &cone)
                .ok_or(ReplaceFaceError::ApexWindowUnknown { face })?;
            // The nappe decides which end of the window is the one
            // nearest the apex; the window decides whether that end has
            // CLEARED the apex. One predicate, on the near end alone,
            // and a window that has not cleared it (because it
            // straddles, touches, or carries a face of the other nappe)
            // is refused before the collapse margin is taken.
            let esc = |source| ReplaceFaceError::Escalated { source };
            let (v_near, sense) = match nappe {
                Nappe::Opening => (v_min, T::one()),
                Nappe::Mirror => (v_max, -T::one()),
            };
            // question-mark: not-a-search — every move's apex nappe is needed.
            match decide(ReplaceFaceRead::ApexNappe, Margin::of(v_near * sense), band)
                .map_err(|e| esc(e.erased()))?
            {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => {
                    return Err(ReplaceFaceError::ApexWindow {
                        face,
                        v_min,
                        v_max,
                        slide,
                    });
                }
            }
            // `inf(v-window) + d·cot α > 0` on the opening nappe, and its
            // mirror on the other — one margin, signed by the nappe.
            let realized = (v_near + slide) * sense;
            // question-mark: not-a-search — every move's apex window is needed.
            match decide(ReplaceFaceRead::ApexWindow, Margin::of(realized), band)
                .map_err(|e| esc(e.erased()))?
            {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => {
                    return Err(ReplaceFaceError::ApexWindow {
                        face,
                        v_min,
                        v_max,
                        slide,
                    });
                }
            }
        }
        charts.push(MovedChart {
            faces,
            old_key,
            old_surface,
            new_slot,
            nappe,
            d,
            shift,
        });
    }
    // The body moves as it stands, and where the move refuses on a straight
    // cut of a round wall, with that line of cuts off ([`crate::cuts`]).
    let faces: Vec<FaceKey> = charts.iter().flat_map(|c| c.faces).copied().collect();
    let (joins, moved) = crate::cuts::move_past_cuts(
        body,
        ("offset_charts_staged", &faces),
        |_, key, line, at| Ok(carried(&charts, key, line, at, band)),
        |body, taken, then| {
            let Some(taken) = taken else {
                return move_charts(body, &charts, (band, tol), then);
            };
            let left: Vec<Vec<FaceKey>> = charts.iter().map(|c| taken.standing(c.faces)).collect();
            let left: Vec<MovedChart<'_, T>> = charts
                .iter()
                .zip(&left)
                .map(|(chart, faces)| chart.worn_by(faces))
                .collect();
            move_charts(body, &left, (band, tol), then)
        },
        (band, tol),
        then,
    )?;
    Ok(StagedMove { joins, need, moved })
}

/// **Every chart of `charts` moved at once on a clone of `body`**, which is
/// adopted where the move goes through: the joins it ended with, where `then`
/// asks for them.
///
/// A loop much longer than the edges on it is read near them first, which is
/// far less work ([`read_across`]). A move that refuses with one read so is made
/// again with the whole of each section read first, and what that says is the
/// answer: **no refusal rests on the shorter reading**, whatever it names.
fn move_charts<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    charts: &[MovedChart<'_, T>],
    (band, tol): (Band, Tol),
    then: Then,
) -> Result<Vec<crate::EdgeJoin>, ReplaceFaceError<T>> {
    let read_near = core::cell::Cell::new(false);
    let near_first = LongLoops::NearFirst(&read_near);
    match move_charts_reading(body, charts, (band, tol), then, near_first) {
        Err(_) if read_near.get() => {
            move_charts_reading(body, charts, (band, tol), then, LongLoops::WholeFirst)
        }
        moved => moved,
    }
}

/// [`move_charts`], a long loop read as `long` says. `body` is as it was where
/// it refuses.
fn move_charts_reading<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    charts: &[MovedChart<'_, T>],
    (band, tol): (Band, Tol),
    then: Then,
    long: LongLoops<'_>,
) -> Result<Vec<crate::EdgeJoin>, ReplaceFaceError<T>> {
    // ---- Decide: the boundary plan. ----
    let boundary = charts_boundary(body, charts);
    // Each wall's chart is minted at most once for all its edges, and each
    // pair's section is marched at most once for them.
    let walls = wall_charts::<T>(body, charts.len());
    let slots = chart_slots(charts);
    let pairs = pair_sections(body, &boundary, (charts, &slots));
    let planned = |edge, wider| {
        plan_edge(
            body,
            edge,
            (charts, &slots),
            band,
            tol,
            (
                crate::offset_derive::section_marches(&pairs),
                walls.as_ref(),
            ),
            ReadOver { wider, long },
        )
    };
    let mut plans: Vec<EdgePlan<T>> = Vec::with_capacity(boundary.len());
    for &edge in &boundary {
        plans.push(planned(edge, None)?);
    }

    // ---- Decide: where each moved corner lands, and the agreement. ----
    let mut keys: Vec<VertexKey> = Vec::new();
    for plan in &plans {
        for v in [plan.start, plan.end] {
            if !keys.contains(&v) {
                keys.push(v);
            }
        }
    }
    let moving: Vec<MovedSurface<'_, T>> = charts
        .iter()
        .map(|c| MovedSurface {
            key: c.old_key,
            to: c.new_surface(),
            by: c.d,
            offset_from: Some(&c.old_surface),
        })
        .collect();
    let corners = solve_corners(
        body,
        &plans,
        &boundary,
        keys,
        &moving,
        band,
        tol,
        T::section_lane(),
    )?;
    let surface_of = |key: SurfaceKey| surface_after(body, charts, key);
    let moved = corners.moved_points();
    let vertex_groups = corners.groups.clone();
    let wall = |key| as_moved(body, (charts, &slots), key);
    let loops: Vec<Option<OnLoop<'_, T>>> = plans
        .iter()
        .map(|plan| on_loop(body, plan, &plans, &moved, wall))
        .collect();
    for (plan, on_loop) in plans.iter_mut().zip(&loops) {
        let rooted = |v| corners.rooted.contains(&v);
        if plan.ends.is_none() {
            end_derived(
                plan,
                on_loop.as_ref(),
                (&moved, planned),
                |plan| {
                    let sides = plan.sides.map(surface_of);
                    between_its_corners(body, plan, &corners, &moved, sides, band);
                },
                (band, tol),
                T::spline_foot(),
            )?;
        } else if rooted(plan.start) || rooted(plan.end) {
            // A transported edge whose corner a root placed ends there.
            let seeds = (plan.spec.param_start, plan.spec.param_end);
            read_ends(plan, &moved, Some(seeds), band, tol, T::spline_foot())?;
        }
        let spec = &plan.spec;
        corners_in_order(
            body,
            plan.edge,
            (&spec.carrier, (spec.param_start, spec.param_end)),
            |v| moved.get(&v).copied(),
            band,
        )?;
    }
    // The corners of every edge are asked for their order first: where two
    // passed each other, an edge beside them can also have left its reading,
    // and the refusal is about the corners.
    for plan in &mut plans {
        if let Some(refused) = plan.refused.take() {
            return Err(refused);
        }
        read_over_its_span(plan, band)?;
    }
    // ---- Decide: the apex window again, on the boundary as derived. ----
    // The window above shifts the face's old rims by the action's own
    // shift, which is where a TRANSPORTED rim lands. A derived rim is a
    // section with a neighbour and lands where that surface puts it,
    // so the window is read again off the moved cone and the carriers
    // the face now has: its near end must still clear the moved apex.
    for chart in charts {
        let Surface::Cone(cone) = chart.new_surface() else {
            continue;
        };
        let face = chart.faces[0];
        let own = group_boundary(body, chart.faces);
        let mut window: Option<(T, T)> = None;
        for plan in plans.iter().filter(|p| own.contains(&p.edge)) {
            let (lo, hi) = cone_v_range(
                &plan.spec.carrier,
                plan.spec.param_start,
                plan.spec.param_end,
                cone,
            );
            window = Some(match window {
                None => (lo, hi),
                Some((a, b)) => (a.min(lo), b.max(hi)),
            });
        }
        let (v_min, v_max) = window.ok_or(ReplaceFaceError::ApexWindowUnknown { face })?;
        let (v_near, sense) = match chart.nappe {
            Nappe::Opening => (v_min, T::one()),
            Nappe::Mirror => (v_max, -T::one()),
        };
        let inside = Margin::of(v_near * sense);
        let esc = |source| ReplaceFaceError::Escalated { source };
        // question-mark: not-a-search — every move's apex window is needed.
        match decide(ReplaceFaceRead::ApexWindow, inside, band).map_err(|e| esc(e.erased()))? {
            Sign::Positive => {}
            // Stated from the base's apex, as the gate above states it: the
            // moved window less the slide.
            Sign::Zero | Sign::Negative => {
                let slide = geom_brep::ConeOffset::new(*cone, chart.d).slide();
                return Err(ReplaceFaceError::ApexWindow {
                    face,
                    v_min: v_min - slide,
                    v_max: v_max - slide,
                    slide,
                });
            }
        }
    }

    // ---- Decide: the incident edges that only need re-anchoring. ----
    let anchored = plan_reanchors(body, &boundary, &corners, band, tol, T::spline_foot())?;

    // ---- Mutation, on a clone (infallible decisions are done). ----
    //
    // The clone is under a surgery scope for the whole of it: the
    // setters below are this door's operator sequence, and the door's
    // whole-body check is the tier-2 gate the clone is adopted on.
    let mut staged = body.clone();
    let mut work = staged.begin_surgery();
    // Each group moves onto one new chart: it wore one surface before
    // and wears one after, which is what keeps its shared seams
    // describable, and a plan's old key stands for that chart.
    let mut recharts: Vec<Rechart<T>> = Vec::with_capacity(charts.len());
    for chart in charts {
        recharts.push(offset_rechart(
            &work,
            SurfaceSlot::of(chart.new_slot.clone()),
            chart.faces,
        )?);
    }
    let specs: Vec<(EdgeKey, Redescription<T>)> = plans
        .into_iter()
        .map(|plan| (plan.edge, Redescription::TakesCurve(plan.spec)))
        .collect();
    // The edges this call rewrites. A vertex neither of whose edges is
    // one of them stands as the operand stated it, and is not this
    // call's to join, so these edges' ends are every vertex the closing
    // join reads.
    let written: Vec<EdgeKey> = specs
        .iter()
        .map(|(e, _)| *e)
        .chain(anchored.iter().map(|(e, _, _)| *e))
        .collect();
    move_points_then_rechart(&mut work, &vertex_groups, recharts, &specs, tol)?;
    drop_rows_at(&mut work, |v| moved.contains_key(&v));
    reanchor(&mut work, anchored, tol)?;
    work.close_gated("offset_charts_staged")
        .map_err(|errors| ReplaceFaceError::ResultNotClosed { errors })?;
    moved_boundary_holds(&staged, written.iter().copied(), band)?;
    let ends: std::collections::BTreeSet<crate::VertexKey> = written
        .iter()
        .filter_map(|&e| staged.get_edge(e))
        .flat_map(|e| [e.he_plus, e.he_minus])
        .filter_map(|h| staged.get_half_edge(h).map(|h| h.start))
        .collect();
    let cells = crate::MovedCells::default();
    adopt_moved(body, (staged, &cells), then, tol, &|v| ends.contains(&v))
}

/// The offset surface for `old`: the analytic mint, or the fit door's
/// certified `Approx` where the kind is not closed under offset. Beside
/// it, the work factor that minting it needed.
///
/// `offset_fit` is that door ([`geom_brep::OffsetFitLane`]), handed in
/// as a parameter; what a `None` means is
/// [`crate::AtRestPolicy::offset_fit_lane`]'s subject. `None` is not a
/// pass — a caller that cannot mint the offset refuses with
/// [`ReplaceFaceError::ApproxLaneUnsupported`].
// `band` is the one [`replace_faces_offset`] derived from `tol`: the
// analytic arm classifies at it, and the fit door re-derives the same
// band from the witness it is handed.
fn mint_offset<T: Decide>(
    face: FaceKey,
    old: &Surface<T>,
    d: T,
    band: Band,
    tol: Tol,
    allowance: WorkAllowance,
    offset_fit: Option<impl geom_brep::OffsetFitLaneOf<T>>,
) -> Result<(crate::geometry::Described<T>, WorkNeed), ReplaceFaceError<T>> {
    if let Surface::Nurbs(base) = old {
        let Some(lane) = offset_fit else {
            return Err(ReplaceFaceError::ApproxLaneUnsupported {
                face,
                scalar: T::NAME,
            });
        };
        let fit = |error| ReplaceFaceError::Fit { face, error };
        let (spec, need) = lane
            .fit_spec(Arc::clone(base), d, tol, allowance)
            .map_err(fit)?;
        let slot = crate::geometry::Described::certify_by(spec, |description, net, window| {
            lane.minted(description, net, window, tol)
        })
        .map_err(fit)?;
        return Ok((slot, need));
    }
    // `d` is `geom_brep::offset_surface`'s own convention here, turned
    // at the door by the face's nappe (`crate::offset_nappe`) — the
    // mint is nappe-blind by contract and this call does not re-read it.
    let surface = geom_brep::offset_surface(old, d, band)
        .map_err(|error| ReplaceFaceError::Offset { face, error })?;
    Ok((exact_offset(face, surface)?, WorkNeed::ONE))
}

/// The plain slot of `face`'s exact offset `surface`. An approximating
/// surface is no exact offset: it is refused as the offset door refuses
/// one ([`geom_brep::no_offset_of`]).
///
/// # Errors
///
/// [`ReplaceFaceError::Offset`] for an approximating `surface`.
pub(crate) fn exact_offset<T: Real>(
    face: FaceKey,
    surface: Surface<T>,
) -> Result<crate::geometry::Described<T>, ReplaceFaceError<T>> {
    if let Surface::Approx(a) = &surface {
        return Err(ReplaceFaceError::Offset {
            face,
            error: geom_brep::no_offset_of(a),
        });
    }
    crate::geometry::Described::plain(surface).map_err(|crate::UncertifiedApprox| {
        unreachable!("an approximating surface is refused above")
    })
}

/// **Whether the arm serves this pose** at the C5 gate: the moved
/// surface against the untouched one, read over the edge's region
/// ([`geom_brep::Reach::Region`]). Every arm is levered by the region's
/// cover, never by a ball around the edge: a looser lever decides an
/// in-band pose as served ([`geom_brep::intersect::route_pose`]).
fn pose_route<T: Decide>(
    moved: &Surface<T>,
    other: &Surface<T>,
    reach: &geom_brep::Reach<T>,
    band: Band,
) -> Result<geom_brep::intersect::PairRoute, geom_brep::SectionError> {
    geom_brep::intersect::route_pose(moved, other, reach, band)
}

/// **An edge's region as a reach**: its cover ([`region_cover`]).
///
/// # Panics
///
/// As [`region_cover`].
pub(crate) fn region_reach<T: Real>(
    edge: EdgeKey,
    cover: Result<geom::cover::Cover<T>, crate::cover::EdgeUncovered>,
) -> Result<geom_brep::Reach<T>, ReplaceFaceError<T>> {
    region_cover(edge, cover).map(geom_brep::Reach::Region)
}

/// **An edge's region**: its cover ([`crate::cover::edge_cover`]
/// of an edge with a certified curve, or [`crate::cover::arc_cover`] of
/// a moved carrier over its span), or the refusal naming `edge`
/// ([`ReplaceFaceError::EdgeUncovered`]).
///
/// # Panics
///
/// On [`crate::cover::EdgeUncovered::Scaffold`]: every caller reads a
/// certified curve or a carrier, so scaffolding here is a kernel bug.
pub(crate) fn region_cover<T: Real>(
    edge: EdgeKey,
    cover: Result<geom::cover::Cover<T>, crate::cover::EdgeUncovered>,
) -> Result<geom::cover::Cover<T>, ReplaceFaceError<T>> {
    match cover {
        Ok(cover) => Ok(cover),
        Err(crate::cover::EdgeUncovered::Scaffold) => {
            unreachable!("{edge:?}: a certified curve's cover refused as scaffolding")
        }
        Err(source) => Err(ReplaceFaceError::EdgeUncovered { edge, source }),
    }
}

/// The cone offset's `v` shift ([`geom_brep::ConeOffset::shift`]); zero on
/// every other kind (no other chart's parameterization moves under offset).
fn apex_shift<T: Real>(old: &Surface<T>, d: T) -> T {
    match old {
        Surface::Cone(cone) => geom_brep::ConeOffset::new(*cone, d).shift(),
        _ => T::zero(),
    }
}

/// `face`'s `v`-window on a cone chart: the hull of its BOUNDARY
/// carriers' `v`-ranges.
///
/// Its `v` is the slant from the apex, an affine functional of position
/// on a cone ([`geom::Cone::slant_from_apex`] of `(p − held)·axis / cos α`),
/// so each carrier's range is closed form — endpoints for a line, centre ±
/// amplitude for a conic, the control net's own hull for a spline (the
/// convex-hull property). And a coordinate's extremes over a compact chart
/// region are attained on its boundary, so the hull of the boundary's ranges
/// IS the face's window. Nothing is sampled and nothing is padded.
///
/// `None` when the face has no boundary carrier to read.
fn group_cone_v_window<T: Decide>(
    body: &Body<T>,
    group: &[FaceKey],
    cone: &geom::Cone<T>,
) -> Option<(T, T)> {
    let mut window: Option<(T, T)> = None;
    for edge in group_boundary(body, group) {
        let edge_data = body.proven_edge(edge);
        let curve = edge_data.certified()?;
        let (t0, t1) = curve.params();
        let (lo, hi) = cone_v_range(curve.carrier(), t0, t1, cone);
        window = Some(match window {
            None => (lo, hi),
            Some((a, b)) => (a.min(lo), b.max(hi)),
        });
    }
    window
}

/// The `v`-range of one carrier on a cone chart (see
/// [`group_cone_v_window`]).
fn cone_v_range<T: Decide>(carrier: &Curve3<T>, t0: T, t1: T, cone: &geom::Cone<T>) -> (T, T) {
    let (held, axis, cos_a) = (cone.held_point(), cone.axis(), cone.slope().cos());
    let slant = |up: T| cone.slant_from_apex(up / cos_a);
    let v_of = |p: Point3<T>| slant((p - held).dot(axis));
    match carrier {
        // `v` is affine in `t`, so the endpoints are the extremes.
        Curve3::Line(_) => {
            let (a, b) = (v_of(carrier.eval(t0)), v_of(carrier.eval(t1)));
            (a.min(b), a.max(b))
        }
        // A conic's height along the axis is a first harmonic, read from
        // the point the conic stores ([`geom::Conic::height_along`]).
        // Taken over the FULL period, which is conservative on a sub-arc
        // and exact on a closed rim.
        Curve3::Circle(_) | Curve3::Ellipse(_) => {
            let Some(conic) = carrier.conic() else {
                unreachable!("a circle or an ellipse is a conic")
            };
            let (lo, hi) = conic.height_along(held, axis).extremes();
            (slant(lo), slant(hi))
        }
        // The convex-hull property: the image lies in the hull of the
        // control polygon, and an affine functional's range over a hull
        // is its range over the vertices.
        Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            let Some(net) = carrier.whole_net() else {
                unreachable!("a spline has a net");
            };
            let mut lo: Option<T> = None;
            let mut hi: Option<T> = None;
            for p in net.control() {
                let v = v_of(*p);
                lo = Some(lo.map_or(v, |x: T| x.min(v)));
                hi = Some(hi.map_or(v, |x: T| x.max(v)));
            }
            (lo.unwrap_or_else(T::zero), hi.unwrap_or_else(T::zero))
        }
        // A spiric lies on no cone, and this range is asked of a cone
        // face's own boundary edges — every one certified on its chart
        // at rest — so a spiric here is a kernel bug, not a body's.
        Curve3::Spiric { .. } => {
            unreachable!("cone_v_range: a spiric carrier bounds no cone face")
        }
    }
}

/// The group's boundary edges, in face-then-loop-then-cycle order,
/// each once — including the seams INTERNAL to the group, which move
/// with the chart exactly as its outer edges do. Every member resolved
/// at the door, and the walk from it reads links, so a miss panics
/// naming the record ([`crate::live::FaceView::half_edges`]).
#[track_caller]
pub(crate) fn group_boundary<T: geom_core::Decide>(
    body: &Body<T>,
    group: &[FaceKey],
) -> Vec<EdgeKey> {
    let mut out: Vec<EdgeKey> = Vec::new();
    for &face in group {
        for he in body.proven_face(face).half_edges() {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            if !out.contains(&edge) {
                out.push(edge);
            }
        }
    }
    out
}

/// The chart row an `IsoLine` image of `edge` on the chart `chart` runs
/// along: the axis it holds fixed, the value it holds it at, and its
/// span along the row over the edge's interval `(t0, t1)`. `None` for
/// any other image.
///
/// The held line is the image's structure ([`geom_brep::Pcurve::held_line`],
/// held to `IsoLine`s). The span's two ends are read by [`iso_row_span`]
/// from the lift of the loop the edge's half-edge on `chart` is a member
/// of, the first of its two half-edges that sits on `chart`.
///
/// **No lift**: where the edge has no half-edge on a face of `chart`, or
/// that face's loop has no lift to read ([`crate::pcurves::Lift::read`]
/// refuses: a member stores no image, or no element on the joint into
/// it), both ends are the image's own values. That is not a missing row
/// read as a present one: the row read is the DESCRIPTION's image, which
/// is at hand, and only the exactness of its ends is the lift's to add.
/// A body mid-offset, whose rows a caller has not minted, reads its
/// extracted row's span through the map, as every image whose ends no
/// mint stated did before an image stored none.
fn iso_image_row<T: Decide>(
    body: &Body<T>,
    edge: &crate::entity::Edge,
    chart: SurfaceKey,
    image: &geom_brep::Pcurve<T>,
    (t0, t1): (T, T),
) -> Option<(geom_brep::ChartAxis, T, (T, T))> {
    let geom_brep::Pcurve::IsoLine { line, .. } = *image else {
        return None;
    };
    let corners = [edge.he_plus, edge.he_minus]
        .into_iter()
        .find_map(|he| {
            let half = proven(&body.half_edges, he, EntityId::HalfEdge);
            let face = proven(&body.loops, half.parent_loop, EntityId::Loop).face;
            let record = proven(&body.faces, face, EntityId::Face);
            if record.surface != chart {
                return None;
            }
            // No lift to read: the ends are the image's own (above).
            let lift = crate::pcurves::Lift::read(body, half.parent_loop).ok()?;
            let row = lift.rows().iter().position(|row| row.half_edge == he)?;
            let periods =
                crate::pcurves::ChartPeriods::stated(body.proven_face(face).expect_described());
            Some(lift.stored_corners(row, periods))
        })
        .unwrap_or([None, None]);
    Some((
        line.axis,
        line.value,
        iso_row_span(line, image, (t0, t1), corners),
    ))
}

/// **The span of an iso image along its line over `(t0, t1)`**, given
/// the corners its row's lift reads at the edge's two ends
/// ([`crate::pcurves::Lift::stored_corners`]).
///
/// - **A corner** (the row meets a row across it: a rectangle's side
///   between two sides): the neighbour's stored held value, on the
///   image's own branch. A row that runs a chart's whole side spans its
///   domain exactly at every scalar, however far the lift moved it. The
///   span becomes the new edge's parameters on the extracted row, whose
///   domain is the chart's, so an end a rounding past the domain would
///   be a parameter off its carrier.
/// - **No corner** at an end: the image's own value there, through its
///   map. That is every end that is not a rectangle's corner: a cut
///   between two images on one line; a neighbour that holds no line (a
///   trimmed side meeting a general curve in UV), or an iso image along
///   the same line; an open run's end and the closure
///   joint of a loop that winds a period; and either row on the twin
///   sheet. Such an end is an interior point of the row or of its
///   domain's side, and its rounding moves the new edge's end along its
///   own carrier, inside the domain unless the image's map already ran
///   past it, which the image's certificate gates (check 4's domain
///   reach).
fn iso_row_span<T: Decide>(
    line: geom_brep::ChartLine<T>,
    image: &geom_brep::Pcurve<T>,
    (t0, t1): (T, T),
    corners: [Option<T>; 2],
) -> (T, T) {
    let [a, b] = [(corners[0], t0), (corners[1], t1)]
        .map(|(corner, t)| corner.unwrap_or_else(|| line.along(image.eval(t))));
    (a, b)
}

/// One boundary edge's re-derivation: the description re-stated against
/// the moved chart, the carrier transported, the endpoints read off the
/// transported carrier — or, between two distinct moved charts,
/// [`plan_between_moved`]. `over` is what a section is read over.
fn plan_edge<'s, T: crate::props::AtRestPolicy>(
    body: &'s Body<T>,
    edge: EdgeKey,
    (charts, slots): (&'s [MovedChart<'_, T>], &ChartSlots),
    band: Band,
    tol: Tol,
    (marches, walls): (
        SectionMarches<'_, T, impl crate::SectionLaneOf<T>, impl geom_brep::SsiLaneOf<T>>,
        Option<&crate::offset_derive::WallCharts<'s>>,
    ),
    over: ReadOver<'_, T>,
) -> Result<EdgePlan<T>, ReplaceFaceError<T>> {
    // A moved chart's slot is its place among the operation's charts.
    let moved_slot = |key: SurfaceKey| walls.and_then(|w| w.moved(*slots.get(&key)?));
    let moved_of = |key: SurfaceKey| slots.get(&key).and_then(|&slot| charts.get(slot));
    let edge_data = body.proven_edge(edge);
    let sides = edge_side_keys(body, edge, edge_data.record());
    let he_plus = edge_data.record().he_plus;
    let start = linked(
        &body.half_edges,
        he_plus,
        EntityId::HalfEdge,
        EntityId::Edge(edge),
        "he_plus",
    )
    .start;
    let end = body.proven_half_edge_end(he_plus);
    let Some(curve) = edge_data.certified() else {
        return Err(ReplaceFaceError::CarrierLaneUnsupported {
            edge,
            what: "it has no curve to move",
        });
    };
    let mover = match (moved_of(sides[0]), moved_of(sides[1])) {
        (Some(a), Some(b)) if a.old_key != b.old_key => {
            // cover-reader: two-sided — the old edge's cover is the region the moved pair's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
            return plan_between_moved(
                (body, edge, (start, end, sides)),
                (
                    curve,
                    (
                        region_reach(edge, crate::cover::edge_cover_linked(body, edge_data)),
                        over,
                    ),
                ),
                crate::wedge_reach(
                    body,
                    crate::edge_faces(body, edge),
                    curve.carrier(),
                    curve.params(),
                    band,
                )
                .bounds(),
                (a, b),
                band,
                tol,
                (marches, (moved_slot(a.old_key), moved_slot(b.old_key))),
            );
        }
        (Some(mover), _) | (None, Some(mover)) => mover,
        (None, None) => unreachable!("{edge:?} bounds a moved chart, which is why it was planned"),
    };
    let (group, old_key, old_surface, new_surface, nappe, d, shift) = (
        mover.faces,
        mover.old_key,
        &mover.old_surface,
        mover.new_surface(),
        mover.nappe,
        mover.d,
        mover.shift,
    );
    let (t0, t1) = curve.params();
    let description = curve.description().clone();
    let mid = curve.mid_point();

    // The one description that gets an EXACT carrier rather than a
    // transported one: a row of the fit's own control net, extracted
    // from the new fit, which lands the carrier in the fit's spline
    // space — its degree and its refined interior knots — without
    // elevating or refining anything. That row is the edge only where
    // both of its sides move with the fit: a seam the moved chart shares
    // with itself, or a distinct neighbour that holds the move along
    // the row. Any other iso image on the fit is the section of the fit
    // with its neighbour, derived below.
    let mut iso_section = false;
    if let (EdgeDescription::Chart(c), Surface::Approx(approx)) = (&description, new_surface)
        && c.surface == old_key
        && matches!(*c.pcurve, geom_brep::Pcurve::IsoLine { .. })
    {
        let (fa, fb) = crate::readback::edge_sides_of(body, edge, edge_data.record()).faces();
        let other = if group.contains(&fa) { fb } else { fa };
        let self_shared = group.contains(&other);
        // The image's own line, read as a row only where it holds a
        // parameter EXACTLY fixed: an exact test can only refuse more
        // than a margined one, so it needs no band.
        let row = iso_image_row(body, edge_data.record(), old_key, &c.pcurve, (t0, t1));
        // The hold is read on the OLD chart and the row extracted from
        // the new fit at the same `at`: the fit lives on the old
        // chart's own parameter rectangle, ends exact
        // (`geom_brep::offset_fit`, its knots `on_domain` the base's).
        // Were they ever to differ, an `at` at an end of the old domain
        // but not the fit's refuses typed at the extraction
        // (`IsoRowError::Interior`) rather than reading another row.
        // The Zero it holds on is not named: a fit is minted at `f64`
        // alone, where nothing reads what a number rests on.
        let extract = row.filter(|&(axis, at, _)| {
            self_shared || {
                // A pending neighbour holds nothing: its section refuses below.
                body.proven_face(other).surface().is_ok_and(|held| {
                    crate::offset_derive::holds_the_move(
                        old_surface,
                        held,
                        Some((axis, at)),
                        d,
                        band,
                    )
                    .is_some()
                })
            }
        });
        iso_section = extract.is_none() && !self_shared;
        if let Some((axis, at, (s0, s1))) = extract {
            // The carrier is extracted from the NEW fit rather than
            // transported, and a fit's offset is no rigid shift, so a
            // declared sketch record has nothing to travel by.
            if curve.authority().is_declared() {
                return Err(ReplaceFaceError::CarrierLaneUnsupported {
                    edge,
                    what: "its declared sketch record cannot follow the face, whose offset is not a \
                           rigid shift",
                });
            }
            let (row, fixed) = geom_brep::iso_boundary_row(approx.fit(), axis, at, band)
                .map_err(|error| ReplaceFaceError::IsoRow { edge, error })?;
            // An edge laid against the row runs on the row reflected
            // through 0 (`geom::NurbsCurve3::reversed`), `t ↦ −t`, so its
            // span runs forward on its carrier.
            // The span's sign along the row: a parameter difference with no
            // certifiable inf rate to meter it (a fit's stretch floor can
            // vanish), so it rides the finding lane, ledger row F44.
            let against = matches!(
                geom_core::k_stats::decide_flagged(
                    ReplaceFaceRead::IsoRowRunsAgainst,
                    s1 - s0,
                    band,
                    "F44"
                )
                .map_err(|source| ReplaceFaceError::Escalated {
                    source: source.erased()
                })?,
                Sign::Negative
            );
            let (row, (s0, s1), along) = if against {
                (row.reversed(), (-s0, -s1), -T::one())
            } else {
                (row, (s0, s1), T::one())
            };
            let carrier = Curve3::Nurbs(Arc::new(row));
            let ends = Some((carrier.eval(s0), carrier.eval(s1)));
            // The image is `(fixed, along·t)` or `(along·t, fixed)`: the
            // row's own parameter, run back on a reflected carrier.
            let description = EdgeDescriptionSpec::Chart {
                surface: old_key,
                image: Some(Box::new(geom_brep::Pcurve::IsoLine {
                    line: geom_brep::ChartLine { axis, value: fixed },
                    at0: T::zero(),
                    rate: along,
                })),
                wrap: c.wrap,
                declared: None,
            };
            return Ok(EdgePlan {
                edge,
                spec: EdgeCurveSpec {
                    description,
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: s0,
                    param_end: s1,
                },
                start,
                end,
                ends,
                hold: None,
                sides,
                refused: None,
                plane_cone: None,
                read_over: None,
                follows: Follows::TheEdge,
                by: Vec3::zero(),
            });
        }
    }

    // Past the fit's own rows, a fitted face keeps only the edges it
    // meets a DISTINCT held surface along, each derived below as the
    // section of the fit with that surface where the pair routes (a
    // plane); every other lane transports a carrier off the chart that
    // is supposed to hold it.
    if matches!(new_surface, Surface::Approx(_)) {
        let what = match description {
            EdgeDescription::Chart(ref c) if c.surface == old_key && !iso_section => {
                Some("a curve on this face's fit that does not run along its fitted rows")
            }
            EdgeDescription::Scaffold(_) => Some("a curve still under construction"),
            EdgeDescription::Chart(_)
            | EdgeDescription::Intersection { .. }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::OnPair { .. } => {
                (sides[0] == sides[1]).then_some("a seam the fitted face shares with itself")
            }
        };
        if let Some(what) = what {
            return Err(ReplaceFaceError::FittedBoundaryUnsupported { edge, what });
        }
    }

    // **Between the moved surface and a distinct held one, the edge is
    // their section** — transported only where the held surface is
    // carried onto itself by the move (`offset_derive`'s shortcut), and
    // never for a spline wall's iso beside a moved plane: once the plane
    // moves, the edge is the wall's iso at its new level where the wall
    // holds one, which the section states and a transported carrier
    // does not. The kind test names the walls this routing changes: a
    // fitted (`Approx`) wall never holds a plane's move, so its iso is
    // derived either way, and an analytic wall's iso keeps the
    // transport, which is the section exactly where it holds.
    let other_key = if sides[0] == old_key {
        sides[1]
    } else {
        sides[0]
    };
    let mut hold = None;
    if other_key != old_key {
        let held = held_surface(body, edge, other_key)?;
        let extent = geom_brep::edge_extent_inf(curve.carrier(), t0, t1);
        let wall_iso = matches!(new_surface, Surface::Plane { .. })
            && held.kind() == SurfaceKind::Nurbs
            && matches!(&description, EdgeDescription::Chart(c)
                if c.surface == other_key && matches!(*c.pcurve, geom_brep::Pcurve::IsoLine { .. }));
        if !wall_iso {
            hold = crate::offset_derive::holds_the_move(old_surface, held, None, d, band);
        }
        if hold.is_none() {
            return derive_edge(
                (
                    (
                        edge,
                        crate::edge_wedge::states_or_reads_tangent(body, edge, band),
                    ),
                    start,
                    end,
                    sides,
                ),
                (
                    crate::offset_derive::Continued {
                        carrier: curve.carrier(),
                        span: (t0, t1),
                        on: Some([old_surface, held]),
                    },
                    &description,
                ),
                (
                    // cover-reader: two-sided — the old edge's cover is the region the moved pair's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
                    region_reach(edge, crate::cover::edge_cover_linked(body, edge_data)),
                    over,
                ),
                (old_key, other_key, new_surface, held),
                (
                    extent,
                    crate::wedge_reach(
                        body,
                        crate::edge_faces(body, edge),
                        curve.carrier(),
                        (t0, t1),
                        band,
                    )
                    .bounds(),
                ),
                band,
                (
                    marches,
                    (moved_slot(old_key), walls.and_then(|w| w.held(other_key))),
                ),
            );
        }
    }

    let (carrier, delta) =
        transport_curve(old_surface, nappe, d, curve.stored_carrier(), mid, band)
            .map_err(|unmoved| unmoved.refused(edge, d))?
            .ok_or(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "its kind of curve has no exact offset on this kind of surface",
            })?;
    // Off the Zero its neighbour held on, the edge is their section.
    let carrier = match hold {
        Some(zero) => resting_on(&carrier, zero),
        None => carrier,
    };
    let new_mid = carrier.mid_point(t0, t1);

    // The declaring sketch record beside the edge travels with it, and is
    // asked for only where the restated edge keeps it.
    let carry =
        |mc| crate::offset_restate::carried_record(mc, delta, (&carrier, t0, t1), edge, band);
    let carried_declaration = || curve.authority().declared().map(carry).transpose();

    // Whether the section of the moved chart and an untouched neighbour
    // is one this kernel can state.
    let neighbour_section = |other: SurfaceKey| -> Result<(), ReplaceFaceError<T>> {
        let other_surface = body.get_surface(other).unwrap_or_else(|miss| {
            crate::live::described_link(EntityId::Edge(edge), "description", other, miss)
        });
        let other_kind = other_surface.kind();
        let kind = new_surface.kind();
        if !geom_brep::intersect::route(kind, other_kind).implemented {
            return Err(ReplaceFaceError::NeighborPairUnroutable {
                edge,
                kind,
                other_kind,
            });
        }
        // The kind pair routes; the arm is asked whether it serves
        // THIS pose — the moved surface against the untouched one,
        // read over the edge's own reach.
        // cover-reader: two-sided — the moved carrier's cover over its span is the region the moved pair's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
        let reach = region_reach(edge, crate::cover::arc_cover(&carrier, (t0, t1)))?;
        let posed = pose_route(new_surface, other_surface, &reach, band).map_err(
            |e| match e {
                geom_brep::SectionError::Escalated(margin) => ReplaceFaceError::Escalated {
                    source: margin.reading(),
                },
                geom_brep::SectionError::ApexStandOff(source) => {
                    ReplaceFaceError::Escalated { source }
                }
                spent @ geom_brep::SectionError::Spent(_) => ReplaceFaceError::EdgeSection {
                    edge,
                    kind,
                    other_kind,
                    verdict: crate::offset_derive::SectionVerdict::Closed(spent),
                },
                // `route_pose` returns only an escalation, a sweep out
                // of cells or a dispatch naming the wrong arm or seat — this
                // kernel's own bug, not the body's (its `# Errors`);
                // every other variant is answered inside it and
                // never returned.
                other @ (geom_brep::SectionError::WrongLane { .. }
                | geom_brep::SectionError::NoRegion { .. }
                | geom_brep::SectionError::DegenerateOperand { .. }
                | geom_brep::SectionError::ConeAtTheBand { .. }
                | geom_brep::SectionError::CoincidentSurfaces
                | geom_brep::SectionError::RoutesToGeneralRung { .. }
                | geom_brep::SectionError::Carrier(_)
        | geom_brep::SectionError::Size { .. }
                | geom_brep::SectionError::Pinched { .. }
                | geom_brep::SectionError::Unordered { .. }
                | geom_brep::SectionError::NoMarch { .. }
                | geom_brep::SectionError::Unaccounted { .. }
                | geom_brep::SectionError::Spiric(_)) => unreachable!(
                    "{edge:?}: `route_pose` answers only an escalation, a spent sweep, a torus refusal or a misdispatch, and \
                 returned {other:?}"
                ),
            },
        )?;
        if !posed.implemented {
            return Err(ReplaceFaceError::NeighborPoseUnroutable {
                edge,
                kind,
                other_kind,
                why: posed.note,
            });
        }
        Ok(())
    };

    let new_description = match description {
        // A wrap edge on the moved chart is stated anew there: its
        // image is DERIVED from the transported carrier against the
        // new chart (`image: None`), as a construction states one,
        // rather than shifted, and the flag travels: its two halves
        // still bound the one face.
        EdgeDescription::Chart(ref c) if c.surface == old_key && c.wrap => {
            EdgeDescriptionSpec::Chart {
                surface: old_key,
                image: None,
                wrap: true,
                declared: carried_declaration()?,
            }
        }
        // Every other image on the MOVED chart shifts with the chart's
        // own offset action: `d·cot α` in `v` on a cone, zero on every
        // other kind — where the rule still reads the moved pair
        // under-determined. It is asked again beside a distinct
        // neighbour, as every door that keeps an image does
        // (`offset_restate::re_ask_chart`). For a closed form the
        // demand is unreachable from a valid body today: this arm runs
        // only where the neighbour holds the move (`holds_the_move`),
        // every such pose meets the moved surface square
        // (`offset_derive`'s `every_held_pose_routes_and_reads_the_section`),
        // and an offset leaves the normals along the edge as they were,
        // so the edge was already a corner, where an image is refused.
        EdgeDescription::Chart(ref c) if c.surface == old_key => {
            let held = held_surface(body, edge, other_key)?;
            let demanded = crate::offset_restate::re_ask_chart(
                edge,
                [(old_key, new_surface), (other_key, held)],
                &carrier,
                (t0, t1),
                crate::wedge_reach(
                    body,
                    crate::edge_faces(body, edge),
                    &carrier,
                    (t0, t1),
                    band,
                )
                .bounds(),
                band,
            )?;
            match demanded {
                Some(intrinsic) => intrinsic,
                None => EdgeDescriptionSpec::Chart {
                    surface: old_key,
                    image: Some(Box::new(shift_chart_v(&c.pcurve, shift).ok_or(
                        ReplaceFaceError::CarrierLaneUnsupported {
                            edge,
                            what: "it is drawn on a fitted or cone surface, where the offset \
                                   has no exact shift for it",
                        },
                    )?)),
                    wrap: false,
                    declared: carried_declaration()?,
                },
            }
        }
        // A pair the two surfaces under-determined: the moved edge lies
        // on the moved surface and on its held neighbour, which the move
        // carries onto itself, and the rule is asked of the pair as it
        // now stands.
        EdgeDescription::OnPair { pair } if let Some(other) = pair.other(old_key) => {
            neighbour_section(other)?;
            let held = body.get_surface(other).unwrap_or_else(|miss| {
                crate::live::described_link(EntityId::Edge(edge), "description", other, miss)
            });
            crate::offset_restate::re_ask_on_pair(
                edge,
                [(old_key, new_surface), (other, held)],
                &carrier,
                (t0, t1),
                crate::wedge_reach(
                    body,
                    crate::edge_faces(body, edge),
                    &carrier,
                    (t0, t1),
                    band,
                )
                .bounds(),
                carried_declaration,
                band,
            )?
        }
        EdgeDescription::Intersection { pair, .. }
        | EdgeDescription::TangentIntersection { pair, .. }
            if let Some(other) = pair.other(old_key) =>
        {
            neighbour_section(other)?;
            if crate::edge_wedge::states_or_reads_tangent(body, edge, band) {
                EdgeDescriptionSpec::TangentIntersection {
                    pair,
                    witness: new_mid,
                }
            } else {
                EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: geom_brep::CurveSelector::Witness(new_mid),
                }
            }
        }
        // Unreachable for a body at rest, where a scaffold is refused
        // (`ValidationError::ScaffoldAtRest`).
        EdgeDescription::Scaffold(mapped) => EdgeDescriptionSpec::Scaffold(carry(mapped)?),
        // An image in an untouched neighbour's chart: the edge has left
        // the locus it draws and lies on the moved surface and that
        // neighbour, whose pair the rule is asked; it stores what the
        // rule reads, declared or not. (A spline wall's iso beside a
        // moved plane is derived above, never here.)
        EdgeDescription::Chart(ref c) => {
            neighbour_section(c.surface)?;
            let held = body.get_surface(c.surface).unwrap_or_else(|miss| {
                crate::live::described_link(EntityId::Edge(edge), "description", c.surface, miss)
            });
            crate::offset_restate::re_ask_on_pair(
                edge,
                [(old_key, new_surface), (c.surface, held)],
                &carrier,
                (t0, t1),
                crate::wedge_reach(
                    body,
                    crate::edge_faces(body, edge),
                    &carrier,
                    (t0, t1),
                    band,
                )
                .bounds(),
                carried_declaration,
                band,
            )?
        }
        EdgeDescription::Intersection { pair, selector } => {
            EdgeDescriptionSpec::Intersection { pair, selector }
        }
        EdgeDescription::TangentIntersection { pair, witness } => {
            EdgeDescriptionSpec::TangentIntersection { pair, witness }
        }
        EdgeDescription::OnPair { pair } => EdgeDescriptionSpec::OnPair {
            pair,
            declared: carried_declaration()?,
        },
    };

    Ok(EdgePlan {
        edge,
        spec: EdgeCurveSpec {
            description: new_description,
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
        },
        start,
        end,
        ends: Some((carrier.eval(t0), carrier.eval(t1))),
        hold,
        sides,
        refused: None,
        plane_cone: None,
        read_over: None,
        follows: Follows::TheEdge,
        by: Vec3::zero(),
    })
}

/// The surface a face beside a moved edge wears: [`ReplaceFaceError::PendingSurface`]
/// naming that face where it is still pending, which has no locus to
/// hold or section.
fn held_surface<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    key: SurfaceKey,
) -> Result<&Surface<T>, ReplaceFaceError<T>> {
    match body.get_surface(key) {
        Ok(surface) => Ok(surface),
        Err(SurfaceMiss::Stale) => {
            dangling_link(EntityId::Edge(edge), "face", GeomRef::Surface(key))
        }
        Err(SurfaceMiss::Pending) => {
            let [a, b] = crate::edge_faces(body, edge);
            let face = if body.proven_face(a).record().surface == key {
                a
            } else {
                b
            };
            Err(ReplaceFaceError::PendingSurface { face })
        }
    }
}

/// The surface keys on `edge`'s two sides.
fn edge_side_keys<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    data: &crate::entity::Edge,
) -> [SurfaceKey; 2] {
    let (a, b) = crate::readback::edge_sides_of(body, edge, data).faces();
    [a, b].map(|f| proven(&body.faces, f, EntityId::Face).surface)
}

/// **An edge between two distinct charts that both move.** Where the
/// pair's relative motion carries it rigidly it is transported: each
/// side's offset action is a closed form on its own chart, and where
/// the two put every point of the edge in the same place — a G1 pair
/// whose normals agree along the edge and whose distances agree, two
/// coplanar charts moved alike — that image lies on both moved
/// surfaces, so it is their section. Anywhere else the edge is the
/// section of the two MOVED surfaces through C5, seeded by the old
/// carrier for branch and sense ([`derive_edge`]).
fn plan_between_moved<'w, 's, T: crate::props::AtRestPolicy>(
    (body, edge, (start, end, sides)): (&Body<T>, EdgeKey, (VertexKey, VertexKey, [SurfaceKey; 2])),
    (curve, over): (&geom_brep::EdgeCurve<T>, AboutEdge<T>),
    reach: geom_brep::ReachBounds<'_, T>,
    (a, b): (&'s MovedChart<'_, T>, &'s MovedChart<'_, T>),
    band: Band,
    tol: Tol,
    (marches, slots): (
        SectionMarches<'_, T, impl crate::SectionLaneOf<T>, impl geom_brep::SsiLaneOf<T>>,
        (WallSlot<'w, 's>, WallSlot<'w, 's>),
    ),
) -> Result<EdgePlan<T>, ReplaceFaceError<T>> {
    let (t0, t1) = curve.params();
    let old = curve.carrier();
    let description = curve.description().clone();
    untilted(edge, &description)?;
    let stored = curve.stored_carrier();
    let image = carried_alike(edge, stored, (t0, t1), (a, b), band, tol)?;
    let derived = || {
        let extent = geom_brep::edge_extent_inf(old, t0, t1);
        derive_edge(
            (
                (
                    edge,
                    crate::edge_wedge::states_or_reads_tangent(body, edge, band),
                ),
                start,
                end,
                sides,
            ),
            (
                crate::offset_derive::Continued {
                    carrier: curve.carrier(),
                    span: (t0, t1),
                    on: Some([&a.old_surface, &b.old_surface]),
                },
                &description,
            ),
            over,
            (a.old_key, b.old_key, a.new_surface(), b.new_surface()),
            (extent, reach),
            band,
            (marches, slots),
        )
    };
    let (carrier, delta) = match image {
        None => return derived(),
        Some((image, Alike::One)) => image,
        Some((image, Alike::Beside)) => {
            let why =
                "the planes give no section, and the image is the edge to what its corners ask";
            match geom_core::k_stats::step(why, derived, no_section) {
                undecided if no_section(&undecided) => image,
                section => return section,
            }
        }
    };
    // Both charts move, so an image in either has slid within it and
    // is derived afresh from the moved carrier.
    let carried =
        |mc| crate::offset_restate::carried_record(mc, delta, (&carrier, t0, t1), edge, band);
    let description = crate::offset_restate::restate(
        description,
        curve.authority(),
        [(a.old_key, true), (b.old_key, true)],
        true,
        (&carrier, t0, t1),
        carried,
        |declared| {
            crate::offset_restate::re_ask_on_pair(
                edge,
                [(a.old_key, a.new_surface()), (b.old_key, b.new_surface())],
                &carrier,
                (t0, t1),
                reach,
                declared,
                band,
            )
        },
        || {
            crate::offset_restate::re_ask_chart(
                edge,
                [(a.old_key, a.new_surface()), (b.old_key, b.new_surface())],
                &carrier,
                (t0, t1),
                reach,
                band,
            )
        },
    )?;
    Ok(EdgePlan {
        edge,
        spec: EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
        },
        start,
        end,
        ends: Some((carrier.eval(t0), carrier.eval(t1))),
        hold: None,
        sides,
        refused: None,
        plane_cone: None,
        read_over: None,
        follows: Follows::TheEdge,
        by: Vec3::zero(),
    })
}

/// Whether two planes' section was refused because they are too nearly one to
/// have it: whether they are parallel was not decided. Any other refusal is the
/// edge's own answer.
fn no_section<T: Real>(plan: &Result<EdgePlan<T>, ReplaceFaceError<T>>) -> bool {
    matches!(plan, Err(ReplaceFaceError::Escalated { source })
        if source.predicate == geom_brep::PoseRead::PlanesParallel.erased())
}

/// How near each other an edge's two images are ([`carried_alike`]).
enum Alike {
    /// One curve, to ε: the edge.
    One,
    /// Two lines between two planes, past ε apart and within twice that. The
    /// planes' section is the edge, and the image stands in only where they
    /// have none to give.
    Beside,
}

/// The edge's image under both sides' offset actions, where the two
/// agree: each side's transport ([`transport_curve`]) read at the
/// edge's ends and middle, and every pair within ε.
///
/// Only a lane that IS its surface's offset action on the carrier is a
/// witness: a plane's translation of any carrier, a cylinder's or a
/// cone's of a line (a ruling, along which the action's displacement is
/// constant), and the closed-form re-mint of a circle on a cylinder,
/// cone, sphere or torus. A spline carrier on a cylinder or a cone is
/// translated by the displacement at its middle, exact only along a
/// ruling, and a fitted or spline chart's lane by its mid-domain
/// normal, so neither decides anything and the edge takes the section.
///
/// Three samples decide agreement for these images. Each is the
/// carrier translated, the carrier under a homothety (a sphere), or a
/// circle. Two translations that agree at one point are one map; a
/// translation and a homothety, or two homotheties, that agree at two
/// distinct points are one map; and three points fix a circle.
///
/// **Between two planes** a straight edge is asked less: whether its two images
/// are one as its certificate will read it ([`Alike::One`]), or no further than
/// twice that apart ([`Alike::Beside`]). Past that the section is the edge, and
/// no gap refuses it.
///
/// One question, [`ReplaceFaceRead::CarriedAlike`]. The image comes back off
/// the record, and says no more than that there is one: its reader goes on with
/// it, or takes the section.
fn carried_alike<T: Decide>(
    edge: EdgeKey,
    old: &Curve3<T>,
    span: (T, T),
    sides: (&MovedChart<'_, T>, &MovedChart<'_, T>),
    band: Band,
    tol: Tol,
) -> Result<Option<(Image<T>, Alike)>, ReplaceFaceError<T>> {
    if let (Surface::Plane { frame: a }, Surface::Plane { frame: b }, Curve3::Line(_)) =
        (&sides.0.old_surface, &sides.1.old_surface, old)
    {
        let [by, other] = [a.axis() * sides.0.d, b.axis() * sides.1.d];
        let gap = (by - other).norm();
        let within = |gap| {
            geom_core::k_stats::step(
                "the image and the section are each the edge, to what its certificate asks",
                || crate::offset_together::passes(gap, band),
                |_| true,
            )
        };
        let one = within(gap);
        let image = (one || within(gap - band.zero_width().at::<T>())).then(|| {
            let alike = if one { Alike::One } else { Alike::Beside };
            ((translate_curve(old, by), Some(by)), alike)
        });
        return Ok(image);
    }
    ask_found(
        ReplaceFaceRead::CarriedAlike,
        || {
            let image = image_alike(edge, old, span, sides, band, tol)?;
            Ok(image.map(|image| (image, Alike::One)))
        },
        |e| crate::ray_walk::ending_of(ReplaceFaceError::refusal(e)),
    )
}

/// [`carried_alike`]'s reading.
fn image_alike<T: Decide>(
    edge: EdgeKey,
    old: &Curve3<T>,
    (t0, t1): (T, T),
    (a, b): (&MovedChart<'_, T>, &MovedChart<'_, T>),
    band: Band,
    tol: Tol,
) -> Result<Transported<T>, ReplaceFaceError<T>> {
    let exact = |c: &MovedChart<'_, T>| match c.old_surface {
        Surface::Nurbs(_)
        | Surface::Approx(_)
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. } => false,
        Surface::Cylinder { .. } | Surface::Cone(_) => {
            !matches!(old, Curve3::Nurbs(_) | Curve3::Periodic(_))
        }
        Surface::Plane { .. } | Surface::Sphere { .. } | Surface::Torus { .. } => true,
    };
    if !exact(a) || !exact(b) {
        return Ok(None);
    }
    let mid = old.mid_point(t0, t1);
    let transport = |c: &MovedChart<'_, T>| {
        // A side whose circle collapses has no image, as a side with no
        // lane has none: the section reads the collapse. A side whose
        // circle grows past the range refuses, a limit (DESIGN `[sizes]`
        // Q6), where the climb reaches it: a collapse read on the other
        // side answers first, and the edge goes to the moved surfaces'
        // section, which reads the same circle: its pose, or the closed
        // form's mint, refuses it there (an overflowing circle's mint is
        // `SectionError::Size`, a limit).
        match transport_curve(&c.old_surface, c.nappe, c.d, old, mid, band) {
            Ok(image) => Ok(image),
            Err(Unmoved::Collapses) => Ok(None),
            Err(refused @ (Unmoved::Beyond(_) | Unmoved::Escalated(_))) => {
                Err(refused.refused(edge, c.d))
            }
        }
    };
    // A side with no image is no witness, whatever the other side read
    // ([`climb`], [`Answering::Any`]): an escalation on one side is kept,
    // and refuses only where the other side has an image.
    let (mut on_a, mut on_b) = (None, None);
    // any-climb: pin — a_side_with_no_image_answers_past_one_in_band
    let unwitnessed = climb(
        Answering::Any,
        [(a, &mut on_a), (b, &mut on_b)],
        |(c, image)| match transport(c) {
            Ok(Some(read)) => {
                *image = Some(read);
                Rung::Passes
            }
            Ok(None) => Rung::Answers(Ok(())),
            Err(e) => Rung::refused(e, ReplaceFaceError::refusal, Err),
        },
    );
    let (on_a, (on_b, _)) = match (unwitnessed, on_a, on_b) {
        (Climb::Answered { answer, .. }, ..) => return answer.map(|()| None),
        (Climb::Undecided(e), ..) => return Err(e),
        (Climb::Passed, Some(on_a), Some(on_b)) => (on_a, on_b),
        (Climb::Passed, ..) => unreachable!("every side passed, so each side's image was read"),
    };
    let tm = geom::mid_param(t0, t1);
    // Alike at every sample: any sample decided past ε answers "not
    // alike", whatever an earlier sample read ([`gaps_apart`]).
    let samples = [t0, tm, t1].map(|t| on_a.0.eval(t).distance(on_b.eval(t)));
    match gaps_apart(samples.map(|gap| (gap, None)), tol, band) {
        Ok(Some(_)) => Ok(None),
        Ok(None) => Ok(Some(on_a)),
        Err(source) => Err(ReplaceFaceError::Escalated { source }),
    }
}

/// An edge still scaffolded between two distinct surfaces, at least one
/// moving, is tilted by the move, and its sketch record cannot follow
/// ([`ReplaceFaceError::DeclaredEdgeTilted`]).
fn untilted<T: Real>(
    edge: EdgeKey,
    description: &EdgeDescription<T>,
) -> Result<(), ReplaceFaceError<T>> {
    match description {
        EdgeDescription::Scaffold(_) => Err(ReplaceFaceError::DeclaredEdgeTilted { edge }),
        _ => Ok(()),
    }
}

/// **The kind pair routes; whether its arm serves the pose** of `a` and
/// `b` over `over`, or the edge is
/// [`ReplaceFaceError::NeighborPoseUnroutable`].
fn arm_serves<T: Decide>(
    edge: EdgeKey,
    (a, b): (&Surface<T>, &Surface<T>),
    over: &geom_brep::Reach<T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    use geom_brep::SectionError as E;
    let posed = pose_route(a, b, over, band).map_err(|e| match e {
        E::Escalated(margin) => ReplaceFaceError::Escalated {
            source: margin.reading(),
        },
        E::ApexStandOff(source) => ReplaceFaceError::Escalated { source },
        spent @ E::Spent(_) => ReplaceFaceError::EdgeSection {
            edge,
            kind: a.kind(),
            other_kind: b.kind(),
            verdict: crate::offset_derive::SectionVerdict::Closed(spent),
        },
        // As at `neighbour_section`: every other variant is answered
        // inside `route_pose` and never returned.
        other @ (E::WrongLane { .. }
        | E::NoRegion { .. }
        | E::DegenerateOperand { .. }
        | E::ConeAtTheBand { .. }
        | E::CoincidentSurfaces
        | E::RoutesToGeneralRung { .. }
        | E::Carrier(_)
        | E::Size { .. }
        | E::Pinched { .. }
        | E::Unordered { .. }
        | E::NoMarch { .. }
        | E::Unaccounted { .. }
        | E::Spiric(_)) => unreachable!(
            "{edge:?}: `route_pose` answers only an escalation, a spent sweep, a torus \
             refusal or a misdispatch, and returned {other:?}"
        ),
    })?;
    if posed.implemented {
        return Ok(());
    }
    Err(ReplaceFaceError::NeighborPoseUnroutable {
        edge,
        kind: a.kind(),
        other_kind: b.kind(),
        why: posed.note,
    })
}

/// **An edge between the moved surface and a neighbour the move does not
/// carry onto itself** — a held surface, or another moved one — or a
/// spline wall's iso beside a moved plane: their section, nearest the
/// old carrier and running with it, stated as their `Intersection` with
/// any sketch record beside it dropped — the moved edge is not the curve
/// a sketch drew — or as the wall's iso where the section is one
/// ([`crate::offset_derive::Sectioned`]), or, for a pair that
/// under-determined the old edge, as the must-carry rule reads the
/// section ([`crate::offset_restate::re_ask_on_pair`]). An edge that its
/// walls touch along (`tangent`,
/// [`crate::edge_wedge::states_or_reads_tangent`]) has no such section.
/// `was` holds the two surfaces before the move, in the order of the two
/// after it: which way the old edge ran about them is which way the section
/// runs.
/// Its ends are its corners', read once those are solved.
pub(crate) fn derive_edge<'w, 's, T: geom_brep::ScalarLanes>(
    ((edge, tangent), start, end, sides): ((EdgeKey, bool), VertexKey, VertexKey, [SurfaceKey; 2]),
    (was, description): (crate::offset_derive::Continued<'_, T>, &EdgeDescription<T>),
    (region, read_over): AboutEdge<'_, T>,
    (old_key, other_key, new_surface, neighbour): (
        SurfaceKey,
        SurfaceKey,
        &'s Surface<T>,
        &'s Surface<T>,
    ),
    (extent, reach): (geom_core::Lever<T>, geom_brep::ReachBounds<'_, T>),
    band: Band,
    (marches, (new_slot, neighbour_slot)): (
        SectionMarches<'_, T, impl crate::SectionLaneOf<T>, impl geom_brep::SsiLaneOf<T>>,
        (WallSlot<'w, 's>, WallSlot<'w, 's>),
    ),
) -> Result<EdgePlan<T>, ReplaceFaceError<T>> {
    let (old, (t0, t1)) = (was.carrier, was.span);
    use crate::offset_derive::SectionVerdict;
    untilted(edge, description)?;
    let (kind, other_kind) = (new_surface.kind(), neighbour.kind());
    if !geom_brep::intersect::route(kind, other_kind).implemented {
        return Err(ReplaceFaceError::NeighborPairUnroutable {
            edge,
            kind,
            other_kind,
        });
    }
    let refused = |verdict| ReplaceFaceError::EdgeSection {
        edge,
        kind,
        other_kind,
        verdict,
    };
    if tangent {
        return Err(refused(SectionVerdict::Tangent));
    }
    let region = region?;
    let esc = |source| ReplaceFaceError::Escalated { source };
    let analytic = |s: &&Surface<T>| geom_brep::is_analytic(s);
    // An edge that its two surfaces under-determined has no way about them.
    let crossed = !matches!(description, EdgeDescription::OnPair { .. });
    let continued = crate::offset_derive::Continued {
        on: was.on.filter(|on| crossed && on.iter().all(analytic)),
        ..was
    };
    let unlaned = || ReplaceFaceError::NurbsLaneUnsupported {
        edge,
        scalar: T::NAME,
    };
    let walls = (new_surface, neighbour);
    let pair = marches.pairs.and_then(|p| p.of(old_key, other_key));
    let read = |ball: Option<geom_brep::ExtentBall<T>>, whole: bool| {
        let over = match ball {
            Some(ball) => geom_brep::Reach::Ball(ball),
            None => region.clone(),
        };
        arm_serves(edge, walls, &over, band)?;
        let section = crate::offset_derive::section_of(
            || marches.walls.ok_or_else(unlaned),
            (marches.general, pair.filter(|_| whole)),
            (new_surface, new_slot),
            (neighbour, neighbour_slot),
            continued,
            &over,
            extent,
            band,
            esc,
        )?;
        Ok(OverBall {
            ball,
            section,
            cut: false,
        })
    };
    let near = || match read_over.wider {
        Some(ball) => Ok(Some(ball)),
        None => moved_region((old, (t0, t1)), walls, &region, band)
            .map_err(esc)?
            .map_err(|cause| ReplaceFaceError::MovedEdgeOffRegion { edge, cause }),
    };
    let over_ball = read_across(walls, (&region, read_over), (near, read), band)?;
    let follows = over_ball.follows();
    let OverBall {
        ball: read_over,
        section,
        cut: loop_cut,
    } = over_ball;
    let cut = || ReplaceFaceError::MovedEdgeOffRegion {
        edge,
        cause: MovedEdgeCause::CutOpen,
    };
    let (carrier, iso, over, refused) = match section {
        Ok(crate::offset_derive::Sectioned { carrier, iso, over }) => (carrier, iso, over, None),
        // A marched section at a scalar with no march: refused by name.
        Err(SectionVerdict::Value(crate::offset_derive::ValueAnswer::GeneralRung))
            if marches.general.is_none() =>
        {
            return Err(unlaned());
        }
        // Two pieces of a loop that the ball cut open are not two branches.
        Err(SectionVerdict::BranchesPart) if loop_cut => (old.clone(), None, None, Some(cut())),
        Err(verdict) => (old.clone(), None, None, Some(refused(verdict))),
    };
    // The plane×cone arm serves a line only as the pair through the apex,
    // and a spline as an open conic's arc, both read over the old edge's
    // span; the new edge's is read once its ends are known.
    let plane_cone = match (new_surface, neighbour) {
        _ if refused.is_some() || !matches!(carrier, Curve3::Line(_) | Curve3::Nurbs(_)) => None,
        (plane @ Surface::Plane { .. }, cone @ Surface::Cone(_))
        | (cone @ Surface::Cone(_), plane @ Surface::Plane { .. }) => {
            Some((plane.clone(), cone.clone()))
        }
        _ => None,
    };
    // A derived section is a new curve running with the old carrier: the
    // old edge's parameters name nothing on it. A marched component or an
    // open conic's arc is read under the old edge's ends, a spline wall's
    // section spans its own domain, and a closed form the feet of the old edge's ends, read on
    // the new carrier alone: each quarter point's foot is read near the
    // last, a step well short of the half turn `param_near` ties at, so a
    // closed edge keeps its full turn and the old carrier's parameter
    // rate enters nothing. The span is the region a corner's root along
    // it is levered by, until `read_ends` reads the corners.
    //
    // The feet are of the old points carried with a closed curve's centre.
    let by = crate::offset_derive::centre_moved((old, (t0, t1)), &carrier, band);
    let (t0, t1) = match (&carrier, over, &refused) {
        (_, Some(over), _) => over,
        (Curve3::Nurbs(spline), None, None) => spline.knot_values().domain(),
        (c, None, None) => {
            let foot = |t, near| {
                c.param_near(old.eval(t) + by, near).unwrap_or_else(|| {
                    unreachable!("a derived closed form has a closed-form parameter")
                })
            };
            let quarter = (t1 - t0) / T::from_f64(4.0);
            let s0 = foot(t0, T::zero());
            let s1 = [quarter, quarter + quarter, t1 - t0 - quarter]
                .into_iter()
                .fold(s0, |near, at| foot(t0 + at, near));
            (s0, foot(t1, s1))
        }
        (_, None, Some(_)) => (t0, t1),
    };
    let witness = carrier.mid_point(t0, t1);
    // A pair the two surfaces under-determined is re-asked the rule over
    // the section: the moved pair may now cross, touch determinately or
    // still under-determine it. A section that is a wall's own iso is
    // that iso, on the whole row, as the import states it.
    let description = match (description, &refused, iso) {
        (EdgeDescription::OnPair { .. }, None, _) => crate::offset_restate::re_ask_on_pair(
            edge,
            [(old_key, new_surface), (other_key, neighbour)],
            &carrier,
            (t0, t1),
            reach,
            || Ok(None),
            band,
        )?,
        (_, None, Some(crate::offset_derive::SectionIso { on_second, image })) => {
            EdgeDescriptionSpec::Chart {
                surface: if on_second { other_key } else { old_key },
                image: Some(Box::new(image)),
                wrap: false,
                declared: None,
            }
        }
        _ => EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(old_key, other_key),
            selector: geom_brep::CurveSelector::Witness(witness),
        },
    };
    Ok(EdgePlan {
        edge,
        spec: EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        start,
        end,
        ends: None,
        hold: None,
        sides,
        read_over: read_over.filter(|_| refused.is_none()),
        follows,
        by,
        refused,
        plane_cone,
    })
}

/// A chart image with its `v` channel shifted by `shift` — the cone
/// offset's `d·cot α` parameter action, and the identity on every
/// other chart kind (`shift` is zero there).
///
/// The shift lands on the image's CONSTANT term, which is the only
/// place a `v` translation can go for an image whose moving channels
/// are the chart's own: the offset re-parameterizes the chart, it does
/// not bend the curve drawn in it. `None` for a fitted image, whose
/// `v` channel is a control net rather than a closed form — refused
/// rather than shifted point-by-point, which would author a fit this
/// door has no certificate for — and for a focal-section image, whose
/// offset is no section of the offset chart.
fn shift_chart_v<T: Real>(pcurve: &geom_brep::Pcurve<T>, shift: T) -> Option<geom_brep::Pcurve<T>> {
    use geom_brep::Pcurve;
    Some(match *pcurve {
        Pcurve::Harmonic { .. } | Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => {
            return pcurve.translate(T::zero(), shift);
        }
        // Both spiric images are affine in the chart's SECOND channel
        // — the cap's `v` coordinate is its constant term's, the
        // wall's is `v0` — so the shift lands on one field exactly, as
        // it does on the three arms above. The shift this door
        // computes is the cone's `d·cot α` and zero on every other
        // chart kind, so on the two charts a spiric lives on it is
        // zero; the arm is written for the action, not for the value.
        Pcurve::Spiric {
            major,
            minor,
            offset,
            ref image,
        } => Pcurve::Spiric {
            major,
            minor,
            offset,
            image: match *image {
                geom_brep::SpiricImage::Cap { p0, pm, pa } => geom_brep::SpiricImage::Cap {
                    p0: geom_core::Point2::new(p0.x, p0.y + shift),
                    pm,
                    pa,
                },
                geom_brep::SpiricImage::Wall {
                    u0,
                    v0,
                    sense,
                    torus,
                } => geom_brep::SpiricImage::Wall {
                    u0,
                    v0: v0 + shift,
                    sense,
                    torus,
                },
            },
        },
        // A focal section's image is tied to its chart through `β`, the
        // projected ellipse's eccentricity: the offset moves the curve
        // off the section it was, so no image of the same form is
        // shifted out of this one.
        // A projected image is the chart's inverse of its carrier, so the
        // offset chart's image of the offset carrier is another one.
        Pcurve::FocalSection(_) | Pcurve::Fitted(_) | Pcurve::General(_) | Pcurve::Projected(_) => {
            return None;
        }
    })
}

/// `faces` onto one fresh chart, `slot`, each keeping the material
/// side it has now. The chart in `slot` is the old one moved, and its
/// normal moved with it (an offset leaves the normal, a draft turns it
/// with the wall), so the material stays on the same side of it.
pub(crate) fn offset_rechart<T: Real>(
    body: &Body<T>,
    slot: SurfaceSlot<T>,
    faces: &[FaceKey],
) -> Result<Rechart<T>, ReplaceFaceError<T>> {
    // The faces are the plan's, resolved before the clone was taken.
    let sense = |face: FaceKey| proven(&body.faces, face, EntityId::Face).sense;
    let (&first, rest) = faces.split_first().ok_or(ReplaceFaceError::EmptyGroup)?;
    let mut chart = Rechart::of_slot(slot, first, sense(first));
    for &face in rest {
        chart = chart.with(face, sense(face));
    }
    Ok(chart)
}

/// **No blend stays that was made against one of `moved`**
/// ([`Body::bands_on`]): an offset moves its faces and restates no band.
pub(crate) fn supports_no_blend<T: Decide>(
    body: &Body<T>,
    moved: &[FaceKey],
) -> Result<(), ReplaceFaceError<T>> {
    let bands = body.bands_on(moved.iter().copied());
    match bands.iter().find(|on| !moved.contains(&on.band)) {
        Some(on) => Err(ReplaceFaceError::BlendSupport {
            face: on.support,
            band: on.band,
        }),
        None => Ok(()),
    }
}

/// **The points move first, then one re-chart**: every group in
/// `moved` moves onto its new point, and then every chart moves in ONE
/// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) with every spec, which so
/// certifies each at the endpoints the offset leaves it. One call,
/// because an edge between two moving charts certifies on neither pair
/// of mixed charts; a spec names a chart by the key its face wears now.
/// The offset doors' shared mutation step, run on their staged clone.
///
/// A group is the vertices that move together: the moved vertices on
/// one point ([`group_by_point`]), solved once, so copies that share a
/// point before the offset share one after it. A vertex the op does
/// not move is in no group and keeps its point.
pub(crate) fn move_points_then_rechart<T: Decide + crate::props::AtRestPolicy>(
    work: &mut Body<T>,
    moved: &[(Vec<VertexKey>, Point3<T>)],
    charts: Vec<Rechart<T>>,
    specs: &[(EdgeKey, Redescription<T>)],
    tol: Tol,
) -> Result<(), ReplaceFaceError<T>> {
    for (vertices, point) in moved {
        if work.move_vertices(vertices, *point).is_none() {
            unreachable!(
                "{vertices:?}, which the plan resolved before the clone was taken, do not \
                 resolve in the clone: nothing removes a record during a plan, and \
                 {}",
                crate::live::NAMES_ONLY_LIVE
            );
        }
    }
    work.set_face_surfaces_describing(charts, specs, tol)
        .map_err(|error| ReplaceFaceError::Op {
            edge: None,
            error: error.from_driver(),
        })?;
    Ok(())
}

/// **The rows a move of vertices stales**, dropped: every row of an edge
/// that ends at a vertex `moved` names. A row is stated over its edge's
/// interval, which ends at the edge's vertices. They go before the
/// re-anchors' site mints ([`reanchor`]) could keep them, for the finish
/// to complete. That includes a fitted row on a neighbour that keeps its
/// chart: its image ends on the chart point of the vertex where it was
/// stated, so once that vertex is displaced past the band it is stale. A
/// vertex that lands within the band of where it was keeps a current row
/// that this drop loses
/// (`work/shell/replace-faces-offset-drops-rows-at-a-vertex-the-move-leaves-in-place`).
pub(crate) fn drop_rows_at<T: Decide>(work: &mut Body<T>, moved: impl Fn(VertexKey) -> bool) {
    let staled: Vec<_> = work
        .half_edges
        .values()
        .filter(|h| moved(h.start))
        .flat_map(|h| {
            let edge = proven(&work.edges, h.edge, EntityId::Edge);
            [edge.he_plus, edge.he_minus]
        })
        .collect();
    work.drop_rows(staled);
}

/// **The re-anchored edges written** ([`plan_reanchors`]), once their
/// ends have moved.
pub(crate) fn reanchor<T: Decide + crate::props::AtRestPolicy>(
    work: &mut Body<T>,
    anchored: Vec<Reanchored<T>>,
    tol: Tol,
) -> Result<(), ReplaceFaceError<T>> {
    for (edge, spec, unwound) in anchored {
        work.set_edge_curve(edge, spec, tol)
            .map_err(|error| match (error, unwound) {
                // The edge was forward before the re-anchor and its
                // carrier has no turn to choose, so a span that is not
                // forward is the move's length.
                (
                    EulerOpError::DescriptionUncertified {
                        error:
                            geom_brep::CertifyError::IntervalNotForward { .. }
                            | geom_brep::CertifyError::StatedInterval {
                                refused: geom_brep::StatedSpan::Forward(_),
                            },
                        ..
                    },
                    Some(offset),
                ) => ReplaceFaceError::ReanchorCollapse { edge, offset },
                (error, _) => ReplaceFaceError::Op {
                    edge: Some(edge),
                    error: error.from_driver(),
                },
            })?;
    }
    Ok(())
}

/// `vertices` grouped by the point each sits on, groups in order of
/// first appearance and each group in `vertices`' order (D9): the
/// copies of one vertex that an op moves together. A group may span
/// several solids: a split's halves keep one point at a tip, and a
/// boolean puts two solids' corners it decided one point on one key
/// (`boolean::ops::record_classes`). Each caller solves such a group as
/// one corner where it can, and parts it per solid where it cannot
/// ([`split_by_solid`]). Each vertex is one this call resolved or read
/// out of a record.
#[track_caller]
pub(crate) fn group_by_point<T: Real>(
    body: &Body<T>,
    vertices: impl IntoIterator<Item = VertexKey>,
) -> Vec<Vec<VertexKey>> {
    let mut groups: Vec<Vec<VertexKey>> = Vec::new();
    let mut group_of: std::collections::BTreeMap<crate::PointKey, usize> =
        std::collections::BTreeMap::new();
    for vertex in vertices {
        let point = proven(&body.vertices, vertex, EntityId::Vertex).point;
        match group_of.entry(point) {
            std::collections::btree_map::Entry::Occupied(at) => groups[*at.get()].push(vertex),
            std::collections::btree_map::Entry::Vacant(at) => {
                at.insert(groups.len());
                groups.push(vec![vertex]);
            }
        }
    }
    groups
}

/// `group`, parted by the solid each vertex lies in, in `group`'s order:
/// one part where the group is one solid's. A corner is one solid's
/// problem (`offset_together`'s scope), so a group on a key two solids
/// share whose joint solve refuses (two cubes kissing at a corner,
/// whose six planes do not concur after the offset) is solved per
/// solid, and its corners part.
pub(crate) fn split_by_solid<T: Real>(body: &Body<T>, group: &[VertexKey]) -> Vec<Vec<VertexKey>> {
    let solid = |vertex: VertexKey| {
        let he = proven(&body.vertices, vertex, EntityId::Vertex).emanating?;
        body.solid_of_face(body.face_of_half_edge(he)?)
    };
    let mut parts: Vec<(Option<crate::SolidKey>, Vec<VertexKey>)> = Vec::new();
    for &vertex in group {
        let s = solid(vertex);
        match parts.iter_mut().find(|(k, _)| *k == s) {
            Some((_, part)) => part.push(vertex),
            None => parts.push((s, vec![vertex])),
        }
    }
    parts.into_iter().map(|(_, part)| part).collect()
}

/// **Where the corners that several solids have at one point land**
/// ([`touching`]).
pub(crate) enum Touching<T: Real> {
    /// On one point, each to the band's zero: the first solid's.
    One(Point3<T>),
    /// Apart: the group parted by solid.
    Apart(Vec<Vec<VertexKey>>),
    /// Two corners of one solid, `gap` apart: one solid does not part, so the
    /// move is refused at `vertex`.
    Torn {
        /// The second of the two.
        vertex: VertexKey,
        /// How far from the first it lands.
        gap: T,
    },
    /// Two corners of one solid in the band of each other.
    Undecided(geom_core::Indeterminate),
    /// Not said: the group is one corner, or a corner was refused alone, or two
    /// solids' stand in the band of each other. The joint solve answers.
    Unread,
}

/// **Each corner solved on its own surfaces**, by `solve`, where `group` is
/// several. They touch at a point and share no surface's motion, so a point near
/// all their surfaces at once is not a corner of any: between one's near-parallel
/// walls such a point can stand as far along them as another's ask.
///
/// The corners may be two solids', which part where theirs do, or one solid's,
/// which meets itself there and cannot.
pub(crate) fn touching<T: Decide>(
    body: &Body<T>,
    group: &[VertexKey],
    band: Band,
    mut solve: impl FnMut(&[VertexKey]) -> Option<Point3<T>>,
) -> Touching<T> {
    if group.len() < 2 {
        return Touching::Unread;
    }
    let apart = |a: Point3<T>, b: Point3<T>| {
        decide(
            ReplaceFaceRead::CornersTouch,
            Margin::of(a.distance(b)),
            band,
        )
    };
    let parts = split_by_solid(body, group);
    let mut landed = Vec::new();
    for part in &parts {
        let own: Option<Vec<Point3<T>>> = (part.chunks(1)).map(&mut solve).collect();
        let Some([first, others @ ..]) = own.as_deref() else {
            return Touching::Unread;
        };
        for (&other, &vertex) in others.iter().zip(&part[1..]) {
            match apart(*first, other) {
                Ok(Sign::Zero) => {}
                Ok(Sign::Positive | Sign::Negative) => {
                    let gap = first.distance(other);
                    return Touching::Torn { vertex, gap };
                }
                Err(source) => return Touching::Undecided(source.erased()),
            }
        }
        landed.push(*first);
    }
    let [first, others @ ..] = landed.as_slice() else {
        return Touching::Unread;
    };
    let gaps: Vec<_> = (others.iter()).map(|&other| apart(*first, other)).collect();
    if gaps.iter().any(|g| matches!(g, Ok(Sign::Positive))) {
        Touching::Apart(parts)
    } else if gaps.iter().all(|g| matches!(g, Ok(Sign::Zero))) {
        Touching::One(*first)
    } else {
        Touching::Unread
    }
}

/// One re-anchored edge: its key, its new spec, and, where its carrier
/// is unwound ([`plan_reanchors`]), the distance its corner's chart
/// moved by.
pub(crate) type Reanchored<T> = (EdgeKey, EdgeCurveSpec<T>, Option<T>);

/// The edges that end at a moved vertex without lying on the replaced
/// face's boundary: their carriers are unchanged (the surfaces that
/// hold them did not move) and only the parameter at the moved end —
/// and, for a mapped description, the sketch endpoint that parameter
/// images — is re-anchored.
///
/// **An edge on a closed spline takes its turn from the way its corner
/// went.** The root is sought along the loop from the parameter that the
/// end had, over the one turn ahead, and its parameter is stored as found,
/// never brought back by a turn. So the span between the two ends is the
/// arc that they left, and one that runs backward is refused
/// ([`ReplaceFaceError::ReanchorCollapse`]).
///
/// **An end that no root placed was carried with its face**, which on a loop
/// is a move within ε: the walls that a loop lies on do not both hold a
/// longer one. Where the corner still stands within ε of the edge's old end
/// it went nowhere, and the end keeps its parameter. Anywhere else, which way
/// round it went is not known, and it is refused
/// ([`ReplaceFaceError::CornerSection`]).
///
/// A clamped spline's parameter is a foot point read through
/// `spline_foot` ([`crate::AtRestPolicy::spline_foot`]); a scalar holding
/// none refuses with [`ReplaceFaceError::NurbsLaneUnsupported`]. A
/// move through an edge's far end is refused with the distance its
/// corner's chart moved by ([`ReplaceFaceError::ReanchorCollapse`]).
/// Each spec carries that distance where its carrier is unwound (a line
/// or a spline, with no turn to choose), the carriers whose non-forward
/// span the attach door is read as that collapse.
pub(crate) fn plan_reanchors<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    boundary: &[EdgeKey],
    corners: &Corners<T>,
    band: Band,
    tol: Tol,
    spline_foot: Option<impl geom_brep::SplineFootOf<T>>,
) -> Result<Vec<Reanchored<T>>, ReplaceFaceError<T>> {
    let moved = corners.moved_points();
    // The run's R, which a spline foot is posed against
    // (`geom::one_foot`).
    let run_r = tol.rounding_reach().get();
    let on_boundary: std::collections::BTreeSet<EdgeKey> = boundary.iter().copied().collect();
    let solved = &corners.solved;
    let mut out = Vec::new();
    let keys: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for edge in keys {
        if on_boundary.contains(&edge) {
            continue;
        }
        let edge_data = body.proven_edge(edge);
        let he_plus = edge_data.record().he_plus;
        let start = linked(
            &body.half_edges,
            he_plus,
            EntityId::HalfEdge,
            EntityId::Edge(edge),
            "he_plus",
        )
        .start;
        let end = body.proven_half_edge_end(he_plus);
        let at = |v: VertexKey| moved.get(&v).copied();
        let (new_start, new_end) = (at(start), at(end));
        if new_start.is_none() && new_end.is_none() {
            continue;
        }
        let offset_at = |v: VertexKey| {
            corners
                .groups
                .iter()
                .zip(&corners.offsets)
                .find(|((group, _), _)| group.contains(&v))
                .map(|(_, d)| *d)
        };
        // The distance a collapse of this edge names: the move that
        // rooted the end, else the move that placed its corner.
        let distance_at = |v: VertexKey, is_start: bool| {
            solved
                .iter()
                .find(|(e, s, ..)| *e == edge && *s == is_start)
                .map(|(.., d)| *d)
                .or_else(|| offset_at(v))
        };
        let d = new_start
            .and(distance_at(start, true))
            .or_else(|| distance_at(end, false))
            .unwrap_or_else(|| unreachable!("{edge:?} ends at a moved corner, read off its group"));
        let Some(curve) = edge_data.certified() else {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "it has no curve to re-attach",
            });
        };
        let carrier = curve.stored_carrier().clone();
        let (mut t0, mut t1) = curve.params();
        let span = (t0, t1);
        let mut description = curve.restated_description();
        for (point, is_start) in [(new_start, true), (new_end, false)] {
            let Some(point) = point else { continue };
            let (t_old, t_other) = if is_start { span } else { (span.1, span.0) };
            let vertex = if is_start { start } else { end };
            let root = solved
                .iter()
                .find(|(e, s, ..)| *e == edge && *s == is_start)
                .map(|(_, _, t, _)| *t);
            let d = distance_at(vertex, is_start).unwrap_or(d);
            // Anchored at the parameter THIS ENDPOINT had, not at the
            // span's midpoint: the stored range is the traversed arc,
            // not a canonical one, so the turn it sits on is the datum
            // the re-anchor must keep. An offset moves an end along its
            // carrier, so the new parameter is a step from the old one, and
            // `param_beside` ends the step the shorter way round. The `gap`
            // gate below cannot see which way that is: both copies of the
            // point are the point, and what differs is the stored span, by
            // a whole turn. So a box that does not say which way holds both.
            //
            // A clamped spline has no turn to mistake, and its read is
            // Newton from `t_old`, whose risk is a different stationary
            // point. That is a point the gate below measures, so it refuses
            // rather than storing a wrong span unless the carrier passes
            // within ε of itself; one that closes on itself is where that
            // read misnames its refusal
            // (`work/shell/reanchor-reads-a-closed-spline-carrier-from-the-seed-side-only.md`),
            // and `geom_brep`'s `foot_rows` pins that the seed is what
            // picks the foot.
            //
            // A spline carrier has no closed-form inverse: its parameter
            // is Newton's foot from the same anchor. A foot the domain
            // clamp stopped at an end is the carrier's end, which an
            // outward move runs past — the gate below then refuses that
            // by name rather than as a point off the carrier.
            // A corner the solve placed by a root along this edge is that
            // root; any other is read off the carrier from the endpoint's
            // old parameter and must be the corner.
            let t_new = match root {
                Some(t) => t,
                None => {
                    let (t_new, clamped_at, along) = match carrier.curve() {
                        Curve3::Nurbs(spline) => {
                            let foot =
                                spline_foot.ok_or(ReplaceFaceError::NurbsLaneUnsupported {
                                    edge,
                                    scalar: T::NAME,
                                })?;
                            let found = carrier_foot(
                                foot.carrier_foot(spline, point, t_old, band, run_r),
                                spline,
                            )
                            .map_err(|error| {
                                ReplaceFaceError::ReanchorInconclusive { edge, error }
                            })?;
                            (found.t, found.clamped, found.along)
                        }
                        // A point of a loop does not say which way round
                        // the corner went, unless it went nowhere.
                        Curve3::Periodic(_) => {
                            let gone = carrier.eval(t_old).distance(point);
                            if gap_within_eps_along(gone, None, tol, band)? {
                                continue;
                            }
                            return Err(ReplaceFaceError::CornerSection {
                                vertex,
                                edge,
                                verdict: crate::offset_derive::CornerVerdict::Unsupported {
                                    what: "the corner was not followed along that edge's closed \
                                           curve, so which way round it went is not known",
                                },
                            });
                        }
                        Curve3::Line(_)
                        | Curve3::Circle(..)
                        | Curve3::Ellipse(..)
                        | Curve3::Spiric { .. } => (
                            carrier.param_beside(point, t_old).unwrap_or_else(|| {
                                unreachable!("`param_beside` inverts every analytic kind")
                            }),
                            None,
                            None,
                        ),
                    };
                    let on = carrier.eval(t_new);
                    corner_beyond_range(vertex, [(on, point)])?;
                    let gap = on.distance(point);
                    let along = if geom::one_foot::mutant("gap-along-zero") {
                        None
                    } else {
                        along
                    };
                    if !gap_within_eps_along(gap, along, tol, band)? {
                        let Some(end) = clamped_at else {
                            return Err(ReplaceFaceError::VertexDisagreement { vertex, gap });
                        };
                        // The end the clamp stopped at is the edge's FAR end
                        // when the move ran through the whole edge, read off
                        // the feet of the edge's own two ends.
                        let (Curve3::Nurbs(spline), Some(foot)) = (carrier.curve(), spline_foot)
                        else {
                            unreachable!("only the spline foot clamps")
                        };
                        let foot_of = |t: T| {
                            carrier_foot(
                                foot.carrier_foot(spline, carrier.eval(t), t, band, run_r),
                                spline,
                            )
                            .map(|p| p.place)
                            .map_err(|error| ReplaceFaceError::ReanchorInconclusive { edge, error })
                        };
                        let (own, far) = (foot_of(t_old)?, foot_of(t_other)?);
                        return Err(if (end - far).abs() < (end - own).abs() {
                            ReplaceFaceError::ReanchorCollapse { edge, offset: d }
                        } else {
                            ReplaceFaceError::ReanchorPastCarrierEnd { edge, gap }
                        });
                    }
                    t_new
                }
            };
            if is_start {
                t0 = t_new;
            } else {
                t1 = t_new;
            }
        }
        // A loop has no end to run off, so whether one corner ran past the
        // other is asked here. Two that met going round the rest of it
        // would span a turn, which the attach door refuses.
        if matches!(*carrier, Curve3::Periodic(_)) && !is_ahead(&carrier, (t0, t1), band)? {
            return Err(ReplaceFaceError::ReanchorCollapse { edge, offset: d });
        }
        // The sketch record beside the edge ends where the edge now does.
        let corner = |v: VertexKey, moved: Option<Point3<T>>| {
            moved.unwrap_or_else(|| body.point_of(v, proven(&body.vertices, v, EntityId::Vertex)))
        };
        let ends = (corner(start, new_start), corner(end, new_end));
        let restated = |m| crate::offset_restate::reauthor(m, &carrier, ends, edge, band);
        match &mut description {
            EdgeDescriptionSpec::Scaffold(m)
            | EdgeDescriptionSpec::Chart {
                declared: Some(m), ..
            }
            | EdgeDescriptionSpec::OnPair {
                declared: Some(m), ..
            } => *m = restated(*m)?,
            EdgeDescriptionSpec::Intersection { .. }
            | EdgeDescriptionSpec::TangentIntersection { .. }
            | EdgeDescriptionSpec::OnPair { declared: None, .. }
            | EdgeDescriptionSpec::Chart { declared: None, .. } => {}
        }
        // **The witness follows the parameter range.** An intrinsic
        // description's witness is pinned to the edge's MID-PARAMETER
        // point, so re-anchoring an endpoint moves the point the
        // witness has to be — a stored witness from the old range
        // fails `WitnessMidpoint` at the very gate that re-attaches it.
        // The carrier did not move, so the new witness is that carrier
        // read at the new midpoint.
        description = match description {
            mut spec @ (EdgeDescriptionSpec::Intersection { .. }
            | EdgeDescriptionSpec::TangentIntersection { .. }) => {
                crate::offset_restate::repin(&mut spec, (&carrier, t0, t1));
                spec
            }
            // The re-anchor changes the edge's extent, which the
            // must-carry verdict reads, so the pair is asked again over
            // the edge as it now runs; its surfaces hold.
            EdgeDescriptionSpec::OnPair { pair, declared } => {
                let [ka, kb] = pair.keys();
                let surface = |k| {
                    body.get_surface(k).unwrap_or_else(|miss| {
                        crate::live::described_link(EntityId::Edge(edge), "description", k, miss)
                    })
                };
                crate::offset_restate::re_ask_on_pair(
                    edge,
                    [(ka, surface(ka)), (kb, surface(kb))],
                    &carrier,
                    (t0, t1),
                    crate::wedge_reach(
                        body,
                        crate::edge_faces(body, edge),
                        &carrier,
                        (t0, t1),
                        band,
                    )
                    .bounds(),
                    || Ok(declared),
                    band,
                )?
            }
            // An image is asked the same, between the edge's faces.
            chart @ EdgeDescriptionSpec::Chart { wrap: false, .. } => Body::reask_chart_on(
                &crate::wedge_reach::FacePoints::of(body),
                edge,
                &*crate::offset_restate::as_read(edge, &carrier, (t0, t1))?,
                (t0, t1),
                band,
            )
            .map_err(|refusal| crate::offset_restate::pair_refusal(edge, refusal))?
            .unwrap_or(chart),
            other @ (EdgeDescriptionSpec::Chart { .. } | EdgeDescriptionSpec::Scaffold(_)) => other,
        };
        // A line or a clamped spline has no turn to choose, so a span
        // that stops being forward on it is the move's length alone.
        let unwound = matches!(*carrier, Curve3::Line(_) | Curve3::Nurbs(_)).then_some(d);
        let spec = EdgeCurveSpec {
            description,
            carrier,
            param_start: t0,
            param_end: t1,
        };
        // Its surfaces hold, so its images are placed on the body's.
        let spec = body
            .placed_spec(crate::EdgeSubject::Keyed(edge), spec, band)
            .map_err(|error| ReplaceFaceError::Op {
                edge: Some(edge),
                error: error.from_driver(),
            })?;
        out.push((edge, spec, unwound));
    }
    Ok(out)
}

/// The moved corners: each group of vertex copies on one point, and
/// where it lands; and the parameters the roots that placed them read
/// on the untouched edges they were sought along.
pub(crate) struct Corners<T: Real> {
    pub(crate) groups: Vec<(Vec<VertexKey>, Point3<T>)>,
    /// Beside each group, the distance the first chart moving it moved
    /// by: what a move through an edge there is refused with where no
    /// root along the edge names its own (`solved`).
    pub(crate) offsets: Vec<T>,
    /// `(edge, is_start, t, d)`: the corner at that end of an untouched
    /// edge is its carrier at `t`, rooted on a surface moved by `d`.
    solved: Vec<(EdgeKey, bool, T, T)>,
    /// The corners placed by roots rather than by the transports.
    rooted: Vec<VertexKey>,
    /// Of those, the corners their planes placed ([`planar_corner`]).
    planar: Vec<VertexKey>,
}

impl<T: Real> Corners<T> {
    /// No corner.
    pub(crate) fn none() -> Self {
        Self {
            groups: Vec::new(),
            offsets: Vec::new(),
            solved: Vec::new(),
            rooted: Vec::new(),
            planar: Vec::new(),
        }
    }

    /// These corners and `more`.
    pub(crate) fn and(&mut self, more: Self) {
        self.groups.extend(more.groups);
        self.offsets.extend(more.offsets);
        self.solved.extend(more.solved);
        self.rooted.extend(more.rooted);
        self.planar.extend(more.planar);
    }

    /// Where each moved vertex lands, by key: the first group naming
    /// it decides, as a `find` over [`Corners::groups`] would.
    pub(crate) fn moved_points(&self) -> BTreeMap<VertexKey, Point3<T>> {
        let mut moved = BTreeMap::new();
        for (group, point) in &self.groups {
            for &v in group {
                moved.entry(v).or_insert(*point);
            }
        }
        moved
    }
}

/// **A surface that moves, as the corner solve reads it**: what it wore
/// and what it moves onto, whatever moves it.
pub(crate) struct MovedSurface<'s, T: Real> {
    /// The key its faces wear before the move.
    pub(crate) key: SurfaceKey,
    /// Where it moves to.
    pub(crate) to: &'s Surface<T>,
    /// How far it moves: what a move through a whole edge is refused with.
    pub(crate) by: T,
    /// The surface it is offset from, by [`Self::by`]; `None` for one that
    /// turns, which no surface beside it holds.
    pub(crate) offset_from: Option<&'s Surface<T>>,
}

/// The surface `key` names once the charts have moved: a moved one's new
/// surface, a held one's own.
fn surface_after<'a, T: Real>(
    body: &'a Body<T>,
    charts: &'a [MovedChart<'_, T>],
    key: SurfaceKey,
) -> &'a Surface<T> {
    match moved_of(charts, key) {
        Some(chart) => chart.new_surface(),
        None => body.get_surface(key).unwrap_or_else(|miss| {
            unreachable!("{key:?} is a face's described surface, read off a live face: {miss}")
        }),
    }
}

/// Where a carrier an edge meets a moved corner on came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// Transported by the move, or left where it was.
    Kept,
    /// A section the move derived ([`derive_edge`]), the carrier ending
    /// where the edge's reading does.
    Derived,
    /// A derived section whose carrier runs on past the edge
    /// (`Sectioned::over`), a marched one's component or an open conic's
    /// arc: its own end is no end of the edge's.
    RunsPast,
}

impl Made {
    /// Whether the move derived it.
    fn derived(self) -> bool {
        self != Self::Kept
    }
}

/// One end of an [`Incident`] edge.
struct IncidentEnd<T: Real> {
    is_start: bool,
    /// The parameter of the edge's carrier to seek the end from.
    seed: T,
    /// The way the old edge ran at the old corner.
    ran: Vec3<T>,
}

/// One edge meeting a moved corner, as the corner solve reads it.
struct Incident<T: Real> {
    edge: EdgeKey,
    /// Its carrier after the move: the plan's on the boundary, its own
    /// elsewhere.
    carrier: Curve3<T>,
    sides: [SurfaceKey; 2],
    /// Each of its ends at the corner.
    ends: Vec<IncidentEnd<T>>,
    boundary: bool,
    made: Made,
    /// The span of `carrier` the edge runs over: the region a root along
    /// it is levered by ([`corner_arm`] on the spline lane, its reach
    /// from the root on the analytic one).
    span: (T, T),
}

/// **The lever a root along a spline `carrier` over `[t0, t1]` is
/// decided at**: the span's extent, the spline lane isolating its roots
/// over the whole span. On a derived spline section the span is the
/// section's own domain ([`derive_edge`]). An analytic carrier's root is
/// levered at the span's reach from the root
/// ([`crate::offset_derive::analytic_root`]).
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
pub(crate) fn corner_arm<T: Decide>(carrier: &Curve3<T>, t0: T, t1: T) -> geom_core::Lever<T> {
    geom_brep::edge_extent_inf(carrier, t0, t1)
}

/// **Whether every gap of `gaps` is within ε**, each with how far along
/// another candidate for it lies ([`within_eps_along`]): any gap decided past
/// ε is the disagreement, whatever an earlier gap read (a gap in band is
/// kept). One question, [`ReplaceFaceRead::GapPast`], whose record holds
/// whether one is. `Some` of that gap and its index where one is past
/// ε, `None` where every gap is within it.
///
/// **Which gap is reported is a choice among true reports.** The index
/// and the gap are a witness, and every answering rung's is a gap decided
/// past ε. They become [`ReplaceFaceError::VertexDisagreement`]'s vertex
/// and gap, whose ending is "not yet" and sizes nothing, and the shell
/// operation reads the vertex back to name the face that failed
/// (`shell::offending_face`, `ShellError::Face`; the editor's shell verb
/// carries it on). So rung order chooses which disagreeing vertex, and
/// which face, the user is told about, and every choice is a true one.
///
/// # Errors
///
/// The kept reading, where no gap is past ε and one is in band.
fn gaps_apart<T: Decide>(
    gaps: impl IntoIterator<Item = (T, Option<Reach>)>,
    tol: Tol,
    band: Band,
) -> Result<Option<(usize, T)>, Indeterminate> {
    // any-climb: pin — a_pair_past_eps_answers_past_a_pair_in_band
    climb_any_found(
        ReplaceFaceRead::GapPast,
        gaps.into_iter().enumerate(),
        |(at, (gap, along))| {
            within_eps_along(gap, along, tol, band).map(|within| (!within).then_some((at, gap)))
        },
        |&kept| Ok(Refusal::Margin(kept)),
    )
}

/// **Whether a corner's points are past the range apart**
/// ([`ReplaceFaceError::VertexBeyondRange`]): two points whose every
/// coordinate is finite and whose distance is not. A point with a
/// coordinate of no number is poison, which the gap's decision reads as
/// no sign and escalates.
fn corner_beyond_range<T: Real>(
    vertex: VertexKey,
    pairs: impl IntoIterator<Item = (Point3<T>, Point3<T>)>,
) -> Result<(), ReplaceFaceError<T>> {
    let finite = |p: Point3<T>| p.x.is_bounded() && p.y.is_bounded() && p.z.is_bounded();
    match pairs
        .into_iter()
        .any(|(a, b)| finite(a) && finite(b) && !a.distance(b).is_bounded())
    {
        true => Err(ReplaceFaceError::VertexBeyondRange { vertex }),
        false => Ok(()),
    }
}

/// **Whether one corner's solved points are one point**: every pair
/// within ε ([`gaps_apart`]), each point read for every candidate within
/// its reach along (a stored crossing's bracket length; none for a point
/// the model holds), so a pair is within ε only where every pair of
/// candidates is, and apart only where every pair is
/// ([`within_eps_along`]). `Some` of a pair's gap where one is past ε,
/// `None` where every pair is within it.
///
/// # Errors
///
/// The kept reading, where no pair is past ε and one is in band or
/// straddles it.
fn corner_apart<T: Decide>(
    points: &[(Point3<T>, Option<Reach>)],
    tol: Tol,
    band: Band,
) -> Result<Option<T>, Indeterminate> {
    let pairs = points.iter().enumerate().flat_map(|(i, a)| {
        points[i + 1..]
            .iter()
            .map(move |b| (a.0.distance(b.0), Reach::both(a.1, b.1)))
    });
    gaps_apart(pairs, tol, band).map(|apart| apart.map(|(_, gap)| gap))
}

/// **Whether a distance `gap` read at one candidate is within ε for every
/// candidate within `along` of it** (metres; a stored crossing's reach):
/// within where `gap + along` is, past where `gap − along` is, and
/// otherwise undecided over the two, one decision under
/// `ReplaceFaceRead::VertexAgreement`. With no reach the gap is read as
/// itself. The file's one reading of "within ε".
///
/// # Errors
///
/// The band's escalation, over the two ends where they do not agree.
fn within_eps_along<T: Decide>(
    gap: T,
    along: Option<Reach>,
    tol: Tol,
    band: Band,
) -> Result<bool, Indeterminate> {
    let source = |kept| {
        let (KeptReading::InBand(source) | KeptReading::Blocked(source)) = kept;
        source
    };
    let margin = gap_within_eps_margin(gap, tol);
    let row = ReplaceFaceRead::VertexAgreement;
    // A margin that is no finite number is the ladder's funnel's, which keeps
    // one that it cannot read rather than decide it maximally past.
    if !geom_core::is_finite_length(margin.value()) {
        return decided(row, margin, band)
            .map(|d| d.sign != Sign::Negative)
            .map_err(source);
    }
    // The claim `gap ≤ ε`, whose `within` is `ε − gap`. It holds up to the
    // band's zero past ε, a gap of 2ε, and fails from its escalation past.
    decide_bound_reaching(row, margin, along, band)
        .map(|kept| kept == Kept::Holds)
        .map_err(Escalation::erased)
}

/// **Whether the distance `gap`, in metres, is within ε**
/// (`ReplaceFaceRead::VertexAgreement`): two points that should be one corner, a
/// corner and the edge read at it, or a carrier's end and the surface
/// it stands in for a root on. The module's one read of ε: a corner is
/// held to it on every surface.
///
/// The margin `ε − gap` is decided at the band (ε, K·ε), so a gap up to
/// 2ε reads coincident, one past ε + K·ε does not, and one between the
/// two escalates by the predicate's name.
///
/// [`within_eps_along`] for a re-anchor's gap: that reading of a gap whose
/// point stands anywhere within `along` of the one it was read at, the one
/// form every solved value with a reach is held to ε by (a corner's crossing,
/// a carrier's foot).
///
/// # Errors
///
/// [`ReplaceFaceError::Escalated`], as [`within_eps_along`]'s.
fn gap_within_eps_along<T: Decide>(
    gap: T,
    along: Option<Reach>,
    tol: Tol,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    within_eps_along(gap, along, tol, band).map_err(|source| ReplaceFaceError::Escalated { source })
}

/// [`gap_within_eps_along`]'s margin, `ε − gap`: negative where `gap` is past ε.
fn gap_within_eps_margin<T: Decide>(gap: T, tol: Tol) -> Margin<T> {
    Margin::of(eps_of::<T>(tol) - gap)
}

/// The run's ε at `T`, the file's one read of it on the chain.
fn eps_of<T: Decide>(tol: Tol) -> T {
    geom_core::BandWidth::of_eps(tol).at::<T>()
}

/// The parameter of `point`'s foot on the spline `carrier`, nearest
/// `seed`, as the lane found it ([`geom_brep::SplineFootAt`]): the
/// admitted foot with how far along another candidate its check admits
/// could lie, or, where the residual points out of the domain at an end,
/// the carrier's held end knot (the value `corner_of_root`'s short root
/// enters too) and which end, with nothing to reach. With the place the
/// foot stands at, an `f64` a clamp's end reading compares.
fn carrier_foot<T: Decide>(
    foot: Result<geom_brep::SplineFootAt<T>, geom::one_foot::FootUnsettled>,
    carrier: &NurbsCurve3<T>,
) -> Result<CarrierFoot<T>, geom::one_foot::FootUnsettled> {
    use geom::one_foot::HeldEnd;
    let ((lo, hi), (held_lo, held_hi)) = (carrier.domain(), carrier.knot_values().domain());
    Ok(match foot? {
        geom_brep::SplineFootAt::Admitted { t, along } => CarrierFoot {
            t,
            along,
            clamped: None,
            place: t.middle().unwrap_or(f64::NAN),
        },
        geom_brep::SplineFootAt::End(HeldEnd::Lo) => CarrierFoot {
            t: held_lo,
            along: None,
            clamped: Some(lo),
            place: lo,
        },
        geom_brep::SplineFootAt::End(HeldEnd::Hi) => CarrierFoot {
            t: held_hi,
            along: None,
            clamped: Some(hi),
            place: hi,
        },
    })
}

/// [`carrier_foot`]'s reading.
struct CarrierFoot<T> {
    /// The stored parameter.
    t: T,
    /// How far along another candidate could lie, `None` where there is
    /// none.
    along: Option<Reach>,
    /// The domain end the foot stands at, where it does.
    clamped: Option<f64>,
    /// The place the foot stands at, compared and never stored.
    place: f64,
}

/// **A corner's root along the spline carrier of `edge`**, the one
/// [`Sought`] names: the lane's isolated root, or the carrier's near end where
/// the surface lies past it within ε — ε is what a corner is held to on
/// every surface, and `read_ends` and `plan_reanchors` accept an end by
/// the same predicate. Past ε the near end refuses
/// [`ReplaceFaceError::ReanchorPastCarrierEnd`] with its gap, and a
/// move through the whole carrier [`ReplaceFaceError::ReanchorCollapse`].
///
/// The ends of one made [`Made::RunsPast`] are no edge's and no wall's: they are where
/// its reading's region cut it, or a loop's view was opened. A surface it
/// does not meet between them has no root on it
/// ([`CornerVerdict::NoRoot`](crate::offset_derive::CornerVerdict::NoRoot)).
///
/// The inner `Err` is a lane verdict on a DERIVED section, which
/// contributes no root (the caller keeps it for a corner nothing
/// roots): the section is held to each corner by `read_ends` within ε
/// whatever roots it, a surface kind the lane does not root (anything
/// but a plane) was never asked of it before it was seeded, and a graze
/// is decided over the section's whole domain, which on a fit wider
/// than the face reaches past the edge. On any other carrier the
/// verdict refuses the corner.
///
/// The root is the crossing the storing door admitted, and a short
/// root's end the carrier's own end knot
/// ([`crate::offset_derive::SplineRoot`]); whether either is the corner
/// is decided at it, by the corner's pairwise agreement within ε. A
/// short root's gap is measured at that end, one stated number with no
/// other candidate, and is held to ε as every gap is.
#[allow(clippy::type_complexity)]
fn corner_of_root<T: Decide>(
    root: Result<
        Result<crate::offset_derive::SplineRoot<T>, crate::offset_derive::CornerVerdict<T>>,
        Indeterminate,
    >,
    (vertex, edge, made): (VertexKey, EdgeKey, Made),
    d: T,
    band: Band,
    tol: Tol,
) -> Result<Result<(T, Option<Reach>), crate::offset_derive::CornerVerdict<T>>, ReplaceFaceError<T>>
{
    use crate::offset_derive::{CornerVerdict, SplineRoot};
    use geom_brep::curve_face::Candidates;
    // A reading in the band: on a derived section it contributes no root,
    // as every non-fault verdict does there; on any other it refuses the
    // corner, naming its vertex, as a margin question.
    let root = root.unwrap_or_else(|source| Err(CornerVerdict::Undecided { source }));
    match root {
        Ok(SplineRoot::At(stored)) => {
            let (t, _, candidates) = stored.into_parts();
            let along = match candidates {
                Candidates::Within(reach) => reach.along(),
                Candidates::Model => None,
            };
            Ok(Ok((t, along)))
        }
        Ok(SplineRoot::Short {
            end,
            near_gap,
            near: true,
        }) if gap_within_eps_along(near_gap, None, tol, band)? => Ok(Ok((end, None))),
        Ok(SplineRoot::Short { .. }) if made == Made::RunsPast => Ok(Err(CornerVerdict::NoRoot)),
        Ok(SplineRoot::Short {
            near_gap,
            near: true,
            ..
        }) => Err(ReplaceFaceError::ReanchorPastCarrierEnd {
            edge,
            gap: near_gap,
        }),
        Ok(SplineRoot::Short { near: false, .. }) => {
            Err(ReplaceFaceError::ReanchorCollapse { edge, offset: d })
        }
        // A fault is never passed over, on a derived section or not.
        Err(verdict) if made.derived() && !matches!(verdict, CornerVerdict::Fault { .. }) => {
            Ok(Err(verdict))
        }
        Err(verdict) => Err(ReplaceFaceError::CornerSection {
            vertex,
            edge,
            verdict,
        }),
    }
}

/// What a plane's root along a spline carrier is read with.
struct Rooting<S> {
    lane: Option<S>,
    band: Band,
    tol: Tol,
}

/// A root a corner stands on, with its reach along, or the verdict of a
/// derived section it was passed over for ([`corner_of_root`]).
type Rooted<T> = Result<(T, Option<Reach>), crate::offset_derive::CornerVerdict<T>>;

impl<S> Rooting<S> {
    /// The root of `surface` along the spline `carrier` that `sought` names
    /// ([`corner_of_root`]).
    ///
    /// A held edge's loop has no end for a corner to run off: one turn of it
    /// holds every root, and a corner that goes round it and meets none has
    /// none ([`CornerVerdict::NoRoot`](crate::offset_derive::CornerVerdict::NoRoot)).
    /// One that sets out along its edge and comes back through the old plane
    /// first says so with the distance
    /// ([`CornerVerdict::ComesBack`](crate::offset_derive::CornerVerdict::ComesBack)).
    fn of<T: Decide>(
        &self,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        sought: Sought<'_, T>,
        (vertex, edge, made, d): (VertexKey, EdgeKey, Made, T),
    ) -> Result<Rooted<T>, ReplaceFaceError<T>>
    where
        S: crate::SectionLaneOf<T>,
    {
        use crate::offset_derive::{CornerVerdict, SplineRoot};
        let Some(net) = net_about(edge, carrier, sought)? else {
            unreachable!("a root is sought through the lane on a spline only")
        };
        let lane = self.lane.ok_or(ReplaceFaceError::NurbsLaneUnsupported {
            edge,
            scalar: T::NAME,
        })?;
        let root = lane.root(surface, &net, sought, self.band);
        if carrier.period().is_some()
            && made == Made::Kept
            && matches!(root, Ok(Ok(SplineRoot::Short { near: true, .. })))
        {
            return Err(ReplaceFaceError::CornerSection {
                vertex,
                edge,
                verdict: CornerVerdict::NoRoot,
            });
        }
        // An inward walk is denied a root for its return alone.
        if made == Made::Kept
            && matches!(sought, Sought::Along(travel) if !travel.outward)
            && matches!(root, Ok(Err(CornerVerdict::NoRoot)))
        {
            return Err(ReplaceFaceError::CornerSection {
                vertex,
                edge,
                verdict: CornerVerdict::ComesBack { offset: d },
            });
        }
        corner_of_root(root, (vertex, edge, made), d, self.band, self.tol)
    }

    /// The root a corner travels to along the spline `carrier`, as the plane
    /// at its place on it moves from `old` to `new` ([`Travel`]), `outward`
    /// saying whether a way along it is; its old place where the plane moves
    /// by no more than ε.
    fn travelled<T: Decide>(
        &self,
        (carrier, span): (&Curve3<T>, (T, T)),
        (from, outward): (T, impl FnOnce(geom::ParamSide) -> bool),
        (old, new): (&Surface<T>, &Surface<T>),
        place: (VertexKey, EdgeKey, Made, T),
    ) -> Result<Rooted<T>, ReplaceFaceError<T>>
    where
        S: crate::SectionLaneOf<T>,
    {
        use crate::offset_derive::{CornerVerdict, travel};
        let (vertex, edge, made, _) = place;
        let arm = geom_brep::edge_extent_inf(carrier, span.0, span.1);
        let travel = travel((old, new), (carrier, from), outward, arm, self.band)
            .unwrap_or_else(|source| Err(CornerVerdict::Undecided { source }));
        match travel {
            Ok(Some(travel)) => self.of(carrier, new, Sought::Along(travel), place),
            Ok(None) => Ok(Ok((from, None))),
            Err(verdict) if made.derived() => Ok(Err(verdict)),
            Err(verdict) => Err(ReplaceFaceError::CornerSection {
                vertex,
                edge,
                verdict,
            }),
        }
    }
}

/// Whether a way along an edge leaves it past the end a corner stands at, the
/// edge's start where `is_start`.
fn leaves(is_start: bool) -> impl Fn(geom::ParamSide) -> bool {
    move |way| is_start == (way == geom::ParamSide::Below)
}

/// The domain of a clamped spline, and `None` for any other carrier.
fn clamped_span<T: Decide>(carrier: &Curve3<T>) -> Option<(T, T)> {
    match carrier {
        Curve3::Nurbs(net) => Some(net.knot_values().domain()),
        _ => None,
    }
}

/// Where a corner lands along a curve found for it, and the surfaces it lies
/// on there, or why it has no place along it.
type Landed<T> =
    Result<((Point3<T>, Option<Reach>), [SurfaceKey; 3]), crate::offset_derive::CornerVerdict<T>>;

/// **The corner that two planes move together**, on the held surface of
/// `inc`, a section of one of them. No edge there is held, and the corner
/// travels along the curve that the planes' common line sweeps on the held
/// surface ([`crate::offset_derive::common_line_shift`]).
///
/// `None` where the corner is no such one: `inc` has not one moved side, not
/// exactly two surfaces move there, one of them is no plane or turns, so
/// that the planes keep no common direction, or neither has an edge with the
/// held surface. `None` too where the curve read is no
/// clamped spline, as a closed conic is not: the walk runs between its ends.
fn corner_of_two_moves<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plans: &[EdgePlan<T>],
    movers: &[&MovedSurface<'_, T>],
    (group, corner): (&[VertexKey], Point3<T>),
    inc: &Incident<T>,
    rooting: &Rooting<impl crate::SectionLaneOf<T>>,
) -> Result<Option<Landed<T>>, ReplaceFaceError<T>> {
    use crate::offset_derive::{CornerVerdict, common_line_shift, passes_nearest, section_near};
    let &[a, b] = movers else {
        return Ok(None);
    };
    let is_mover = |k: &SurfaceKey| [a.key, b.key].contains(k);
    let Some(held) =
        (inc.sides.into_iter().find(|k| !is_mover(k))).filter(|_| inc.sides.iter().any(is_mover))
    else {
        return Ok(None);
    };
    let (Some(old_a), Some(old_b)) = (a.offset_from, b.offset_from) else {
        return Ok(None);
    };
    let faces = [(old_a, a.to), (old_b, b.to)];
    if !(faces.iter())
        .all(|(old, new)| matches!((old, new), (Surface::Plane { .. }, Surface::Plane { .. })))
    {
        return Ok(None);
    }
    let esc = |source| ReplaceFaceError::Escalated { source };
    let band = rooting.band;
    // Whether the curve leaves the face between the two old edges: where one
    // plane, moved by itself, runs its corner off the other's. A way that
    // reads in the band is taken to stay, where a return is still asked for.
    let mut edges = 0_usize;
    let mut outward = false;
    for ((old, new), beside) in faces.into_iter().zip([b, a]) {
        for plan in plans.iter().filter(|p| {
            p.sides.contains(&held)
                && p.sides.contains(&beside.key)
                && (group.contains(&p.start) || group.contains(&p.end))
        }) {
            let Some(curve) = body
                .edge_views()
                .find(|view| view.key() == plan.edge)
                .and_then(|view| view.certified())
            else {
                continue;
            };
            edges += 1;
            let span = curve.params();
            let is_start = group.contains(&plan.start);
            let from = if is_start { span.0 } else { span.1 };
            let arm = geom_brep::edge_extent_inf(curve.carrier(), span.0, span.1);
            let on = (curve.carrier(), from);
            let way = crate::offset_derive::travel((old, new), on, leaves(is_start), arm, band);
            outward |= matches!(way, Ok(Ok(Some(travel))) if travel.outward);
        }
    }
    if edges == 0 {
        return Ok(None);
    }
    let arm = geom_brep::edge_extent_inf(&inc.carrier, inc.span.0, inc.span.1);
    let line = match common_line_shift(faces, corner, arm, band).map_err(esc)? {
        Ok(line) => line,
        Err(verdict) => return Ok(Some(Err(verdict))),
    };
    let wall = body.get_surface(held).unwrap_or_else(|miss| {
        unreachable!("{held:?} is a face's described surface, read off a live face: {miss}")
    });
    // The section is traced from the middle of a seed that runs the way the
    // line goes.
    let seed = Curve3::Line(geom::Line {
        origin: corner,
        dir: geom_core::UnitVec3::along(line.shift),
    });
    // cover-reader: refuses — the old edge's cover is the region a section is read over where its arm reads one; this pair is a plane and a spline wall, whose section reads none, so no size of it moves an answer; no cover refuses the edge typed
    let region = region_reach(inc.edge, crate::cover::arc_cover(&inc.carrier, inc.span))?;
    let traced = |over: (T, T)| -> Result<Option<Result<_, CornerVerdict<T>>>, _> {
        let pair = (&line.through, wall);
        let read = section_near(
            rooting.lane,
            pair,
            (&seed, over),
            (&region).into(),
            arm,
            band,
        );
        let path = match read.map_err(esc)? {
            Ok(path) => path,
            Err(why) => return Ok(Some(Err(CornerVerdict::PathUnread { why: Box::new(why) }))),
        };
        let Some(span) = clamped_span(&path) else {
            return Ok(None);
        };
        // The section is new, and may have more than one component: the walk
        // is on the one that holds the old corner.
        let (from, off) = passes_nearest(&path, span, corner, band);
        let apart = gaps_apart([(off, None)], rooting.tol, band).map_err(esc)?;
        Ok(Some(match apart {
            None => Ok((path, span, from)),
            Some(_) => Err(CornerVerdict::PathUnread {
                why: Box::new(crate::offset_derive::SectionVerdict::Unsupported {
                    what: "the curve found there does not pass through the corner",
                }),
            }),
        }))
    };
    // From the old corner, which the wall holds; and where no curve is read
    // from there, from its place on the new line. A wall cut to its face has
    // its own corner at the old one, where a trace has no room to start.
    let far = line.shift.norm();
    let read = match traced((T::zero() - far, far))? {
        Some(Err(first)) => traced((T::zero(), far + far))?.map(|again| again.map_err(|_| first)),
        read => read,
    };
    let (path, span, from) = match read {
        Some(Ok(read)) => read,
        Some(Err(verdict)) => return Ok(Some(Err(verdict))),
        None => return Ok(None),
    };
    let place = (group[0], inc.edge, Made::Derived, a.by);
    let rooted = rooting.travelled(
        (&path, span),
        (from, |_| outward),
        (&line.old, &line.new),
        place,
    );
    Ok(Some(match rooted {
        Ok(rooted) => rooted.map(|(t, along)| ((path.eval(t), along), [a.key, b.key, held])),
        // The held surface ends before the curve reaches the new line.
        Err(
            ReplaceFaceError::ReanchorPastCarrierEnd { .. }
            | ReplaceFaceError::ReanchorCollapse { .. },
        ) => Err(CornerVerdict::NoRoot),
        Err(refused) => return Err(refused),
    }))
}

/// The two Zeros taken jointly, where both are.
fn jointly(a: Option<MarginDiag>, b: Option<MarginDiag>) -> Option<MarginDiag> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.jointly(b)),
        (a, b) => a.or(b),
    }
}

/// **Where each moved corner of `keys` lands** (module docs). `plans`
/// holds a plan of every edge there with a moved side, and `boundary`
/// names those edges.
///
/// A corner where ONE chart is offset, and every held surface around which
/// holds that move (`offset_derive::holds_the_move`), is where the
/// transports put it. Any other corner is solved: along each edge
/// meeting it, the root of each surface there the edge does not lie
/// on, every moved surface standing as moved — a moved surface along
/// any edge, a held one along an edge with a moved side — never a
/// transported point tested afterwards. Every candidate is checked
/// against every other, PAIRWISE: a star comparison passes a spread of
/// up to 2ε, and the claim is that the re-derivation is coherent.
///
/// A spline or fitted surface is not rooted: the lane roots a plane
/// along a spline carrier and the closed forms an analytic surface. It
/// is not skipped either. A corner every edge of which is the section of
/// one pair of surfaces has no third surface to root, and is placed on
/// that section ([`place_on_pair`]). A candidate lies on the surface it roots and
/// on both sides of the edge it was rooted along, and every MOVED
/// surface at the corner must lie under at least one candidate, or the
/// corner refuses naming it ([`ReplaceFaceError::CornerSection`]).
///
/// A corner every wall of which is a plane has one place and no candidates:
/// it is moved from where it stands by what its walls move
/// ([`planar_corner`]). Its walls may be near parallel, where each candidate
/// is a rounding over their sine from the next.
///
/// Where no surface gives a root along any edge, the corner is where its
/// edges cross each other ([`edge_crossings`]).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn solve_corners<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plans: &[EdgePlan<T>],
    boundary: &[EdgeKey],
    keys: Vec<VertexKey>,
    charts: &[MovedSurface<'_, T>],
    band: Band,
    tol: Tol,
    section_lane: Option<impl crate::SectionLaneOf<T>>,
) -> Result<Corners<T>, ReplaceFaceError<T>> {
    use crate::offset_derive::CornerVerdict;
    let esc = |source| ReplaceFaceError::Escalated { source };
    let moved_of = |key: SurfaceKey| charts.iter().find(|c| c.key == key);
    let is_moved = |key: SurfaceKey| moved_of(key).is_some();
    let surface_of = |key: SurfaceKey| -> &Surface<T> {
        match moved_of(key) {
            Some(chart) => chart.to,
            None => body.get_surface(key).unwrap_or_else(|miss| {
                unreachable!("{key:?} is a face's described surface, read off a live face: {miss}")
            }),
        }
    };
    let mut holds: Vec<(SurfaceKey, SurfaceKey, Option<MarginDiag>)> = Vec::new();
    let mut corners = Corners::none();
    // One corner's solve, its rows pushed to `corners` only once it holds.
    let solve = |group: Vec<VertexKey>,
                 given: Option<Point3<T>>,
                 corners: &mut Corners<T>,
                 holds: &mut Vec<(SurfaceKey, SurfaceKey, Option<MarginDiag>)>|
     -> Result<(), ReplaceFaceError<T>> {
        let vertex = group[0];
        let old_point = body.resolve_vertex_point(vertex, crate::live::Proven);
        let incident = incident_edges(body, plans, boundary, &group, old_point)?;
        // The moved charts first, in the order they were named, then the
        // held ones in the order the incident edges reach them.
        // A refused section is no incident edge, and its moved side still
        // meets the corner.
        let sides: Vec<SurfaceKey> = incident.iter().flat_map(|i| i.sides).collect();
        let movers: Vec<&MovedSurface<'_, T>> = charts
            .iter()
            .filter(|c| {
                plans
                    .iter()
                    .filter(|p| group.contains(&p.start) || group.contains(&p.end))
                    .any(|p| p.sides.contains(&c.key))
            })
            .collect();
        let Some(d) = movers.first().map(|c| c.by) else {
            unreachable!(
                "{vertex:?} ends a planned edge, and every planned edge bounds a moved chart"
            )
        };
        let mut around: Vec<SurfaceKey> = movers.iter().map(|c| c.key).collect();
        for k in sides {
            if !around.contains(&k) {
                around.push(k);
            }
        }
        // The Zeros the held surfaces hold on, where they all do.
        let mut hold = None;
        let all_hold = match movers.as_slice() {
            &[
                &MovedSurface {
                    key,
                    by,
                    offset_from: Some(old_surface),
                    ..
                },
            ] => {
                let mut all_hold = true;
                for &k in around.iter().filter(|k| **k != key) {
                    let held = match holds.iter().find(|(m, h, _)| *m == key && *h == k) {
                        Some((.., held)) => *held,
                        None => {
                            let held = crate::offset_derive::holds_the_move(
                                old_surface,
                                surface_of(k),
                                None,
                                by,
                                band,
                            );
                            holds.push((key, k, held));
                            held
                        }
                    };
                    all_hold &= held.is_some();
                    hold = jointly(hold, held);
                }
                all_hold
            }
            _ => false,
        };
        let transported: Vec<Point3<T>> = plans
            .iter()
            .filter_map(|p| p.ends.map(|e| (p, e)))
            .flat_map(|(p, (a, b))| [(p.start, a), (p.end, b)])
            .filter(|(v, _)| group.contains(v))
            .map(|(_, point)| point)
            .collect();
        // Where two or more charts move, the transports place the corner
        // exactly when every edge meeting it was transported: each lies on
        // both its moved surfaces, so their ends agreeing (checked
        // pairwise below) puts the corner on every surface there.
        let refused_here = plans
            .iter()
            .filter(|p| group.contains(&p.start) || group.contains(&p.end))
            .find_map(|p| p.refused.clone());
        let carried_whole = movers.len() > 1
            && refused_here.is_none()
            && incident.iter().all(|i| i.boundary && !i.made.derived());
        // Each candidate with its reach along: a transported point and a
        // closed form's are the model's own, a stored crossing's is its
        // bracket's length.
        let points: Vec<(Point3<T>, Option<Reach>)> = if (all_hold || carried_whole)
            && !transported.is_empty()
        {
            if carried_whole {
                hold = (plans.iter())
                    .filter(|p| group.contains(&p.start) || group.contains(&p.end))
                    .fold(None, |hold, p| jointly(hold, p.hold));
            }
            let mut points = transported;
            if let Some(zero) = hold {
                for point in &mut points {
                    *point = resting_on(point, zero);
                }
            }
            points.into_iter().map(|p| (p, None)).collect()
        } else if refused_here.is_none()
            && let Some((point, held)) = planar_corner(
                body,
                (&group, old_point, given),
                &incident,
                (&around, movers.as_slice()),
                &surface_of,
                band,
            )
        {
            corners.rooted.extend(group.iter().copied());
            corners.planar.extend(group.iter().copied());
            let held = held.into_iter();
            corners
                .solved
                .extend(held.map(|(edge, is_start, t)| (edge, is_start, t, d)));
            vec![(point, None)]
        } else if refused_here.is_none()
            && around.len() == 2
            && let Some(point) = place_on_pair(
                (vertex, old_point),
                &incident,
                plans,
                [surface_of(around[0]), surface_of(around[1])],
                band,
            )?
        {
            corners.rooted.extend(group.iter().copied());
            vec![(point, None)]
        } else {
            corners.rooted.extend(group.iter().copied());
            let mut points = Vec::new();
            // The surfaces some candidate lies on.
            let mut covered: Vec<SurfaceKey> = Vec::new();
            // The first lane verdict a derived section passed over.
            let mut passed: Option<(EdgeKey, CornerVerdict<T>)> = None;
            // The surfaces a candidate grazed: a tangent carrier puts no
            // root there, and the corner stands on the other candidates,
            // one of which must lie on the grazed surface.
            let mut grazed: Vec<(SurfaceKey, EdgeKey, CornerVerdict<T>)> = Vec::new();
            // The corner as its travel puts it, once it has one.
            let mut landed: Option<Point3<T>> = None;
            // That place and the surfaces it is on, where two moves gave it.
            let mut path = None;
            let rooting = Rooting {
                lane: section_lane,
                band,
                tol,
            };
            // The held edges first: a moved face's new section names no
            // corner of its own, and is read where the travel ended.
            let (kept, derived): (Vec<_>, Vec<_>) = incident.iter().partition(|i| !i.boundary);
            for inc in kept.into_iter().chain(derived) {
                let on_moved = inc.sides.iter().any(|&k| is_moved(k));
                for &k in around
                    .iter()
                    .filter(|k| !inc.sides.contains(k) && (on_moved || is_moved(**k)))
                {
                    // The move a collapse along this edge is: the rooted
                    // surface's own where it moves, else the edge's moved
                    // side's.
                    let Some(d) = moved_of(k)
                        .or_else(|| inc.sides.iter().find_map(|&s| moved_of(s)))
                        .map(|c| c.by)
                    else {
                        unreachable!("a root is sought only where a surface or the edge moves")
                    };
                    let surface = surface_of(k);
                    if !geom_brep::is_analytic(surface) {
                        continue;
                    }
                    // Nothing is written yet, so the body has every old surface.
                    let stood = held_surface(body, inc.edge, k)?;
                    for &IncidentEnd {
                        is_start,
                        seed,
                        ran,
                    } in &inc.ends
                    {
                        let edge = inc.edge;
                        let was = crate::offset_derive::sine_between(stood, old_point, ran);
                        let corner = |verdict| ReplaceFaceError::CornerSection {
                            vertex,
                            edge,
                            verdict,
                        };
                        let is_spline =
                            matches!(inc.carrier, Curve3::Nurbs(_) | Curve3::Periodic(_));
                        let place = (vertex, edge, inc.made, d);
                        // Two planes that move together take the corner along
                        // one curve, which the sections are read beside.
                        if is_spline && inc.boundary && landed.is_none() {
                            let found = corner_of_two_moves(
                                body,
                                plans,
                                &movers,
                                (&group, old_point),
                                inc,
                                &rooting,
                            )?;
                            match found {
                                Some(Ok((point, on))) => {
                                    landed = Some(point.0);
                                    path = Some((point, on));
                                }
                                Some(Err(verdict)) => {
                                    passed.get_or_insert((edge, verdict));
                                    continue;
                                }
                                None => {}
                            }
                        }
                        let rooted = match moved_of(k).and_then(|c| c.offset_from) {
                            _ if !is_spline => None,
                            // A held edge: the corner travels along it. A
                            // plane that turns has no one way to go there,
                            // and is sought from the old corner.
                            Some(old) if !inc.boundary => Some(rooting.travelled(
                                (&inc.carrier, inc.span),
                                (seed, leaves(is_start)),
                                (old, surface),
                                place,
                            )?),
                            // A new section: where it passes the corner.
                            _ => {
                                let at = landed.map_or(seed, |at| {
                                    let over = (&inc.carrier, inc.span);
                                    crate::offset_derive::passes_nearest(over.0, over.1, at, band).0
                                });
                                Some(rooting.of(
                                    &inc.carrier,
                                    surface,
                                    Sought::Beside(at),
                                    place,
                                )?)
                            }
                        };
                        let (t, along) = match rooted {
                            Some(Ok(rooted)) => rooted,
                            Some(Err(verdict)) => {
                                passed.get_or_insert((edge, verdict));
                                continue;
                            }
                            None => match crate::offset_derive::kept_root(
                                [stood, surface],
                                &inc.carrier,
                                (seed, was),
                                inc.span,
                                band,
                            )
                            .map_err(esc)?
                            {
                                Ok(t) => (t, None),
                                Err(verdict @ CornerVerdict::Graze { .. }) => {
                                    grazed.push((k, edge, verdict));
                                    continue;
                                }
                                Err(verdict) => return Err(corner(verdict)),
                            },
                        };
                        let at = inc.carrier.eval(t);
                        if !inc.boundary {
                            landed.get_or_insert(at);
                        }
                        points.push((at, along));
                        for s in inc.sides.into_iter().chain([k]) {
                            if !covered.contains(&s) {
                                covered.push(s);
                            }
                        }
                        if !inc.boundary {
                            corners.solved.push((edge, is_start, t, d));
                        }
                    }
                }
            }
            // The curve two moves take a corner along names which root of
            // each new section is the corner, and the sections' roots are its
            // place: the curve is a fit of its own, and meets the new line at
            // its own angle. A root decided apart from it is another
            // branch's; one in the band is not, and the roots' own agreement
            // is read below. It is the corner's place only where no section gives
            // one.
            if let Some((point, on)) = path {
                if points.is_empty() {
                    points.push(point);
                    covered.extend(on);
                }
                let off = points
                    .iter()
                    .map(|p| (p.0.distance(point.0), Reach::both(p.1, point.1)));
                if let Ok(Some((_, gap))) = gaps_apart(off, tol, band) {
                    return Err(ReplaceFaceError::VertexDisagreement { vertex, gap });
                }
            }
            if points.is_empty() {
                for crossing in edge_crossings(&incident, band).map_err(esc)? {
                    points.push((crossing.at, None));
                    for s in crossing.on {
                        if !covered.contains(&s) {
                            covered.push(s);
                        }
                    }
                    if let Some((edge, is_start, t)) = crossing.held {
                        corners.solved.push((edge, is_start, t, d));
                    }
                }
            }
            if let Some((_, edge, verdict)) = grazed
                .iter()
                .find(|(k, ..)| !covered.contains(k))
                .cloned()
                .filter(|_| !points.is_empty())
            {
                // A grazed surface no other candidate lies on: the corner
                // is not on it, and the graze is why. A refused section
                // beside the corner is the more specific answer.
                return Err(refused_here.unwrap_or(ReplaceFaceError::CornerSection {
                    vertex,
                    edge,
                    verdict,
                }));
            }
            let bare = movers.iter().find(|c| !covered.contains(&c.key));
            if points.is_empty() || bare.is_some() {
                // A corner with no root to stand on, or a moved surface no
                // candidate lies on, beside a section that refused, is that
                // refusal's.
                if let Some(refused) = refused_here {
                    return Err(refused);
                }
            }
            if let Some(bare) = bare {
                // Else the verdict of a derived section it passed over, or
                // of a candidate that grazed.
                if let Some((edge, verdict)) =
                    passed.or_else(|| grazed.first().map(|(_, e, v)| (*e, v.clone())))
                {
                    return Err(ReplaceFaceError::CornerSection {
                        vertex,
                        edge,
                        verdict,
                    });
                }
                let edge = if points.is_empty() {
                    incident.first()
                } else {
                    incident.iter().find(|i| i.sides.contains(&bare.key))
                }
                .map_or(plans[0].edge, |i| i.edge);
                return Err(ReplaceFaceError::CornerSection {
                    vertex,
                    edge,
                    verdict: CornerVerdict::Unsupported {
                        what: if points.is_empty() {
                            "no edge meeting this corner crosses a surface the corner can be \
                             solved on"
                        } else {
                            "a moved spline or fitted surface meets this corner, and no root here \
                             lies on it"
                        },
                    },
                });
            }
            points
        };
        corner_beyond_range(
            vertex,
            points
                .iter()
                .enumerate()
                .flat_map(|(i, a)| points[i + 1..].iter().map(move |b| (a.0, b.0))),
        )?;
        if let Some(gap) = corner_apart(&points, tol, band)
            .map_err(|source| ReplaceFaceError::Escalated { source })?
        {
            return Err(ReplaceFaceError::VertexDisagreement { vertex, gap });
        }
        corners.groups.push((group, points[0].0));
        corners.offsets.push(d);
        Ok(())
    };
    // A key two solids share is one point now; it stays one where its
    // corners solve as one, and parts per solid where they do not
    // (`split_by_solid`).
    let mut work = group_by_point(body, keys);
    work.reverse();
    while let Some(group) = work.pop() {
        let alone = |part: &[VertexKey]| {
            let mut own = Corners::none();
            solve(part.to_vec(), None, &mut own, &mut holds).ok()?;
            // A corner read along its edges is asked of every surface there.
            let &(_, point) = own.groups.first()?;
            (!own.planar.is_empty()).then_some(point)
        };
        let given = match touching(body, &group, band, alone) {
            Touching::One(point) => Some(point),
            Touching::Apart(parts) => {
                work.extend(parts.into_iter().rev());
                continue;
            }
            Touching::Torn { vertex, gap } => {
                return Err(ReplaceFaceError::VertexDisagreement { vertex, gap });
            }
            Touching::Undecided(source) => return Err(ReplaceFaceError::Escalated { source }),
            Touching::Unread => None,
        };
        let mark = (
            corners.rooted.len(),
            corners.solved.len(),
            corners.planar.len(),
        );
        // Only copies that definitely land apart part; an escalated
        // joint solve is undecided, not refused, and propagates.
        if let Err(refused) = solve(group.clone(), given, &mut corners, &mut holds) {
            if !matches!(refused, ReplaceFaceError::VertexDisagreement { .. }) {
                return Err(refused);
            }
            let parts = split_by_solid(body, &group);
            if parts.len() < 2 {
                return Err(refused);
            }
            corners.rooted.truncate(mark.0);
            corners.solved.truncate(mark.1);
            corners.planar.truncate(mark.2);
            work.extend(parts.into_iter().rev());
        }
    }
    Ok(corners)
}

/// Where [`planar_corner`] lands a corner, and each held edge's end there
/// with its parameter.
type PlanarCorner<T> = (Point3<T>, Vec<(EdgeKey, bool, T)>);

/// **A corner every wall of which is a plane**, moved from where it stands
/// by what each wall is asked to move: a moved one its own distance, a held
/// one nothing.
///
/// So no stand-off is divided by the sine of two walls. Where one held edge ends
/// here, the corner goes along that edge as far as the steepest moved wall says
/// ([`carried_along`](crate::offset_together::carried_along)): its
/// stored direction, and not the one its walls' rounded normals give. The edge may
/// lean off a wall by what its two ends stand off it, and the corner gains that
/// lean over the way that it goes. Anywhere else it is the planes' one solve
/// ([`solve_planar_corner`](crate::offset_together::solve_planar_corner)), and
/// the corner stands off each wall by what it did. `given` is the corner where
/// another solve placed it ([`touching`]), and nothing more is asked of it. A
/// held edge that the corner leaves is refused by its own certificate.
///
/// `None` where the walls do not give one point so: a wall that turns, as a
/// draft's does, a curved wall or edge, a
/// wall past those that placed the corner and off it, or a margin in the band.
/// The candidates along the edges are read there, and they refuse or part the
/// corner.
fn planar_corner<'a, T: Decide + 'a>(
    body: &Body<T>,
    (group, old, given): (&[VertexKey], Point3<T>, Option<Point3<T>>),
    incident: &[Incident<T>],
    (around, movers): (&[SurfaceKey], &[&MovedSurface<'_, T>]),
    surface_of: &impl Fn(SurfaceKey) -> &'a Surface<T>,
    band: Band,
) -> Option<PlanarCorner<T>> {
    use crate::offset_together::{carried_along, corner_arms, solve_planar_corner};
    let lines: Vec<(&Incident<T>, geom::Line<T>)> = (incident.iter())
        .map(|i| match i.carrier {
            Curve3::Line(line) => Some((i, line)),
            _ => None,
        })
        .collect::<Option<_>>()?;
    // A wall that turns is not moved by one distance.
    if movers.iter().any(|m| m.offset_from.is_none()) {
        return None;
    }
    let asked = |k| movers.iter().find(|c| c.key == k).map(|c| c.by);
    let plane_of = |k| crate::offset_axial::plane_normal(surface_of(k));
    let (mut moving, mut still) = (Vec::new(), Vec::new());
    for &k in around {
        match asked(k) {
            Some(d) => moving.push((plane_of(k)?, d)),
            None => still.push((plane_of(k)?, T::zero())),
        }
    }
    let arms = group
        .iter()
        .map(|&v| corner_arms(body, v))
        .collect::<Result<Vec<_>, _>>()
        .ok()?
        .concat();
    let held: Vec<_> = lines.into_iter().filter(|(i, _)| !i.boundary).collect();
    let placed = match (given, held.as_slice(), moving.as_slice()) {
        (Some(given), ..) => Ok(given),
        (None, &[(_, line)], &[_, ..]) => {
            carried_along(old, line.dir, &moving, &still, &arms, band)
        }
        _ => solve_planar_corner(old, &[moving, still].concat(), &arms, band),
    };
    let point = placed.ok()?;
    let mut ends = Vec::new();
    for (inc, _) in held {
        for end in &inc.ends {
            let t = inc.carrier.param_near(point, end.seed)?;
            ends.push((inc.edge, end.is_start, t));
        }
    }
    Some((point, ends))
}

/// **An edge between two planes, run between its corners** where its planes
/// placed one of them ([`planar_corner`]), unless the section's own line passes
/// both: the old edge carried to its corners, or the line from one to the other
/// ([`line_of_two_planes`](crate::offset_together::line_of_two_planes)).
///
/// The section's line is on both planes, and is the narrower at an enclosure,
/// so it is the one to keep. It is placed by a quotient by the planes' sine, so
/// between near-parallel ones it runs beside the corners. Each question is
/// asked as the edge's certificate will ask it, so no line is taken here that
/// would be refused there while another serves.
fn between_its_corners<T: Decide>(
    body: &Body<T>,
    plan: &mut EdgePlan<T>,
    corners: &Corners<T>,
    moved: &BTreeMap<VertexKey, Point3<T>>,
    sides: [&Surface<T>; 2],
    band: Band,
) {
    use crate::offset_together::passes;
    let placed = |v| corners.planar.contains(&v);
    if plan.ends.is_some() || !(placed(plan.start) || placed(plan.end)) {
        return;
    }
    let edge = body.proven_edge(plan.edge);
    let (Some(old), Curve3::Line(section)) = (edge.certified(), plan.spec.carrier.curve()) else {
        return;
    };
    let Curve3::Line(line) = old.carrier() else {
        return;
    };
    let plane = |s| crate::offset_axial::plane_normal(s).is_some();
    if !sides.into_iter().all(plane) {
        return;
    }
    let (Some(&from), Some(&to)) = (moved.get(&plan.start), moved.get(&plan.end)) else {
        return;
    };
    if [from, to]
        .into_iter()
        .all(|p| passes(section.foot(p).distance(p), band))
    {
        return;
    }
    let on_both = || {
        let off = |p| sides.map(|side| geom_brep::implicit_residual(side, p).abs());
        [from, to]
            .into_iter()
            .flat_map(off)
            .all(|gap| passes(gap, band))
    };
    let at = old.carrier().eval(old.params().0);
    let line = crate::offset_together::line_of_two_planes(*line, at, (from, to), on_both, band);
    plan.spec.carrier = geom_brep::StatedCurve::new(Curve3::Line(line));
}

/// **A corner on one pair of surfaces alone**, every edge meeting it a
/// derived section of the two: `None` where some edge is not.
///
/// Where the surfaces are tangent at the old corner it is a **node** of
/// their section, two arcs crossing, and lands at the moved section's
/// node nearest it ([`crate::offset_derive::node_near`]). An offset keeps
/// a surface's normals, so the tangency is read on the moved surfaces at
/// the old point (`ReplaceFaceRead::CornerNode`), levered as the edges' own
/// corner roots are. A moved section with no node there no longer crosses
/// itself, and the arcs meeting at the old one meet nowhere:
/// [`CornerVerdict::NoRoot`](crate::offset_derive::CornerVerdict::NoRoot).
///
/// Anywhere else nothing but the section fixes the vertex: it is a start
/// on it (a closed edge's one vertex, a joint along one curve), and lands
/// at its foot on the moved one. Every edge there reads its end at that
/// point, so two that part there disagree and refuse.
fn place_on_pair<T: geom::StoresFoot>(
    (vertex, old): (VertexKey, Point3<T>),
    incident: &[Incident<T>],
    plans: &[EdgePlan<T>],
    [a, b]: [&Surface<T>; 2],
    band: Band,
) -> Result<Option<Point3<T>>, ReplaceFaceError<T>> {
    use crate::offset_derive::CornerVerdict;
    let [first, ..] = incident else {
        return Ok(None);
    };
    let on_pair = |i: &Incident<T>| i.made.derived() && i.sides[0] != i.sides[1];
    if !incident.iter().all(on_pair) || !geom_brep::is_analytic(a) || !geom_brep::is_analytic(b) {
        return Ok(None);
    }
    let esc = |source| ReplaceFaceError::Escalated { source };
    let refused = |verdict| ReplaceFaceError::CornerSection {
        vertex,
        edge: first.edge,
        verdict,
    };
    let normal = |s| geom_brep::implicit_gradient(s, old).normalize();
    let sine = normal(a).cross(normal(b)).norm();
    let arm = geom_brep::edge_extent_inf(&first.carrier, first.span.0, first.span.1);
    let tangency = decide_reported(
        ReplaceFaceRead::CornerNode,
        Margin::levered(sine, arm),
        band,
    )
    .map_err(|e| esc(e.erased()))?;
    let Some(plan) = plans.iter().find(|p| p.edge == first.edge) else {
        unreachable!("{:?} is derived, so it was planned", first.edge)
    };
    match tangency.sign {
        Sign::Positive => {
            // Its foot, carried with a closed curve's centre as the ends of
            // the edges there were.
            let (t, _) = crate::offset_derive::passes_nearest(
                &first.carrier,
                first.span,
                old + plan.by,
                band,
            );
            Ok(Some(first.carrier.eval(t)))
        }
        Sign::Zero | Sign::Negative => {
            let region = match plan.read_over {
                Some(ball) => ball,
                None => its_own_reach(plan)?.ball(),
            };
            match crate::offset_derive::node_near((a, b), region, old, band).map_err(esc)? {
                // Off that Zero the section has no node.
                Ok(Some(node)) => Ok(Some(resting_on(&node, tangency.margin))),
                Ok(None) => Err(refused(CornerVerdict::NoRoot)),
                Err(verdict) => Err(ReplaceFaceError::EdgeSection {
                    edge: first.edge,
                    kind: a.kind(),
                    other_kind: b.kind(),
                    verdict,
                }),
            }
        }
    }
}

/// Where an edge at a corner crosses a straight one ([`edge_crossings`]).
struct EdgeCrossing<T: Real> {
    at: Point3<T>,
    /// The sides of both edges: the surfaces the point lies on.
    on: [SurfaceKey; 4],
    /// A held edge's end and its parameter there.
    held: Option<(EdgeKey, bool, T)>,
}

/// **Where the edges at a corner cross its straight ones**
/// ([`crate::offset_derive::line_crossing`]): what places a corner no
/// surface gives a root on. That is a corner whose charts share one
/// normal, as a floor does with two rounds that meet on it: each surface
/// touches the edges it does not hold, and the edges cut each other. A
/// surface the lane does not root (a spline) leaves a corner here too, and
/// refuses it unless an edge that crosses lies on it. A pair that does not
/// cross adds nothing, nor does a spline edge.
fn edge_crossings<T: geom_brep::ScalarLanes>(
    incident: &[Incident<T>],
    band: Band,
) -> Result<Vec<EdgeCrossing<T>>, Indeterminate> {
    let mut out = Vec::new();
    for beside in incident {
        let Curve3::Line(line) = beside.carrier else {
            continue;
        };
        for inc in incident {
            let spline = matches!(inc.carrier, Curve3::Nurbs(_) | Curve3::Periodic(_));
            if inc.edge == beside.edge || spline {
                continue;
            }
            for &IncidentEnd { is_start, seed, .. } in &inc.ends {
                let crossing =
                    crate::offset_derive::line_crossing(line, &inc.carrier, seed, inc.span, band)?;
                if let Ok(t) = crossing {
                    let ([a, b], [c, d]) = (inc.sides, beside.sides);
                    out.push(EdgeCrossing {
                        at: inc.carrier.eval(t),
                        on: [a, b, c, d],
                        held: (!inc.boundary).then_some((inc.edge, is_start, t)),
                    });
                }
            }
        }
    }
    Ok(out)
}

/// The edges meeting the vertex copies `group`, as [`solve_corners`]
/// reads them.
fn incident_edges<T: Decide>(
    body: &Body<T>,
    plans: &[EdgePlan<T>],
    boundary: &[EdgeKey],
    group: &[VertexKey],
    old_point: Point3<T>,
) -> Result<Vec<Incident<T>>, ReplaceFaceError<T>> {
    let mut out = Vec::new();
    for view in body.edge_views() {
        let (edge, edge_data) = (view.key(), view.record());
        let he_plus = edge_data.he_plus;
        let start = linked(
            &body.half_edges,
            he_plus,
            EntityId::HalfEdge,
            EntityId::Edge(edge),
            "he_plus",
        )
        .start;
        let end = body.proven_half_edge_end(he_plus);
        let (at_start, at_end) = (group.contains(&start), group.contains(&end));
        if !at_start && !at_end {
            continue;
        }
        let Some(curve) = view.certified() else {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "it has no curve to re-attach",
            });
        };
        let (old_t0, old_t1) = curve.params();
        let ends_at = |seeds: (T, T)| {
            [
                (at_start, true, seeds.0, old_t0),
                (at_end, false, seeds.1, old_t1),
            ]
            .into_iter()
            .filter(|(here, ..)| *here)
            .map(|(_, is_start, seed, old)| IncidentEnd {
                is_start,
                seed,
                ran: curve.carrier().ders1(old).1,
            })
            .collect()
        };
        if boundary.contains(&edge) {
            let Some(plan) = plans.iter().find(|p| p.edge == edge) else {
                unreachable!("{edge:?} is on the boundary, and every boundary edge has a plan")
            };
            if plan.refused.is_some() {
                continue;
            }
            let carrier = plan.spec.carrier.curve().clone();
            let (t0, t1) = (plan.spec.param_start, plan.spec.param_end);
            let ends = match (&plan.ends, &carrier) {
                (Some(_), _) => ends_at((t0, t1)),
                // A derived spline section spans its own domain and runs
                // with the old carrier. A corner found by its travel is
                // sought beside that place, and only one that no travel
                // found from the section's end at it. On a fit wider than
                // the face a plane can cross the section nearer that end
                // than the corner; the pairwise check refuses such a root
                // where another candidate stands at the corner. An analytic
                // one is sought from the old corner's foot, and `kept_root`
                // keeps the crossing that is the corner's own.
                // A marched loop's component is read under the old edge's
                // ends already, and each corner is sought from there.
                (None, Curve3::Nurbs(_) | Curve3::Periodic(_)) => ends_at((t0, t1)),
                (None, c) => {
                    let seed = c.param_near(old_point, T::zero()).unwrap_or_else(|| {
                        unreachable!("`param_near` inverts every analytic kind")
                    });
                    ends_at((seed, seed))
                }
            };
            out.push(Incident {
                edge,
                span: (t0, t1),
                carrier,
                sides: plan.sides,
                ends,
                boundary: true,
                made: match (&plan.ends, plan.follows == Follows::TheEdge) {
                    (Some(_), _) => Made::Kept,
                    (None, true) => Made::Derived,
                    (None, false) => Made::RunsPast,
                },
            });
        } else {
            out.push(Incident {
                edge,
                carrier: curve.stored_carrier().curve().clone(),
                sides: edge_side_keys(body, edge, edge_data),
                ends: ends_at((old_t0, old_t1)),
                boundary: false,
                made: Made::Kept,
                span: (old_t0, old_t1),
            });
        }
    }
    Ok(out)
}

/// **The clamped net a corner is `sought` on**: a clamped spline's own. A
/// loop's is one turn of it, centred on the parameter the corner is sought
/// near, so no corner beside it stands across the view's ends; and for a
/// corner that travels, the turn ahead of it, which it goes round once at
/// most. `None` for a closed form, which has no net.
fn net_about<T: Decide>(
    edge: EdgeKey,
    carrier: &Curve3<T>,
    sought: Sought<'_, T>,
) -> Result<Option<Arc<NurbsCurve3<T>>>, ReplaceFaceError<T>> {
    let (Sought::Beside(at) | Sought::Along(Travel { from: at, .. })) = sought;
    let over = carrier.period().map_or((at, at), |turn| match sought {
        Sought::Beside(near) => {
            let lo = near - turn.half();
            (lo, lo + turn.length())
        }
        Sought::Along(travel) => match travel.way {
            geom::ParamSide::Above => (at, at + turn.length()),
            geom::ParamSide::Below => (at - turn.length(), at),
        },
    });
    carrier
        .clamped_net(over)
        .transpose()
        .map_err(|_| ReplaceFaceError::CarrierLaneUnsupported {
            edge,
            what: "its closed spline has no clamped spline over the turn about its corner",
        })
}

/// An edge's parameters, read where its two corners landed. A derived
/// section (`seeds` `None`) reads a closed form's own inverse — each end
/// from the foot that the old one had on it, so a closed edge keeps its turn
/// — and a spline's foot from where the section passes the corner nearest,
/// a marched loop with one vertex taking its whole turn; a transported edge
/// reads each end from its own parameter. Each must name its corner
/// within ε, or the corner and the edge disagree.
fn read_ends<T: Decide + geom::StoresFoot>(
    plan: &mut EdgePlan<T>,
    moved: &BTreeMap<VertexKey, Point3<T>>,
    seeds: Option<(T, T)>,
    band: Band,
    tol: Tol,
    spline_foot: Option<impl geom_brep::SplineFootOf<T>>,
) -> Result<(), ReplaceFaceError<T>> {
    let edge = plan.edge;
    // The run's R, which a spline foot is posed against
    // (`geom::one_foot`).
    let run_r = tol.rounding_reach().get();
    let at = |v: VertexKey| {
        moved
            .get(&v)
            .copied()
            .unwrap_or_else(|| unreachable!("{v:?} ends a boundary edge, so it moved"))
    };
    let (p_start, p_end) = (at(plan.start), at(plan.end));
    let carrier = &plan.spec.carrier;
    let over = (plan.spec.param_start, plan.spec.param_end);
    // A derived section can pass its end nearer another branch's
    // place than the corner's, so its feet are sought from where it
    // passes the corners, on a loop in the turn it was derived over.
    let beside = |p, end| {
        let at = crate::offset_derive::passes_nearest(carrier, over, p, band).0;
        carrier.period().map_or(at, |turn| turn.near(at, end))
    };
    // How far along another candidate each end's foot admits could lie.
    let mut alongs = (None, None);
    let (t0, t1) = match carrier.curve() {
        Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            let lane = spline_foot.ok_or(ReplaceFaceError::NurbsLaneUnsupported {
                edge,
                scalar: T::NAME,
            })?;
            let (lo, hi) =
                seeds.unwrap_or_else(|| (beside(p_start, over.0), beside(p_end, over.1)));
            let foot = |p, seed| {
                let Some(net) = net_about(edge, carrier, Sought::Beside(seed))? else {
                    unreachable!("a spline has a net")
                };
                carrier_foot(lane.carrier_foot(&net, p, seed, band, run_r), &net)
                    .map(|found| (found.t, found.along))
                    .map_err(|error| ReplaceFaceError::ReanchorInconclusive { edge, error })
            };
            let (t0, r0) = foot(p_start, lo)?;
            let (t1, r1) = match carrier.period() {
                // One vertex on a loop: the edge is the whole turn from it,
                // exactly, and not two feet's roundings apart.
                Some(turn) if plan.start == plan.end => (t0 + turn.length(), r0),
                _ => foot(p_end, hi)?,
            };
            alongs = (r0, r1);
            (t0, t1)
        }
        c => {
            let read = |t: Option<T>| {
                t.unwrap_or_else(|| unreachable!("every analytic kind has an inverse"))
            };
            match seeds {
                // Each end steps from the parameter it had.
                Some((s0, s1)) => (
                    read(c.param_beside(p_start, s0)),
                    read(c.param_beside(p_end, s1)),
                ),
                // Each on the turn that it came by, and the two together on the
                // first: by the old span alone, an arc that got longer or
                // shorter by half a turn, each end by a quarter, would be read
                // a turn off.
                None => {
                    let from = read(c.param_near(p_start, over.0));
                    let run = read(c.param_near(p_end, over.1)) - from;
                    let t0 = read(c.param_near(p_start, T::zero()));
                    (t0, read(c.param_near(p_end, t0 + run)))
                }
            }
        }
    };
    // Both ends on the carrier: either end past ε the disagreement
    // ([`gaps_apart`]).
    let ends = [(plan.start, p_start, t0), (plan.end, p_end, t1)];
    for (vertex, point, t) in ends {
        corner_beyond_range(vertex, [(carrier.eval(t), point)])?;
    }
    let gaps = ends.map(|(_, point, t)| carrier.eval(t).distance(point));
    if let Some((at, gap)) = gaps_apart(gaps.map(|gap| (gap, None)), tol, band)
        .map_err(|source| ReplaceFaceError::Escalated { source })?
    {
        let (vertex, ..) = ends[at];
        return Err(ReplaceFaceError::VertexDisagreement { vertex, gap });
    }
    // Within ε at the admitted feet: and at every candidate their checks
    // admit, or the reading escalates.
    for (((vertex, ..), gap), along) in ends.iter().zip(gaps).zip([alongs.0, alongs.1]) {
        if along.is_some() && !gap_within_eps_along(gap, along, tol, band)? {
            return Err(ReplaceFaceError::VertexDisagreement {
                vertex: *vertex,
                gap,
            });
        }
    }
    plan.spec.param_start = t0;
    plan.spec.param_end = t1;
    // A sketch record beside the edge ends where the edge now does.
    let restated =
        |m| crate::offset_restate::reauthor(m, &plan.spec.carrier, (p_start, p_end), edge, band);
    match &mut plan.spec.description {
        spec @ (EdgeDescriptionSpec::Intersection { .. }
        | EdgeDescriptionSpec::TangentIntersection { .. }) => {
            crate::offset_restate::repin(spec, (&plan.spec.carrier, t0, t1));
        }
        EdgeDescriptionSpec::Chart {
            declared: Some(mc), ..
        }
        | EdgeDescriptionSpec::OnPair {
            declared: Some(mc), ..
        } => *mc = restated(*mc)?,
        EdgeDescriptionSpec::Scaffold(mc) => *mc = restated(*mc)?,
        EdgeDescriptionSpec::OnPair { declared: None, .. }
        | EdgeDescriptionSpec::Chart { declared: None, .. } => {}
    }
    plan.ends = Some((p_start, p_end));
    Ok(())
}

/// **Which reading of a loop much longer than its edge a move takes first**
/// ([`read_across`]). It is the order of the work, and no answer rests on it
/// ([`move_charts`]).
#[derive(Clone, Copy)]
pub(crate) enum LongLoops<'m> {
    /// The whole loop, as of any other section.
    WholeFirst,
    /// The part near the edge, and this is set where one was read so.
    NearFirst(&'m core::cell::Cell<bool>),
}

/// **What a derived edge's section is read over**, where it is read over a
/// region at all ([`read_across`]): the whole of it, or a ball.
#[derive(Clone, Copy)]
pub(crate) struct ReadOver<'m, T: Real> {
    /// The ball, where a reading before fell short ([`wider_than`]), and
    /// otherwise the one about the edge ([`moved_region`]).
    wider: Option<geom_brep::ExtentBall<T>>,
    /// What is read first of a long loop.
    long: LongLoops<'m>,
}

impl<T: Real> ReadOver<'_, T> {
    /// The whole section, or over `wider` where a reading before fell short.
    pub(crate) const fn whole_first(wider: Option<geom_brep::ExtentBall<T>>) -> Self {
        Self {
            wider,
            long: LongLoops::WholeFirst,
        }
    }
}

#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
impl<'m, T: Real> ReadOver<'m, T> {
    /// The ball about the edge, or the whole section.
    const fn about_the_edge(long: LongLoops<'m>) -> Self {
        Self { wider: None, long }
    }
}

/// **What a derived edge's section is read about**: the old edge's region,
/// and what to read it over.
pub(crate) type AboutEdge<'m, T> = (
    Result<geom_brep::Reach<T>, ReplaceFaceError<T>>,
    ReadOver<'m, T>,
);

/// **A section read over one ball.**
struct OverBall<T: Real> {
    /// The ball, where one was used.
    ball: Option<geom_brep::ExtentBall<T>>,
    /// What was read over it.
    section: Result<crate::offset_derive::Sectioned<T>, crate::offset_derive::SectionVerdict>,
    /// The section is bounded, so that every curve of it is a loop, and this
    /// ball is not known to hold it whole.
    cut: bool,
}

impl<T: Real> OverBall<T> {
    /// How far the carrier read runs. On a bounded section, one that does not
    /// repeat is part of a loop that the ball cut open.
    fn follows(&self) -> Follows {
        match (&self.section, self.cut) {
            (Ok(got), _) if got.over.is_none() => Follows::TheEdge,
            (Ok(got), true) if got.carrier.period().is_none() => Follows::PartOfLoop,
            (Ok(_), _) => Follows::Past,
            (Err(_), _) => Follows::TheEdge,
        }
    }
}

/// **The section of the moved walls `(a, b)` for one edge, read over the
/// ball chosen here**: `read` over a ball, and whether it holds the whole
/// section.
///
/// A section that reads no region
/// ([`geom_brep::pair_section::reads_region`]) is read once, over none. One
/// that a ball is known to hold
/// ([`geom_brep::pair_section::whole_section_ball`]) can be read two ways, and
/// the second is read where the first does not serve:
///
/// - **Whole.** No loop of it is cut, every edge of the pair reads the same,
///   and what it says of the edge's branch is final.
/// - **Near the edge**, over the ball `near`. It can cut a loop open, and the
///   part is then known as one ([`OverBall::follows`]).
///
/// The whole comes first, unless its ball is many times as wide as the edge's
/// own and the move reads such loops near first ([`LongLoops`]). Two
/// walls a little out of parallel meet in a loop hundreds of times as long as a
/// body that keeps only its side, and the march of it all is as many times the
/// work. The whole is then not read here at all: a move that such a reading does
/// not serve is made again ([`move_charts`]).
///
/// Neither serves alone. The near reading misses a corner that slid round a
/// loop's tip. The whole one can end undecided far from the body, at a tip that
/// the other walls cut off.
///
/// Any other section is read near the edge. Two walls that rulings run along
/// are cut by that ball, and a cut can land in the band wherever the ball's
/// edge happens to fall. The ball is this door's choice, so a wider one is read
/// then, and the first answer in the band is kept where every one is.
fn read_across<T: Decide>(
    (a, b): (&Surface<T>, &Surface<T>),
    (region, over): (&geom_brep::Reach<T>, ReadOver<'_, T>),
    (near, read): (
        impl Fn() -> Result<Option<geom_brep::ExtentBall<T>>, ReplaceFaceError<T>>,
        impl Fn(Option<geom_brep::ExtentBall<T>>, bool) -> Result<OverBall<T>, ReplaceFaceError<T>>,
    ),
    band: Band,
) -> Result<OverBall<T>, ReplaceFaceError<T>> {
    use crate::offset_derive::SectionVerdict as V;
    use geom_core::ladder::{Answering, Climb, Rung, climb};
    /// How many times as wide as the edge's own ball the whole section's may
    /// be and still be read first. A pair's whole section is marched once for
    /// all its edges and the near one once for each, so up to here the whole
    /// costs a few times the near one at most.
    const MUCH_WIDER: f64 = 32.0;
    /// A ball that the section is read over: one that holds it whole, or the
    /// one near the edge, this many times as wide.
    enum Over<T: Real> {
        Whole(geom_brep::ExtentBall<T>),
        Near(T),
    }
    if !geom_brep::pair_section::reads_region(a.kind(), b.kind()) {
        return read(None, true);
    }
    let in_band = |got: &Result<OverBall<T>, ReplaceFaceError<T>>| match got {
        Err(ReplaceFaceError::Escalated { source }) => !source.margin.is_invalid(),
        Ok(over) => matches!(&over.section, Err(verdict) if verdict.march_in_band()),
        _ => false,
    };
    let ruled = |s: &Surface<T>| !matches!(s, Surface::Plane { .. });
    let widths = geom_brep::section_domain::section_widths();
    let widths = if ruled(a) && ruled(b) {
        &widths[..]
    } else {
        &widths[..1]
    };
    let whole = geom_brep::pair_section::whole_section_ball(a, b, region, band);
    let near_first = |whole: &geom_brep::ExtentBall<T>| {
        let LongLoops::NearFirst(read_near) = over.long else {
            return false;
        };
        let own = over
            .wider
            .map_or_else(|| region.ball().radius(), |ball| ball.radius());
        let past = Margin::of(whole.radius() - own * T::from_f64(MUCH_WIDER));
        let longer = steer_at(ReplaceFaceRead::WholeSectionWidth, past, "F108", band);
        let first = longer == Pick::Positive;
        read_near.set(read_near.get() || first);
        first
    };
    let first = whole.filter(|whole| !near_first(whole)).map(Over::Whole);
    let nears = widths.iter().map(|&wide| Over::Near(wide));
    let climbed = climb(
        Answering::First,
        first.into_iter().chain(nears),
        |over| match over {
            Over::Whole(ball) => match read(Some(ball), true) {
                Ok(over) if matches!(over.section, Ok(_) | Err(V::NoBranch | V::BranchesPart)) => {
                    Rung::Answers(Ok(over))
                }
                _ => Rung::Passes,
            },
            Over::Near(wide) => {
                let ball = near().map(|ball| ball.map(|ball| ball.widened(wide)));
                let cut = whole.is_some();
                let got = ball
                    .and_then(|ball| read(ball, false))
                    .map(|over| OverBall { cut, ..over });
                if in_band(&got) {
                    Rung::InBand(got)
                } else {
                    Rung::Answers(got)
                }
            }
        },
    );
    match climbed {
        Climb::Answered { answer: got, .. } | Climb::Undecided(got) => got,
        Climb::Passed => unreachable!("the reading near the edge answers or is kept"),
    }
}

/// **The ball about a moved edge that its section is read over**, where a
/// ball that holds the section whole does not serve ([`read_across`]): the old
/// edge's ball, inflated by twice the first-order slide of the section along
/// the two surfaces, `(|r_a| + |r_b|) / sin θ`, each `r` a surface's residual
/// at the old edge's middle and `θ` the angle between their normals there.
///
/// **The radius is a hit-rate heuristic, not a bound.** It is read at
/// one point and to first order: the slide is larger where `sin θ` dips
/// along the edge, a ruling moved toward tangency slides past twice it, a
/// cylinder's residual under-reads a move far past its radius, and a plane
/// that turned can pass through the middle and stand off the rest. Soundness
/// is the containment the edge is held to once its ends are read
/// ([`inside_its_reading`]): an edge the ball misses refuses there,
/// whatever made the ball short. Where a corner of the edge lands past the
/// ball, the section is read once more over one that holds both corners
/// ([`past_its_reading`]).
///
/// `ReplaceFaceRead::MovedEdgeDihedral` reads `sin θ`, levered at the old edge's
/// ball, and keeps the radius finite: a decided `Zero` is a tangent pair,
/// whose section slides without bound, refused
/// ([`MovedEdgeCause::TangentDihedral`]); in band it escalates. A slide
/// past the float range is not read here (`None`): the range readings
/// downstream refuse the move.
fn moved_region<T: Decide>(
    (old, (t0, t1)): (&Curve3<T>, (T, T)),
    (a, b): (&Surface<T>, &Surface<T>),
    region: &geom_brep::Reach<T>,
    band: Band,
) -> Result<Result<Option<geom_brep::ExtentBall<T>>, MovedEdgeCause>, Indeterminate> {
    let ball = region.ball();
    let mid = old.eval(geom::mid_param(t0, t1));
    let normal = |s| geom_brep::implicit_gradient(s, mid).normalize();
    let sine = normal(a).cross(normal(b)).norm();
    match decide(
        ReplaceFaceRead::MovedEdgeDihedral,
        Margin::levered(sine, ball.lever()),
        band,
    )
    .map_err(Escalation::erased)?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Ok(Err(MovedEdgeCause::TangentDihedral)),
    }
    let slide = (geom_brep::implicit_residual(a, mid).abs()
        + geom_brep::implicit_residual(b, mid).abs())
        / sine;
    let radius = ball.radius() + T::from_f64(2.0) * slide;
    // A move past the float range: the range readings downstream refuse
    // it (`VertexBeyondRange`, the mint's), and this reading is not read.
    if !geom_core::is_finite_length(radius) {
        return Ok(Ok(None));
    }
    // Unsourced lever: the old edge's cover ball inflated by twice the
    // section's first-order slide, a region no entity holds yet: the
    // moved edge's, read before the edge exists and held to it by
    // `inside_its_reading` once its ends are read.
    Ok(Ok(Some(geom_brep::ExtentBall::unsourced(
        ball.center(),
        radius,
    ))))
}

/// **A moved edge's corners keep their order along the curve it moves
/// onto**, its ends read there at `t0` and `t1` and its corners landed
/// `at` their new places. Where the move carried one corner to or past the
/// other, the run is not forward, or on a closed curve is more than a
/// turn: the walls at the two ends moved in past each other, or a corner
/// slid along the edge with a wall's own seam.
///
/// On a loop read only in part, both corners stand on the part before this is
/// asked ([`on_the_part_read`]).
///
/// Every offset door asks this of every edge that it gives a new curve, so
/// they refuse in one sentence. It cannot tell of a cone and cap's conic
/// arc, which the axial door mints between the moved corners themselves and
/// so always runs forward. A turned section whose cut corner passes its
/// neighbour is refused by the reading after it: the cap's two edges beside
/// that arc cross ([`moved_edges_apart`], [`ReplaceFaceError::MovedEdgesMeet`];
/// `verbs_shell::a_turned_cut_corner_the_wall_moves_past_its_neighbour_refuses`).
/// An edge that keeps its curve and only takes a new end refuses by its own
/// name ([`ReplaceFaceError::ReanchorCollapse`]). The run is read in metres
/// at the least speed of a closed form, and at a spline's speed at its
/// start.
///
/// # Errors
///
/// [`ReplaceFaceError::MovedCornersPass`], and
/// [`ReplaceFaceError::Escalated`] for a run in the band: the edge is as
/// long as the band, and which way it runs is not known.
pub(crate) fn corners_in_order<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    (carrier, (t0, t1)): (&Curve3<T>, (T, T)),
    at: impl Fn(VertexKey) -> Option<Point3<T>>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    let (start, end) = crate::query::edge_ends(body, edge);
    if runs_forward(carrier, (t0, t1), start == end, band)? {
        return Ok(());
    }
    Err(ReplaceFaceError::MovedCornersPass {
        edge,
        cause: pass_cause(body, edge, at, band),
    })
}

/// Whether an edge of `carrier` runs forward from `t0` to `t1`, and, where
/// it is no `closed` edge, by less than the carrier's whole turn
/// ([`corners_in_order`]).
fn runs_forward<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    closed: bool,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let turn = carrier.period().filter(|_| !closed);
    Ok(is_ahead(carrier, (t0, t1), band)?
        && match turn {
            Some(turn) => is_ahead(carrier, (t1, t0 + turn.length()), band)?,
            None => true,
        })
}

/// Whether `to` lies ahead of `from` along `carrier`: the run between them,
/// in metres at the least speed of a closed form and at a spline's speed
/// `from`.
fn is_ahead<T: Decide>(
    carrier: &Curve3<T>,
    (from, to): (T, T),
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let run = match carrier {
        Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            Margin::of((to - from) * carrier.ders1(from).1.norm())
        }
        closed_form => Margin::metered(to - from, geom::carrier_speed::speed_inf(closed_form)),
    };
    decide(ReplaceFaceRead::MovedEdgeRun, run, band)
        .map(|sign| sign == Sign::Positive)
        .map_err(|source| ReplaceFaceError::Escalated {
            source: source.erased(),
        })
}

/// **What tells one arc of a marched loop from the rest of it.**
pub(crate) enum OnLoop<'s, T: Real> {
    /// Its order: where the loop's corners landed that the arc does not end
    /// at, one or more.
    Corners(Vec<Point3<T>>),
    /// Where the arc's two ends are the only corners, which stand in one
    /// order whichever way round they are read: the arcs' old middles.
    Middles(Middles<'s, T>),
}

/// The old middles of a loop's arcs, and the walls that say where on the
/// moved loop each now belongs.
pub(crate) struct Middles<'s, T: Real> {
    /// The arc's own.
    own: Point3<T>,
    /// The other arcs'.
    others: Vec<Point3<T>>,
    /// The loop's two surfaces, moved.
    walls: [&'s Surface<T>; 2],
}

/// **The loop `plan`'s marched section belongs to**: the marched plans of
/// the same two surfaces that share corners with it, one after another.
/// `None` for an edge that is no marched section's, or that is its whole
/// loop, whose one corner names no second arc.
pub(crate) fn on_loop<'s, T: Decide>(
    body: &Body<T>,
    plan: &EdgePlan<T>,
    plans: &[EdgePlan<T>],
    moved: &BTreeMap<VertexKey, Point3<T>>,
    wall: impl Fn(SurfaceKey) -> Option<&'s Surface<T>>,
) -> Option<OnLoop<'s, T>> {
    if plan.follows == Follows::TheEdge || plan.start == plan.end {
        return None;
    }
    let pair = |p: &EdgePlan<T>| {
        let [a, b] = p.sides;
        if a <= b { [a, b] } else { [b, a] }
    };
    let mut rest: Vec<&EdgePlan<T>> = plans
        .iter()
        .filter(|p| p.follows != Follows::TheEdge && p.edge != plan.edge && pair(p) == pair(plan))
        .collect();
    let mut corners = vec![plan.start, plan.end];
    let mut arcs = Vec::new();
    while let Some(k) = rest
        .iter()
        .position(|p| corners.contains(&p.start) || corners.contains(&p.end))
    {
        let next = rest.swap_remove(k);
        for v in [next.start, next.end] {
            if !corners.contains(&v) {
                corners.push(v);
            }
        }
        arcs.push(next.edge);
    }
    let middle = |edge| {
        let old = body.proven_edge(edge).certified()?;
        Some(old.mid_point())
    };
    if let others @ [_, ..] = &corners[2..] {
        let landed = |v: &VertexKey| {
            let Some(&at) = moved.get(v) else {
                unreachable!("{v:?} ends a boundary edge, so it moved")
            };
            at
        };
        return Some(OnLoop::Corners(others.iter().map(landed).collect()));
    }
    Some(OnLoop::Middles(Middles {
        own: middle(plan.edge)?,
        others: arcs.into_iter().filter_map(middle).collect(),
        walls: [wall(plan.sides[0])?, wall(plan.sides[1])?],
    }))
}

/// **The ends of an edge on a loop that its ball cut open**
/// ([`Follows::PartOfLoop`]), sought by `ended`: both have to be on the part
/// that was read, and an edge with an end off it refuses for the loop
/// ([`MovedEdgeCause::CutOpen`]). Two ends that are on it bound one arc of the
/// part. Where that runs backward the corners passed each other, which
/// [`corners_in_order`] says.
fn on_the_part_read<T: Decide>(
    plan: &mut EdgePlan<T>,
    ended: impl FnOnce(&mut EdgePlan<T>) -> Result<(), ReplaceFaceError<T>>,
) -> Result<(), ReplaceFaceError<T>> {
    let edge = plan.edge;
    ended(plan).map_err(|refusal| match refusal {
        ReplaceFaceError::VertexDisagreement { .. } => ReplaceFaceError::MovedEdgeOffRegion {
            edge,
            cause: MovedEdgeCause::CutOpen,
        },
        other => other,
    })
}

/// **A loop's arc named on one turn**. Where a thin loop's tip has slid
/// far past an old end, that end's foot can fall on either side of the
/// loop, and the corner sought from it is then named a turn off.
///
/// Ends that run backward or past a turn are named on the arc shorter than
/// a turn from the first to the second, where that arc is the edge's own.
/// Otherwise they are left for [`corners_in_order`] to refuse.
///
/// Where a third corner is known, the arc is its own where it holds no
/// corner but its ends: the corners landed on the loop, and where no two
/// passed each other they stand round it as they did. That asks nothing of
/// the rest of the loop, which another wall can have cut away.
///
/// Two corners stand in one order whichever way they are named, so there
/// the old middles are asked. Each belongs to the arc on which the two
/// walls somewhere face most nearly as they did at it
/// ([`faces_most`]), and the arc must have its own and none of the others'.
/// A middle's nearest foot would not do: on a thin loop it can fall on the
/// other side.
///
/// The axial door asks which turn an end is on as well, and takes the one
/// that keeps the old span (`offset_axial::on_the_old_turn`): its carriers
/// move with their edges, so a span changes little. A marched loop's arc
/// can change by most of a turn, so its old span says nothing.
///
/// # Errors
///
/// [`ReplaceFaceError::Escalated`] for a run, or a foot against an end, in
/// the band.
fn on_its_turn<T: geom::StoresFoot>(
    plan: &mut EdgePlan<T>,
    on_loop: &OnLoop<'_, T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    let carrier = &plan.spec.carrier;
    let Some(turn) = carrier.period() else {
        return Ok(());
    };
    let (t0, t1) = (plan.spec.param_start, plan.spec.param_end);
    let ahead = |from, to| is_ahead(carrier, (from, to), band);
    if runs_forward(carrier, (t0, t1), false, band)? {
        return Ok(());
    }
    let middle = t0 + turn.half();
    let end = turn.near(t1, middle);
    let has_corner = |p| {
        let (foot, _) =
            crate::offset_derive::passes_nearest(carrier, (t0, t0 + turn.length()), p, band);
        let foot = turn.near(foot, middle);
        Ok::<_, ReplaceFaceError<T>>(ahead(t0, foot)? && ahead(foot, end)?)
    };
    match on_loop {
        OnLoop::Corners(others) => {
            for &corner in others {
                if has_corner(corner)? {
                    return Ok(());
                }
            }
        }
        OnLoop::Middles(middles) => {
            let [a, b] = middles.walls;
            let most = |over, p| faces_most((&**carrier, over), (a, b), p);
            let belongs = |p| {
                let more = most((t0, end), p) - most((end, t0 + turn.length()), p);
                decide(ReplaceFaceRead::MovedArcSide, Margin::of(more), band)
                    .map(|sign| sign == Sign::Positive)
                    .map_err(|source| ReplaceFaceError::Escalated {
                        source: source.erased(),
                    })
            };
            if !belongs(middles.own)? {
                return Ok(());
            }
            for &other in &middles.others {
                if belongs(other)? {
                    return Ok(());
                }
            }
        }
    }
    plan.spec.param_end = end;
    // The witness is the middle of the edge's own parameters.
    let spec = &mut plan.spec;
    if let EdgeDescriptionSpec::Intersection { .. }
    | EdgeDescriptionSpec::TangentIntersection { .. } = spec.description
    {
        crate::offset_restate::repin(&mut spec.description, (&spec.carrier, t0, end));
    }
    Ok(())
}

/// **How nearly the surfaces face, somewhere on `curve` over `(lo, hi)`,
/// as they do at `p`**: over places all along it, the most of the lesser
/// of the two cosines between a surface's normal there and at `p`.
fn faces_most<T: Decide>(
    (curve, (lo, hi)): (&Curve3<T>, (T, T)),
    (a, b): (&Surface<T>, &Surface<T>),
    p: Point3<T>,
) -> T {
    /// The steps between the places the curve is read at, both ends among
    /// them. Two arcs of a loop share their ends, so an arc shows that it
    /// faces as `p` does by a place between them. It is missed, and the
    /// edge refuses, where the place that faces so stands less than about a
    /// step from a corner: at 32, a thirtieth of the arc.
    // work-bound: unspendable — every place is read, and the most of them is what is decided
    const STEPS: u32 = 32;
    let normal = |s, at| geom_brep::implicit_gradient(s, at).normalize();
    let (was_a, was_b) = (normal(a, p), normal(b, p));
    let at = |k| {
        let t = lo + (hi - lo) * T::share(geom_core::Share::of(k, STEPS));
        let q = curve.eval(t);
        normal(a, q).dot(was_a).min(normal(b, q).dot(was_b))
    };
    (1..=STEPS).map(at).fold(at(0), T::max)
}

/// **What the corners of `edge` passing each other says of the body**: the
/// one face beside it that the move uses up ([`is_used_up`]); where that is
/// neither face, or both, a wall's seam at one of the corners. Two faces
/// that both read so are not told apart, and a wrong name is worse than
/// none.
fn pass_cause<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    at: impl Fn(VertexKey) -> Option<Point3<T>>,
    band: Band,
) -> PassCause<T> {
    let (a, b) =
        crate::readback::edge_sides_of(body, edge, proven(&body.edges, edge, EntityId::Edge))
            .faces();
    let at_a_seam = ends_on_a_seam(body, edge);
    let gone = |face| ring_sides(body, face).filter(|ring| is_used_up(ring, &at, band));
    let (face, ring) = match (gone(a), gone(b)) {
        (Some(ring), None) => (a, ring),
        (None, Some(ring)) => (b, ring),
        (None, None) | (Some(_), Some(_)) => {
            return if at_a_seam {
                PassCause::Seam
            } else {
                PassCause::Unnamed
            };
        }
    };
    let Some(k) = ring.iter().position(|side| side.edge == edge) else {
        unreachable!("{edge:?} bounds {face:?}, and a ring with no seam holds each side once")
    };
    // Both sides that run from it, and the narrower reading: a face that
    // tapers is narrower at the end the corners pass at.
    let n = ring.len();
    let across = ring[k].to - ring[k].from;
    let square_to = |side: &Side<T>| {
        let along = side.to - side.from;
        across.cross(along).norm() / along.norm()
    };
    PassCause::UsedUp(UsedUp {
        face,
        kind: body.proven_face(face).expect_described().kind(),
        width: square_to(&ring[(k + 1) % n]).min(square_to(&ring[(k + n - 1) % n])),
        at_a_seam,
    })
}

/// Whether `edge` ends at a corner that a round wall's seam ends at too,
/// the seam an edge with one curved surface on both its sides. An edge
/// that is itself such a seam has its wall's other faces at its corners,
/// and turning the wall moves it along them.
fn ends_on_a_seam<T: Decide>(body: &Body<T>, edge: EdgeKey) -> bool {
    let seam = |e: EdgeKey| {
        let [a, b] = edge_side_keys(body, e, proven(&body.edges, e, EntityId::Edge));
        a == b && !matches!(body.get_surface(a), Ok(Surface::Plane { .. }) | Err(_))
    };
    let (start, end) = crate::query::edge_ends(body, edge);
    !seam(edge)
        && body.edges().any(|(e, _)| {
            let (s, t) = crate::query::edge_ends(body, e);
            ([start, end].contains(&s) || [start, end].contains(&t)) && seam(e)
        })
}

/// One side of a face's outer ring, the way the ring runs, before a move.
struct Side<T: Real> {
    edge: EdgeKey,
    corners: (VertexKey, VertexKey),
    from: Point3<T>,
    to: Point3<T>,
    /// Twice the vector area between the side and its chord.
    bulge: Vec3<T>,
}

/// **The sides of `face`'s outer ring**, or `None` where it has fewer than
/// three corners or meets one twice, as at a seam, and so has no ring whose
/// turning can be read.
fn ring_sides<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<Side<T>>> {
    /// The chords an edge's bulge is summed over: a half circle's is short
    /// by under a hundredth.
    // work-bound: unspendable — it always runs in full, and only a refusal's words turn on it
    const CHORDS: u32 = 16;
    let halves = body.loop_halves(proven(&body.faces, face, EntityId::Face).outer)?;
    let sides = halves
        .iter()
        .map(|&he| {
            let half = proven(&body.half_edges, he, EntityId::HalfEdge);
            let view = body.proven_edge(half.edge);
            let curve = view.certified()?;
            let (t0, t1) = curve.params();
            let with = view.record().he_plus == he;
            let (t0, t1) = if with { (t0, t1) } else { (t1, t0) };
            let point = |k| {
                let share = T::share(geom_core::Share::of(k, CHORDS));
                curve.carrier().eval(t0 + (t1 - t0) * share)
            };
            let from = point(0);
            let bulge = (1..CHORDS).fold(Vec3::zero(), |sum, k| {
                sum + (point(k) - from).cross(point(k + 1) - from)
            });
            Some(Side {
                edge: half.edge,
                corners: (half.start, body.proven_half_edge_end(he)),
                from,
                to: point(CHORDS),
                bulge,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let seamed =
        (1..sides.len()).any(|i| sides[..i].iter().any(|s| s.corners.0 == sides[i].corners.0));
    (sides.len() >= 3 && !seamed).then_some(sides)
}

/// **Whether a move leaves the face inside `ring` nothing**, its corners
/// landing `at` their new places: its ring goes round the other way, or
/// round nothing, about the direction it went round before; or every side
/// of it runs the other way, as a square whose walls all pass each other,
/// whose area keeps its sign. A strip between two walls that pass each
/// other turns so, and the end face that shares its short edge does not.
///
/// The area counts what a side bows off its chord, at the shape it had and
/// the length its chord has now: an end face with a long round side keeps
/// its area though its corners alone go round the other way.
///
/// It says which face a refusal is about, and decides nothing, so a
/// reading in the band answers no.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal: the edge's run is decided, and this names the face it leaves no width"
)]
fn is_used_up<T: Decide>(
    ring: &[Side<T>],
    at: &impl Fn(VertexKey) -> Option<Point3<T>>,
    band: Band,
) -> bool {
    let landed = |v, old| at(v).unwrap_or(old);
    let moved: Vec<(Point3<T>, Point3<T>)> = ring
        .iter()
        .map(|s| (landed(s.corners.0, s.from), landed(s.corners.1, s.to)))
        .collect();
    // Twice the vector area each ring goes round.
    let (o, p) = (ring[0].from, moved[0].0);
    let was = ring.iter().fold(Vec3::zero(), |sum, s| {
        sum + (s.from - o).cross(s.to - o) + s.bulge
    });
    let is = ring
        .iter()
        .zip(&moved)
        .fold(Vec3::zero(), |sum, (s, &(from, to))| {
            let scale = (to - from).norm_squared() / (s.to - s.from).norm_squared();
            sum + (from - p).cross(to - p) + s.bulge * scale
        });
    let length = ring
        .iter()
        .fold(T::zero(), |sum, s| sum + s.from.distance(s.to));
    let area = was.norm();
    // An area over the old ring's length is the width that is read.
    let width = |name, twice: T| decide(name, Margin::of(twice / length), band);
    let gone = geom_core::k_stats::unlogged("F97", || {
        if width(ReplaceFaceRead::FaceWidth, area)? != Sign::Positive {
            return Ok(false);
        }
        if width(ReplaceFaceRead::MovedFaceWidth, is.dot(was) / area)? != Sign::Positive {
            return Ok(true);
        }
        for (s, &(from, to)) in ring.iter().zip(&moved) {
            let old = s.to - s.from;
            let run = Margin::of((to - from).dot(old) / old.norm());
            // question-mark: not-a-search — every side has to read reversed, and one in the band
            // names no face, as one that runs forward does.
            if decide(ReplaceFaceRead::MovedSideRun, run, band)? == Sign::Positive {
                return Ok(false);
            }
        }
        Ok::<_, geom_core::decision::Escalation<ReplaceFaceRead>>(true)
    });
    matches!(gone, Ok(true))
}

/// **A derived edge ended at its corners**: its section, read again over a
/// ball that holds them where one landed outside the ball it was read over
/// ([`past_its_reading`]), and its ends read on it, on the turn that is the
/// edge's own where it is an arc of a marched loop ([`on_its_turn`]). An
/// edge that left its ball is read again over a wider one
/// ([`over_a_wider_ball`]), whose refusal is left in the plan until the
/// corners of every edge are asked for their order. `planned` derives the
/// edge again over a ball, and `run` may lay it between its corners
/// ([`between_its_corners`]).
///
/// # Errors
///
/// The section's own refusal, and the ends'.
pub(crate) fn end_derived<T: Decide + geom::StoresFoot>(
    plan: &mut EdgePlan<T>,
    on_loop: Option<&OnLoop<'_, T>>,
    (moved, planned): (
        &BTreeMap<VertexKey, Point3<T>>,
        impl Fn(EdgeKey, Option<geom_brep::ExtentBall<T>>) -> Result<EdgePlan<T>, ReplaceFaceError<T>>,
    ),
    run: impl Fn(&mut EdgePlan<T>),
    (band, tol): (Band, Tol),
    spline_foot: Option<impl geom_brep::SplineFootOf<T>>,
) -> Result<(), ReplaceFaceError<T>> {
    if let Some(refused) = plan.refused.take() {
        return Err(refused);
    }
    if let Some(wider) = past_its_reading(plan, moved, band) {
        *plan = planned(plan.edge, Some(wider))?;
        if let Some(refused) = plan.refused.take() {
            return Err(refused);
        }
    }
    run(plan);
    let ended = |plan: &mut EdgePlan<T>| {
        let read = |plan: &mut EdgePlan<T>| read_ends(plan, moved, None, band, tol, spline_foot);
        if plan.follows == Follows::PartOfLoop {
            return on_the_part_read(plan, read);
        }
        read(plan)?;
        match on_loop {
            Some(on_loop) => on_its_turn(plan, on_loop, band),
            None => Ok(()),
        }
    };
    ended(plan)?;
    match over_a_wider_ball(plan, planned, ended, band) {
        Ok(Some(again)) => *plan = again,
        Ok(None) => {}
        Err(refused) => plan.refused = Some(refused),
    }
    Ok(())
}

/// **An edge that left the ball its section was read over, read again over
/// one that holds it**: over [`its_own_points`], `planned` and then `ended`
/// at its corners. `None` where the edge has not left its ball, and where
/// the second reading does not hold it whole either: what refuses is then
/// the first.
///
/// Two corners can stand inside a ball near the edge ([`moved_region`]) with
/// the tip of a long thin section between them outside it, as on a flat end
/// cut across a rod at a slant. An edge that does not run forward is not
/// read again: its corners passed.
///
/// # Errors
///
/// The second reading's own refusal, and [`ReplaceFaceError::Escalated`]
/// for an edge whose way along its curve is in the band.
fn over_a_wider_ball<T: Decide>(
    plan: &EdgePlan<T>,
    planned: impl Fn(
        EdgeKey,
        Option<geom_brep::ExtentBall<T>>,
    ) -> Result<EdgePlan<T>, ReplaceFaceError<T>>,
    ended: impl Fn(&mut EdgePlan<T>) -> Result<(), ReplaceFaceError<T>>,
    band: Band,
) -> Result<Option<EdgePlan<T>>, ReplaceFaceError<T>> {
    match held(plan, band)? {
        Held::Leaves => {}
        Held::Whole | Held::NotForward => return Ok(None),
    }
    let Some(ball) = plan.read_over else {
        return Ok(None);
    };
    let mut again = planned(plan.edge, Some(wider_than(ball, its_own_points(plan))))?;
    if let Some(refused) = again.refused.take() {
        return Err(refused);
    }
    ended(&mut again)?;
    Ok(match held(&again, band)? {
        Held::Whole => Some(again),
        Held::Leaves | Held::NotForward => None,
    })
}

/// **What a derived edge has read again over the edge it became**, its ends
/// at its corners: a plane and a cone's line pair or open conic
/// ([`pair_over_its_span`]), and the edge is held inside the ball its
/// section was read across ([`inside_its_reading`]). Asked once the corners of
/// every edge are known to be in order ([`corners_in_order`]): the region of an
/// edge that runs backwards on a loop is not its own, but the loop's whole.
pub(crate) fn read_over_its_span<T: Decide>(
    plan: &mut EdgePlan<T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    if plan.plane_cone.is_none() && plan.read_over.is_none() {
        return Ok(());
    }
    let reach = its_own_reach(plan)?;
    pair_over_its_span(plan, &reach, band)?;
    inside_its_reading(plan, &reach, band)
}

/// The derived edge's cover over its own span, as the region read over
/// the edge it became.
fn its_own_reach<T: Decide>(
    plan: &EdgePlan<T>,
) -> Result<geom_brep::Reach<T>, ReplaceFaceError<T>> {
    // cover-reader: two-sided — the moved carrier's cover over its own span is read twice, once per use: as the region the moved pair's pose is read over again (pair_over_its_span, Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign (Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band); and as the edge the containment holds inside the ball its section was read across (inside_its_reading, the farthest it stands from that ball's centre), where a looser cover only refuses more (MovedEdgeOffRegion); the first use is two-sided, so the door is; no cover refuses the edge typed
    region_reach(
        plan.edge,
        crate::cover::arc_cover(
            &plan.spec.carrier,
            (plan.spec.param_start, plan.spec.param_end),
        ),
    )
}

/// **How a derived edge, its ends read, stands to the ball that its section
/// was read across.**
enum Held {
    /// It runs forward along the curve inside the ball, or was read across
    /// none.
    Whole,
    /// It runs forward, and is not shown inside the ball.
    Leaves,
    /// Its ends do not run forward ([`runs_forward`]).
    NotForward,
}

/// How `plan`'s edge is [`Held`] by its reading.
fn held<T: Decide>(plan: &EdgePlan<T>, band: Band) -> Result<Held, ReplaceFaceError<T>> {
    let spec = &plan.spec;
    let ends = (spec.param_start, spec.param_end);
    if !runs_forward(&spec.carrier, ends, plan.start == plan.end, band)? {
        return Ok(Held::NotForward);
    }
    let Some(ball) = &plan.read_over else {
        return Ok(Held::Whole);
    };
    let reach = its_own_reach(plan)?;
    let inside = geom_core::k_stats::step(
        "an edge not shown inside its ball is read again over a wider one, which is asked",
        || stands_inside(ball, &reach, band),
        |inside| !matches!(inside, Ok(true)),
    );
    Ok(match inside {
        Ok(true) => Held::Whole,
        Ok(false) | Err(_) => Held::Leaves,
    })
}

/// **The ball that a section read over `ball` is read over again**: one
/// that holds all of `ball`, and `points`, and is wider than what it holds.
/// It keeps `ball`'s centre, since a section is held on its arc beside that
/// point, and one worked out from a moved edge is as wide as the edge's own
/// reading: over a wall that leans by a hundredth of a degree, an ellipse
/// held beside it is thousands of times wider again.
fn wider_than<T: Real>(
    ball: geom_brep::ExtentBall<T>,
    points: impl IntoIterator<Item = Point3<T>>,
) -> geom_brep::ExtentBall<T> {
    let points = geom::cover::Cover::points(points.into_iter().collect());
    ball.reaching(geom_brep::ExtentBall::of_covered(points.as_ref()))
        .widened(T::from_f64(1.25))
}

/// Points evenly along a derived edge, its two ends among them.
fn its_own_points<T: Decide>(plan: &EdgePlan<T>) -> Vec<Point3<T>> {
    /// The arcs an edge's own points stand between.
    // work-bound: unspendable — every point is read, and the ball is held to the edge after
    const POINTS: u32 = 8;
    let (t0, t1) = (plan.spec.param_start, plan.spec.param_end);
    let along = |k| t0 + (t1 - t0) * T::share(geom_core::Share::of(k, POINTS));
    (0..=POINTS)
        .map(|k| plan.spec.carrier.eval(along(k)))
        .collect()
}

/// **A derived section's edge lies inside the ball its poses were read
/// across.** Every pose reading levers its margins at that ball
/// ([`moved_region`]), so a reading is sound for the edge only where the
/// edge, `reach` its cover over its own span, lies inside it:
/// `ReplaceFaceRead::MovedEdgeInRegion`, the ball's radius less the
/// farthest the cover stands from its centre, decided positive. Otherwise
/// the moved edge left the region its section was read over: refused
/// ([`MovedEdgeCause::OffItsReading`]), in band escalated.
fn inside_its_reading<T: Decide>(
    plan: &mut EdgePlan<T>,
    reach: &geom_brep::Reach<T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    let Some(read_over) = plan.read_over.take() else {
        return Ok(());
    };
    if stands_inside(&read_over, reach, band)? {
        return Ok(());
    }
    Err(ReplaceFaceError::MovedEdgeOffRegion {
        edge: plan.edge,
        cause: MovedEdgeCause::OffItsReading,
    })
}

/// Whether an edge whose own cover is `reach` lies inside `ball`
/// ([`inside_its_reading`]).
fn stands_inside<T: Decide>(
    ball: &geom_brep::ExtentBall<T>,
    reach: &geom_brep::Reach<T>,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let geom_brep::Reach::Region(cover) = reach else {
        unreachable!("an edge's own reach is its cover")
    };
    let (_, farthest) = cover.distance_range(&geom::cover::Site::Point(ball.center()));
    let margin = Margin::of(ball.radius() - farthest);
    decide(ReplaceFaceRead::MovedEdgeInRegion, margin, band)
        .map(|sign| sign == Sign::Positive)
        .map_err(|source| ReplaceFaceError::Escalated {
            source: source.erased(),
        })
}

/// **The wider ball to read a derived edge's section over again**
/// ([`wider_than`]), where one of the edge's corners is not shown inside the
/// ball that it was read over. `None` where both are inside it, or the section
/// was read over none.
///
/// A ball near the edge is sized by the slide at the old edge's middle,
/// before the corners are known ([`moved_region`]), and on a long thin
/// section a tip slides farther. One that holds the whole section holds the
/// corners. A corner within the band of the ball's edge asks for it too: which
/// side it is on is a fact of the ball, and the wider one holds it.
fn past_its_reading<T: Decide>(
    plan: &EdgePlan<T>,
    moved: &BTreeMap<VertexKey, Point3<T>>,
    band: Band,
) -> Option<geom_brep::ExtentBall<T>> {
    let ball = plan.read_over?;
    let corners = [plan.start, plan.end].map(|v| {
        let Some(&at) = moved.get(&v) else {
            unreachable!("{v:?} ends a boundary edge, so it moved")
        };
        at
    });
    let shown = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Positive));
    let inside = |at| {
        let inside = Margin::of(ball.radius() - ball.center().distance(at));
        let read = geom_core::k_stats::step(
            "a corner not shown inside the ball is read over a wider one, which is asked",
            || decide(ReplaceFaceRead::MovedCornerInRegion, inside, band),
            |read| !shown(read),
        );
        shown(&read)
    };
    (!corners.into_iter().all(inside)).then(|| wider_than(ball, corners))
}

/// **The faces beside the edges `written` on the body `staged` that an
/// offset door made are bounded as a face is**: no edge of one runs into
/// another ([`moved_edges_apart`]), and none has its cone's apex inside it
/// ([`tips_outside`]). Every offset door asks it before it adopts the body.
pub(crate) fn moved_boundary_holds<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    staged: &Body<T>,
    written: impl IntoIterator<Item = EdgeKey>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    let written: std::collections::BTreeSet<EdgeKey> = written.into_iter().collect();
    let faces: std::collections::BTreeSet<FaceKey> = written
        .iter()
        .flat_map(|&edge| crate::edge_faces(staged, edge))
        .collect();
    moved_edges_apart(staged, &faces, &written, band)?;
    tips_outside(staged, &faces, band)
}

/// **No cone face among `faces` holds its apex inside it**: the face's door
/// asked at the apex, as tier 3 asks it (`crate::validate`'s check 6, the
/// chart singularities). A move of the cone, or of a face that cuts it, can
/// carry the boundary across the apex, and the face then runs on around it.
/// An apex at a corner of the face is the vertex it owes, which that door
/// does not know: it reads a point off the boundary. One that the door does
/// not place stands for that check to read.
///
/// # Errors
///
/// [`ReplaceFaceError::ApexInsideFace`]; [`ReplaceFaceError::Escalated`]
/// where the side is read in band.
fn tips_outside<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    faces: &std::collections::BTreeSet<FaceKey>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    for &face in faces {
        let Ok(cone_chart @ Surface::Cone(cone)) = staged.proven_face(face).surface() else {
            continue;
        };
        let apex = cone.apex();
        let mut held = false;
        for member in staged.proven_face(face).boundary() {
            let corner = staged.resolve_vertex_point(member.vertex(), crate::live::Proven);
            held |= crate::edge_join::singular_at(cone_chart, corner, band)
                .map_err(|source| ReplaceFaceError::Escalated { source })?;
        }
        if held {
            continue;
        }
        let side = crate::one_region::door_region(staged, face, band)
            .map_or(Ok(None), |mut door| {
                crate::one_region::door_side(&mut door, apex, band)
            });
        match side {
            Ok(Some(true)) => return Err(ReplaceFaceError::ApexInsideFace { face }),
            Ok(Some(false) | None) => {}
            Err(source) => return Err(ReplaceFaceError::Escalated { source }),
        }
    }
    Ok(())
}

/// **No moved edge runs into another edge of a face it bounds, or into
/// itself on a flat one**: the edges
/// `written` on the body `staged` that an offset door made, over the `faces`
/// beside them, read as [`crate::edges_apart`] reads a moved face's
/// boundary.
fn moved_edges_apart<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    staged: &Body<T>,
    faces: &std::collections::BTreeSet<FaceKey>,
    written: &std::collections::BTreeSet<EdgeKey>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    use crate::edges_apart::{EdgesMeet, HowEdgesMeet, Met, edges_stand_apart};
    edges_stand_apart(staged, faces.iter().copied(), written, band).map_err(|found| {
        let EdgesMeet { face, how } = found;
        // The face is on one side of an edge that is read against itself.
        let across = |edge| {
            let [a, b] = crate::edge_faces(staged, edge);
            if a == face { b } else { a }
        };
        match how {
            HowEdgesMeet::Meet(Met::Two([edge, other])) => {
                ReplaceFaceError::MovedEdgesMeet { face, edge, other }
            }
            HowEdgesMeet::Undecided(source) => ReplaceFaceError::Escalated { source },
            HowEdgesMeet::Unread([edge, other], why) => ReplaceFaceError::MovedEdgesUnread {
                face,
                edge,
                other,
                why,
            },
            HowEdgesMeet::Meet(Met::Itself(edge)) => ReplaceFaceError::MovedEdgeMeetsItself {
                wall: across(edge),
                face,
                edge,
            },
            HowEdgesMeet::ItselfUnread(edge, why) => ReplaceFaceError::MovedEdgeItselfUnread {
                wall: across(edge),
                face,
                edge,
                why,
            },
        }
    })
}

/// **A plane and a cone's section, read over the edge it became.**
/// [`derive_edge`] asks the plane×cone arm over the OLD edge's span,
/// which picks the carrier; the new edge ends at its corners, which move
/// with the moved face where a neighbour there is not across the cone's
/// axis, so the old span can stand farther from the apex than the new
/// one and overstate how far a line pair stands within the section. Once
/// [`read_ends`] has put the edge's ends, the arm is asked again over
/// the edge's own span:
///
/// - a line stands only where the line pair serves the edge there too;
/// - an open conic's arc over the region is minted again between the
///   edge's two ends ([`geom_brep::OpenConicSection::arc_beside`]). Two edges of one
///   conic that meet at a vertex so end there, as a split's chords and the
///   axial door's arcs do, and neither is a stretch of a longer carrier
///   that the other's is not.
fn pair_over_its_span<T: Decide>(
    plan: &mut EdgePlan<T>,
    reach: &geom_brep::Reach<T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    use crate::offset_derive::SectionVerdict;
    use geom_brep::PlaneConeSection as Pk;
    let Some((plane, cone)) = plan.plane_cone.take() else {
        return Ok(());
    };
    let (edge, kinds) = (plan.edge, (plane.kind(), cone.kind()));
    let refused = |verdict| ReplaceFaceError::EdgeSection {
        edge,
        kind: kinds.0,
        other_kind: kinds.1,
        verdict,
    };
    let escalated = |source| ReplaceFaceError::Escalated { source };
    let section = match geom_brep::plane_cone_section(&plane, &cone, reach, band) {
        Ok(section) => section,
        Err(geom_brep::SectionError::Escalated(margin)) => return Err(escalated(margin.reading())),
        Err(e) => return Err(refused(SectionVerdict::Closed(e))),
    };
    let arc = matches!(plan.spec.carrier.curve(), Curve3::Nurbs(_));
    match section {
        Pk::ApexLinePair { .. } if !arc => Ok(()),
        Pk::OpenConic(section) if arc => {
            let (t0, t1) = (plan.spec.param_start, plan.spec.param_end);
            let [from, mid, to] =
                [t0, geom::mid_param(t0, t1), t1].map(|t| plan.spec.carrier.eval(t));
            let (own, (t0, t1)) =
                section
                    .arc_beside(mid, (from, to), band)
                    .map_err(|why| match why {
                        geom_brep::ConicArcError::Escalated(source) => escalated(source),
                        source => refused(SectionVerdict::Carry(geom_brep::CarryError::Refused(
                            geom_brep::CarryRefusal::OpenArc {
                                conic: section.conic(),
                                source,
                            },
                        ))),
                    })?;
            crate::offset_restate::repin(&mut plan.spec.description, (&own, t0, t1));
            plan.spec.param_start = t0;
            plan.spec.param_end = t1;
            plan.spec.carrier = geom_brep::StatedCurve::new(own);
            Ok(())
        }
        Pk::OpenConic(section) => Err(refused(SectionVerdict::OpenConic {
            conic: section.conic(),
        })),
        _ => Err(refused(SectionVerdict::Unsupported {
            what: "the plane meets the cone in another curve over the new edge than over the \
                   old one",
        })),
    }
}

impl<T: Real> ReplaceFaceError<T> {
    /// The door's refusal for `edge`'s sketch line restated through two
    /// points ([`geom_brep::SketchLine::through`]).
    pub(crate) fn declared_line(refusal: geom_brep::ChordRefusal, edge: EdgeKey) -> Self {
        match refusal {
            geom_brep::ChordRefusal::NotApart => Self::DeclaredLineCollapses { edge },
            geom_brep::ChordRefusal::Unbounded => Self::DeclaredLineBeyondRange { edge },
        }
    }
}

/// **The offset mint's fit door, as the pass takes it** — the rows that
/// say what each of its two answers costs.
///
/// [`mint_offset`] is called directly because these rows are about the
/// PARAMETER: the public doors read the scalar's own seam
/// (`crate::AtRestPolicy::offset_fit_lane`), and a row that could only reach the
/// door the seam hands it could not tell an absent door from a scalar
/// that has none.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod offset_fit_door_rows {
    use geom_brep::OffsetFitLane;
    use geom_core::{Band, Tol};

    use super::{Arc, ReplaceFaceError, Surface, mint_offset};

    /// The `+0.05` mint on the bowed patch, through whatever door the
    /// caller names.
    fn mint(
        door: Option<OffsetFitLane<f64>>,
    ) -> Result<crate::SurfaceSlot<f64>, ReplaceFaceError<f64>> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (_, face) = crate::fixtures::approx_faced_body::<f64>();
        let base = Surface::Nurbs(Arc::new(crate::fixtures::bowed_patch()));
        mint_offset(
            face,
            &base,
            0.05,
            band,
            tol,
            geom_core::WorkAllowance::ONE,
            door,
        )
        .map(|(slot, _)| crate::SurfaceSlot::of(slot))
    }

    /// **No door: the mint refuses**, naming the face and the scalar it
    /// ran at — here `f64`, the door's own scalar, handed none — never
    /// an analytic fallback and never a pass.
    #[test]
    fn no_door_refuses_the_mint_by_name() {
        let (_, face) = crate::fixtures::approx_faced_body::<f64>();
        match mint(None) {
            Err(ReplaceFaceError::ApproxLaneUnsupported { face: f, scalar }) => {
                assert_eq!((f, scalar), (face, "f64"));
            }
            other => panic!("the absence must name the face and the scalar: {other:?}"),
        }
    }

    /// **The `f64` door mints what the free function mints**, limb for
    /// limb, bit for bit — the assertion that the body moved rather
    /// than being rewritten.
    #[test]
    fn the_f64_door_mints_the_free_function_s_surface() {
        let tol = Tol::witness();
        let Ok(slot) = mint(Some(OffsetFitLane::fit())) else {
            panic!("the bowed patch's offset fits at the witness tolerance");
        };
        let Ok(Surface::Approx(through_door)) = slot.described() else {
            panic!("the mint puts an approximating surface on the slot");
        };
        let Ok(free) =
            geom_brep::approx_offset_surface(Arc::new(crate::fixtures::bowed_patch()), 0.05, tol)
        else {
            panic!("the free function mints the same surface");
        };
        let (a, b) = (
            slot.certificate()
                .and_then(geom::FitCertificate::offset)
                .expect("a minted slot holds one"),
            free.certificate(),
        );
        crate::fixtures::assert_certificates_agree("the mint door", a, b);
        // The fit's whole net, as bits: control points, weights and
        // both knot vectors.
        let bits = |n: &geom::NurbsSurface<f64>| -> Vec<u64> {
            n.control()
                .iter()
                .flat_map(|p| p.to_array())
                .chain(n.weights().iter().copied())
                .chain(n.knots_u_f64_interim().knots().iter().copied())
                .chain(n.knots_v_f64_interim().knots().iter().copied())
                .map(f64::to_bits)
                .collect()
        };
        assert_eq!(
            bits(through_door.fit()),
            bits(free.fit()),
            "the door's fit and the free function's differ in some bit of their nets"
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod shift_chart_v_rows {
    use geom_brep::{FocalImage, Pcurve};
    use geom_core::{Point2, Vec2};

    use super::shift_chart_v;

    /// The offset's `v` shift moves a harmonic image's constant term and
    /// refuses a focal-section image, whose offset is no plane section of
    /// the offset cone.
    #[test]
    fn a_cone_section_image_has_no_shift() {
        let section = Pcurve::FocalSection(FocalImage {
            u0: 0.1,
            t0: 0.0,
            second: geom_brep::Channel::Free {
                c: 2.0,
                a: -0.4,
                b: 0.0,
                l: 0.0,
            },
            beta: 0.2,
            sense: 1.0,
        });
        assert!(shift_chart_v(&section, 0.3).is_none());
        let harmonic = Pcurve::free_harmonic(
            Point2::new(0.0, 1.0),
            Vec2::new(0.5, 0.0),
            Vec2::new(0.0, 0.5),
            Vec2::new(0.0, 0.0),
        );
        let Some(Some((p0, ..))) = shift_chart_v(&harmonic, 0.25).map(|p| p.harmonic_form()) else {
            panic!("a harmonic image shifts");
        };
        assert_eq!(p0.y, 1.25);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod pose_reach_rows {
    use geom::{Curve3, Surface};
    use geom_brep::Reach;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::pose_route;

    /// The edge `carrier` over `span` as a reach.
    fn span(carrier: &Curve3<f64>, span: (f64, f64)) -> Reach<f64> {
        Reach::of_span(carrier, span).expect("the span is covered")
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("a linear band")
    }

    /// **The reach bounds every point of an ellipse arc in either stored
    /// order.** The mint certifies an ellipse stored with `minor > major`;
    /// the span's lever from a surface's anchor must still be at least
    /// each point's distance from it over the span, which runs past the
    /// stored minor axis's vertex. Read at `major`, it falls short by
    /// `minor − major`.
    #[test]
    fn the_reach_bounds_an_ellipse_in_any_stored_frame() {
        let anchor = Point3::new(0.3, -0.2, 0.1);
        for (major, minor, u) in [(0.5, 0.9, 1.0), (0.9, 0.5, -1.0)] {
            let e = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.1, 0.2, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(u, 0.0, 0.0),
                ),
                geom_core::Size::fixture(major),
                geom_core::Size::fixture(minor),
            ));
            let span = 2.0;
            let reach = Reach::of_span(&e, (0.0, span))
                .expect("the span is covered")
                .lever_from(anchor)
                .length();
            for k in 0..=720 {
                let t = span * f64::from(k) / 720.0;
                let far = (e.eval(t) - anchor).norm();
                assert!(
                    reach >= far,
                    "({major}, {minor}): the reach {reach} falls short of {far} at θ = {t}"
                );
            }
        }
    }

    /// **A near-parabola is not admitted as an ellipse by a loose
    /// lever.** Plane×cone, apex at the origin, half-angle 0.5; the
    /// plane tilted so `geom_brep::SectionPoseRead::PlaneConeType`'s `D` levered at the edge's
    /// EXACT reach is `−k·ε`, in the band. The edge is a line whose
    /// midpoint stands 2 m from the apex, 2 m either side of it at
    /// right angles: its endpoints stand `2√2` from the apex, its ball
    /// reaches 4. Read at the ball's lever the same `D` is `−k·ε·√2`,
    /// definitely an ellipse for `k ≥ 8`, and the gate admitted a pose
    /// the arm cannot tell from a parabola.
    #[test]
    fn a_line_edges_pose_is_read_at_its_endpoints_not_its_ball() {
        let eps = band().zero();
        let alpha: f64 = 0.5;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let edge = Curve3::line(
            Point3::new(2.0, -2.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        );
        let tight = 8.0_f64.sqrt();
        let reach = span(&edge, (0.0, 4.0));
        assert!((reach.lever_from(Point3::origin()).length() - tight).abs() < 1e-12);
        // `k = 1.2` is in the band too, and reads Zero if the lever is
        // cut below the endpoints' distance.
        for k in [1.2, 6.0, 8.0, 9.0, 9.9] {
            // `D = sin α·sin β − cos α·cos β = −cos(α + β)` for a normal
            // tilted `β` off the axis.
            let beta = (k * eps / tight).acos() - alpha;
            let plane = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(beta.sin(), 0.0, beta.cos()),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            };
            let got = pose_route(&plane, &cone, &span(&edge, (0.0, 4.0)), band());
            assert!(
                matches!(got, Err(geom_brep::SectionError::Escalated(_))),
                "k = {k}: an in-band near-parabola must escalate, got {got:?}"
            );
        }
    }

    /// **The cone×cylinder pose is read at the apex.** A cone (apex at
    /// the origin, axis `z`) and a cylinder whose stored origin stands on
    /// the cone's axis 1000 m up, its axis tilted `θ` so that the edge
    /// near the apex reads the tilt in the zero band from the apex (lever
    /// 1.5). Its axis passes `1000·θ` from the apex, which `geom_brep::SectionPoseRead::ConeCylinderCoaxial`
    /// reads definite, and the arm refuses the pose. Read at the stored
    /// origin instead, the axes were coaxial, and the arm served a pose
    /// whose axes stand `1000·θ` apart at the edge.
    ///
    /// The refusal is the offset row's: the arm refuses the same way a
    /// cylinder EXACTLY parallel to the cone's axis and as far off the
    /// apex is refused, which only `geom_brep::SectionPoseRead::ConeCylinderCoaxial` can do.
    /// **A cylinder × torus pose is served at the neighbour gate, general
    /// or square**: the section value classifies both, the general one
    /// as its march's, so `route_pose` answers the kind's arm
    /// implemented. Past the gate the offset door derives the moved
    /// edge's section in closed form only (`offset_derive::section_closed`),
    /// reading the same section value: the general pose's section is the
    /// march's, so the edge refuses as the value's answer (`GeneralRung`) and no carrier is
    /// minted for it.
    #[test]
    fn a_general_cylinder_torus_pose_is_served() {
        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
        };
        let rod = |axis: Vec3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(1.0, 0.05, 0.02),
                axis,
                axis.cross(Vec3::new(0.3, 0.5, 0.7)).normalize(),
            ),
            radius: geom::Radius::fixture(0.1, geom_core::Tol::witness()),
        };
        let edge = Curve3::line(Point3::new(1.0, 0.0, 0.2), geom_core::UnitVec3::exact_z());
        let general = rod(Vec3::new(0.3, 0.4, 1.0).normalize());
        for (label, a, b) in [
            ("cyl, torus", &general, &torus),
            ("torus, cyl", &torus, &general),
        ] {
            let got = pose_route(a, b, &span(&edge, (0.0, 0.1)), band());
            assert!(
                matches!(got, Ok(ref r) if r.implemented),
                "({label}): the general pose is served, got {got:?}"
            );
        }
        let square = rod(Vec3::unit_x());
        let got = pose_route(&square, &torus, &span(&edge, (0.0, 0.1)), band());
        assert!(
            matches!(got, Ok(ref r) if r.implemented),
            "the square pose is served, got {got:?}"
        );
        for (label, a, b) in [
            ("cyl, torus", &general, &torus),
            ("torus, cyl", &torus, &general),
        ] {
            let derived = crate::offset_derive::section_closed(
                a,
                b,
                crate::offset_derive::Continued::seed(&edge, (0.0, 0.1)),
                &span(&edge, (0.0, 0.1)),
                super::corner_arm(&edge, 0.0, 0.1),
                band(),
            );
            assert!(
                matches!(
                    derived,
                    Ok(Err(crate::offset_derive::SectionVerdict::Value(
                        crate::offset_derive::ValueAnswer::GeneralRung,
                    )))
                ),
                "({label}): the offset door's derivation past the gate, got {derived:?}"
            );
        }
    }

    /// **A cone × torus pose is served at the neighbour gate, coaxial
    /// or not**, since `route(Cone, Torus)` is implemented. Past the gate
    /// the offset door derives the coaxial pose's edge in closed form, a
    /// crossing circle of `cone_torus_section`; an off-axis pose is the
    /// section value's march, which the closed-form derivation answers as
    /// `GeneralRung` for the marched one to serve.
    /// Red where a coaxial neighbour stops being derived, or where the
    /// off-axis refusal is not the value's answer.
    #[test]
    fn a_cone_torus_neighbour_is_served_and_derived_coaxial_alone() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let torus = |x: f64| Surface::Torus {
            frame: geom::Frame::new(Point3::new(x, 0.0, 2.0), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        };
        // On the coaxial pose's outer crossing circle, `λ = 2√2 + 1` from
        // the apex: radius and height `λ/√2`.
        let at = (2.0 * 2.0_f64.sqrt() + 1.0) / 2.0_f64.sqrt();
        let edge = Curve3::line(Point3::new(at, 0.0, at), geom_core::UnitVec3::exact_y());
        for x in [0.0, 0.5] {
            let got = pose_route(&cone, &torus(x), &span(&edge, (0.0, 0.1)), band());
            assert!(
                matches!(got, Ok(ref r) if r.implemented),
                "the pose with the torus {x} off the axis is served, got {got:?}"
            );
        }
        let derive = |x: f64| {
            crate::offset_derive::section_closed(
                &cone,
                &torus(x),
                crate::offset_derive::Continued::seed(&edge, (0.0, 0.1)),
                &span(&edge, (0.0, 0.1)),
                super::corner_arm(&edge, 0.0, 0.1),
                band(),
            )
        };
        let coaxial = derive(0.0);
        assert!(
            matches!(
                &coaxial,
                Ok(Ok(Curve3::Circle(c))) if (c.radius() - at).abs() < 1e-12
            ),
            "the coaxial edge is the crossing circle, got {coaxial:?}"
        );
        let off = derive(0.5);
        assert!(
            matches!(
                &off,
                Ok(Err(crate::offset_derive::SectionVerdict::Value(
                    crate::offset_derive::ValueAnswer::GeneralRung,
                )))
            ),
            "the off-axis edge refuses as the march's, got {off:?}"
        );
    }

    /// The marched rows' unit: a march's cost grows with its size over ε.
    const CM: f64 = 0.01;

    /// A rod of radius `r` about `dir` through `(0, y, z)`, in centimetres,
    /// as every length of the marched rows is.
    fn wall(r: f64, dir: Vec3<f64>, (y, z): (f64, f64)) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, y * CM, z * CM), dir, Vec3::unit_y()),
            radius: geom::Radius::fixture(r * CM, Tol::witness()),
        }
    }

    /// The marched components of `a` and `b` over a ball about the origin.
    fn marched(a: &Surface<f64>, b: &Surface<f64>) -> Vec<geom_brep::CarriedComponent<f64>> {
        let march = <f64 as crate::AtRestPolicy>::ssi_lane().expect("f64 marches");
        let ball = span(
            &Curve3::line(
                Point3::new(-6.0 * CM, 0.0, 0.0),
                geom_core::UnitVec3::exact_x(),
            ),
            (0.0, 12.0 * CM),
        )
        .ball();
        let Ok(geom_brep::SectionRead::Built(section)) =
            geom_brep::pair_section(a, b, Some(ball), Some(march), band())
        else {
            panic!("the pair's section builds")
        };
        let carried = section.carry(Some(march), band()).expect("it is carried");
        carried.components().to_vec()
    }

    /// The offset lane's section of `a` and `b` continuing `old` over
    /// `over`, with the march or without it.
    fn continued(
        (a, b): (&Surface<f64>, &Surface<f64>),
        edge: (&Curve3<f64>, (f64, f64)),
        marches: bool,
    ) -> Result<crate::offset_derive::Sectioned<f64>, crate::offset_derive::SectionVerdict> {
        let march = <f64 as crate::AtRestPolicy>::ssi_lane().filter(|_| marches);
        continued_from((a, b), edge, (march, None))
    }

    /// [`continued`] with the march it is given, and the pair's slot.
    fn continued_from(
        (a, b): (&Surface<f64>, &Surface<f64>),
        (old, over): (&Curve3<f64>, (f64, f64)),
        marches: (
            Option<<f64 as crate::AtRestPolicy>::SsiLane>,
            Option<&crate::offset_derive::PairSection<f64>>,
        ),
    ) -> Result<crate::offset_derive::Sectioned<f64>, crate::offset_derive::SectionVerdict> {
        read_for((a, b), (old, over), marches, super::LongLoops::WholeFirst)
            .0
            .section
    }

    /// What [`super::read_across`] answers where a long loop is read as `long`
    /// says, and what it read for that in turn: `true` for the whole section.
    fn read_for(
        (a, b): (&Surface<f64>, &Surface<f64>),
        (old, over): (&Curve3<f64>, (f64, f64)),
        marches: (
            Option<<f64 as crate::AtRestPolicy>::SsiLane>,
            Option<&crate::offset_derive::PairSection<f64>>,
        ),
        long: super::LongLoops<'_>,
    ) -> (super::OverBall<f64>, Vec<bool>) {
        let covered = span(old, over);
        let asked = std::cell::RefCell::new(Vec::new());
        let near = || {
            Ok(super::moved_region((old, over), (a, b), &covered, band())
                .expect("the dihedral is decided")
                .expect("the walls cross at the edge's middle"))
        };
        let read = |ball: Option<geom_brep::ExtentBall<f64>>, whole| {
            asked.borrow_mut().push(whole);
            let section = crate::offset_derive::section_of(
                || Err::<crate::SectionLane<f64>, _>("a closed-form pair asks no spline lane"),
                marches,
                (a, None),
                (b, None),
                crate::offset_derive::Continued::seed(old, over),
                &ball.map_or_else(|| covered.clone(), Reach::Ball),
                geom_brep::edge_extent_inf(old, over.0, over.1),
                band(),
                |_| "a reading in the band",
            );
            Ok(super::OverBall {
                ball,
                section: section.expect("and it is no escalation"),
                cut: false,
            })
        };
        let about = (&covered, super::ReadOver::about_the_edge(long));
        let got = super::read_across((a, b), about, (near, read), band())
            .expect("a region's reading is decided");
        (got, asked.into_inner())
    }

    /// **A marched section's edge follows its own component, whichever
    /// pair marches it**: each component of the old pair's section, a
    /// third of it for the edge, run with every other one and against the
    /// rest, continues on a moved
    /// pair's component that lies on both moved surfaces, runs with the
    /// edge, and stands under its ends. Without the march the same edge
    /// is the value's answer.
    #[test]
    fn an_edge_on_a_marched_section_continues_on_the_moved_one() {
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let torus = |r: f64| Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z, x),
            ring: geom::RingTorus::fixture(2.0 * CM, r * CM, Tol::witness()),
        };
        let cone = |at: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::new(0.0, 0.0, at * CM), z, x),
                geom::ConeSlope::fixture_half_angle(0.2),
            ))
        };
        let sphere = |r: f64| Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), z, x),
            radius: geom::Radius::fixture(r * CM, Tol::witness()),
        };
        let rod = |r: f64| wall(r, x, (0.2, 0.1));
        for (label, old, new, count) in [
            (
                "two rods",
                [wall(1.0, z, (0.0, 0.0)), rod(0.6)],
                [wall(0.9, z, (0.0, 0.0)), rod(0.5)],
                2,
            ),
            (
                "a rod through a torus",
                [torus(0.8), rod(0.4)],
                [torus(0.7), rod(0.3)],
                4,
            ),
            (
                "a rod through a cone",
                [cone(-5.0), rod(0.4)],
                [cone(-4.5), rod(0.3)],
                2,
            ),
            (
                "a rod through a ball",
                [sphere(1.0), rod(0.4)],
                [sphere(0.9), rod(0.3)],
                2,
            ),
        ] {
            let components = marched(&old[0], &old[1]);
            assert_eq!(components.len(), count, "{label}: its loops");
            for (i, c) in components.iter().enumerate() {
                let (lo, hi) = c.span();
                let over = (lo + 0.1 * (hi - lo), lo + 0.4 * (hi - lo));
                let (way, edge, over) = if i % 2 == 0 {
                    ("on", c.carrier().clone(), over)
                } else {
                    let back = c.carrier().reversed();
                    ("back", back, (-over.1, -over.0))
                };
                let label = format!("{label}, loop {i} run {way}");
                let got = continued((&new[0], &new[1]), (&edge, over), true)
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                let (t0, t1) = got.over.expect("a marched section says where it lies");
                assert!(t0 < t1, "{label}: forward, {t0} to {t1}");
                for k in 0..=8 {
                    let s = f64::from(k) / 8.0;
                    let (p, d) = got.carrier.ders1(t0 + s * (t1 - t0));
                    let (q, along) = edge.ders1(over.0 + s * (over.1 - over.0));
                    for on in &new {
                        let off = geom_brep::implicit_residual(on, p).abs();
                        assert!(off < 2.0 * band().zero(), "{label}: {off} off at {s}");
                    }
                    assert!(p.distance(q) < 0.6 * CM, "{label}: {} away", p.distance(q));
                    assert!(d.dot(along) > 0.0, "{label}: runs against the edge at {s}");
                }
                assert!(
                    matches!(
                        continued((&new[0], &new[1]), (&edge, over), false),
                        Err(crate::offset_derive::SectionVerdict::Value(
                            crate::offset_derive::ValueAnswer::GeneralRung
                        ))
                    ),
                    "{label}: without the march it is the value's answer"
                );
            }
        }
    }

    /// Two surfaces' keys, of no body.
    fn pair_keys() -> [crate::SurfaceKey; 2] {
        [1, 2].map(|n| slotmap::KeyData::from_ffi((1_u64 << 32) | n).into())
    }

    /// Each loop of the section of `old` cut into two edges.
    fn halves(old: &[Surface<f64>; 2]) -> Vec<(Curve3<f64>, (f64, f64))> {
        let halved = |c: &geom_brep::CarriedComponent<f64>| {
            let ((lo, hi), curve) = (c.span(), c.carrier().curve().clone());
            let mid = 0.5 * (lo + hi);
            [(curve.clone(), (lo, mid)), (curve, (mid, hi))]
        };
        marched(&old[0], &old[1]).iter().flat_map(halved).collect()
    }

    /// The two sections end at the same two points.
    fn ends_agree(label: &str, got: [&crate::offset_derive::Sectioned<f64>; 2]) {
        let [a, b] = got.map(|s| {
            let (t0, t1) = s.over.expect("a marched section says where it lies");
            [s.carrier.eval(t0), s.carrier.eval(t1)]
        });
        for (p, q) in a.into_iter().zip(b) {
            let off = p.distance(q);
            assert!(off < 2.0 * band().zero(), "{label}: {off} apart");
        }
    }

    /// **Every edge of a pair picks from one march**, and stands where a
    /// march of its own puts it. Each loop of the old section is two
    /// edges, and the second asks for the pair's surfaces the other way
    /// round. Two rods' section is read over a region, and a rod's with a
    /// torus over none. A pair with one edge gets no slot.
    #[test]
    fn the_edges_of_a_pair_pick_from_one_march() {
        use crate::offset_derive::PairSections;
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let torus = |r: f64| Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z, x),
            ring: geom::RingTorus::fixture(2.0 * CM, r * CM, Tol::witness()),
        };
        let rod = |r: f64| wall(r, x, (0.2, 0.1));
        let keys = pair_keys();
        for (label, old, new) in [
            (
                "two rods",
                [wall(1.0, z, (0.0, 0.0)), rod(0.6)],
                [wall(0.9, z, (0.0, 0.0)), rod(0.5)],
            ),
            (
                "a rod through a torus",
                [torus(0.8), rod(0.4)],
                [torus(0.7), rod(0.3)],
            ),
        ] {
            let edges = halves(&old);
            let alone = PairSections::<f64>::new([keys]);
            assert!(alone.of(keys[0], keys[1]).is_none(), "{label}: one edge");
            let pairs = PairSections::new(edges.iter().map(|_| keys));
            let slot = pairs.of(keys[1], keys[0]).expect("several edges");
            for (i, (curve, over)) in edges.iter().enumerate() {
                let label = format!("{label}, edge {i}");
                let walls = if i % 2 == 0 {
                    (&new[0], &new[1])
                } else {
                    (&new[1], &new[0])
                };
                let march = <f64 as crate::AtRestPolicy>::ssi_lane();
                let from = |pair| {
                    continued_from(walls, (curve, *over), (march, pair))
                        .unwrap_or_else(|e| panic!("{label}: {e:?}"))
                };
                let shared = from(Some(slot));
                ends_agree(&label, [&shared, &from(None)]);
                let same = |c: &Curve3<f64>| format!("{c:?}") == format!("{:?}", shared.carrier);
                let listed = slot.components().expect("the pair is marched");
                assert!(
                    listed
                        .iter()
                        .any(|c| same(c.carrier().curve()) || same(&c.carrier().reversed())),
                    "{label}: it is on no component of the pair's march"
                );
            }
        }
    }

    /// **An edge no one loop continues refuses, and is never put on one
    /// of them.** Two rods, the thin one grown past the other: the loops
    /// that went round it, one at each side of the other wall, become
    /// loops round the other, above and below. An old loop whose quarter
    /// points stand off the plane between the two new loops has one
    /// nearest each; one whose first stands on it is as near both.
    #[test]
    fn an_edge_no_one_loop_continues_refuses() {
        use crate::offset_derive::SectionVerdict;
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let big = wall(1.0, z, (0.0, 0.0));
        let [first, ..] = &marched(&big, &wall(0.95, x, (0.0, 0.0)))[..] else {
            panic!("the thin rod's loops")
        };
        let turn = first.span().1 - first.span().0;
        let up = |t: f64| first.carrier().eval(t).z;
        // The parameter where the loop stands highest, by a scan, and where
        // it crosses the middle after it, by halving.
        let top = (0..720)
            .map(|k| first.span().0 + turn * f64::from(k) / 720.0)
            .max_by(|s, t| up(*s).total_cmp(&up(*t)))
            .expect("a scan");
        let (mut above, mut below) = (top, top + turn / 2.0);
        for _ in 0..60 {
            let mid = 0.5 * (above + below);
            *(if up(mid) > 0.0 {
                &mut above
            } else {
                &mut below
            }) = mid;
        }
        let grown = wall(1.05, x, (0.0, 0.0));
        let of =
            |from: f64| continued((&big, &grown), (first.carrier(), (from, from + turn)), true);
        let parted = of(top + turn / 8.0);
        assert!(
            matches!(parted, Err(SectionVerdict::BranchesPart)),
            "{parted:?}"
        );
        let tied = of(above - turn / 4.0);
        assert!(
            matches!(tied, Err(SectionVerdict::BranchesTied)),
            "{tied:?}"
        );
    }

    /// **A loop that slides past itself is followed the way it ran.** A rod
    /// of radius 0.5 mm leaning 30° off the axis of one of 10, whose wall
    /// is inset by 2 mm: the loop, 2 mm long, slides 3.5 mm along the thin
    /// rod. The part of the old loop toward the new one lies nearest the
    /// new loop's side that faces it, which runs the other way, and no part
    /// of the new loop runs with it there. The new loop on the old one's
    /// side of the wall is taken, and it goes round the thin rod as the old
    /// one did. Red where a loop has to run with the edge at its nearest
    /// place: the edge refuses for want of a loop.
    #[test]
    fn a_loop_that_slides_past_itself_is_followed_the_way_it_ran() {
        let z = Vec3::unit_z();
        let lean = Vec3::new(0.5, 0.0, 0.75_f64.sqrt());
        let thin = wall(0.05, lean, (0.0, 0.0));
        let (old, moved) = (wall(1.0, z, (0.0, 0.0)), wall(0.8, z, (0.0, 0.0)));
        // Where a loop's middle stands along the thin rod, and twice the
        // area it goes round about that rod.
        let round = |c: &Curve3<f64>| {
            let turn = c.period().expect("a loop repeats").length();
            let at = |k: i32| c.eval(turn * f64::from(k) / 64.0);
            let sum = (0..64).fold(Vec3::zero(), |sum, k| sum + (at(k) - Point3::origin()));
            let area = (0..64).fold(Vec3::zero(), |sum, k| {
                sum + (at(k) - at(0)).cross(at(k + 1) - at(0))
            });
            (sum.dot(lean) / 64.0, area.dot(lean))
        };
        for (i, c) in marched(&old, &thin).iter().enumerate() {
            let turn = c.span().1 - c.span().0;
            // The loop's nearest place to where the axes cross.
            let out = |t: &f64| c.carrier().eval(*t).distance(Point3::origin());
            let near = (0..720)
                .map(|k| c.span().0 + turn * f64::from(k) / 720.0)
                .min_by(|s, t| out(s).total_cmp(&out(t)))
                .expect("a scan");
            let edge = (
                c.carrier().curve(),
                (near - 0.05 * turn, near + 0.05 * turn),
            );
            let got = continued((&moved, &thin), edge, true)
                .unwrap_or_else(|e| panic!("loop {i}: {e:?}"));
            let (was, is) = (round(c.carrier().curve()), round(&got.carrier));
            assert!(was.0 * is.0 > 0.0, "loop {i}: from {} to {}", was.0, is.0);
            assert!(was.1 * is.1 > 0.0, "loop {i}: round {} and {}", was.1, is.1);
        }
    }

    /// **A loop much longer than the edge on it is read near the edge, and is
    /// known as cut.** A rod of 300 ε crosses one of 1 cm at 3°, and an edge
    /// runs along the loop's side. The whole loop is not read for it: that
    /// would be hundreds of times the march. On the part, an edge with a corner
    /// off it refuses as [`super::MovedEdgeCause::CutOpen`], and one whose
    /// corners are on it is left to their order. Of a loop no longer than some
    /// edges the whole is read, and is not cut.
    #[test]
    fn a_loop_read_near_its_edge_is_known_as_cut() {
        use super::{Follows, MovedEdgeCause, ReplaceFaceError};
        let march = <f64 as crate::AtRestPolicy>::ssi_lane();
        let big = wall(1.0, Vec3::unit_z(), (0.0, 0.0));
        let leant = |degrees: f64| {
            let slant = degrees.to_radians();
            Vec3::new(slant.sin(), 0.0, slant.cos())
        };
        let whole = wall(0.3, leant(20.0), (0.0, 0.0));
        let c = &marched(&big, &whole)[0];
        let (t0, turn) = (c.span().0, c.carrier().period().expect("a loop").length());
        let edge = (c.carrier().curve(), (t0, t0 + 0.1 * turn));
        let read_near = core::cell::Cell::new(false);
        let first = super::LongLoops::NearFirst(&read_near);
        let (got, asked) = read_for((&big, &whole), edge, (march, None), first);
        assert_eq!((got.follows(), asked), (Follows::Past, vec![true]));
        assert!(!read_near.get(), "the whole is no much longer");

        let thin = 300.0 * band().zero();
        let axis = leant(3.0);
        let sharp = wall(thin / CM, axis, (0.0, 0.0));
        // The loop's side, where its tangent is the big rod's ruling, and a
        // tenth of its length there.
        let out = (CM * CM - thin * thin).sqrt() / axis.x;
        let side = Point3::origin() + axis * out + Vec3::unit_y() * thin;
        let half = 0.1 * thin / axis.x;
        let old = Curve3::line(side - Vec3::unit_z() * half, geom_core::UnitVec3::exact_z());
        let (near, asked) = read_for(
            (&big, &sharp),
            (&old, (0.0, 2.0 * half)),
            (march, None),
            first,
        );
        assert_eq!(near.follows(), Follows::PartOfLoop, "{:?}", near.section);
        assert_eq!(asked, vec![false], "the whole loop is not marched");
        assert!(read_near.get(), "and the move is told");
        let part = near.section.expect("the part is followed");
        let ends = part.over.expect("a marched section says where it lies");
        let seek = |got: Result<(), ReplaceFaceError<f64>>| {
            let mut plan = an_arc(
                super::EdgeKey::default(),
                &part.carrier,
                [super::SurfaceKey::default(); 2],
                [super::VertexKey::default(); 2],
                ends,
            );
            super::on_the_part_read(&mut plan, |_| got)
        };
        assert!(seek(Ok(())).is_ok());
        let off = ReplaceFaceError::VertexDisagreement {
            vertex: super::VertexKey::default(),
            gap: CM,
        };
        let got = seek(Err(off));
        let cut = matches!(
            got,
            Err(ReplaceFaceError::MovedEdgeOffRegion {
                cause: MovedEdgeCause::CutOpen,
                ..
            })
        );
        assert!(cut, "a corner is off the part: {got:?}");
    }

    /// The loop through `points`, evenly spread, run in their order.
    fn a_loop_through(points: &[Point3<f64>]) -> (Curve3<f64>, f64) {
        let net = geom::PeriodicNurbs3::interpolate(points).expect("a loop");
        let carrier = Curve3::Periodic(std::sync::Arc::new(net));
        let turn = carrier.period().expect("a loop repeats").length();
        (carrier, turn)
    }

    /// The marched plan of `edge` along `carrier`, between `corners` at
    /// `ends`.
    fn an_arc(
        edge: super::EdgeKey,
        carrier: &Curve3<f64>,
        sides: [super::SurfaceKey; 2],
        corners: [super::VertexKey; 2],
        ends: (f64, f64),
    ) -> super::EdgePlan<f64> {
        super::EdgePlan {
            edge,
            spec: super::EdgeCurveSpec {
                description: super::EdgeDescriptionSpec::Intersection {
                    pair: super::SurfacePair::new(sides[0], sides[1]),
                    selector: geom_brep::CurveSelector::Witness(carrier.eval(ends.0)),
                },
                carrier: geom_brep::StatedCurve::new(carrier.clone()),
                param_start: ends.0,
                param_end: ends.1,
            },
            start: corners[0],
            end: corners[1],
            ends: None,
            hold: None,
            sides,
            refused: None,
            plane_cone: None,
            read_over: None,
            follows: super::Follows::Past,
            by: Vec3::zero(),
        }
    }

    /// **A loop's arc is named on the turn that holds its own middle and
    /// none of the loop's other arcs**, and otherwise left as it was read,
    /// each place below a share of the turn. The first two are an arc read
    /// a turn short and one read a turn long. In the last two the corners
    /// have passed each other: once with the arc's own middle outside them,
    /// and once with it inside, beside another arc's.
    #[test]
    fn a_loops_arc_is_named_where_it_is_its_own() {
        let points: Vec<_> = (0..12)
            .map(|k| core::f64::consts::TAU * f64::from(k) / 12.0)
            .map(|a| Point3::new(a.cos(), a.sin(), 0.0))
            .collect();
        let (carrier, turn) = a_loop_through(&points);
        let at = |share: f64| carrier.eval(share * turn);
        // The unit circle is where these two meet.
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        let (round, flat) = (
            Surface::Cylinder { frame, radius },
            Surface::Plane { frame },
        );
        for (label, ends, middle, others, want) in [
            ("a turn short", (1.2, 0.7), 0.45, vec![0.95], 1.7),
            ("a turn long", (0.2, 1.7), 0.45, vec![0.95], 0.7),
            ("its middle outside", (0.5, 0.45), 0.475, vec![0.475], 0.45),
            ("another's inside", (0.5, 0.45), 0.6, vec![0.1], 0.45),
        ] {
            let mut keys = slotmap::SlotMap::<super::VertexKey, ()>::with_key();
            let mut sides = slotmap::SlotMap::<super::SurfaceKey, ()>::with_key();
            let mut plan = an_arc(
                super::EdgeKey::default(),
                &carrier,
                [sides.insert(()), sides.insert(())],
                [keys.insert(()), keys.insert(())],
                (ends.0 * turn, ends.1 * turn),
            );
            let on_loop = super::OnLoop::Middles(super::Middles {
                own: at(middle),
                others: others.into_iter().map(at).collect(),
                walls: [&round, &flat],
            });
            super::on_its_turn(&mut plan, &on_loop, band()).expect("nothing in the band");
            let got = plan.spec.param_end / turn;
            assert!((got - want).abs() < 1e-12, "{label}: ends at {got}");
        }
    }

    /// **A corner just past the place where its loop's parameter starts is
    /// found**, from an old end's foot on either side of it and from the
    /// loop's other side: on a loop ten times as long as it is wide, the
    /// first corner of an arc stands 0.00645 of a turn past the start. Each
    /// end is at its corner, a whole number of turns off at most. Red where
    /// the loop is opened at its own start, and not half a turn from the
    /// foot ([`super::net_about`]).
    #[test]
    fn a_corner_just_past_its_loops_start_is_found() {
        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let (edge, _) = body.edges().next().expect("a cube has edges");
        let (start, end) = crate::query::edge_ends(&body, edge);
        let points: Vec<_> = (0..24)
            .map(|k| core::f64::consts::TAU * (0.1 + f64::from(k) / 24.0))
            .map(|a| Point3::new(a.cos(), 0.1 * a.sin(), 0.0))
            .collect();
        let (carrier, turn) = a_loop_through(&points);
        let places = [0.00645, 0.3];
        let [p, q] = places.map(|place| carrier.eval(place * turn));
        let corners = std::collections::BTreeMap::from([(start, p), (end, q)]);
        for foot in [0.6866, 0.9, 0.02] {
            let sides = [super::SurfaceKey::default(); 2];
            let feet = (foot * turn, foot * turn);
            let mut plan = an_arc(edge, &carrier, sides, [start, end], feet);
            let lane = <f64 as crate::props::AtRestPolicy>::spline_foot();
            super::read_ends(&mut plan, &corners, None, band(), Tol::witness(), lane)
                .unwrap_or_else(|e| panic!("from {foot}: {e:?}"));
            for (place, t) in places
                .into_iter()
                .zip([plan.spec.param_start, plan.spec.param_end])
            {
                let turns = t / turn - place;
                let off = turns - turns.round();
                assert!(off.abs() < 1e-9, "from {foot}: {place} is read {off} off");
            }
        }
    }

    /// **An edge of a loop runs forward by less than a turn**, and an edge
    /// that is its whole loop by a turn. Red where the turn is not asked.
    #[test]
    fn two_corners_more_than_a_turn_apart_are_out_of_order() {
        let points: Vec<_> = (0..12)
            .map(|k| core::f64::consts::TAU * f64::from(k) / 12.0)
            .map(|a| Point3::new(a.cos(), a.sin(), 0.0))
            .collect();
        let (carrier, turn) = a_loop_through(&points);
        for (ends, closed, want) in [
            ((0.2, 0.7), false, true),
            ((0.7, 0.2), false, false),
            ((0.2, 1.7), false, false),
            ((0.2, 1.2), true, true),
        ] {
            let span = (ends.0 * turn, ends.1 * turn);
            let got = super::runs_forward(&carrier, span, closed, band());
            assert_eq!(got.expect("nothing in the band"), want, "{ends:?}");
        }
    }

    /// **What tells a loop's arcs apart is the others' middles, and the
    /// corners the arc does not end at where they landed.** The four edges
    /// of a cube's face stand for a loop's arcs, and the loop runs through
    /// their middles and corners. An arc read a turn short is left where it
    /// is, though it holds its own middle, once where it holds the middle
    /// of the one other arc, and once where it holds the landed third
    /// corner of three arcs and no other's middle. Red where either is not
    /// gathered. Where neither stands in it, it is named.
    #[test]
    fn a_loops_other_arcs_and_corners_are_gathered() {
        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let (_, face) = body.faces().next().expect("a cube has faces");
        let halves = body.loop_halves(face.outer).expect("a ring");
        let edges: Vec<_> = halves
            .iter()
            .map(|&h| super::proven(&body.half_edges, h, super::EntityId::HalfEdge))
            .collect();
        let corner = |k: usize| edges[k % 4].start;
        let stands = |k: usize| body.resolve_vertex_point(corner(k), crate::live::Proven);
        let middle = |k: usize| stands(k).lerp(stands(k + 1), 0.5);
        let points: Vec<_> = (0..4).flat_map(|k| [stands(k), middle(k)]).collect();
        let (carrier, turn) = a_loop_through(&points);
        let foot = |p| {
            crate::offset_derive::passes_nearest(&carrier, (0.0, turn), p, band())
                .0
                .rem_euclid(turn)
        };
        let mut sides = slotmap::SlotMap::<super::SurfaceKey, ()>::with_key();
        let sides = [sides.insert(()), sides.insert(())];
        let arc = |k: usize, corners: [usize; 2], ends| {
            an_arc(edges[k].edge, &carrier, sides, corners.map(corner), ends)
        };
        // Edge 0 from a little before its start to a little past its end.
        let (from, to) = (foot(middle(3)) + 0.04 * turn, foot(stands(1)) + 0.04 * turn);
        assert!(from > to && to > foot(middle(0)) && to < foot(middle(1)));
        let landed = |share: f64| [(corner(2), carrier.eval(share * turn))].into();
        let two = vec![arc(0, [0, 1], (from, to)), arc(1, [1, 0], (0.0, 1.0))];
        let past = foot(middle(1)) + 0.04 * turn;
        let passed = vec![arc(0, [0, 1], (from, past)), arc(1, [1, 0], (0.0, 1.0))];
        let three = || {
            vec![
                arc(0, [0, 1], (from, to)),
                arc(1, [1, 2], (0.0, 1.0)),
                arc(2, [2, 0], (0.0, 1.0)),
            ]
        };
        // Two walls that meet round the face: a ball about its middle, and
        // the face's own plane.
        let middle_of_face = stands(0).lerp(stands(2), 0.5);
        let normal = (stands(1) - stands(0))
            .cross(stands(2) - stands(1))
            .normalize();
        let frame = geom::Frame::new(middle_of_face, normal, (stands(1) - stands(0)).normalize());
        let radius = geom::Radius::fixture(middle_of_face.distance(stands(0)), Tol::witness());
        let (ball, flat) = (Surface::Sphere { frame, radius }, Surface::Plane { frame });
        let wall = |key| Some(if key == sides[0] { &ball } else { &flat });
        for (label, mut plans, landed, named) in [
            ("two arcs in order", two, landed(0.5), true),
            ("the other's middle inside", passed, landed(0.5), false),
            ("three arcs in order", three(), landed(0.5), true),
            (
                "the third corner inside",
                three(),
                landed(to / turn - 0.02),
                false,
            ),
        ] {
            let on_loop =
                super::on_loop(&body, &plans[0], &plans, &landed, wall).expect("an arc of a loop");
            let plan = &mut plans[0];
            let was = plan.spec.param_end;
            super::on_its_turn(plan, &on_loop, band()).expect("nothing in the band");
            let want = if named { was + turn } else { was };
            let got = plan.spec.param_end;
            assert!((got - want).abs() < 1e-12, "{label}: {got}, want {want}");
        }
    }

    /// **A pair moved clear of itself has no loop to continue on.**
    #[test]
    fn an_edge_of_walls_moved_apart_refuses() {
        use crate::offset_derive::SectionVerdict;
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let big = wall(1.0, z, (0.0, 0.0));
        let [first, ..] = &marched(&big, &wall(0.95, x, (0.0, 0.0)))[..] else {
            panic!("the thin rod's loops")
        };
        let clear = wall(0.95, x, (2.5, 0.0));
        let gone = continued((&big, &clear), (first.carrier(), first.span()), true);
        assert!(matches!(gone, Err(SectionVerdict::NoBranch)), "{gone:?}");
    }

    /// **The offset lane reads the section value for a sphere pair and a
    /// cylinder × sphere pair.** Two unit spheres about `(0, 0, ±½)` meet
    /// in the radical circle on `z = 0`, radius `√¾`, which the lane
    /// derives nearest an old edge beside it; a cylinder off the sphere's
    /// axis cuts a section the value marches, which the closed-form
    /// derivation answers as `GeneralRung` for the marched one to serve. Red where either pair is refused by a
    /// kind list of the lane's own.
    #[test]
    fn the_offset_lane_reads_sphere_pairs_off_the_section_value() {
        let sphere = |z: f64| Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let derive = |a: &Surface<f64>, b: &Surface<f64>, edge: &Curve3<f64>| {
            crate::offset_derive::section_closed(
                a,
                b,
                crate::offset_derive::Continued::seed(edge, (0.0, 0.1)),
                &span(edge, (0.0, 0.1)),
                super::corner_arm(edge, 0.0, 0.1),
                band(),
            )
        };
        let beside = Curve3::line(
            Point3::new(0.85, -0.05, 0.0),
            geom_core::UnitVec3::exact_y(),
        );
        let (low, high) = (sphere(0.5), sphere(-0.5));
        for (label, a, b) in [("low, high", &low, &high), ("high, low", &high, &low)] {
            let got = derive(a, b, &beside);
            assert!(
                matches!(
                    &got,
                    Ok(Ok(Curve3::Circle(c)))
                        if (c.radius() - 0.75_f64.sqrt()).abs() < 1e-12
                            && c.frame().origin().z.abs() < 1e-12
                ),
                "({label}): the radical circle, got {got:?}"
            );
        }
        let rod = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.3, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let unit = sphere(0.0);
        let on_both = Curve3::line(Point3::new(0.8, -0.05, 0.6), geom_core::UnitVec3::exact_y());
        for (label, a, b) in [("cyl, sphere", &rod, &unit), ("sphere, cyl", &unit, &rod)] {
            let got = derive(a, b, &on_both);
            assert!(
                matches!(
                    got,
                    Ok(Err(crate::offset_derive::SectionVerdict::Value(
                        crate::offset_derive::ValueAnswer::GeneralRung,
                    )))
                ),
                "({label}): the off-axis section is the march's, got {got:?}"
            );
        }
    }

    /// The plane parallel to a unit cylinder's axis `z` that cuts it at
    /// ruling angle `phi`, moved off the axis by `d`, and the old ruling
    /// at `phi` over `z ∈ [0, 1]`: the moved edge rows below.
    fn ruling_pose(phi: f64, d: f64) -> (Surface<f64>, Surface<f64>, Curve3<f64>) {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let moved = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(phi.cos() + d, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
        };
        let old = Curve3::line(
            Point3::new(phi.cos(), phi.sin(), 0.0),
            geom_core::UnitVec3::exact_z(),
        );
        (moved, cylinder, old)
    }

    /// No march at all, at `f64`: a closed form's derivation asks none.
    fn no_marches() -> super::SectionMarches<'static, f64, geom_core::NoLane, geom_core::NoLane> {
        super::SectionMarches {
            walls: None,
            general: None,
            pairs: None,
        }
    }

    /// `derive_edge` of the old ruling between `a` and `b`.
    fn derived_ruling(
        a: &Surface<f64>,
        b: &Surface<f64>,
        old: &Curve3<f64>,
    ) -> Result<super::EdgePlan<f64>, super::ReplaceFaceError<f64>> {
        let description = geom_brep::EdgeDescription::Intersection {
            pair: geom_brep::SurfacePair::new(
                crate::geometry::SurfaceKey::default(),
                crate::geometry::SurfaceKey::default(),
            ),
            selector: geom_brep::CurveSelector::Witness(old.eval(0.5)),
        };
        let extent = super::corner_arm(old, 0.0, 1.0);
        super::derive_edge(
            (
                (crate::entity::EdgeKey::default(), false),
                crate::entity::VertexKey::default(),
                crate::entity::VertexKey::default(),
                [crate::geometry::SurfaceKey::default(); 2],
            ),
            (
                crate::offset_derive::Continued {
                    carrier: old,
                    span: (0.0, 1.0),
                    on: Some([a, b]),
                },
                &description,
            ),
            (
                Ok(span(old, (0.0, 1.0))),
                super::ReadOver::about_the_edge(super::LongLoops::WholeFirst),
            ),
            (
                crate::geometry::SurfaceKey::default(),
                crate::geometry::SurfaceKey::default(),
                a,
                b,
            ),
            (extent, geom_brep::ReachBounds::exact(extent)),
            band(),
            (no_marches(), (None, None)),
        )
    }

    /// The derived ruling, checked to be the moved one through
    /// `(cos φ′, sin φ′)`, `cos φ′ = cos φ + d`, and held inside the ball
    /// its section was read over.
    fn the_moved_ruling(plan: &mut super::EdgePlan<f64>, phi: f64, d: f64, label: &str) {
        assert!(plan.refused.is_none(), "({label}): {:?}", plan.refused);
        let phi_moved = (phi.cos() + d).acos();
        let on = Point3::new(phi_moved.cos(), phi_moved.sin(), 0.5);
        let Curve3::Line(line) = &*plan.spec.carrier else {
            panic!("({label}): a ruling: {:?}", plan.spec.carrier)
        };
        let w = on - line.origin;
        let off = (w - line.dir.get() * w.dot(line.dir.get())).norm();
        assert!(off < 1e-12, "({label}): the moved ruling, {off:e} off it");
        let reach = super::its_own_reach(plan).expect("a line's cover");
        super::inside_its_reading(plan, &reach, band())
            .unwrap_or_else(|e| panic!("({label}): inside its reading, got {e:?}"));
    }

    /// **A ruling moved toward tangency, past where its slide is
    /// first-order, serves the true ruling.** At ruling angle 0.5 a move
    /// of `½(½ sin² φ + 1 − cos φ)`, and at ruling angle 0.1 one of
    /// `½ sin² φ` less three zeros, where the slide `φ − φ′` is about
    /// twice the first-order `d / sin φ`: both derive the moved ruling,
    /// inside the ball they were read over, in both orders. The region's
    /// inflation is a hit-rate heuristic; a lane that refused these
    /// on a first-order bound, or picked the other ruling: red.
    #[test]
    fn a_ruling_moved_toward_tangency_serves_the_true_ruling() {
        let wide: f64 = 0.5;
        let phi: f64 = 0.1;
        let (sine, zero) = (phi.sin(), band().zero());
        let slide = 0.5 * sine;
        for (phi, d) in [
            (
                wide,
                0.5 * (0.5 * wide.sin() * wide.sin() + 1.0 - wide.cos()),
            ),
            (phi, sine * (slide - 3.0 * zero / (0.5 + 2.0 * slide))),
        ] {
            let (moved, cylinder, old) = ruling_pose(phi, d);
            for (label, a, b) in [
                ("plane, cyl", &moved, &cylinder),
                ("cyl, plane", &cylinder, &moved),
            ] {
                let mut plan = derived_ruling(a, b, &old)
                    .unwrap_or_else(|e| panic!("({label}, φ {phi}): derives, got {e:?}"));
                the_moved_ruling(&mut plan, phi, d, label);
            }
        }
    }

    /// **A ruling on the tangent plane refuses at its dihedral.** The
    /// plane tangent to the cylinder along the old ruling (`φ = 0`,
    /// unmoved): the two normals agree there, so the region's slide
    /// `d / sin θ` has no reading, refused typed
    /// ([`super::MovedEdgeCause::TangentDihedral`]) in both orders. A
    /// dihedral that is not read: red.
    #[test]
    fn a_ruling_on_the_tangent_plane_refuses_at_its_dihedral() {
        let (moved, cylinder, old) = ruling_pose(0.0, 0.0);
        for (label, a, b) in [
            ("plane, cyl", &moved, &cylinder),
            ("cyl, plane", &cylinder, &moved),
        ] {
            let got = derived_ruling(a, b, &old);
            assert!(
                matches!(
                    got,
                    Err(super::ReplaceFaceError::MovedEdgeOffRegion {
                        cause: super::MovedEdgeCause::TangentDihedral,
                        ..
                    })
                ),
                "({label}): tangent, refused at the dihedral, got {:?}",
                got.map(|p| p.spec.carrier)
            );
        }
    }

    /// **The inflated ball holds a ruling slid past first order.** At
    /// ruling angle `0.1` a move of `0.45·sin² φ` slides the ruling
    /// `φ − φ′`, more than the first-order `d / sin φ`. The derived ruling
    /// is the moved one (through `(cos φ′, sin φ′)`), and it lies inside
    /// the ball its section was read over. A region inflated by the
    /// first-order slide alone, or a pick of the other ruling: red.
    #[test]
    fn a_ruling_slid_past_first_order_stays_inside_its_reading() {
        let phi: f64 = 0.1;
        let d = 0.45 * phi.sin() * phi.sin();
        let (moved, cylinder, old) = ruling_pose(phi, d);
        let phi_moved = (phi.cos() + d).acos();
        let on = Point3::new(phi_moved.cos(), phi_moved.sin(), 0.5);
        for (label, a, b) in [
            ("plane, cyl", &moved, &cylinder),
            ("cyl, plane", &cylinder, &moved),
        ] {
            let mut plan = derived_ruling(a, b, &old)
                .unwrap_or_else(|e| panic!("({label}): the ruling derives, got {e:?}"));
            let ball = plan.read_over.expect("a section read over a ball");
            let true_slide = (on - Point3::new(phi.cos(), phi.sin(), 0.5)).norm();
            assert!(
                true_slide > d / phi.sin() && true_slide < ball.radius() - 0.5,
                "({label}): the true slide {true_slide} exceeds the first-order {} and the ball \
                 ({}) holds it",
                d / phi.sin(),
                ball.radius()
            );
            the_moved_ruling(&mut plan, phi, d, label);
        }
    }

    /// **Of two parallel cylinders' rulings, the moved edge is the one on
    /// the old edge's side.** Two radius-1 cylinders on axes `z` 1.5 apart
    /// meet in two rulings at `y = ±√(1 − 0.75²)`; the first grows by
    /// 0.05, and the old edge is the `+y` ruling. Both moved rulings lie
    /// in the ball the section is read over, and the lane takes the `+y`
    /// one, which the move slid less than the other stands from it. A pick
    /// that is not the nearest, or a ball that drops the true ruling and
    /// keeps the other: red.
    #[test]
    fn of_two_parallel_cylinders_rulings_the_moved_edge_is_on_its_side() {
        let cylinder = |x: f64, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let (grown, held) = (cylinder(0.0, 1.05), cylinder(1.5, 1.0));
        let old = Curve3::line(
            Point3::new(0.75, (1.0f64 - 0.75 * 0.75).sqrt(), 0.0),
            geom_core::UnitVec3::exact_z(),
        );
        // The grown cylinder meets the held one where `x = (1.5² + 1.05² − 1) / 3`.
        let x = (1.5f64 * 1.5 + 1.05 * 1.05 - 1.0) / 3.0;
        let on = Point3::new(x, (1.05f64 * 1.05 - x * x).sqrt(), 0.5);
        for (label, a, b) in [
            ("grown, held", &grown, &held),
            ("held, grown", &held, &grown),
        ] {
            let plan = derived_ruling(a, b, &old)
                .unwrap_or_else(|e| panic!("({label}): the ruling derives, got {e:?}"));
            assert!(plan.refused.is_none(), "({label}): {:?}", plan.refused);
            let Curve3::Line(line) = &*plan.spec.carrier else {
                panic!("({label}): a ruling: {:?}", plan.spec.carrier)
            };
            let w = on - line.origin;
            let off = (w - line.dir.get() * w.dot(line.dir.get())).norm();
            assert!(off < 1e-12, "({label}): the +y ruling, {off:e} off it");
        }
    }

    /// **Two parallel cylinders moved apart past touching have no
    /// ruling.** The pair of the row above, the first shrunk to radius
    /// 0.4, so its wall stands 0.1 short of the held one's: the section
    /// is empty, refused as the section's own `NoBranch`, in both orders.
    /// A lane that served a ruling off either cylinder, or refused
    /// untyped: red.
    #[test]
    fn two_parallel_cylinders_moved_apart_have_no_ruling() {
        let cylinder = |x: f64, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let (shrunk, held) = (cylinder(0.0, 0.4), cylinder(1.5, 1.0));
        let old = Curve3::line(
            Point3::new(0.75, (1.0f64 - 0.75 * 0.75).sqrt(), 0.0),
            geom_core::UnitVec3::exact_z(),
        );
        for (label, a, b) in [
            ("shrunk, held", &shrunk, &held),
            ("held, shrunk", &held, &shrunk),
        ] {
            let plan = derived_ruling(a, b, &old)
                .unwrap_or_else(|e| panic!("({label}): the plan derives, got {e:?}"));
            assert!(
                matches!(
                    plan.refused,
                    Some(super::ReplaceFaceError::EdgeSection {
                        verdict: crate::offset_derive::SectionVerdict::NoBranch,
                        ..
                    })
                ),
                "({label}): no branch, got {:?} / {:?}",
                plan.refused,
                plan.spec.carrier
            );
        }
    }

    /// **An edge ended at its corners is held inside its reading**
    /// ([`super::read_over_its_span`]): the ruling row's derived plan, its
    /// corner moved onto the moved ruling, ends there and stands inside
    /// the ball it was read over; the same plan read over a ball of
    /// radius `0.01` about the old edge's middle, which the moved corner
    /// stands `≈ 0.1` from, refuses off its reading. Red where the
    /// containment is not asked.
    #[test]
    fn a_derived_edge_ended_off_its_reading_refuses_typed() {
        let phi: f64 = 0.1;
        let d = 0.45 * phi.sin() * phi.sin();
        let (moved, cylinder, old) = ruling_pose(phi, d);
        let phi_moved = (phi.cos() + d).acos();
        let corner = Point3::new(phi_moved.cos(), phi_moved.sin(), 0.5);
        let corners =
            std::collections::BTreeMap::from([(crate::entity::VertexKey::default(), corner)]);
        let end = |plan: &mut super::EdgePlan<f64>| {
            super::read_ends(
                plan,
                &corners,
                None,
                band(),
                geom_core::Tol::witness(),
                None::<geom_core::NoLane>,
            )?;
            super::read_over_its_span(plan, band())
        };
        let mut plan = derived_ruling(&moved, &cylinder, &old).expect("the ruling derives");
        end(&mut plan).unwrap_or_else(|e| panic!("inside its reading, got {e:?}"));
        let mut plan = derived_ruling(&moved, &cylinder, &old).expect("the ruling derives");
        plan.read_over = Some(geom_brep::ExtentBall::fixture(old.eval(0.5), 0.01));
        let got = end(&mut plan);
        assert!(
            matches!(
                got,
                Err(super::ReplaceFaceError::MovedEdgeOffRegion {
                    cause: super::MovedEdgeCause::OffItsReading,
                    ..
                })
            ),
            "ended off its reading, refused typed, got {got:?}"
        );
    }

    /// **An edge outside the ball its section was read over refuses.**
    /// The ruling row's derived plan, its ball shrunk to the old edge's
    /// own: the moved ruling lies outside it, so its poses were read at a
    /// lever short of it. A containment that is not read: red.
    #[test]
    fn an_edge_outside_its_reading_refuses_typed() {
        let phi: f64 = 0.1;
        let (moved, cylinder, old) = ruling_pose(phi, 0.45 * phi.sin() * phi.sin());
        let mut plan = derived_ruling(&moved, &cylinder, &old).expect("the ruling derives");
        plan.read_over = Some(span(&old, (0.0, 1.0)).ball());
        let reach = super::its_own_reach(&plan).expect("a line's cover");
        let got = super::inside_its_reading(&mut plan, &reach, band());
        assert!(
            matches!(
                got,
                Err(super::ReplaceFaceError::MovedEdgeOffRegion {
                    cause: super::MovedEdgeCause::OffItsReading,
                    ..
                })
            ),
            "outside its reading, refused typed, got {got:?}"
        );
    }

    /// **The containment is the edge's own, not its bounding ball's.** The
    /// derived ruling, a unit long, beside a ball whose surface its ends
    /// stand `0.01` inside: the ball about the edge reaches past it on the
    /// far side, and the edge does not. Red where the two centres' distance
    /// and the edge's radius are added.
    #[test]
    fn an_edge_along_its_reading_s_rim_is_inside_it() {
        let phi: f64 = 0.1;
        let (moved, cylinder, old) = ruling_pose(phi, 0.45 * phi.sin() * phi.sin());
        let mut plan = derived_ruling(&moved, &cylinder, &old).expect("the ruling derives");
        let (t0, t1) = (plan.spec.param_start, plan.spec.param_end);
        let middle = plan.spec.carrier.eval(0.5 * (t0 + t1));
        let half = 0.5 * (t1 - t0);
        let centre = middle + Vec3::unit_x() * (2.0 * half);
        let radius = 5.0_f64.sqrt() * half + 0.01;
        assert!(3.0 * half > radius, "the edge's own ball reaches past it");
        plan.read_over = Some(geom_brep::ExtentBall::fixture(centre, radius));
        let reach = super::its_own_reach(&plan).expect("a line's cover");
        super::inside_its_reading(&mut plan, &reach, band()).expect("the edge is inside");
    }

    /// **A derived arc spans the feet of the old edge's ends** before
    /// `read_ends`: a rim circle the move derives on a plane lifted
    /// `0.1` along a unit cylinder's axis, from an old rim whose `u_ref`
    /// is turned a quarter turn from the cylinder's. The old span names
    /// parameters of the old circle, so the new one is read at the feet of
    /// the old ends: a sixth of a turn, one straddling the new circle's
    /// seam, and a whole turn. Red where the old parameters are kept.
    #[test]
    fn a_derived_arcs_span_is_its_old_ends_feet() {
        use core::f64::consts::{FRAC_PI_3, PI};
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let lifted = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.1), Vec3::unit_z(), Vec3::unit_x()),
        };
        let old = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::new(1.0).expect("a unit radius"),
            Vec3::unit_y(),
        );
        let lift = |p: Point3<f64>| Point3::new(p.x, p.y, 0.1);
        let description = geom_brep::EdgeDescription::Intersection {
            pair: geom_brep::SurfacePair::new(
                crate::geometry::SurfaceKey::default(),
                crate::geometry::SurfaceKey::default(),
            ),
            selector: geom_brep::CurveSelector::Witness(old.eval(0.0)),
        };
        for (label, (t0, t1)) in [
            ("a sixth", (0.0, FRAC_PI_3)),
            ("across the seam", (-2.0 * FRAC_PI_3, -FRAC_PI_3)),
            ("a whole turn", (0.0, 2.0 * PI)),
            (
                "a whole turn from a third",
                (2.0 * FRAC_PI_3, 2.0 * FRAC_PI_3 + 2.0 * PI),
            ),
            (
                "a whole turn from minus a third",
                (-FRAC_PI_3, -FRAC_PI_3 + 2.0 * PI),
            ),
        ] {
            let extent = super::corner_arm(&old, t0, t1);
            let plan = super::derive_edge(
                (
                    (crate::entity::EdgeKey::default(), false),
                    crate::entity::VertexKey::default(),
                    crate::entity::VertexKey::default(),
                    [crate::geometry::SurfaceKey::default(); 2],
                ),
                (
                    crate::offset_derive::Continued {
                        carrier: &old,
                        span: (t0, t1),
                        on: Some([&lifted, &cylinder]),
                    },
                    &description,
                ),
                (
                    Ok(span(&old, (t0, t1))),
                    super::ReadOver::about_the_edge(super::LongLoops::WholeFirst),
                ),
                (
                    crate::geometry::SurfaceKey::default(),
                    crate::geometry::SurfaceKey::default(),
                    &lifted,
                    &cylinder,
                ),
                (extent, geom_brep::ReachBounds::exact(extent)),
                band(),
                (no_marches(), (None, None)),
            )
            .unwrap_or_else(|e| panic!("({label}): the rim derives, got {e:?}"));
            assert!(plan.refused.is_none(), "({label}): {:?}", plan.refused);
            let new = &plan.spec.carrier;
            let (s0, s1) = (plan.spec.param_start, plan.spec.param_end);
            for (what, got, want) in [
                ("start", new.eval(s0), lift(old.eval(t0))),
                ("middle", new.mid_point(s0, s1), lift(old.mid_point(t0, t1))),
                ("end", new.eval(s1), lift(old.eval(t1))),
            ] {
                assert!(
                    got.distance(want) < 1e-12,
                    "({label}): the {what} is the old {what}'s foot {want:?}, got {got:?}"
                );
            }
            assert!(
                ((s1 - s0) - (t1 - t0)).abs() < 1e-12,
                "({label}): the span keeps the old turn, {s0}..{s1}"
            );
        }
    }

    /// **A derived whole turn keeps its turn whatever its seam and start**:
    /// the rim lifted `0.1` along a unit cylinder, from an old rim turned
    /// to 90 seams over 9 starts each, every span a whole turn. Its middle
    /// stands on `param_near`'s half-turn tie, where rounding picks a side;
    /// red where the span is read through it and comes back `−2π`.
    #[test]
    fn a_derived_whole_turn_keeps_its_turn_at_every_seam_and_start() {
        use core::f64::consts::{PI, TAU};
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let lifted = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.1), Vec3::unit_z(), Vec3::unit_x()),
        };
        let key = crate::geometry::SurfaceKey::default;
        for i in 0..90 {
            let th = TAU * f64::from(i) / 90.0 + 1e-3 * f64::from(i % 7);
            let old = Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::new(1.0).expect("a unit radius"),
                Vec3::new(th.cos(), th.sin(), 0.0),
            );
            let description = geom_brep::EdgeDescription::Intersection {
                pair: geom_brep::SurfacePair::new(key(), key()),
                selector: geom_brep::CurveSelector::Witness(old.eval(0.0)),
            };
            for j in 0..9 {
                let phi = if j == 0 {
                    0.0
                } else {
                    -PI + TAU * f64::from(j) / 9.0 + 0.37 * f64::from(i % 3)
                };
                let extent = super::corner_arm(&old, phi, phi + TAU);
                let plan = super::derive_edge(
                    (
                        (crate::entity::EdgeKey::default(), false),
                        crate::entity::VertexKey::default(),
                        crate::entity::VertexKey::default(),
                        [key(); 2],
                    ),
                    (
                        crate::offset_derive::Continued {
                            carrier: &old,
                            span: (phi, phi + TAU),
                            on: Some([&lifted, &cylinder]),
                        },
                        &description,
                    ),
                    (
                        Ok(span(&old, (phi, phi + TAU))),
                        super::ReadOver::about_the_edge(super::LongLoops::WholeFirst),
                    ),
                    (key(), key(), &lifted, &cylinder),
                    (extent, geom_brep::ReachBounds::exact(extent)),
                    band(),
                    (no_marches(), (None, None)),
                )
                .unwrap_or_else(|e| panic!("θ {th} φ {phi}: the rim derives, got {e:?}"));
                let turn = plan.spec.param_end - plan.spec.param_start;
                assert!((turn - TAU).abs() < 1e-9, "θ {th} φ {phi}: span {turn}");
            }
        }
    }

    /// **Two cones through one apex are served by no reading.** The
    /// section value reads the pair elsewhere and no closed form serves
    /// it, so the gate refuses the pose and the offset lane refuses it
    /// typed, in either order. Red where the gate serves what nothing
    /// classifies.
    #[test]
    fn two_cones_through_one_apex_are_served_by_no_reading() {
        let cone = |axis: Vec3<f64>, u: Vec3<f64>, half: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), axis, u),
                geom::ConeSlope::fixture_half_angle(half),
            ))
        };
        let (a, b) = (
            cone(Vec3::unit_z(), Vec3::unit_x(), 0.5),
            cone(Vec3::unit_x(), Vec3::unit_y(), 0.4),
        );
        let edge = Curve3::line(Point3::new(0.5, 0.0, 1.0), geom_core::UnitVec3::exact_y());
        for (label, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
            let got = pose_route(x, y, &span(&edge, (0.0, 0.1)), band());
            assert!(
                matches!(got, Ok(ref r) if !r.implemented),
                "({label}): the gate refuses the pose, got {got:?}"
            );
            let derived = crate::offset_derive::section_closed(
                x,
                y,
                crate::offset_derive::Continued::seed(&edge, (0.0, 0.1)),
                &span(&edge, (0.0, 0.1)),
                super::corner_arm(&edge, 0.0, 0.1),
                band(),
            );
            assert!(
                matches!(
                    derived,
                    Ok(Err(
                        crate::offset_derive::SectionVerdict::Unclassified { .. }
                    ))
                ),
                "({label}): the lane refuses it typed, got {derived:?}"
            );
        }
    }

    /// **A cone × cylinder pose is read at the apex.** A radius-½
    /// cylinder tilted by `θ` about a stored origin 1000 m up the cone's
    /// axis stands, at the apex, as far off the axis as a parallel
    /// cylinder offset by `1000·sin θ`. The closed form refuses both with
    /// one ground (a tilt levered from the stored origin would read the
    /// first as tilted instead), and the gate reads both on the section
    /// value, which builds the quartic: served, in both orders. The same
    /// tilt through the apex, its origin stored 1000 m up its own axis, is
    /// coaxial at the apex: over a ball about its upper circle, the value
    /// lists that circle in closed form. Red where the gate reads the coaxial closed form
    /// instead of the value, or where the value levers the pose from the
    /// cylinder's stored origin (it reads that cylinder tilted and sweeps
    /// a quartic).
    #[test]
    fn a_cone_cylinder_pose_is_read_at_the_apex() {
        let theta: f64 = 0.5 * band().zero() / 1.5;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let cylinder = |origin, axis| Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, Vec3::unit_y()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let stored = Point3::new(0.0, 0.0, 1000.0);
        let cyl = cylinder(stored, Vec3::new(theta.sin(), 0.0, theta.cos()));
        let off = 1000.0 * theta.sin();
        let parallel = cylinder(Point3::new(-off, 0.0, 0.0), Vec3::unit_z());
        let edge = Curve3::line(Point3::new(1.0, 0.0, 1.0), geom_core::UnitVec3::exact_z());
        let refusal = |cyl: &Surface<f64>| match geom_brep::cone_cylinder_section(
            &cone,
            cyl,
            geom_brep::ExtentBall::point(Point3::new(1.0, 0.0, 1.1)),
            band(),
        ) {
            Err(geom_brep::SectionError::RoutesToGeneralRung {
                pair: "cone×cylinder",
                why,
            }) => why,
            other => panic!("the arm refuses the pose to the general rung: {other:?}"),
        };
        assert_eq!(
            refusal(&cyl),
            refusal(&parallel),
            "the tilted cylinder is refused by the offset row"
        );
        for (label, a, b) in [
            ("cone, cyl", &cone, &cyl),
            ("cyl, cone", &cyl, &cone),
            ("cone, parallel", &cone, &parallel),
            ("parallel, cone", &parallel, &cone),
        ] {
            let got = pose_route(a, b, &span(&edge, (0.0, 0.1)), band());
            assert!(
                matches!(got, Ok(ref r) if r.implemented),
                "({label}): the value builds the pose, served, got {got:?}"
            );
        }
        let axis = Vec3::new(theta.sin(), 0.0, theta.cos());
        let through = cylinder(Point3::origin() + axis * 1000.0, axis);
        // A ball the coaxial circles' (at `±R·cot α ≈ ±0.915`) reach: the
        // value lists a circle only where its region reaches it.
        let ball = geom_brep::ExtentBall::fixture(Point3::new(0.0, 0.0, 0.9), 1.0);
        for (label, a, b) in [
            ("cone, through", &cone, &through),
            ("through, cone", &through, &cone),
        ] {
            let got = geom_brep::pair_section(a, b, Some(ball), None::<geom_core::NoLane>, band());
            let circles = match &got {
                Ok(geom_brep::SectionRead::Built(s)) => s.counted().map(|c| {
                    c.iter()
                        .filter(|c| matches!(c.carrier, geom_brep::ClassCarrier::Closed(_)))
                        .count()
                }),
                _ => None,
            };
            assert_eq!(
                circles,
                Some(1),
                "({label}): coaxial at the apex, the upper closed circle, got {got:?}"
            );
        }
    }

    /// **The cone×cylinder tilt is levered at the edge's distance from
    /// the apex.** A cone (apex at the origin, axis `z`) and a radius-½
    /// cylinder coaxial through the apex, its origin stored 1000 m along
    /// its axis, tilted so the edge (`(1, 0, 1)` to `(1, 0, 1.1)`, whose
    /// far end stands `L ≈ 1.487` from the apex) reads `k·zero`. At
    /// `k = 0.8` the arm serves the coaxial circles; at `k = 1.3` it
    /// escalates on the axis row. A lever half as long serves both, one
    /// 1.42 times as long escalates both, and one from the stored origin
    /// refuses both.
    #[test]
    fn a_cone_cylinder_tilt_is_levered_at_the_edges_distance_from_the_apex() {
        let edge = Curve3::line(Point3::new(1.0, 0.0, 1.0), geom_core::UnitVec3::exact_z());
        let lever = (Point3::new(1.0, 0.0, 1.1_f64) - Point3::origin()).norm();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        for (k, serves) in [(0.8, true), (1.3, false)] {
            let theta: f64 = k * band().zero() / lever;
            let axis = Vec3::new(theta.sin(), 0.0, theta.cos());
            let cyl = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin() + axis * 1000.0, axis, Vec3::unit_y()),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            };
            for (label, a, b) in [("cone, cyl", &cone, &cyl), ("cyl, cone", &cyl, &cone)] {
                let got = pose_route(a, b, &span(&edge, (0.0, 0.1)), band());
                if serves {
                    assert!(
                        matches!(got, Ok(ref r) if r.implemented),
                        "k = {k} ({label}): the tilt is in the zero band, served: {got:?}"
                    );
                } else {
                    assert!(
                        matches!(
                            got,
                            Err(geom_brep::SectionError::Escalated(ref d))
                                if d.predicate == geom_brep::SectionPoseRead::ConeCylinderParallel.erased()
                        ),
                        "k = {k} ({label}): the tilt is in band, escalated: {got:?}"
                    );
                }
            }
        }
    }

    /// **A NURBS ruling's pose is one verdict across its
    /// parametrisations.** Row A's two cylinders and ruling, the edge
    /// `(1, 0, z)`, `z ∈ [−1, 1]`, carried by three degree-1 NURBS nets
    /// with uneven control points and knots: `z = (−1, 0.8, 1)` (knots
    /// `[0, 0, 0.9, 1, 1]`), `z = (−1, 0.9, 0.95, 1)`, and a net clustered
    /// at one end on uniform knots. Each is the same region, so it is
    /// read at the same pivot, the middle of its window (`z = 0`), at
    /// the same lever, `√2`, and every one escalates an in-band tilt in
    /// both orders. Red against a pivot that moves with the
    /// parametrisation: the control points' mean levered 1.6–1.8 and the
    /// mid-parameter point 2.2, and `geom_brep::CcDecision::Parallel` read the tilt as
    /// definite and served the meeting axes' ellipse pair (from `k = 8`
    /// or `9`).
    #[test]
    fn a_nurbs_rulings_pose_is_one_verdict_across_its_parametrisations() {
        let eps = band().zero();
        let c1 = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ruling = |zs: &[f64], knots: Vec<f64>| {
            let control: Vec<Point3<f64>> = zs.iter().map(|&z| Point3::new(1.0, 0.0, z)).collect();
            let weights = vec![1.0; control.len()];
            let kv =
                geom_core::spline::KnotVector::clamped(knots, 1).expect("a clamped knot vector");
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                    control,
                    weights,
                )
                .expect("a degree-1 net"),
            ))
        };
        let edges = [
            (
                "nurbs3",
                ruling(&[-1.0, 0.8, 1.0], vec![0.0, 0.0, 0.9, 1.0, 1.0]),
            ),
            (
                "nurbs4",
                ruling(&[-1.0, 0.9, 0.95, 1.0], vec![0.0, 0.0, 0.9, 0.95, 1.0, 1.0]),
            ),
            // Clustered at one end with uniform knots: the curve's
            // mid-parameter point stands at `z = 0.98`, whose lever to
            // `z = −1` is 2.2 against the window's middle's √2.
            (
                "nurbs5",
                ruling(
                    &[-1.0, 0.97, 0.98, 0.99, 1.0],
                    vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0],
                ),
            ),
        ];
        for (name, edge) in &edges {
            for k in [1.2, 8.0, 9.0, 9.9] {
                let theta: f64 = k * eps / 2.0_f64.sqrt();
                let c2 = Surface::Cylinder {
                    frame: geom::Frame::new(
                        Point3::new(2.0, 0.0, 0.0),
                        Vec3::new(theta.sin(), 0.0, theta.cos()),
                        Vec3::unit_y(),
                    ),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                };
                for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
                    let got = pose_route(a, b, &span(edge, (0.0, 1.0)), band());
                    assert!(
                        matches!(got, Err(geom_brep::SectionError::Escalated(_))),
                        "{name}, k = {k} ({label}): an in-band tilt must escalate, got {got:?}"
                    );
                }
            }
        }
    }

    /// **A ruling edge's pose is levered at its endpoints, not its
    /// ball** (row A). Two unit cylinders, the first along `z`, the
    /// second through `(2, 0, 0)` tilted `θ = k·ε/√2` in `xz`: tangent
    /// along the ruling `(1, 0, z)`, the edge `(1, 0, −1)..(1, 0, 1)`.
    /// The edge's endpoints stand `√2` from either axis's foot of its
    /// midpoint, so `geom_brep::CcDecision::Parallel` reads `k·ε`, in the band, and the
    /// gate escalates in both orders. Levered at the edge's ball
    /// (`r + half = 2`), it read `k·ε·√2`, definitely crossing for
    /// `k ≥ 8`, and the gate served the meeting axes' ellipse pair.
    /// `k = 1.2` is in the band too, and reads Zero if the lever is cut
    /// below the endpoints' distance.
    #[test]
    fn a_ruling_edges_pose_is_read_at_its_endpoints_not_its_ball() {
        let eps = band().zero();
        let c1 = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let edge = Curve3::line(Point3::new(1.0, 0.0, -1.0), geom_core::UnitVec3::exact_z());
        for k in [1.2, 6.0, 8.0, 9.0, 9.9] {
            let theta: f64 = k * eps / 2.0_f64.sqrt();
            let c2 = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(2.0, 0.0, 0.0),
                    Vec3::new(theta.sin(), 0.0, theta.cos()),
                    Vec3::unit_y(),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
                let got = pose_route(a, b, &span(&edge, (0.0, 2.0)), band());
                assert!(
                    matches!(got, Err(geom_brep::SectionError::Escalated(_))),
                    "k = {k} ({label}): an in-band tilt must escalate, got {got:?}"
                );
            }
        }
    }
}

/// The face-replacement doors over a torn body: a key the caller hands
/// over that does not resolve stays a typed [`ReplaceFaceError::StaleFace`],
/// while a record of the body naming something that does not resolve
/// panics naming that record (D2 row 4) before the body is written.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_body_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{ReplaceFaceError, Surface, replace_faces_offset};
    use crate::body::Body;
    use crate::entity::{EntityId, FaceKey, GeomRef, HalfEdgeKey, LoopBoundary, ShellKey};
    use crate::review_d18::assert_torn_op_panics;
    use crate::test_support_fixtures::geometric_cube;

    fn cube() -> (Body<f64>, FaceKey) {
        let cube = geometric_cube::<f64>(Tol::witness());
        let face = cube.mefs[2].face;
        (cube.body, face)
    }

    /// A surface key the arena no longer holds.
    fn dead_surface(body: &mut Body<f64>) -> crate::geometry::SurfaceKey {
        let dead = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        });
        body.surfaces.remove(dead);
        dead
    }

    #[test]
    fn a_stale_argument_face_stays_typed() {
        let tol = Tol::witness();
        let (mut body, face) = cube();
        let stale = FaceKey::default();
        assert!(matches!(
            replace_faces_offset(&mut body, &[face, stale], 0.1, tol, geom_core::WorkAllowance::ONE),
            Err(ReplaceFaceError::StaleFace { face }) if face == stale
        ));
    }

    #[test]
    fn a_torn_shell_link_panics_naming_the_face() {
        let tol = Tol::witness();
        let (mut body, face) = cube();
        body.get_face_mut(face).unwrap().shell = ShellKey::default();
        let premise = format!(
            "{}'s shell names {}, which does not resolve",
            EntityId::Face(face),
            EntityId::Shell(ShellKey::default())
        );
        assert_torn_op_panics(
            "replace_faces_offset",
            &mut body,
            &[&premise, crate::live::NAMES_ONLY_LIVE],
            |b| replace_faces_offset(b, &[face], 0.1, tol, geom_core::WorkAllowance::ONE),
        );
    }

    #[test]
    fn a_torn_chart_link_panics_naming_the_face() {
        let tol = Tol::witness();
        let (mut body, face) = cube();
        let dead = dead_surface(&mut body);
        body.get_face_mut(face).unwrap().surface = dead;
        let premise = format!(
            "{}'s surface names {}, which does not resolve",
            EntityId::Face(face),
            GeomRef::Surface(dead)
        );
        assert_torn_op_panics("replace_faces_offset", &mut body, &[&premise], |b| {
            replace_faces_offset(b, &[face], 0.1, tol, geom_core::WorkAllowance::ONE)
        });
    }

    #[test]
    fn a_boundary_walk_that_breaks_panics_naming_the_walk() {
        let tol = Tol::witness();
        let (mut body, face) = cube();
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("a cube face bounds a cycle");
        };
        body.get_half_edge_mut(first).unwrap().next = HalfEdgeKey::default();
        assert_torn_op_panics(
            "replace_faces_offset",
            &mut body,
            &["loop walk from", crate::body::WALKS_CLOSE],
            |b| replace_faces_offset(b, &[face], 0.1, tol, geom_core::WorkAllowance::ONE),
        );
    }

    /// The simultaneous planar door reads each moved face's chart as a
    /// link, so a torn one panics naming it rather than refusing as if
    /// the face were not planar.
    #[test]
    fn the_planar_door_panics_on_a_torn_chart_link() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, face) = cube();
        let moves: Vec<crate::offset_together::ChartMove<f64>> = body
            .faces()
            .map(|(k, _)| crate::offset_together::ChartMove {
                faces: vec![k],
                distance: -0.1,
            })
            .collect();
        let dead = dead_surface(&mut body);
        body.get_face_mut(face).unwrap().surface = dead;
        let premise = format!(
            "{}'s surface names {}, which does not resolve",
            EntityId::Face(face),
            GeomRef::Surface(dead)
        );
        assert_torn_op_panics("offset_planes_together", &mut body, &[&premise], |b| {
            crate::offset_planes_together(b, &moves, band, tol)
        });
    }
}

/// [`read_ends`] — the check that an edge read at its corners names
/// them, which no fixture's coherent geometry reaches.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod read_ends_rows {
    use geom::Curve3;
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::{Band, Point3, Tol};

    use super::{EdgePlan, ReplaceFaceError, read_ends};
    use crate::entity::{EdgeKey, VertexKey};
    use crate::geometry::SurfaceKey;

    fn plan(carrier: Curve3<f64>) -> EdgePlan<f64> {
        EdgePlan {
            edge: EdgeKey::default(),
            spec: EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(SurfaceKey::default(), SurfaceKey::default()),
                    selector: geom_brep::CurveSelector::Witness(Point3::origin()),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: 0.0,
                param_end: 1.0,
            },
            start: VertexKey::default(),
            end: VertexKey::default(),
            ends: None,
            hold: None,
            sides: [SurfaceKey::default(); 2],
            refused: None,
            plane_cone: None,
            read_over: None,
            follows: super::Follows::TheEdge,
            by: geom_core::Vec3::zero(),
        }
    }

    /// A corner off the derived carrier: the edge and the corner
    /// disagree, by the carrier's distance from it.
    #[test]
    fn a_corner_off_the_derived_carrier_is_a_disagreement() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let off = Point3::new(0.5, 1e-3, 0.0);
        let mut p = plan(line.clone());
        let got = read_ends(
            &mut p,
            &std::collections::BTreeMap::from([(VertexKey::default(), off)]),
            None,
            band,
            tol,
            None::<geom_core::NoLane>,
        );
        let Err(ReplaceFaceError::VertexDisagreement { gap, .. }) = got else {
            panic!("expected the corner's disagreement, got {got:?}");
        };
        assert!(
            (gap - 1e-3).abs() < 1e-15,
            "the gap is the corner's distance, {gap}"
        );
        // On the carrier, the same read places both ends there.
        let on = Point3::new(0.5, 0.0, 0.0);
        let mut p = plan(line);
        read_ends(
            &mut p,
            &std::collections::BTreeMap::from([(VertexKey::default(), on)]),
            None,
            band,
            tol,
            None::<geom_core::NoLane>,
        )
        .expect("a corner on the carrier reads");
        assert_eq!((p.spec.param_start, p.spec.param_end), (0.5, 0.5));
    }

    /// **An end is within ε at every candidate its foot admits**: a corner
    /// a straight spline passes by a little less than the 2ε that reads
    /// coincident, by less than the float step its foot's bracket is long.
    /// The foot's own gap is within ε, and another candidate's need not be:
    /// it escalates. Ten times that nearer, it reads. Red where the ends are
    /// read at their feet alone.
    #[test]
    fn an_end_is_within_eps_at_every_candidate_of_its_foot() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let read = |short: f64| {
            let net = geom::NurbsCurve3::new(
                geom_core::KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
                vec![Point3::origin(), Point3::new(1.0, 0.0, 0.0)],
                vec![1.0; 2],
            )
            .unwrap();
            let corner = Point3::new(0.3, 2.0 * band.zero() - short, 0.0);
            read_ends(
                &mut plan(Curve3::Nurbs(std::sync::Arc::new(net))),
                &std::collections::BTreeMap::from([(VertexKey::default(), corner)]),
                None,
                band,
                tol,
                <f64 as crate::AtRestPolicy>::spline_foot(),
            )
        };
        let got = read(1e-18);
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "{got:?}"
        );
        assert!(read(1e-14).is_ok(), "{:?}", read(1e-14));
    }
}

/// [`place_on_pair`]: a corner put on its section's node.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod place_on_pair_rows {
    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
    use geom_core::sym::resting::Rests;
    use geom_core::{
        Band, ParamSymbol, Point3, Real, Sym, SymBudget, SymRetry, SymRules, Tol, Vec3,
    };

    use super::{EdgePlan, Incident, IncidentEnd, Made, place_on_pair};
    use crate::entity::{EdgeKey, VertexKey};
    use crate::geometry::SurfaceKey;

    type S = Sym<f64>;

    /// Two unit cylinders on crossing axes, moved in to the radii `[a, b]`:
    /// where the corner on the two alone lands, whether it rests on
    /// nothing open, and whether an edge of their section does.
    fn node(radii: impl FnOnce() -> [S; 2]) -> ([f64; 3], [bool; 2]) {
        let budget = SymBudget {
            max_terms: 512,
            max_degree: 128,
        };
        let run = || {
            let band = Band::linear(Tol::witness()).unwrap();
            let l = S::from_f64;
            let [a, b] = radii();
            let wall = |axis: Vec3<S>, r: S| Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_y()),
                radius: geom::Radius::fixture(r, Tol::witness()),
            };
            let pair = |a, b| (wall(Vec3::unit_z(), a), wall(Vec3::unit_x(), b));
            let ball = geom_brep::ExtentBall::fixture(Point3::origin(), l(3.0));
            let (a, b) = pair(a, b);
            let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
            let sides = [keys.insert(()), keys.insert(())];
            let old = Point3::new(l(0.0), l(1.0), l(0.0));
            let carrier = Curve3::line(old, geom_core::UnitVec3::exact_x());
            let span = (l(0.0), l(1.0));
            let edge = Incident {
                edge: EdgeKey::default(),
                carrier: carrier.clone(),
                sides,
                ends: vec![IncidentEnd {
                    is_start: true,
                    seed: l(0.0),
                    ran: carrier.ders1(l(0.0)).1,
                }],
                boundary: true,
                made: Made::Derived,
                span,
            };
            let plan = EdgePlan {
                edge: EdgeKey::default(),
                spec: EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(sides[0], sides[1]),
                        selector: geom_brep::CurveSelector::Witness(old),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: span.0,
                    param_end: span.1,
                },
                start: VertexKey::default(),
                end: VertexKey::default(),
                ends: None,
                hold: None,
                sides,
                refused: None,
                plane_cone: None,
                read_over: Some(ball),
                follows: super::Follows::TheEdge,
                by: Vec3::zero(),
            };
            let got = place_on_pair(
                (VertexKey::default(), old),
                &[edge],
                &[plan],
                [&a, &b],
                band,
            );
            let Ok(Some(at)) = got else {
                panic!("the corner stands on a node: {got:?}")
            };
            let value = [at.x, at.y, at.z].map(|c| c.value());

            // An arc of the unit walls' section, followed onto the moved.
            let (u, v) = pair(l(1.0), l(1.0));
            let none = None::<geom_core::NoLane>;
            let Ok(geom_brep::SectionRead::Built(unit)) =
                geom_brep::pair_section(&u, &v, Some(ball), none, band)
            else {
                panic!("the unit walls have a section")
            };
            let arc = unit
                .counted()
                .unwrap()
                .iter()
                .find_map(|c| match &c.carrier {
                    geom_brep::ClassCarrier::Span { curve, span } => Some((curve, *span)),
                    _ => None,
                });
            let (old, (t0, t1)) = arc.unwrap();
            // Short of the node at either end.
            let quarter = (t1 - t0) * l(0.25);
            let over = (t0 + quarter, t1 - quarter);
            let edge = crate::offset_derive::section_closed(
                &a,
                &b,
                crate::offset_derive::Continued::seed(old, over),
                &geom_brep::Reach::Ball(ball),
                geom_brep::edge_extent_inf(old, over.0, over.1),
                band,
            );
            let edge = edge.unwrap().unwrap();
            let stands = [Rests::of_all(&at), Rests::of_all(&edge)];
            (value, stands.map(|rests| rests_or_why(rests).is_ok()))
        };
        with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), run).0
    }

    /// The moved walls meet in ellipses that cross at a node only while
    /// their radii are one: as one variable they do whatever the value, as
    /// two the node and the edge rest on their being equal.
    #[test]
    fn a_node_and_an_ellipse_rest_on_the_two_radii_being_one() {
        let p = |name: &str| S::param(ParamSymbol::new(test_utils::symbol_id(name)), 0.75);
        let (at, stands) = node(|| [p("a"), p("b")]);
        assert_eq!((at, stands), ([0.0, 0.75, 0.0], [false; 2]));
        let (at, stands) = node(|| [p("a"), p("a")]);
        assert_eq!((at, stands), ([0.0, 0.75, 0.0], [true; 2]));
    }
}

/// [`pair_over_its_span`]: a line pair through a cone's apex served over
/// an old edge's span is read again over the new edge's.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pair_over_its_span_rows {
    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, OpenConic, SurfacePair};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{EdgePlan, ReplaceFaceError, pair_over_its_span};
    use crate::entity::{EdgeKey, VertexKey};
    use crate::geometry::SurfaceKey;
    use crate::offset_derive::SectionVerdict;

    /// **A new edge reaching nearer the apex than its section starts is
    /// refused.** The plane along the axis of the needle `sin α = 1/64`,
    /// `0.4·ε` off its apex, starts both branches of its hyperbola
    /// `25.6·ε` out. A line of the pair it serves over a span from twice
    /// that start stands within ε of the section there, and the edge
    /// keeps it; the same line over a span from the apex holds points
    /// `25.6·ε` short of the section, and the edge refuses it naming the
    /// hyperbola. Reading the old span, or any window narrower than the
    /// new edge's, keeps the line there too.
    #[test]
    fn a_new_edge_reaching_the_apex_reads_the_start() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let eps = band.zero();
        let alpha = (1.0_f64 / 64.0).asin();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(-0.4 * eps, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
        };
        let start = 0.4 * eps * 64.0;
        let old = {
            let lever = 0.5 - 2.0 * start;
            geom_brep::Reach::fixture(Point3::new(0.0, 0.0, 0.5), lever)
        };
        let Ok(geom_brep::PlaneConeSection::ApexLinePair { l1, .. }) =
            geom_brep::plane_cone_section(&plane, &cone, &old, band)
        else {
            panic!("the old edge's span, clear of the start, is served the pair");
        };
        let Curve3::Line(line) = l1 else {
            unreachable!("a line of the pair")
        };
        let apex = line.param(Point3::origin());
        let to = apex + 1.0 / line.dir.get().z;
        for (label, from, kept) in [
            ("from twice the start", apex + 2.0 * start, true),
            ("from the apex", apex, false),
        ] {
            let mut plan = EdgePlan {
                edge: EdgeKey::default(),
                spec: EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(SurfaceKey::default(), SurfaceKey::default()),
                        selector: geom_brep::CurveSelector::Witness(Point3::origin()),
                    },
                    carrier: geom_brep::StatedCurve::new(l1.clone()),
                    param_start: from,
                    param_end: to,
                },
                start: VertexKey::default(),
                end: VertexKey::default(),
                ends: None,
                hold: None,
                sides: [SurfaceKey::default(); 2],
                refused: None,
                plane_cone: Some((plane.clone(), cone.clone())),
                read_over: None,
                follows: super::Follows::TheEdge,
                by: Vec3::zero(),
            };
            let reach = super::its_own_reach(&plan).unwrap();
            let got = pair_over_its_span(&mut plan, &reach, band);
            match (&got, kept) {
                (Ok(()), true) => {}
                (
                    Err(ReplaceFaceError::EdgeSection {
                        verdict:
                            SectionVerdict::OpenConic {
                                conic: OpenConic::Hyperbola,
                            },
                        ..
                    }),
                    false,
                ) => {}
                _ => panic!("{label}: kept {kept}, got {got:?}"),
            }
        }
    }

    /// **A new edge from the apex reads the start on its own nappe.** The
    /// cone of half-angle `π/12` about `z`, cut by a plane leaning to
    /// `D = 1/512` (`M ≈ 0.52`) `0.04·ε` off the apex: its section starts
    /// `≈ 0.08·ε` out on the nappe its gap and lean put nearest and
    /// `≈ 20·ε` out on the other. A line of the pair served over a span
    /// clear of the apex, then ending at the apex on the cone's `+z`
    /// nappe, is kept where that nappe is the near one and refused naming
    /// the hyperbola where it is the far one: the gap's sign, decided well
    /// past its rounding, names the nappe.
    #[test]
    fn a_new_edge_from_the_apex_reads_its_own_nappe() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let eps = band.zero();
        let alpha = core::f64::consts::PI / 12.0;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let lean = (-1.0_f64 / 512.0).acos() - alpha;
        let n = Vec3::new(lean.sin(), 0.0, lean.cos());
        // `δ = (apex − origin)·n`: the `+z` nappe is the near one where
        // `δ·(axis·n) < 0`, so where `δ < 0`.
        for (delta, kept) in [(-0.04 * eps, true), (0.04 * eps, false)] {
            let plane = Surface::Plane {
                frame: geom::Frame::new(Point3::origin() - n * delta, n, Vec3::unit_y()),
            };
            let old = geom_brep::Reach::fixture(Point3::new(0.0, 0.0, 0.75), 0.25);
            let Ok(geom_brep::PlaneConeSection::ApexLinePair { l1, .. }) =
                geom_brep::plane_cone_section(&plane, &cone, &old, band)
            else {
                panic!("δ = {delta:e}: a span clear of the apex is served the pair");
            };
            let Curve3::Line(line) = l1 else {
                unreachable!("a line of the pair")
            };
            let apex = line.param(Point3::origin());
            let mut plan = EdgePlan {
                edge: EdgeKey::default(),
                spec: EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(SurfaceKey::default(), SurfaceKey::default()),
                        selector: geom_brep::CurveSelector::Witness(Point3::origin()),
                    },
                    carrier: geom_brep::StatedCurve::new(l1.clone()),
                    param_start: apex,
                    param_end: apex + 1.0 / line.dir.get().z,
                },
                start: VertexKey::default(),
                end: VertexKey::default(),
                ends: None,
                hold: None,
                sides: [SurfaceKey::default(); 2],
                refused: None,
                plane_cone: Some((plane, cone.clone())),
                read_over: None,
                follows: super::Follows::TheEdge,
                by: Vec3::zero(),
            };
            let reach = super::its_own_reach(&plan).unwrap();
            let got = pair_over_its_span(&mut plan, &reach, band);
            match (&got, kept) {
                (Ok(()), true) => {}
                (
                    Err(ReplaceFaceError::EdgeSection {
                        verdict:
                            SectionVerdict::OpenConic {
                                conic: OpenConic::Hyperbola,
                            },
                        ..
                    }),
                    false,
                ) => {}
                _ => panic!("δ = {delta:e}: kept {kept}, got {got:?}"),
            }
        }
    }
}

/// [`corner_of_root`] on one spline carrier, the straight segment
/// `(-1, 0, 0) → (0, 0, 0)` on `[0, 1]`: where a plane past its end is
/// taken as the corner, and what a surface the lane does not root does.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_corner {
    use geom::{NurbsCurve3, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Made, ReplaceFaceError, corner_of_root, gap_within_eps_along};
    use crate::entity::{EdgeKey, VertexKey};
    use crate::offset_derive::{CornerVerdict, SectionLane, SectionLaneOf};
    use geom_core::test_support::metres_of;

    fn segment() -> NurbsCurve3<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        NurbsCurve3::new(
            geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
            vec![Point3::new(-1.0, 0.0, 0.0), Point3::origin()],
            vec![geom_core::Real::one(); 2],
        )
        .unwrap()
    }

    /// The plane `x = at`, across the segment's run.
    fn across(at: f64) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::new(at, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        }
    }

    /// The root nearest the segment's `t = 1` end, on a derived section
    /// or not.
    fn root(
        surface: &Surface<f64>,
        derived: bool,
    ) -> Result<Result<f64, CornerVerdict<f64>>, ReplaceFaceError<f64>> {
        let tol = Tol::witness();
        let (spline, band) = (segment(), Band::linear(tol).unwrap());
        corner_of_root(
            SectionLaneOf::root(
                SectionLane::f64(),
                surface,
                &std::sync::Arc::new(spline),
                crate::offset_derive::Sought::Beside(1.0),
                band,
            ),
            (
                VertexKey::default(),
                EdgeKey::default(),
                if derived { Made::Derived } else { Made::Kept },
            ),
            0.1,
            band,
            tol,
        )
        .map(|rooted| rooted.map(|(t, _)| t))
    }

    /// The band `ReplaceFaceRead::VertexAgreement` is decided at: ε and K·ε.
    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A marched section's end is no edge's end**: a plane a metre past
    /// either end of it has no root on it, where the same plane on a
    /// carrier that ends with its wall is the move past that end. A gap
    /// within ε is the end on both.
    #[test]
    fn a_marched_sections_end_bounds_no_edge() {
        let (tol, band) = (Tol::witness(), band());
        let spline = std::sync::Arc::new(segment());
        let read = |at: f64, marched| {
            corner_of_root(
                crate::offset_derive::plane_spline_root(
                    &across(at),
                    &spline,
                    crate::offset_derive::Sought::Beside(1.0),
                    band,
                ),
                (
                    VertexKey::default(),
                    EdgeKey::default(),
                    if marched {
                        Made::RunsPast
                    } else {
                        Made::Derived
                    },
                ),
                0.1,
                band,
                tol,
            )
        };
        for at in [1.0, -2.0] {
            let got = read(at, true);
            assert!(
                matches!(got, Ok(Err(CornerVerdict::NoRoot))),
                "{at}: {got:?}"
            );
        }
        assert!(matches!(
            read(1.0, false),
            Err(ReplaceFaceError::ReanchorPastCarrierEnd { .. })
        ));
        assert!(matches!(
            read(-2.0, false),
            Err(ReplaceFaceError::ReanchorCollapse { .. })
        ));
        for marched in [true, false] {
            let got = read(0.5 * band.zero(), marched);
            assert!(matches!(got, Ok(Ok((1.0, _)))), "{marched}: {got:?}");
        }
    }

    /// A plane past the end by a gap whose margin `ε − gap` is within
    /// the band's zero (a gap up to 2ε): the end is the corner.
    #[test]
    fn a_gap_inside_the_zero_band_takes_the_end() {
        let eps = band().zero();
        for gap in [eps * (1.0 - 1e-3), 2.0 * eps * (1.0 - 1e-3)] {
            for derived in [true, false] {
                let got = root(&across(gap), derived);
                assert!(
                    matches!(got, Ok(Ok(t)) if t == 1.0),
                    "derived {derived}: a gap of {gap:e} is coincident, got {got:?}"
                );
            }
        }
    }

    /// Just past 2ε the margin is in the band's escalation: the corner
    /// escalates by the predicate's name rather than taking the end.
    #[test]
    fn a_gap_just_past_the_zero_band_escalates() {
        let gap = 2.0 * band().zero() * (1.0 + 1e-3);
        let got = root(&across(gap), true);
        assert!(
            matches!(
                &got,
                Err(ReplaceFaceError::Escalated { source })
                    if source.predicate == crate::replace_face::ReplaceFaceRead::VertexAgreement.erased()
            ),
            "a gap of {gap:e} escalates, got {got:?}"
        );
    }

    /// Past the escalation (a gap over ε + K·ε) the end refuses with its
    /// gap.
    #[test]
    fn a_gap_past_the_escalation_band_refuses_with_it() {
        let gap = (band().zero() + band().escalate()) * (1.0 + 1e-3);
        for derived in [true, false] {
            let got = root(&across(gap), derived);
            assert!(
                matches!(got, Err(ReplaceFaceError::ReanchorPastCarrierEnd { gap: g, .. }) if g == gap),
                "derived {derived}: a gap of {gap:e} refuses, got {got:?}"
            );
        }
    }

    /// **A corner's root inside the carrier is a crossing the storing door
    /// admitted, at `f64` and at `Interval`.** The plane `x = −0.3` crosses
    /// the segment at `t = 0.7`. The ring composite proposes the crossing,
    /// the door admits it inside the bracket its walk closed on, and the
    /// corner stores the admitted parameter: at `f64` the root a bisection
    /// to adjacent scalars gives, its point on the plane; at `Interval` one
    /// number for the family, inside the same bracket. Its reach is the
    /// bracket's length, far inside the band's zero.
    ///
    /// The reach is pinned from both sides: at least the carrier's length
    /// over the one float step the bisection closed on, at most a few.
    ///
    /// Mutants: the door widening the enclosure by the band's zero (the
    /// reach is a band long), its length halved (the reach is under the
    /// step), or the root stored outside the door (no reach is handed
    /// on).
    #[test]
    fn a_corner_root_inside_the_carrier_is_admitted_through_the_crossing_door() {
        use crate::offset_derive::{SplineRoot, plane_spline_root};
        use geom_brep::curve_face::Candidates;
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let (tol, band) = (Tol::witness(), band());
        let spline = std::sync::Arc::new(segment());
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::clone(&spline));
        let plane = across(-0.3);
        let at_f64 = match plane_spline_root(
            &plane,
            &spline,
            crate::offset_derive::Sought::Beside(1.0),
            band,
        ) {
            Ok(Ok(SplineRoot::At(stored))) => stored,
            other => panic!("the plane crosses the segment inside: {other:?}"),
        };
        let (t, point, candidates) = at_f64.into_parts();
        let Candidates::Within(reach) = candidates else {
            panic!("a searched crossing is stored with its reach: {candidates:?}");
        };
        assert!(
            (t - 0.7).abs() <= 1e-15 && (point.x + 0.3).abs() <= 1e-15,
            "the root at 0.7, its point on the plane: {t} at {point:?}"
        );
        // The segment has unit speed: the bracket's length is its width.
        let step = t.next_up() - t;
        assert!(
            step <= metres_of(reach.along()) && metres_of(reach.along()) <= 4.0 * step,
            "the reach is the bracket's length, one to a few float steps of {step:e}: {:e}",
            metres_of(reach.along())
        );
        let stored = corner_of_root(
            plane_spline_root(
                &plane,
                &spline,
                crate::offset_derive::Sought::Beside(1.0),
                band,
            ),
            (VertexKey::default(), EdgeKey::default(), Made::Kept),
            0.1,
            band,
            tol,
        );
        assert!(
            matches!(stored, Ok(Ok((s, along))) if s.to_bits() == t.to_bits()
                && along == reach.along()),
            "the corner stores the admitted root with its reach: {stored:?}"
        );

        // At `Interval`, the same crossing door: the table's proposal
        // stored through the door (the lane is built at `f64` alone, so
        // `plane_spline_root` is not reached at `Interval`). What the
        // corner's half pins is that `corner_of_root` keeps the door's
        // parameter and reach as the door handed them on.
        let point = |x: f64| Interval::from_bounds(x, x);
        let carrier = carrier.fixture_at(geom_core::lift::Stated(&point));
        let plane = plane.fixture_at(geom_core::lift::Stated(&point));
        let span = geom_brep::curve_pair::Span::new(&carrier, (point(0.0), point(1.0)));
        let read = geom_brep::curve_face::cross(&span, &plane, band).expect("the crossing reads");
        let [meeting] = &read.meetings[..] else {
            panic!("one crossing at Interval: {:?}", read.meetings);
        };
        let at_interval = meeting
            .place
            .stored(&span, &plane, band)
            .expect("the door admits it at Interval");
        let (ti, _, candidates) = at_interval.into_parts();
        let Candidates::Within(reach_i) = candidates else {
            panic!("stored with its reach: {candidates:?}");
        };
        assert!(
            ti.lo().to_bits() == ti.hi().to_bits()
                && (ti.lo() - t).abs() <= metres_of(reach_i.along()) + metres_of(reach.along()),
            "one number, within the two reaches of the f64 root {t}: {ti:?}"
        );
        assert!(
            step <= metres_of(reach_i.along()) && metres_of(reach_i.along()) <= 4.0 * step,
            "a family of points spreads no further than the f64 bracket: {:e}",
            metres_of(reach_i.along())
        );
        let stored = corner_of_root(
            Ok(Ok(SplineRoot::At(at_interval))),
            (VertexKey::default(), EdgeKey::default(), Made::Kept),
            point(0.1),
            band,
            tol,
        );
        assert!(
            matches!(stored, Ok(Ok((s, along))) if s.lo().to_bits() == ti.lo().to_bits()
                && along == reach_i.along()),
            "the corner stores the admitted root at Interval: {stored:?}"
        );
    }

    /// **Review row (red at `d46e362660`): an edge lying in the moved
    /// plane is refused, never rooted at its end.** The segment lies in
    /// the plane `y = 0`. The crossing table refuses it with one window
    /// over the whole carrier, which `plane_spline_root` reads as "a
    /// window at an end" and answers `Short { near_gap: 0 }`, so the
    /// corner takes the carrier's end as the root. Before the root was a
    /// crossing this was `Unsupported("the edge lies in the moved
    /// plane")`.
    #[test]
    fn review_an_edge_lying_in_the_moved_plane_is_refused_not_rooted_at_its_end() {
        use crate::offset_derive::plane_spline_root;
        let spline = std::sync::Arc::new(segment());
        let lying = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
        };
        let root = plane_spline_root(
            &lying,
            &spline,
            crate::offset_derive::Sought::Beside(1.0),
            band(),
        );
        assert!(
            matches!(root, Ok(Err(CornerVerdict::Unsupported { .. }))),
            "a carrier in the plane has no root along it: {root:?}"
        );
        let corner = corner_of_root(
            plane_spline_root(
                &lying,
                &spline,
                crate::offset_derive::Sought::Beside(1.0),
                band(),
            ),
            (VertexKey::default(), EdgeKey::default(), Made::Kept),
            0.1,
            band(),
            Tol::witness(),
        );
        assert!(
            !matches!(corner, Ok(Ok(_))),
            "no corner is stored on an edge the plane holds whole: {corner:?}"
        );
    }

    /// **Review row (red at `d46e362660`): a transverse root a few ε
    /// inside the carrier's end is a root.** The plane `x = −kε` crosses
    /// the segment at `t = 1 − kε`, inside the carrier. The crossing
    /// table leaves a window at the end there (its end reading is in the
    /// band's gap), `plane_spline_root` answers `Short`, and the corner
    /// takes the end (k ≤ 2), escalates (2 < k ≲ 11), where the old root
    /// answered the crossing. An end-to-end body that moved with it:
    /// `sweep` `encl_curved_loft_shell`'s twisted loft, cap offset inward
    /// by 0.5ε to 8ε.
    #[test]
    fn review_a_root_a_few_eps_inside_the_carriers_end_is_a_root() {
        use crate::offset_derive::{SplineRoot, plane_spline_root};
        let spline = std::sync::Arc::new(segment());
        let eps = band().zero();
        for k in [1.5, 3.0, 5.0, 8.0] {
            let plane = across(-k * eps);
            let root = plane_spline_root(
                &plane,
                &spline,
                crate::offset_derive::Sought::Beside(1.0),
                band(),
            );
            let Ok(Ok(SplineRoot::At(stored))) = root else {
                panic!("k = {k}: the plane crosses the segment inside its end: {root:?}");
            };
            let (_, point, _) = stored.into_parts();
            assert!(
                (point.x + k * eps).abs() <= 0.5 * eps,
                "k = {k}: the root's point is on the plane, not the carrier's end: {point:?}"
            );
        }
    }

    /// **A root a few ε inside the carrier's end is carried past the end
    /// rule's window and admitted through the door, and the corner's ε
    /// reading decides it at the admitted value.** The plane `x = −kε`
    /// crosses the segment at `t = 1 − kε`:
    ///
    /// - k = 1.5, 3, 10: the crossing table leaves a window at the end
    ///   (the root's chord to it in the band's gap), which carries the
    ///   root its walk closed on. The corner stores it with its reach,
    ///   and its point is within ε of the plane at every candidate
    ///   ([`gap_within_eps_along`]).
    /// - k = 0.5: the walk reads the end as the meeting, stored at the
    ///   end's own parameter; k = 12: a meeting inside. Both as before.
    /// - At k = 3 the lanes' reader of the table still reads a refusal
    ///   (`boolean::reduce::beside_end_rows`).
    ///
    /// Mutant: the window's carried root dropped (the corner reads a
    /// short root and takes the end, or escalates).
    #[test]
    fn a_root_a_few_eps_inside_the_end_is_carried_past_the_end_window() {
        use crate::offset_derive::plane_spline_root;
        let (tol, band) = (Tol::witness(), band());
        let eps = band.zero();
        let spline = std::sync::Arc::new(segment());
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::clone(&spline));
        let stored = |k: f64| {
            corner_of_root(
                plane_spline_root(
                    &across(-k * eps),
                    &spline,
                    crate::offset_derive::Sought::Beside(1.0),
                    band,
                ),
                (VertexKey::default(), EdgeKey::default(), Made::Kept),
                0.1,
                band,
                tol,
            )
        };
        for k in [1.5, 3.0, 10.0] {
            let got = stored(k);
            let Ok(Ok((t, along))) = got else {
                panic!("k = {k}: the corner stores the carried root: {got:?}");
            };
            let point = carrier.eval(t);
            assert!(
                (t - (1.0 - k * eps)).abs() <= 1e-15 && metres_of(along) <= 4.0 * (t.next_up() - t),
                "k = {k}: the root at 1 − kε with its bracket's reach: {t} {along:?}"
            );
            assert!(
                matches!(
                    gap_within_eps_along((point.x + k * eps).abs(), along, tol, band),
                    Ok(true)
                ),
                "k = {k}: the admitted point is within ε of the plane at every candidate"
            );
        }
        assert!(
            matches!(stored(0.5), Ok(Ok((t, along))) if t.to_bits() == 1.0f64.to_bits() && along.is_none()),
            "k = 0.5: the end is the meeting: {:?}",
            stored(0.5)
        );
        assert!(
            matches!(stored(12.0), Ok(Ok((t, _))) if (t - (1.0 - 12.0 * eps)).abs() <= 1e-15),
            "k = 12: a meeting inside: {:?}",
            stored(12.0)
        );
        // A second reader of the same window, the lanes', still reads a
        // refusal there: `boolean::reduce::beside_end_rows`.
    }

    /// The three shapes of the delta review's finding B, against the
    /// plane z = 0, seed 1.0, ε the witness band's zero.
    fn b_shapes() -> Vec<(&'static str, geom::NurbsCurve3<f64>)> {
        use geom_core::spline::KnotVector;
        let eps = geom_core::Band::linear(geom_core::Tol::witness())
            .unwrap()
            .zero();
        let quad = |z: [f64; 3]| {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                vec![
                    geom_core::Point3::new(-1.0, 0.0, z[0]),
                    geom_core::Point3::new(0.0, 0.0, z[1]),
                    geom_core::Point3::new(1.0, 0.0, z[2]),
                ],
                vec![geom_core::Real::one(); 3],
            )
            .unwrap()
        };
        let a = 0.1;
        vec![
            ("touch", quad([a, -a, a])),
            (
                "two-below",
                quad([a - 10.0 * eps, -a - 10.0 * eps, a - 10.0 * eps]),
            ),
            ("off-5eps", quad([5.0 * eps, 5.0 * eps, 5.0 * eps])),
        ]
    }
    fn b_plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        }
    }

    /// **A corner whose root reads in the band**: the three shapes of PR
    /// 9200's delta review, against the plane `z = 0`, a quadratic touching
    /// it, one 10ε below a touch (two real roots the band does not part),
    /// and one 5ε off it along its length. The touch is one meeting and no
    /// crossing (`CornerVerdict::Graze`), and the crossing table reads
    /// the others in the band, the one below where it turns
    /// (`geom_brep::CompositeRead::Turn`) and the level one at its end
    /// (`geom_brep::CompositeRead::RootOn`): on a derived section each
    /// contributes no root; elsewhere the corner refuses naming its vertex
    /// (`CornerSection`, so the shell door names its face), and the
    /// refusal reads as a margin question where the band made it.
    #[test]
    fn a_root_read_in_the_band_is_passed_over_on_a_derived_section_and_refused_by_its_vertex_elsewhere()
     {
        let (tol, band) = (Tol::witness(), band());
        for (name, spline) in b_shapes() {
            let spline = std::sync::Arc::new(spline);
            let corner = |derived| {
                corner_of_root(
                    SectionLaneOf::root(
                        SectionLane::f64(),
                        &b_plane(),
                        &spline,
                        crate::offset_derive::Sought::Beside(1.0),
                        band,
                    ),
                    (
                        VertexKey::default(),
                        EdgeKey::default(),
                        if derived { Made::Derived } else { Made::Kept },
                    ),
                    0.1,
                    band,
                    tol,
                )
            };
            let read = if name == "off-5eps" {
                geom_brep::CompositeRead::RootOn
            } else {
                geom_brep::CompositeRead::Turn
            };
            let reads = |verdict: &CornerVerdict<f64>| match verdict {
                CornerVerdict::Undecided { source } => {
                    name != "touch" && source.predicate == read.erased()
                }
                CornerVerdict::Graze { .. } => name == "touch",
                _ => false,
            };
            assert!(
                matches!(corner(true), Ok(Err(verdict)) if reads(&verdict)),
                "{name}: a derived section passes it over: {:?}",
                corner(true)
            );
            let refused = corner(false);
            assert!(
                matches!(&refused, Err(ReplaceFaceError::CornerSection { verdict, .. })
                    if reads(verdict)),
                "{name}: any other section refuses the corner, naming its vertex: {refused:?}"
            );
            let Err(refused) = refused else {
                unreachable!()
            };
            assert_eq!(
                matches!(refused.refusal(), Ok(geom_core::ladder::Refusal::Margin(_))),
                name != "touch",
                "{name}: in the band it is a margin question, which a tighter ε decides"
            );
        }
    }

    /// **A fault is never passed over, on a derived section or not**, and
    /// a reading in the band is: on a derived section it contributes no
    /// root (`CornerVerdict::Undecided`), elsewhere it refuses the corner
    /// with it.
    ///
    /// Mutants: a fault passed over on a derived section; the band
    /// reading refused before `derived` is read.
    #[test]
    fn a_fault_is_never_passed_over_and_a_band_reading_is_on_a_derived_section() {
        let (tol, band) = (Tol::witness(), band());
        let corner = |root, derived| {
            corner_of_root(
                root,
                (
                    VertexKey::default(),
                    EdgeKey::default(),
                    if derived { Made::Derived } else { Made::Kept },
                ),
                0.1,
                band,
                tol,
            )
        };
        for derived in [true, false] {
            assert!(
                matches!(
                    corner(Ok(Err(CornerVerdict::Fault { what: "x" })), derived),
                    Err(ReplaceFaceError::CornerSection {
                        verdict: CornerVerdict::Fault { .. },
                        ..
                    })
                ),
                "derived {derived}: a fault refuses the corner"
            );
        }
        let diag = geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            geom_core::Margin::of(0.5e-9),
            Band::new(1e-10, 1e-9).unwrap(),
        )
        .map_err(geom_core::Escalation::erased)
        .unwrap_err();
        assert!(
            matches!(
                corner(Err(diag), true),
                Ok(Err(CornerVerdict::Undecided { .. }))
            ),
            "a derived section passes a band reading over"
        );
        assert!(
            matches!(
                corner(Err(diag), false),
                Err(ReplaceFaceError::CornerSection {
                    verdict: CornerVerdict::Undecided { .. },
                    ..
                })
            ),
            "any other section refuses the corner, naming its vertex"
        );
    }

    /// A cylinder, which the lane roots no spline against: a derived
    /// section passes it over with the lane's verdict, any other carrier
    /// refuses the corner with it.
    #[test]
    fn a_surface_the_lane_does_not_root_passes_a_derived_section_over() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        assert!(
            matches!(
                root(&cylinder, true),
                Ok(Err(CornerVerdict::Unsupported { .. }))
            ),
            "a derived section passes the cylinder over, got {:?}",
            root(&cylinder, true)
        );
        assert!(
            matches!(
                root(&cylinder, false),
                Err(ReplaceFaceError::CornerSection {
                    verdict: CornerVerdict::Unsupported { .. },
                    ..
                })
            ),
            "an untouched spline edge refuses the corner, got {:?}",
            root(&cylinder, false)
        );
    }
}

#[cfg(test)]
mod from_computed_rows {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use geom::NurbsCurve3;
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Real};

    use super::carrier_foot;
    use crate::revalue_pin::{Revalued, S, revalued};

    /// A carrier foot enters as a computed value: the lane's foot of a
    /// point the parameter moves along a spline segment at `Sym<f64>`
    /// does not re-value to the parameter `p0` measured, and neither does
    /// the residual its admission reads at the candidate (a steep foot's
    /// bracket is read at `f64` as real numbers, and logs no decision).
    #[test]
    fn a_carrier_foot_enters_as_computed() {
        let found = revalued([-0.25, -0.25 + 1.0e-3], |_, x| {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let segment = NurbsCurve3::new(
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                [Point3::new(-1.0, 0.0, 0.0), Point3::origin()]
                    .map(|p| p.map(S::from_f64))
                    .to_vec(),
                vec![geom_core::Real::one(); 2],
            )
            .unwrap();
            let point = Point3::new(x, S::from_f64(0.125), S::zero());
            let foot = geom_brep::SplineFoot::certified();
            let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            let found = carrier_foot(
                foot.carrier_foot(
                    &segment,
                    point,
                    S::from_f64(0.5),
                    band,
                    geom_core::tolerance::SESSION_BOX_EXTENT,
                ),
                &segment,
            )
            .unwrap();
            vec![found.t]
        });
        assert_eq!(
            found,
            Revalued {
                kept: 0,
                opaque: 2,
                laundered: 0,
            }
        );
    }

    /// A foot the domain clamp stops at an end is the carrier's held end
    /// knot: with the segment's upper end knot a variable and the point
    /// past that end, the foot re-values with the knot (`kept`) rather
    /// than entering as the lane's computed `f64` (`opaque`).
    #[test]
    fn a_clamped_carrier_foot_is_the_held_end_knot() {
        let found = revalued([1.0, 1.0 + 1.0e-3], |_, end_knot| {
            let two = core::num::NonZeroUsize::new(2).unwrap();
            let knots =
                geom_core::spline::Knots::new(vec![(S::from_f64(0.0), two), (end_knot, two)], 1)
                    .unwrap();
            let segment = NurbsCurve3::new(
                knots,
                [Point3::new(-1.0, 0.0, 0.0), Point3::origin()]
                    .map(|p| p.map(S::from_f64))
                    .to_vec(),
                vec![geom_core::Real::one(); 2],
            )
            .unwrap();
            let point = Point3::new(S::from_f64(5.0), S::from_f64(0.125), S::zero());
            let foot = geom_brep::SplineFoot::certified();
            let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            let found = carrier_foot(
                foot.carrier_foot(
                    &segment,
                    point,
                    S::from_f64(0.5),
                    band,
                    geom_core::tolerance::SESSION_BOX_EXTENT,
                ),
                &segment,
            )
            .unwrap();
            vec![found.t]
        });
        assert_eq!(
            found,
            Revalued {
                kept: 1,
                opaque: 0,
                laundered: 0,
            }
        );
    }
}

/// **`ReplaceFaceError`'s standing by row** ([`ReplaceFaceError::refusal`]):
/// a lane not built (row 2) is a limit, and an invalid input (row 1(a))
/// aborts.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod refusal_rows {
    use geom_core::ladder::{Aborts, Refusal};

    use super::ReplaceFaceError;
    use crate::entity::FaceKey;

    #[test]
    fn an_unbuilt_lane_is_a_limit_and_invalid_input_aborts() {
        let unbuilt = ReplaceFaceError::<f64>::ApproxLaneUnsupported {
            face: FaceKey::default(),
            scalar: "f64",
        };
        assert_eq!(unbuilt.refusal(), Ok(Refusal::Limit));
        assert_eq!(ReplaceFaceError::<f64>::EmptyGroup.refusal(), Err(Aborts));
    }

    /// **A corner past the range is two finite points whose distance is
    /// not** (`corner_beyond_range`): points at the top of the range a
    /// half-range apart in each coordinate are past it; a point of no
    /// number is poison, which the gap's decision escalates, and is not
    /// told as past the range; two near points are not. Red with the
    /// finiteness test dropped.
    #[test]
    fn a_corner_past_the_range_is_finite_points_an_overflow_apart() {
        use crate::entity::VertexKey;
        use geom_core::Point3;
        let v = VertexKey::default();
        let (top, low) = (
            Point3::new(1.7e308, 1.7e308, 0.0),
            Point3::new(-1e308, -1e308, 0.0),
        );
        assert!(matches!(
            super::corner_beyond_range(v, [(top, low)]),
            Err(ReplaceFaceError::VertexBeyondRange { .. })
        ));
        let poison = Point3::new(f64::NAN, 0.0, 0.0);
        let unbounded = Point3::new(f64::INFINITY, 0.0, 0.0);
        for (what, pair) in [
            ("a point of no number", (poison, top)),
            ("an infinite point", (unbounded, top)),
            (
                "two near points",
                (Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 1e-9, 0.0)),
            ),
        ] {
            assert!(super::corner_beyond_range(v, [pair]).is_ok(), "{what}");
        }
    }

    /// **An over-range offset is a limit** (DESIGN `[sizes]` Q6): a
    /// corner past the range, an offset radius past it, and a section's
    /// size past it are limits, a section's zero size aborts as its own
    /// standing does, and every other offset or section refusal still
    /// aborts. A corner's path stands by its section, and its return whose
    /// pieces ran out is open. Red with a delegated arm dropped.
    #[test]
    fn an_over_range_offset_is_a_limit() {
        use crate::entity::{EdgeKey, VertexKey};
        use crate::offset_derive::{CornerVerdict, SectionVerdict};
        use geom::SurfaceKind;
        let past = || geom_core::Size::new(f64::INFINITY).unwrap_err();
        let zero = || geom_core::Size::new(0.0_f64).unwrap_err();
        let offset = |error| ReplaceFaceError::<f64>::Offset {
            face: FaceKey::default(),
            error,
        };
        let section = |verdict| ReplaceFaceError::<f64>::EdgeSection {
            edge: EdgeKey::default(),
            kind: SurfaceKind::Sphere,
            other_kind: SurfaceKind::Plane,
            verdict,
        };
        let corner = |verdict| ReplaceFaceError::<f64>::CornerSection {
            vertex: VertexKey::default(),
            edge: EdgeKey::default(),
            verdict,
        };
        let size = |refusal| {
            section(SectionVerdict::Closed(geom_brep::SectionError::Size {
                what: "a row's circle",
                refusal,
            }))
        };
        for (what, refused, standing) in [
            (
                "a corner past the range",
                ReplaceFaceError::<f64>::VertexBeyondRange {
                    vertex: VertexKey::default(),
                },
                Ok(Refusal::Limit),
            ),
            (
                "an offset radius past the range",
                offset(geom_brep::OffsetError::RadiusBeyondRange {
                    kind: SurfaceKind::Sphere,
                    refusal: past(),
                }),
                Ok(Refusal::Limit),
            ),
            (
                "an offset radius at its floor",
                offset(geom_brep::OffsetError::RadiusFloor {
                    kind: SurfaceKind::Sphere,
                    realized: 0.0,
                }),
                Err(Aborts),
            ),
            (
                "a section's size past the range",
                size(past()),
                Ok(Refusal::Limit),
            ),
            ("a section's size at zero", size(zero()), Err(Aborts)),
            (
                "a section with no branch",
                section(SectionVerdict::NoBranch),
                Err(Aborts),
            ),
            (
                "a corner's path whose section ran out",
                corner(CornerVerdict::PathUnread {
                    why: Box::new(SectionVerdict::Ssi(geom_brep::SsiError::CellBudget {
                        budget: 1,
                    })),
                }),
                Ok(Refusal::Unsettled),
            ),
            (
                "a corner's path with no branch",
                corner(CornerVerdict::PathUnread {
                    why: Box::new(SectionVerdict::NoBranch),
                }),
                Err(Aborts),
            ),
            (
                "a corner's return whose pieces ran out",
                corner(CornerVerdict::ReturnUnread {
                    spent: geom_core::work::Allowed::fixed(crate::offset_derive::RETURN_PIECES)
                        .ran_out(1),
                }),
                Ok(Refusal::Unsettled),
            ),
        ] {
            assert_eq!(refused.refusal(), standing, "{what}");
        }
    }

    /// **An uncovered edge stands by its cause**: a poisoned net, a datum
    /// that is not finite, a non-finite end and a carrier refusal mixing
    /// classes abort as stored-data faults; only an unbounded locus is a
    /// limit. Red against one standing for every cause.
    #[test]
    fn an_uncovered_edge_stands_by_its_cause() {
        use geom::cover::{Covered, Entity, Lattice, Uncovered, Unknown};

        use crate::cover::EdgeUncovered;
        let curve = Entity::Curve(geom::CurveKind::Nurbs);
        let carrier = |what: Unknown| EdgeUncovered::Carrier(Uncovered::new(curve, what));
        let refused = |what: Unknown| -> Covered<f64> { Err(Uncovered::new(curve, what)) };
        let Err(mixed) = refused(Unknown::Unbounded).meet(refused(Unknown::PoisonedNet)) else {
            unreachable!("two refusals meet in a refusal")
        };
        for (what, source, want) in [
            ("a poisoned net", carrier(Unknown::PoisonedNet), Err(Aborts)),
            (
                "a non-finite datum",
                carrier(Unknown::NonFinite),
                Err(Aborts),
            ),
            ("a non-finite end", EdgeUncovered::Ends, Err(Aborts)),
            (
                "a mixed refusal",
                EdgeUncovered::Carrier(mixed),
                Err(Aborts),
            ),
            (
                "an unbounded locus",
                carrier(Unknown::Unbounded),
                Ok(Refusal::Limit),
            ),
        ] {
            let error = ReplaceFaceError::<f64>::EdgeUncovered {
                edge: crate::entity::EdgeKey::default(),
                source,
            };
            assert_eq!(error.refusal(), want, "{what}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod corner_rows {
    use geom_core::{Band, Point3, Tol};

    use super::{corner_apart, gaps_apart};

    /// A corner whose first pair is in band and whose next pair is a unit
    /// apart disagrees: the pair past ε answers past the pair in band.
    #[test]
    fn a_pair_past_eps_answers_past_a_pair_in_band() {
        let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
        // A gap between ε and the band's edge, found by reading the rung
        // itself over a fine geometric sweep (the file reads ε once).
        let in_band = (0..2000)
            .map(|k| 1e-14 * 1.01f64.powi(k))
            .find(|&g| gaps_apart([(g, None)], tol, band).is_err())
            .expect("some gap between ε and its band's edge reads in band");
        let points = [
            (Point3::new(0.0, 0.0, 0.0), None),
            (Point3::new(in_band, 0.0, 0.0), None),
            (Point3::new(0.0, 1.0, 0.0), None),
        ];
        assert_eq!(corner_apart(&points, tol, band).ok(), Some(Some(1.0)));
    }

    /// **A gap that is no finite number is kept, not decided, with a
    /// reach as without one**: an infinite gap, or one past the range,
    /// read for every candidate within a reach of ε.
    ///
    /// Mutant: the reach's readings taken past the ladder's funnel (an
    /// infinite gap reads definitely past ε).
    #[test]
    fn a_gap_that_is_no_number_is_kept_with_a_reach_as_without() {
        use super::{gap_within_eps_along, within_eps_along};
        let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
        for gap in [f64::INFINITY, f64::MAX * 2.0, f64::NAN] {
            for along in [None, Some(geom_core::solved::Reach::metres(band.zero()))] {
                assert!(
                    within_eps_along(gap, along, tol, band).is_err(),
                    "gap {gap:e}, reach {along:?}: kept"
                );
                assert!(
                    matches!(
                        gap_within_eps_along(gap, along, tol, band),
                        Err(super::ReplaceFaceError::Escalated { .. })
                    ),
                    "gap {gap:e}, reach {along:?}: escalated, never past"
                );
            }
        }
    }

    /// **A corner decides for every candidate within its crossing's
    /// reach.** Two points half ε apart, one a stored crossing whose
    /// bracket reaches `r` along. With no reach they are one point. With
    /// a reach of 4ε, some candidate stands within ε and some past it:
    /// the pair straddles, and escalates under `ReplaceFaceRead::VertexAgreement`.
    /// With a reach of a quarter ε, every candidate is within. Two points
    /// 20ε apart with a reach of 4ε are past ε at every candidate. The
    /// test door's enclosure states the reach: the composite closes a
    /// transverse crossing on adjacent scalars today.
    ///
    /// Mutant: the reach dropped from the reading (the straddle reads
    /// within).
    #[test]
    fn a_pair_is_read_for_every_candidate_within_its_reach() {
        use geom_core::solved::{Checked, decide_admit};
        let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
        let eps = band.zero();
        // A crossing's reach, as the door hands it on.
        let reach = |along: f64| {
            let held = geom_core::test_support::enclosure((0.5, 0.5), along);
            let (admitted, ()) = decide_admit::<f64, ()>(
                geom_core::test_support::StandIn::Reading,
                0.5,
                &held,
                band,
                |_| Checked {
                    residual: geom_core::Margin::of(0.0),
                    witness: (),
                },
            )
            .unwrap();
            admitted.into_parts().1.along()
        };
        let pair = |gap: f64, along| {
            corner_apart(
                &[
                    (Point3::new(0.0, 0.0, 0.0), None),
                    (Point3::new(gap, 0.0, 0.0), along),
                ],
                tol,
                band,
            )
        };
        assert_eq!(
            pair(0.5 * eps, None).ok(),
            Some(None),
            "no reach: one point"
        );
        assert_eq!(
            pair(0.5 * eps, reach(0.25 * eps)).ok(),
            Some(None),
            "every candidate within ε"
        );
        let straddle = pair(0.5 * eps, reach(4.0 * eps));
        assert!(
            matches!(&straddle, Err(d) if d.predicate == crate::replace_face::ReplaceFaceRead::VertexAgreement.erased()),
            "some candidate within ε and some past it: {straddle:?}"
        );
        assert!(
            matches!(pair(20.0 * eps, reach(4.0 * eps)), Ok(Some(_))),
            "past ε at every candidate"
        );
    }

    /// **A gap keeps to ε up to 2ε, and does not from ε and the band's
    /// escalation on**, with no reach, under a small one and at an enclosure;
    /// one between is undecided. Red where the claim is read against another
    /// bound than ε.
    #[test]
    fn a_gap_keeps_to_eps_up_to_two_and_not_past_the_bands_edge() {
        use super::within_eps_along;
        use geom_core::solved::Reach;
        use geom_core::{Decide, Interval, Real as _};
        fn reads<T: Decide>(at: impl Fn(f64) -> T) {
            let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
            let (eps, past) = (band.zero(), band.zero() + band.escalate());
            for reach in [None, Some(Reach::metres(1e-3 * eps))] {
                let read = |gap: f64| within_eps_along(at(gap), reach, tol, band).ok();
                for (gap, want) in [
                    (0.0, Some(true)),
                    (1.99 * eps, Some(true)),
                    (2.01 * eps, None),
                    (0.99 * past, None),
                    (1.01 * past, Some(false)),
                    (1e3 * past, Some(false)),
                ] {
                    assert_eq!(read(gap), want, "{gap:e} under {reach:?}");
                }
            }
        }
        reads::<f64>(|x| x);
        reads(Interval::from_f64);
    }

    /// **A corner's disagreement under a reach is final where every gap within
    /// it is between ε and the band's edge, and split where one is not**: a gap
    /// of half ε within three of it may stand past ε, and within one it does
    /// not. A gap of four is in between wherever it is drawn within one, and
    /// within three it may be drawn within ε. Red where every refusal is final,
    /// and where none is.
    #[test]
    fn a_gap_within_eps_is_split_for_its_reach_and_one_between_is_a_sliver() {
        use super::within_eps_along;
        use geom_core::solved::Reach;
        use geom_core::{Interval, Real as _};
        let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
        let eps = band.zero();
        let read = |gap: f64, reach: f64| {
            let reach = Some(Reach::metres(reach * eps));
            within_eps_along(Interval::from_f64(gap * eps), reach, tol, band)
                .map_err(|d| d.terminal_sliver)
        };
        assert_eq!(read(0.5, 3.0), Err(false));
        assert_eq!(read(0.5, 1.0), Ok(true));
        assert_eq!(read(4.0, 1.0), Err(true));
        assert_eq!(read(4.0, 3.0), Err(false));
    }

    /// **Two ends of a corner's reach that are decided apart are its
    /// straddle**, at `f64` and at an enclosure: past ε at the farthest
    /// candidate, and at the nearest in the zero band, or within ε by more
    /// than the band. Each escalates with the two ends for its
    /// margin, the lower first. Red where the ends are handed to the straddle
    /// the other way round, which panics.
    #[test]
    fn a_pairs_ends_decided_apart_are_its_straddle() {
        use super::{ReplaceFaceRead, within_eps_along};
        use geom_core::solved::Reach;
        use geom_core::{Decide, ErrorTextReading, Interval, Real as _};
        fn parts<T: Decide>(gap: T, reach: f64, (lo, hi): (f64, f64)) {
            let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
            let got = within_eps_along(gap, Some(Reach::metres(reach)), tol, band);
            let Err(diag) = got else {
                unreachable!("the ends part: {got:?}")
            };
            assert_eq!(diag.predicate, ReplaceFaceRead::VertexAgreement.erased());
            let told = diag.margin.diagnostic_f64_for_error_text();
            let ErrorTextReading::Enclosure { lo: l, hi: h } = told else {
                unreachable!("a straddle holds both ends: {told:?}")
            };
            let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * hi.abs().max(lo.abs());
            assert!(
                near(l, lo) && near(h, hi),
                "[{l:e}, {h:e}], owed [{lo:e}, {hi:e}]"
            );
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let (eps, past) = (band.zero(), band.escalate());
        // The nearest within ε by half of it; and past the band on its side.
        let half = 0.5 * past + eps;
        for (gap, reach) in [(half + 0.5 * eps, half), (0.5 * eps, 3.0 * past)] {
            let ends = (eps - gap - reach, eps - gap + reach);
            assert!(ends.0 <= -past, "past ε at the farthest: {ends:?}");
            assert!(ends.1.abs() <= eps || ends.1 >= past, "decided: {ends:?}");
            parts(gap, reach, ends);
            parts(Interval::from_f64(gap), reach, ends);
        }
    }
}

/// **A moved circle's radius is decided as the sum the image stores.**
/// Each row's mutant is `moved_radius` answering `Ok(Some(size))`
/// undecided, under which the row panics in `Circle::new`.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod moved_radius_rows {
    use geom::{Curve3, Surface};
    use geom_brep::Nappe;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};

    use super::{Unmoved, transport_curve};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn frame_at(z: f64) -> geom::Frame<f64> {
        geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x())
    }

    /// The moved radius of the circle of `radius` at height `z` about
    /// the z axis: `Ok(Some(_))` its image's, `Err(Some(Collapses))`
    /// decided not positive, `Err(Some(Beyond))` decided positive and no
    /// size, `Err(None)` escalated.
    fn moved_at<T: Decide>(
        old: &Surface<T>,
        d: T,
        radius: T,
        z: T,
    ) -> Result<Option<T>, Option<Unmoved>> {
        let (zero, one) = (T::zero(), T::one());
        let circle = Curve3::circle(
            Point3::new(zero, zero, z),
            Vec3::new(zero, zero, one),
            geom_core::Size::fixture(radius),
            Vec3::new(one, zero, zero),
        );
        let mid = Point3::new(zero - radius, zero, z);
        transport_curve(old, Nappe::Opening, d, &circle, mid, band())
            .map(|image| {
                image.map(|(c, _)| match c {
                    Curve3::Circle(c) => c.radius(),
                    other => panic!("a circle's image is a circle: {other:?}"),
                })
            })
            .map_err(|e| match e {
                Unmoved::Collapses => Some(Unmoved::Collapses),
                Unmoved::Beyond(refusal) => Some(Unmoved::Beyond(refusal)),
                Unmoved::Escalated(_) => None,
            })
    }

    const COLLAPSES: Result<Option<f64>, Option<Unmoved>> = Err(Some(Unmoved::Collapses));
    const ESCALATES: Result<Option<f64>, Option<Unmoved>> = Err(None);

    fn moved(
        old: &Surface<f64>,
        d: f64,
        radius: f64,
        z: f64,
    ) -> Result<Option<f64>, Option<Unmoved>> {
        moved_at(old, d, radius, z)
    }

    /// Whether a move refused as past the range: decided positive, and
    /// no size because unbounded.
    fn beyond<T>(got: &Result<Option<T>, Option<Unmoved>>) -> bool {
        matches!(
            got,
            Err(Some(Unmoved::Beyond(
                geom_core::SizeRefusal::Unbounded { .. }
            )))
        )
    }

    /// [`moved_at`] at `Interval`, every operand a point: whether the
    /// image refuses as past the range.
    fn beyond_at_interval(old: &Surface<f64>, d: f64, radius: f64, z: f64) -> bool {
        let iv = Interval::from_f64;
        beyond(&moved_at(
            &old.fixture_at(geom_core::lift::Stated(&iv)),
            iv(d),
            iv(radius),
            iv(z),
        ))
    }

    /// A stored circle whose radius is not its cylinder's: the surface's
    /// floor decides `1 − 0.75`, the image stores `0.5 − 0.75`.
    #[test]
    fn a_cylinder_circle_past_its_own_collapse_has_no_image() {
        let cylinder = Surface::Cylinder {
            frame: frame_at(0.0),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        assert_eq!(
            moved(&cylinder, -0.75, 0.5, 0.0),
            COLLAPSES,
            "decided not positive"
        );
        assert_eq!(
            moved(&cylinder, 0.25, 1.0, 0.0),
            Ok(Some(1.25)),
            "the control"
        );
        let got = moved(&cylinder, f64::INFINITY, 1.0, 0.0);
        assert!(beyond(&got), "no finite radius: {got:?}");
        assert_eq!(
            moved(&cylinder, f64::NAN, 1.0, 0.0),
            ESCALATES,
            "a NaN distance escalates at the pose decision"
        );
    }

    /// The homothety's ratio `(R + d)/R` overflows at a finite `d` that
    /// the floor passes: the moved radius is decided positive and is no
    /// size, a limit (`Unmoved::Beyond`, Q6), and no longer an
    /// escalation.
    ///
    /// Mutant: `moved_radius` deciding its pose after the mint (the mint's
    /// refusal first) reads red on the collapse rows, a decided negative
    /// sum refused as `Beyond(Negative)`.
    #[test]
    fn a_sphere_circle_moved_past_the_float_range_refuses_past_the_range() {
        let sphere = Surface::Sphere {
            frame: frame_at(0.0),
            radius: geom::Radius::fixture(1e-3, geom_core::Tol::witness()),
        };
        let got = moved(&sphere, 1e306, 1e-3, 0.0);
        assert!(beyond(&got), "the ratio overflows: {got:?}");
        let got = moved(&sphere, f64::INFINITY, 1e-3, 0.0);
        assert!(beyond(&got), "an infinite move: {got:?}");
        assert_eq!(
            moved(&sphere, 1e-3, 1e-3, 0.0),
            Ok(Some(2e-3)),
            "the control"
        );
    }

    /// **A cone parallel moved onto the apex collapses** (claim 3's zero
    /// on the cone arm): the 45° cone's parallel of radius 1 at height 1
    /// stands `√2` down the slant, and a move by `−√2` takes it to the
    /// apex, where `ReplaceFaceRead::MovedRadius` decides its magnitude `Zero`
    /// before the mint reads it; a move by `−1` is the control.
    #[test]
    fn a_cone_parallel_moved_onto_the_apex_collapses() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame_at(0.0),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        assert_eq!(
            moved(&cone, -core::f64::consts::SQRT_2, 1.0, 1.0),
            COLLAPSES,
            "onto the apex"
        );
        let got = moved(&cone, -1.0, 1.0, 1.0);
        assert!(
            matches!(got, Ok(Some(r)) if (r - (1.0 - core::f64::consts::FRAC_1_SQRT_2)).abs() < 1e-15),
            "the control: {got:?}"
        );
    }

    /// **A cone's parallel moves to one circle wherever its cone is
    /// held**: out along the wall's normal, by `d·cos α` in radius and
    /// `−d·sin α` in height, on a wall down to a tenth of a micron a meter
    /// off its axis.
    #[test]
    fn a_cone_parallel_moves_alike_wherever_its_cone_is_held() {
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = geom::ConeSlope::fixture(k);
            let circle = |h: f64| {
                let radius = geom::Radius::fixture(1.0 + k * h, geom_core::Tol::witness());
                geom::Cone::at_circle(frame_at(h), radius, slope)
            };
            let rim = Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            );
            // The moved radius is read off a slant from the apex.
            let far = 1e-15 + 8.0 * f64::EPSILON / k;
            for cone in [
                geom::Cone::at_apex(frame_at(-1.0 / k), slope),
                circle(0.0),
                circle(0.5),
            ] {
                let (surface, mid) = (Surface::Cone(cone), Point3::new(-1.0, 0.0, 0.0));
                for d in [0.05, -0.3] {
                    let got = transport_curve(&surface, Nappe::Opening, d, &rim, mid, band());
                    let Ok(Some((Curve3::Circle(got), _))) = got else {
                        panic!("k = {k:e}, d = {d}: a circle's image, {got:?}")
                    };
                    let (sin, cos) = slope.sin_cos();
                    let want = Curve3::circle(
                        Point3::new(0.0, 0.0, -d * sin),
                        Vec3::unit_z(),
                        geom_core::Size::fixture(1.0 + d * cos),
                        Vec3::unit_x(),
                    );
                    let got = Curve3::Circle(got);
                    let off = got.eval(0.4).distance(want.eval(0.4));
                    assert!(
                        off <= far,
                        "k = {k:e}, d = {d}, {:?}: {off:e} off",
                        cone.hold()
                    );
                }
            }
        }
    }

    /// A torus parallel moves by `d·cos v` from its own stored radius:
    /// the outer equator by `d`, the inner by `−d`, the top circle not
    /// at all; a parallel stored inside the inner equator collapses
    /// before the tube's ring does.
    #[test]
    fn a_torus_parallel_moves_from_its_own_radius() {
        let torus = Surface::Torus {
            frame: frame_at(0.0),
            ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
        };
        assert_eq!(
            moved(&torus, 0.125, 1.25, 0.0),
            Ok(Some(1.375)),
            "outer equator"
        );
        assert_eq!(
            moved(&torus, 0.125, 0.75, 0.0),
            Ok(Some(0.625)),
            "inner equator"
        );
        assert_eq!(moved(&torus, 0.125, 1.0, 0.25), Ok(Some(1.0)), "top circle");
        // `cos v = (0.25 − 1)/0.25 = −3`: off the torus, and `0.25 − 3·0.125 < 0`.
        assert_eq!(
            moved(&torus, 0.125, 0.25, 0.0),
            COLLAPSES,
            "decided not positive"
        );
    }

    /// A parallel near the axis moves from its own radius, not from
    /// `R + (r + d)·cos v`, whose `R` cancels against the `R` inside
    /// `cos v = (ρ − R)/r` and leaves its rounding in a size thirty
    /// times smaller. The expected value is the exact
    /// `ρ + d·(ρ − 1)/0.99` correctly rounded.
    ///
    /// Mutant: the arm re-posed as `R + (r + d)·cos v` reads 39 ulps
    /// off; the re-pose reads within 2.
    #[test]
    fn a_parallel_near_the_axis_keeps_its_own_radius() {
        let torus = Surface::Torus {
            frame: frame_at(0.0),
            ring: geom::RingTorus::fixture(1.0, 0.99, geom_core::Tol::witness()),
        };
        let (radius, d) = (0.063, 0.038);
        let cos_v: f64 = (radius - 1.0) / 0.99;
        let z = 0.99 * (1.0 - cos_v * cos_v).sqrt();
        let expected = 0.027_034_343_434_343_435_f64;
        let got = moved(&torus, d, radius, z).unwrap().unwrap();
        let ulps = got.to_bits().abs_diff(expected.to_bits());
        assert!(ulps <= 2, "{got:e} against {expected:e}: {ulps} ulps");
    }

    /// **At `Interval` a size past the float range has an infinite
    /// upper end** (`[MAX, ∞]` from the sum), whose own width is not
    /// poison: each arm decides it positive and its mint refuses it as
    /// unbounded (`Unmoved::Beyond`), where a read of `is_finite_length`
    /// would pass it.
    ///
    /// Mutant: the mint's finiteness read switched to `is_finite_length`
    /// (geom-core's own mutant row) builds a circle at `[MAX, ∞]` here.
    #[test]
    fn a_size_past_the_float_range_refuses_past_the_range_at_interval() {
        let max = f64::MAX;
        let cylinder = Surface::Cylinder {
            frame: frame_at(0.0),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        assert!(beyond_at_interval(&cylinder, max, 1.0, 0.0), "cylinder");
        let sphere = Surface::Sphere {
            frame: frame_at(0.0),
            radius: geom::Radius::fixture(1e-3, geom_core::Tol::witness()),
        };
        assert!(beyond_at_interval(&sphere, 1e306, 1e-3, 0.0), "sphere");
        let torus = Surface::Torus {
            frame: frame_at(0.0),
            ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
        };
        assert!(beyond_at_interval(&torus, max, 1.25, 0.0), "torus parallel");
        // A parallel of the 45° cone at height 1: radius 1.
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame_at(0.0),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        assert!(beyond_at_interval(&cone, max, 1.0, 1.0), "cone parallel");
        let iv = Interval::from_f64;
        let control = moved_at(
            &cylinder.fixture_at(geom_core::lift::Stated(&iv)),
            iv(0.25),
            iv(1.0),
            iv(0.0),
        );
        assert!(
            matches!(control, Ok(Some(r)) if r.lo() <= 1.25 && 1.25 <= r.hi()),
            "the control: {control:?}"
        );
    }
}

/// **An extracted row's span is its lift's corners** ([`iso_row_span`],
/// [`iso_image_row`]'s reading): on a chart whose `u` domain is
/// `[0.4, 1.7]`, a whole-side row's span is `(0.4, 1.7)` as points at
/// both scalars, lifted a period or not, where its own map's ends round
/// or have width; an end with no corner is the map's value.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]
mod iso_row_span_rows {
    use super::iso_row_span;
    use crate::joint::{Deck, Winding};
    use crate::pcurves::{ChartPeriods, Lift, LiftedRow};
    use geom::Surface;
    use geom_brep::Pcurve;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Decide, Interval, Point3, Real};

    /// The bilinear patch over `[lo, hi] × [0, 1]`.
    fn patch<T: Decide>(lo: f64, hi: f64) -> Surface<T> {
        let ku = KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec();
        let net = geom::NurbsSurface::new(ku, kv, control, vec![1.0; 4]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(net.fixture_at(T::from_f64)))
    }

    /// A span neither of whose ends is zero or a literal.
    fn span<T: Real>() -> (T, T) {
        (
            T::from_f64(0.1) + T::from_f64(0.2),
            T::from_f64(1.2) + T::one(),
        )
    }

    fn row<T: Decide>(v: f64, (u0, u1): (f64, f64)) -> LiftedRow<T> {
        let f = T::from_f64;
        LiftedRow::stated_for_tests(Pcurve::iso_row(f(v), (f(u0), f(u1)), span()), span(), true)
    }

    fn column<T: Decide>(u: f64, (v0, v1): (f64, f64)) -> LiftedRow<T> {
        let f = T::from_f64;
        LiftedRow::stated_for_tests(
            Pcurve::iso_column(f(u), (f(v0), f(v1)), span()),
            span(),
            true,
        )
    }

    fn closed() -> Option<Winding> {
        Some(Winding {
            deck: Deck::IDENTITY,
        })
    }

    /// The span [`super::iso_image_row`] reads for row `i` of `lift`,
    /// whose stored image is `stored`, as two brackets. A macro: the body
    /// reads brackets of a deciding scalar, and names no compound bound
    /// to do it.
    macro_rules! read {
        ($lift:expr, $i:expr, $stored:expr, $periods:expr) => {{
            let line = $stored.held_line().unwrap().line;
            let (a, b) = iso_row_span(line, $stored, span(), $lift.stored_corners($i, $periods));
            [(a.lo(), a.hi()), (b.lo(), b.hi())]
        }};
    }

    /// Red under `iso_row_span` reading the image's own ends where the
    /// lift reads a corner (the span is then the map's values: with width
    /// at `Interval`),
    /// and under `Lift::stored_corners` un-moving the neighbour's moved
    /// value (the lifted row's far end is `1.7000000000000002`).
    #[test]
    fn a_whole_side_rows_span_is_its_domain_and_a_cut_is_the_maps_value() {
        macro_rules! at {
            ($t:ty, $scalar:expr, $map_has_width:expr) => {{
                let scalar: &str = $scalar;
                let (lo, hi) = (0.4, 1.7);
                let surface = patch::<$t>(lo, hi);
                let periods = ChartPeriods::stated(&surface);
                let whole = [(lo, lo), (hi, hi)];
                // The image's own ends, through its map: what the corner
                // replaces. At `Interval` enclosures with width, never the
                // domain's ends as points (at `f64` they may round onto
                // them, on this span they do).
                let bottom = row::<$t>(0.0, (lo, hi));
                let stored = bottom.image.stored_form().clone();
                let (t0, t1) = span::<$t>();
                let own = [stored.eval(t0).x, stored.eval(t1).x].map(|x| (x.lo(), x.hi()));
                if $map_has_width {
                    assert_eq!(
                        own.map(|(lo, hi)| lo < hi),
                        [true, true],
                        "{scalar}: the map's own ends over a computed span have width: {own:?}"
                    );
                }
                // Unmoved.
                let plain = Lift::stated_for_tests(
                    vec![
                        bottom.clone(),
                        column::<$t>(hi, (0.0, 1.0)),
                        row::<$t>(1.0, (hi, lo)),
                        column::<$t>(lo, (1.0, 0.0)),
                    ],
                    closed(),
                );
                assert_eq!(
                    read!(&plain, 0, &stored, periods),
                    whole,
                    "{scalar}: a whole-side row spans its domain"
                );
                // Lifted one period, between the seam's column moved once
                // and moved twice.
                let moved = |r: LiftedRow<$t>, k: i32| {
                    let deck = Deck {
                        u: k,
                        v: 0,
                        twin: false,
                    };
                    let image = deck
                        .apply(r.image.stored_form(), &surface, periods)
                        .unwrap();
                    let mut out = r.moved_for_tests(deck);
                    out.image = geom_brep::LiftedImage::from(image);
                    out
                };
                let lifted = Lift::stated_for_tests(
                    vec![
                        moved(bottom.clone(), 1),
                        moved(column::<$t>(lo, (0.0, 1.0)), 2),
                        moved(row::<$t>(1.0, (hi, lo)), 1),
                        moved(column::<$t>(lo, (1.0, 0.0)), 1),
                    ],
                    closed(),
                );
                assert_eq!(
                    read!(&lifted, 0, &stored, periods),
                    whole,
                    "{scalar}: lifted one period, the row still spans its stored domain"
                );
                // A cut: the first piece's far end is its own map's value.
                let mid = t0 + (t1 - t0) / <$t>::from_f64(2.0);
                let cut = Lift::stated_for_tests(
                    vec![
                        bottom.clone().piece_for_tests((t0, mid)),
                        bottom.piece_for_tests((mid, t1)),
                        column::<$t>(hi, (0.0, 1.0)),
                        row::<$t>(1.0, (hi, lo)),
                        column::<$t>(lo, (1.0, 0.0)),
                    ],
                    closed(),
                );
                let line = stored.held_line().unwrap().line;
                let (a, b) = iso_row_span(line, &stored, (t0, mid), cut.stored_corners(0, periods));
                let at_cut = stored.eval(mid).x;
                assert_eq!(
                    [(a.lo(), a.hi()), (b.lo(), b.hi())],
                    [whole[0], (at_cut.lo(), at_cut.hi())],
                    "{scalar}: a piece's corner is exact and its cut is the map's value"
                );
                // No lift at all: both ends through the map.
                let (a, b) = iso_row_span(line, &stored, (t0, t1), [None, None]);
                assert_eq!(
                    [(a.lo(), a.hi()), (b.lo(), b.hi())],
                    own,
                    "{scalar}: with no corner read, the image's own values"
                );
            }};
        }
        at!(f64, "f64", false);
        at!(Interval, "Interval", true);
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::unwrap_used)]
mod cone_v_range_rows {
    use geom::{Conic, Curve3};
    use geom_core::exact::Expansion;
    use geom_core::{Point3, UnitVec3, Vec3};

    use super::cone_v_range;

    fn arr(v: Vec3<f64>) -> [f64; 3] {
        [v.x, v.y, v.z]
    }

    /// `e / c` to well past an ulp: one rounded quotient and the
    /// remainder's correction, read exactly ([`Expansion`]).
    fn quotient(e: &Expansion, c: f64) -> (f64, f64) {
        let r = e.estimate() / c;
        let mut rest = e.clone();
        rest.add_expansion(&Expansion::product(r, c).negated());
        (r, rest.estimate() / c)
    }

    /// The exact `(lo, hi)` of `(P(θ) − apex)·axis / cos α` over the
    /// whole turn of an ellipse held at its vertex anchor (phase
    /// `(1, 0)`), from its stored numbers: the anchor's height
    /// `H = (anchor − apex)·axis − p` with `p = a·(u·axis)`,
    /// `q = b·(v·axis)`, and the swing `√(p² + q²)` refined once past its
    /// rounding. Each end as a rounded value and its correction.
    fn truth(
        e: &geom::Ellipse<f64>,
        apex: Point3<f64>,
        axis: Vec3<f64>,
        cos_a: f64,
    ) -> [(f64, f64); 2] {
        let (a, b) = e.semi_axes();
        let anchor = e.point_at(0.0);
        let p = Expansion::dot(arr(e.plane_basis().0), arr(axis)).scaled(a);
        let q = Expansion::dot(arr(e.plane_basis().1), arr(axis)).scaled(b);
        let mut h = Expansion::difference_dot(
            [anchor.x, anchor.y, anchor.z],
            [apex.x, apex.y, apex.z],
            arr(axis),
        );
        h.add_expansion(&p.negated());
        let mut square = p.times(&p);
        square.add_expansion(&q.times(&q));
        let s0 = square.estimate().sqrt();
        let mut rest = square.clone();
        rest.add_expansion(&Expansion::product(s0, s0).negated());
        let ds = rest.estimate() / (2.0 * s0);
        [-1.0, 1.0].map(|sign| {
            let mut end = h.clone();
            end.add(sign * s0);
            end.add(sign * ds);
            quotient(&end, cos_a)
        })
    }

    /// **A cone's `v`-window over an arc-held ellipse is read from its
    /// stored point**, within 2 ulp of the window its stored numbers
    /// state, on tilted ellipses held at their vertex (the form
    /// `plane_cone_section`'s `TiltedEllipse` is minted in), semi-axes
    /// from 1e2 to 6e6. Read about the derived centre, as the door once
    /// was, the second fixture misses by 4.8 ulp: red if the door goes
    /// back to `frame()`.
    #[test]
    fn a_cone_v_window_over_an_arc_held_ellipse_is_the_stored_numbers() {
        let apex = Point3::new(0.25, -0.5, 1.0);
        let axis = UnitVec3::along(Vec3::new(0.2, -0.1, 1.0));
        let frame = geom::Frame::new(apex, axis.get(), axis.get().orthonormal_basis().0);
        let cone = geom::Cone::at_apex(frame, geom::ConeSlope::fixture(0.75));
        let cos_a = cone.slope().cos();
        for (i, (a, b, at)) in [
            (3.7e3, 1.1e3, Point3::new(1.0e4, -3.0e3, 2.0e3)),
            (1.9e5, 4.0e4, Point3::new(-2.0e5, 1.0e5, 7.0e4)),
            (7.3e1, 3.3e1, Point3::new(4.0e2, 9.0e1, -3.0e2)),
            (6.1e6, 5.9e6, Point3::new(3.0e6, -1.0e7, 4.0e6)),
        ]
        .into_iter()
        .enumerate()
        {
            let n = Vec3::new(0.3, 0.1 * i as f64, 1.0);
            let toward = Vec3::new(1.0, -0.2, 0.1 * i as f64).reject_from(n);
            let carrier = Curve3::ellipse_anchored(
                at,
                n,
                toward,
                (geom_core::Size::fixture(a), geom_core::Size::fixture(b)),
            )
            .unwrap();
            let Curve3::Ellipse(e) = carrier else {
                panic!("an ellipse")
            };
            let got = cone_v_range(&carrier, 0.0, 1.0, &cone);
            let want = truth(&e, apex, axis.get(), cos_a);
            for (g, (r, c)) in [got.0, got.1].into_iter().zip(want) {
                let ulps = ((g - r) - c).abs() / (r.abs() * f64::EPSILON);
                assert!(
                    ulps <= 2.0,
                    "fixture {i}: {ulps} ulp from the stored numbers"
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "replace_face_question_rows.rs"]
mod question_rows;
