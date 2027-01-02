//! Closed-form flux/area for the curved M2 surfaces, over every loop
//! of a face, holes included ([`curved_face_loops`]): cylinder,
//! cone and torus faces by their chart Green forms at the face, and
//! sphere faces bounded by circle arcs at their anchors, or by
//! Gauss–Bonnet where they are as wide as the radius (see [`super`]
//! module docs for the formulation and the stored-data discipline). A
//! spheroid's face is read on the sphere it is a stretch of
//! ([`spheroid`]).
//!
//! **Not everything public here serves that lane, and neither door may
//! be cited by it.** This module hosts two structural predicates beside
//! the flux arms: [`require_iso_rectangle`], the shape door, and
//! [`require_one_chart_branch`], the BRANCH door. No crate's lane
//! cites them now (`mesh` reads a face's domain through the lift). The
//! flux lane reads no chart extent on the sphere and measures a
//! pole-crossing arc EXACTLY (rows of
//! `geom-brep/tests/cert1_sphere_polar.rs`), so citing the branch door
//! from [`curved_face`] or from `mass_properties` would retract those
//! rows.
//!
//! Classification vocabulary: a boundary edge of a revolution surface
//! is a **rim** (iso-`v` circle about the surface axis — carrier axis
//! parallel or antiparallel to the surface axis) or a **meridian**
//! (iso-`u`: an axial/generator line, a great circle through the
//! sphere's poles, or a torus minor circle — carrier axis
//! perpendicular to the surface axis). Every decision goes through the
//! crate's recording funnel with a `props_*` predicate name; a
//! definite-nonzero consistency residual or an out-of-inventory shape
//! is a typed [`PropsError`].

use geom::Curve3;
use geom::Surface;
use geom_core::period::{Exact, Extent, NotForward, TurnRate, TurnRows};
use geom_core::{
    AxisFoot, Band, Decide, Decided, Indeterminate, InfSpeed, Lever, LeveredUnitError, Margin,
    Point3, Real, RigidMotion, Sign, UnitDirection, UnitVec3, UnitVec3Error, Vec3,
};

use super::closure::{
    self, ChartLoop, EdgeTurn, Joint, pick, turn_about, turn_arms, turn_less_sine, turn_over,
};
use super::feet::{RimFeet, second_order};
use super::{
    FaceAnchor, FaceContribution, LoopEdge, PropsCheck, PropsError, cone_shape, loop_vector_area,
};
use crate::dihedral::{decide, decide_reported};
use crate::implicit::cone_offset;
use crate::pcurve_cache::{BranchMiss, IsoFamily, Period, Ruling, ruling_miss};
use geom_core::NonzeroSign;

mod spheroid;
use geom_core::ladder::{Answering, Climb, Rung, climb, climb_agreeing, climb_any};
pub(super) use spheroid::{
    mean_to_the_pole as spheroid_mean_to_the_pole, whole_mean as spheroid_whole_mean,
};
pub use spheroid::{reads_by_quadrature, spheroid_face_rounds};

geom_core::decisions! {
    /// What a torus face's closed form reads of its boundary.
    pub enum TorusFaceRead {
        /// Two pieces of one split edge abut.
        PiecesMeet,
        /// How many turns a rim's tube angle is from the loop's
        /// running one.
        LiftTurns,
        /// A junction is at an apex of a spindle's sheet.
        SheetApexJunction,
        /// Which way a loop turns as it passes an apex.
        SheetApexTurn,
    }
}

geom_core::decisions! {
    /// What a seam region's cover census reads of its faces' areas.
    pub enum RegionClaimRead {
        /// Which side of a whole count of surfaces a face's area lies.
        ClaimSide,
        /// Which side of a whole count of surfaces the faces' areas lie
        /// together.
        RegionSide,
    }
}

geom_core::decisions! {
    /// What a sphere face's closed form reads of its boundary.
    pub enum SphereFaceRead {
        /// The outer loop holds an area.
        LoopArea,
        /// A hole holds an area.
        HoleArea,
        /// A circle's axis passes through the sphere's centre.
        CircleOn,
        /// A circle lies at the sphere's radius.
        CircleFit,
        /// An arc's span runs forward.
        ArcSpanForward,
        /// An arc's span is at most a turn.
        ArcSpanWinding,
        /// Two arcs of a loop meet.
        LoopClosed,
        /// One of a junction's two arcs reaches past the other's
        /// ends.
        LoopCuspReach,
        /// A junction's two arcs part beyond the vertex they share.
        LoopCusp,
        /// A junction does not turn straight back.
        LoopTurn,
        /// The side whose area the face claims.
        FaceArea,
        /// A region's cover count is one a tiled region can have.
        RegionCoverUntiled,
        /// How many times a region's members cover the sphere.
        RegionCover,
        /// A point stands off an arc's circle.
        PoleCircle,
        /// A point stands off an arc's axis, so its foot on the
        /// circle is one.
        PoleOffAxis,
        /// A point's foot on an arc's circle lies in the arc.
        PoleOnArc,
        /// The side of a loop a pole lies on.
        PoleWinding,
        /// Where a pole stands to a loop, asked of the loop's arcs and
        /// winding together: Positive on its right, Negative on its left,
        /// Zero on it.
        PoleSide,
        /// Some arc of a seam region's members holds a pole, asked of the
        /// arcs together.
        PoleHeld,
        /// A pole's turning about a loop is past a half turn.
        PoleTurning,
        /// An arc is a whole circle.
        PoleArcFull,
        /// Two arcs of a spheroid face that share no vertex stand apart.
        EdgesApart,
    }
}

geom_core::decisions! {
    /// What the read of a cone face reads of its boundary.
    pub enum ConeFaceRead {
        /// The apex lies inside a generator's span.
        Apex,
        /// A loop through the apex sweeps some azimuth.
        ApexLoopNet,
        /// A loop through the apex sweeps at most a turn.
        ApexLoopSweep,
        /// The side the loops' area encodes.
        AreaSide,
        /// Which nappe the boundary lies on.
        Nappe,
        /// A circle's plane is square to the axis.
        CircleTilt,
        /// A circle's centre is on the axis.
        CircleOffAxis,
        /// An ellipse arc keeps to one nappe.
        EllipseNappe,
        /// An ellipse arc lies on the cone over its whole span.
        EllipseOnCone,
        /// Which way the loops that bound a ringed face wind.
        OuterSide,
        /// The apex's vertices of a pinched loop are one point.
        ApexVertices,
        /// A vertex of one lobe stands clear of the others'.
        ApexLobeVertex,
        /// Two lobes at the apex lie apart.
        ApexLobes,
        /// The side a lobe's area encodes.
        ApexLobeSide,
        /// A loop passes no vertex twice.
        LoopVertex,
        /// Two passes of a vertex are the two sides of a cut.
        LoopVertexSheet,
        /// A ring stands clear of the apex.
        RingOffApex,
        /// A loop's vertex stands clear of the apex.
        LoopOffApex,
        /// An arc runs with or against the azimuth.
        ArcSense,
        /// The side of its half turn an arc's azimuth lies on.
        ArcTurn,
        /// A boundary of rims alone has an extent, or its apex is its
        /// other end.
        RimOnlyExtent,
        /// A rim closes about the apex.
        RimOnlyClosed,
        /// Two pieces of a rim meet.
        RimOnlyJoin,
    }
}

geom_core::decisions! {
    /// Whether a circle on a cylinder's boundary is a rim of it.
    pub enum CylinderFaceRead {
        /// The circle's plane is square to the axis.
        CircleTilt,
        /// The circle's centre is on the axis.
        CircleOffAxis,
    }
}

geom_core::decisions! {
    /// What a closed form reads of a meridian: a ruling, or a circle
    /// whose plane holds the surface's axis.
    pub enum MeridianRead {
        /// A line is a generator of the cone, before its apex is
        /// looked for.
        Apex,
        /// A meridian's span has no pole inside it.
        Pole,
        /// A line lies on the surface over its span.
        OnSurface,
        /// A line on a cylinder is a ruling.
        Axial,
        /// A line on a cone is a generator.
        Generator,
        /// The meridian's span runs forward.
        SpanForward,
        /// The meridian's span is at most a turn.
        SpanWinding,
        /// A circle on a sphere is a great circle.
        Great,
        /// A circle on a torus is a circle of its tube.
        Fit,
        /// A tube circle's plane holds the torus's axis.
        Plane,
        /// Two pieces of one meridian abut.
        PiecesMeet,
        /// The rejoined pieces' span runs forward.
        PiecesForward,
        /// The rejoined pieces' span is at most a turn.
        PiecesWinding,
        /// The torus's axis has a length to be read as a direction.
        TorusAxis,
        /// The tube's centre stands off the torus's axis.
        Radial,
        /// The meridian runs with or against the tube angle.
        Orient,
    }
}

geom_core::decisions! {
    /// What a closed form reads of a rim: a circle about the surface's
    /// axis.
    pub enum RimRead {
        /// The circle's axis is parallel to the surface's.
        AxisParallel,
        /// The circle's centre is on the surface's axis.
        CenterOnAxis,
        /// The rim sits at one of the face's two extreme levels.
        Level,
        /// The side of the rim the face lies on.
        Side,
        /// A circle square to no ruling lies on the cylinder, at four
        /// of its points.
        Fit,
        /// The rim's span runs forward.
        SpanForward,
        /// The rim's span is at most a turn.
        SpanWinding,
    }
}

geom_core::decisions! {
    /// What every curved face's closed form reads of its boundary.
    pub enum FaceRead {
        /// An edge lies on its face's surface, at its farthest over
        /// nine points.
        CarrierOnSurface,
        /// A circle is a rim or a meridian.
        CircleAxisClass,
        /// The face has an extent.
        Extent,
        /// The side the loops' area on the chart encodes.
        AreaSide,
        /// Which way a hole winds.
        RingWinding,
        /// An ellipse arc's span runs forward.
        EllipseSpanForward,
        /// An ellipse arc's span is at most a turn.
        EllipseSpanWinding,
        /// An ellipse arc's two bounds decide its turn apart.
        EllipseSpanWindingStraddle,
    }
}

/// The flux and area of a curved face from its **outer** loop:
/// [`curved_face_loops`] over that one loop. `band` is the run's
/// linear band, built once at operation entry.
///
/// `sense` is the face's orientation BIT (`topo::Face::sense`): `true`
/// where the surface's chart normal already points out of the
/// material, `false` where the face reverses it. It is
/// **deliberately not applied to every term**: `A⃗` and every chart
/// Green form are recovered from the face's STORED LOOP TRAVERSAL,
/// which the interior-left rule already ties to the outward normal —
/// `revert` reverses loops and flips `sense` together, so signing
/// those terms by the sense as well would double-count and negate the
/// volume twice. `sense` is consumed by the two closed surfaces: the sphere
/// ([`sphere_face`]), whose area, and whose radial term where it reads
/// one, are read against the outward normal the bit gives, after
/// [`sphere_loop_side`] has held the bit against the boundary; and the ring
/// torus ([`torus_face`]), whose loops encode no side, so that the bit says
/// whether a face is what they bound or the rest of it.
///
/// # Errors
///
/// [`PropsError`] — unimplemented kinds, out-of-inventory boundary
/// shapes, definite consistency failures, escalated classifications.
pub fn curved_face<T: Decide>(
    surface: &Surface<T>,
    outer: &[LoopEdge<T>],
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    curved_face_loops(surface, &[outer], sense, band)
}

/// The material side a curved face's **boundary traversal** encodes —
/// [`boundary_material_sign`]'s answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSign {
    /// The boundary encodes the side: `Sign::Positive` ⇔ the stored
    /// traversal places the material where a `sense: true` face's
    /// outward normal (`+chart_normal`) claims. Definite
    /// (`Positive`/`Negative`) by construction: every factor is a
    /// definite `classify` outcome — the `Zero` arms refuse typed
    /// before a sign is minted.
    Encoded(Sign),
    /// The boundary does not encode the side, so the face's bit is its
    /// one encoding and nothing cross-checks it — the documented
    /// residual of the curved sense gate. Two one-loop sphere faces
    /// answer this ([`sphere_loop_side`]):
    ///
    /// * one with both chart poles on its loop (a lune, a hemisphere
    ///   split at its poles), whose loop bounds the face and its
    ///   complement alike with neither holding a pole. Tier 3 reads
    ///   such a face through the region it forms with its seam
    ///   siblings, the faces of its surface it reaches across shared
    ///   edges, where that region's boundary encodes one
    ///   ([`sphere_region_material_sign`]). A region whose boundary
    ///   carries both poles stays unread: for a region of one face that
    ///   is no defect, as the flipped bit describes the complement,
    ///   another valid body;
    ///   and, the same answer by the band rather than by the geometry,
    ///   one each of whose poles is off its loop but within the
    ///   ambiguity band of an arc of it, so neither is read, though the
    ///   face may hold neither;
    /// * one whose loop has a pole off it on EACH side, neither at a tip
    ///   the face holds (a rim-only cap or a tilted cap holding a pole).
    ///   Under either sense such a face holds a pole that is not its
    ///   vertex, which breaks the rule that a chart singularity inside a
    ///   face is a vertex of it; the reading carries nothing about the
    ///   bit, and tier 3's chart-singularity check, not the side reader,
    ///   is what refuses the face ([`crate::chart_singularity`]). A
    ///   wrap-tip cap, whose loop's chart image drops the tip at its
    ///   pole, is read: it holds that pole and not the other
    ///   ([`boundary_material_sign_holding`]).
    Unencoded,
}

/// The flux derivations' material-side sign, factored public (M6-6):
/// which side of the chart normal the face's **stored loop traversal**
/// says the material lies on — the boundary's own encoding of the
/// orientation fact `Face::sense` (M5 S10) also encodes. Tier 3's
/// curved check-6 arm compares the two encodings. Over the outer loop
/// alone; [`boundary_material_sign_loops`] takes a face's rings too,
/// and is where each kind's reading is stated.
///
/// # Errors
///
/// [`PropsError`] exactly as the flux lanes: unimplemented kinds
/// (NURBS), out-of-inventory boundary shapes (including conic-trimmed
/// faces the quadrature lane owns), escalated classifications,
/// degenerate faces. Gating callers MUST treat an error as exempt,
/// never as disagreement (the check-7 posture).
pub fn boundary_material_sign<T: Decide>(
    surface: &Surface<T>,
    outer: &[LoopEdge<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    boundary_material_sign_loops(surface, &[outer], band)
}

/// [`boundary_material_sign`] over a face's outer loop AND its rings,
/// read per kind off the quantity that kind's flux integrates:
///
/// - **cylinder**: the sign of the chart Green form's area
///   ([`cylinder_chart`]), every loop included, metered as a mean width
///   (`FaceRead::AreaSide`), and a spindle sheet's as its chart's
///   ([`sheet_material_sign`]);
/// - **torus**: none. It is closed both ways and has no singular point, so
///   its loops bound a face on either side of them, and what is read of its
///   faces' bits is how often they claim it
///   ([`super::quad::region_cover_by_area`]);
/// - **cone**: the sign of its area against the chart normal, from the
///   axial vector area its flux reads ([`cone_material_sign`],
///   `ConeFaceRead::AreaSide`);
/// - **spheroid**: its sphere's, which the stretch between them keeps, for
///   loops of any plane sections ([`spheroid`]);
/// - **sphere**: [`sphere_loop_side`] — the sign of the Gauss–Bonnet
///   area for a face with holes, the pole-free side of the loop for a
///   one-loop face.
///
/// None rests on an iso-rectangle premise: a notched or ringed face
/// encodes its side as a rectangle does. A face whose loops' chart
/// images dropped tips reads its side with them
/// ([`boundary_material_sign_holding`]).
///
/// # Errors
///
/// As [`boundary_material_sign`].
pub fn boundary_material_sign_loops<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    boundary_material_sign_holding(surface, loops, &[], band)
}

/// [`boundary_material_sign_loops`] of a face that holds the points
/// `held`: the stored points of the tips its loops' chart images drop
/// (`topo::surface_boundary::tips`), each a wrap edge's tip and so, on a
/// valid body, a chart singularity of the face. A tip bounds nothing, so
/// its spur leaves the image, but the face holds it, and it is the datum
/// of the face's side (DESIGN `[topology.tiers]`, one region per face).
/// A one-loop sphere face lies on the side of its loop that holds its
/// own singular vertices and not the others ([`pole_free_side`]). A cone
/// face's reading already holds its apex wherever its loops wind it, and
/// a cylinder or torus has no singular point, so `held` enters no other
/// kind's reading.
///
/// # Errors
///
/// As [`boundary_material_sign`].
pub fn boundary_material_sign_holding<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    if !loops.iter().any(|l| crate::chart_image::bounds_area(l)) {
        // An empty chart image encodes no side: on a closed surface the
        // face is the whole of it, signed by its bit alone
        // ([`whole_surface`]); elsewhere it bounds nothing.
        return match closed_surface(surface)? {
            Some(_) => Ok(MaterialSign::Unencoded),
            None => Err(PropsError::DegenerateFace),
        };
    }
    match *surface {
        Surface::Plane { .. } => Err(PropsError::Defect {
            what: "boundary_material_sign called on a plane (planar orientation is the \
                   check-6 Newell winding, not a props derivation)",
        }),
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            cylinder_material_sign(origin, axis, radius.get(), loops, band)
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            cone_material_sign(surface, apex, axis, slope, loops, band)
        }
        Surface::Sphere { frame, radius, .. } => {
            let (center, axis) = (frame.origin(), frame.axis());
            sphere_loop_side(
                center,
                radius.get(),
                SphereMetre::OWN,
                crate::uniform_curvature_arm(surface),
                axis,
                loops,
                held,
                band,
            )
        }
        Surface::Torus { .. } => Ok(MaterialSign::Unencoded),
        // A spindle sheet is the torus's parametrisation with a signed
        // major radius, so it reads the torus's chart.
        Surface::Spindle { frame, sheet, .. } => {
            let (major_radius, minor_radius) = sheet.radii();
            let (center, axis) = (frame.origin(), frame.axis_unit());
            sheet_material_sign(
                center,
                axis,
                (major_radius, minor_radius),
                crate::uniform_curvature_arm(surface),
                loops,
                held,
                band,
            )
        }
        Surface::EllipticCylinder { frame, section } => {
            super::elliptic::material_sign(surface, &frame, section, loops, band)
        }
        Surface::Spheroid { frame, radii } => {
            spheroid::Stretch::of(frame, radii).side(surface, loops, held, band)
        }
        // As `curved_face_loops`: no closed form for a spline or for an
        // offset description over one.
        Surface::Nurbs(_) | Surface::Approx(_) => Err(PropsError::Unimplemented),
    }
}

/// **The iso-rectangle SHAPE door** — *is this curved face's domain an
/// iso-parameter rectangle?* — answered by the S58 single-home
/// predicate (`require_rims_at_extremes`, decided as `RimRead::Level`)
/// and its sense-free companion (`unanimous_rim_side`: the rims all
/// encode one material side), on top of the same per-kind boundary
/// classification the flux lane and [`boundary_material_sign`] parse
/// with, and by nothing else: no flux, no area, and no material side
/// DERIVED for the face — the second predicate asks the rims to agree
/// with each other, which takes no `Face::sense` and answers nothing
/// about where the material is. A consumer whose own lane rests on
/// the premise cites this door itself rather than inheriting the
/// refusal transitively through a mass-properties call (no crate's
/// lane cites it now: `mesh` reads a face's domain through the lift):
/// no consumer keeps a transitive
/// floor, so when the certified-quadrature lane learns notched
/// domains, each door's line changes visibly instead of a floor
/// silently vanishing.
///
/// **What it decides, per kind.** The boundary parse certifies every
/// edge's CARRIER as a rim (a coaxial iso-`v` circle, incident on the
/// surface) or a meridian carrier (an axial line, a generator through
/// the apex, a great circle through the poles, a minor circle in an
/// axial plane) — a carrier that is neither refuses there, on every
/// kind (an oblique sphere section on `RimRead::AxisParallel`, a
/// torus Villarceau circle on `RimRead::Fit`) — and the predicate
/// then requires
/// every rim to sit at one of the face's two extreme levels: the
/// cylinder's, cone's and sphere's from `min_max` over every level the
/// parse touched (the sphere's with each meridian arc's span-derived
/// pole extremes folded in; a spheroid's is its sphere's, each edge
/// first carried there, `spheroid`), the torus's from its anchor
/// meridian's stored span. One home and one band: the margins are `RimArms`-
/// levered through the same named decides as the flux lane
/// (`FaceRead::CircleAxisClass`, `RimRead::Fit`,
/// `props_cylinder_circle_*` and `props_cone_circle_*`,
/// `RimRead::AxisParallel`, `RimRead::CenterOnAxis`, the
/// `props_meridian_*` decides, `RimRead::Level`), so a
/// `NotIsoRectangle` from here carries the `what` the flux lane would
/// report for the same face.
///
/// **Carrier membership is not arc membership; this door decides the
/// former and [`require_one_chart_branch`] decides the latter** (issue
/// 1571). A certified meridian CARRIER can carry an arc that leaves
/// one chart meridian: a great circle contains both poles, so a sphere
/// meridian arc may cross a pole mid-edge, where the chart's `u` jumps
/// by π; a generator is a line through the apex, so a cone generator
/// segment may run through it. This parse folds the singularity into
/// the face's extent (the closed form is right about the area) and
/// says nothing about the arc's chart image — deliberately, because
/// the flux lane must keep measuring such a face. A consumer whose
/// walk assumes each edge stays on one iso curve — `mesh`'s — no
/// longer inherits that premise: it cites the branch door beside this
/// one, and gets it.
///
/// **It inherits the extent derivations, and says so.** The door
/// decides shape from rim structure against the extremes each kind
/// derives; where a derivation mis-read the extent, the answer would
/// be a false "not at an extreme", not a shape verdict. Each kind
/// derives its extremes from spans certification bounded per edge:
/// the linear kinds' are `min_max` over endpoint levels, the sphere's
/// fold each arc's pole extremes in (after re-deciding the arc's span
/// against those bounds, `MeridianRead::SpanForward` and
/// `MeridianRead::SpanWinding`, inside the pole helper), and the
/// torus's is its anchor meridian's whole stored span — the pieces of a split edge folded
/// into that meridian first, under the same per-edge invariants
/// re-decided on the span the fold reconstructs
/// ([`fold_torus_meridians`]). What no derivation sees is a meridian
/// an importer states as several edges on one curve entity: those
/// carry no split lineage, stay several meridians, and the torus
/// refuses the far rim by `RimRead::Level`.
///
/// **A rimless sphere band is a chart rectangle and PASSES.** A lune
/// between two meridians is `[u0, u1] × [−π/2, π/2]` whatever
/// `u1 − u0` is; the predicate is vacuous on it (no rim to place) and
/// this door says so.
///
/// **The flux lane does not ask this door's question on the sphere.**
/// [`sphere_face`] reads any loop of circles, with no chart, so a
/// face this door refuses can still measure, and a face it admits is
/// measured by a formula that does not rest on it. The door's sphere
/// arm serves `mesh`'s walk alone. It cannot tell the L-shaped
/// complement of a half-cap from the half-cap — one rim at an extreme
/// either way, and the door takes no sense bit — and `mesh` walks the
/// boundary it is given, which bounds the L-shaped face itself. What
/// the door DOES take is the sense-free residue of the side question —
/// every rim encodes the same side ([`unanimous_rim_side`], via
/// [`linear_rims_at_extremes`]) — which catches a multi-rim
/// contradiction without a bit.
///
/// **A zero-extent face PASSES too.** Two rims at one level joined by
/// zero-length meridians have every rim at an extreme (`lo == hi`);
/// the flux lane refuses `DegenerateFace` at its own `require_extent`
/// first. Extent is not a shape question — a degenerate rectangle is a
/// rectangle — so this door does not ask it: a consumer that cannot
/// mesh a zero-area face refuses it on its own terms (the walk's and
/// the CDT's), and one that can is not told otherwise by a shape
/// predicate. The unanimity companion is vacuous there for the same
/// reason ([`linear_rims_at_extremes`]): with no extreme to sit at, no
/// rim encodes a side for another to contradict. Pinned beside the
/// lune in `tests/r2_mesh7_door_probes`.
///
/// **A plane is not its question.** A planar face's loop is arbitrary
/// by design (rings, polygons, splines); asked anyway, this refuses
/// typed exactly as [`curved_face`] does, rather than answer "yes" for
/// a domain no chart rectangle describes.
///
/// # Errors
///
/// [`PropsError::NotIsoRectangle`] naming the failed structural
/// expectation, and [`PropsError::Unimplemented`] for a NURBS carrier or
/// surface: each a verdict that the face is no iso-rectangle of this
/// inventory; [`PropsError::Escalated`] when a
/// classification lands in the ambiguity band (escalate, never guess);
/// [`PropsError::OffSurface`] and [`PropsError::SpanUncertified`] where
/// the stored boundary contradicts its own surface or its certification.
///
/// **There is no recourse lane for a genuinely notched iso domain, and
/// a line here used to say there was.** It named the certified
/// quadrature; `topo::props`' per-face dispatch routes structurally,
/// on the carrier KIND — only an `Ellipse`/`Nurbs`-trimmed boundary or
/// a spline chart enters `quad(…)` — so an iso-bounded face refused by
/// the closed form is refused, final, with no enclosure to fall back
/// to. D2 addendum row 2 (valid input, lane not built) is still the
/// classification; what it costs is the whole answer, not a `pad > 0`.
/// The recourse a caller has is to STATE the face as iso-rectangles:
/// split the notch out with a meridian, which is what the three-face
/// sphere does where the two-face one cannot be measured at all.
pub fn require_iso_rectangle<T: Decide>(
    surface: &Surface<T>,
    outer: &[LoopEdge<T>],
    band: Band,
) -> Result<(), PropsError> {
    iso_rectangle_sides(surface, outer, band).map(|_| ())
}

/// **[`require_iso_rectangle`], answering what it decided**: on a pass,
/// each edge of `outer`'s iso family in loop order, as the parse
/// certified it — a meridian (`U`) or a rim (`V`). A consumer that walks
/// the rectangle reads this answer rather than classifying the carriers
/// again, so the face's sides are decided once, here.
///
/// # Errors
///
/// As [`require_iso_rectangle`].
pub fn iso_rectangle_sides<T: Decide>(
    surface: &Surface<T>,
    outer: &[LoopEdge<T>],
    band: Band,
) -> Result<Vec<IsoFamily>, PropsError> {
    if let Some(chart) = IsoChart::of(surface) {
        for e in outer {
            chart.admits(e, band)?;
        }
    }
    match *surface {
        Surface::Plane { .. } => Err(PropsError::Defect {
            what: "require_iso_rectangle called on a plane (a planar loop is not a chart rectangle)",
        }),
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            let level_from = cylinder_anchor(&[outer])
                .map_err(|_| empty_boundary())?
                .lever;
            let record = CylinderRecord::stored(origin, axis, radius.get());
            let b = cylinder_boundary(record, level_from, outer, &record.edges(outer), band)?;
            linear_rims_at_extremes(&b, band)?;
            Ok(b.sides)
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            let b = cone_boundary(apex, axis, slope, outer, band)?;
            linear_rims_at_extremes(&b, band)?;
            Ok(b.sides)
        }
        Surface::Sphere { frame, radius, .. } => {
            let (center, axis) = (frame.origin(), frame.axis_unit());
            let b = sphere_boundary(
                center,
                radius.get(),
                SphereMetre::OWN,
                crate::uniform_curvature_arm(surface),
                axis,
                outer,
                band,
            )?;
            linear_rims_at_extremes(&b, band)?;
            Ok(b.sides)
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis_unit());
            let tube_arm = crate::uniform_curvature_arm(surface);
            let p = torus_parse(
                center,
                axis.get(),
                major_radius,
                minor_radius,
                tube_arm,
                outer,
                band,
            )?;
            torus_rims_at_extremes(&p, center, axis, major_radius, minor_radius, tube_arm, band)?;
            Ok(p.sides)
        }
        Surface::Spheroid { frame, radii } => spheroid::Stretch::of(frame, radii)
            .carried(&[outer], &[], band)?
            .iso_sides(band),
        // As `curved_face`: no rim inventory for a spline or for an
        // offset description over one.
        Surface::EllipticCylinder { .. } => Err(PropsError::KindUnbuilt {
            kind: surface.kind(),
        }),
        Surface::Nurbs(_) | Surface::Approx(_) => Err(PropsError::Unimplemented),
    }
}

/// **The carrier kinds each iso parse reads**, and the refusal every
/// other kind gets: a line or a circle on a cylinder or a cone
/// ([`RuledChart`]), a circle on a sphere or a torus ([`RoundChart`];
/// a spindle reads as a torus). Each family's `read` is the one home of
/// its parses' carrier match and of [`require_iso_rectangle`]'s first
/// pass, which asks it of every edge before any parse decides anything,
/// so a face carrying a carrier of no iso kind is decided no rectangle
/// wherever its loop starts, rather than escalating on an earlier edge
/// in band. A read answers the carrier in the family's own type, so a
/// parse matches only the kinds it reads.
///
/// **The refusal.**
///
/// - A kind that lies on such a surface (an ellipse on a cylinder or a
///   cone, a curved cut; a spiric on a torus) is outside the inventory:
///   [`PropsError::NotIsoRectangle`], or [`PropsError::Unimplemented`]
///   for a spline or a periodic curve, which no parse has a reading of
///   whatever it lies on.
/// - A kind that lies on no such surface (a line or an ellipse on a
///   sphere or a torus, whose plane sections are circles or no conic; a
///   spiric off its torus) is data that contradicts itself unless it is
///   within band of the surface. That is decided on the refusing path,
///   by the edge's greatest distance from the surface over nine points
///   of its span ([`off_surface_or`]).
#[derive(Clone, Copy)]
enum IsoChart<T: Real> {
    Ruled(RuledChart<T>),
    Round(RoundChart<T>),
}

/// The cylinder and the cone: generators (lines) and rims (circles).
#[derive(Clone, Copy)]
enum RuledChart<T: Real> {
    Cylinder(CylinderRecord<T>),
    Cone {
        apex: Point3<T>,
        axis: Vec3<T>,
        sin_a: T,
        cos_a: T,
    },
}

/// The sphere and the torus: rims and meridians, every one a circle.
#[derive(Clone, Copy)]
enum RoundChart<T: Real> {
    Sphere {
        center: Point3<T>,
        radius: T,
    },
    Torus {
        center: Point3<T>,
        axis: Vec3<T>,
        major: T,
        minor: T,
    },
}

/// A carrier a [`RuledChart`] reads.
enum Ruled<T: Real> {
    Line(geom::Line<T>),
    Circle(geom::Circle<T>),
}

/// **A cylinder's record as its faces read it**: the axis origin as
/// stored, wherever along the axis it stands, and the carry its face's
/// loops were moved by. Every point is read against the record through
/// its own foot ([`Self::foot`]), so the origin is read by an error-free
/// difference alone and is never slid along the axis nor moved with the
/// loops, each of which would round it at its own distance.
#[derive(Clone, Copy)]
struct CylinderRecord<T: Real> {
    origin: Point3<T>,
    axis: UnitVec3<T>,
    radius: T,
    /// The face's loops are the stored ones moved by `−carry`.
    carry: Vec3<T>,
}

impl<T: Real> CylinderRecord<T> {
    /// The record as stored, its face's loops with it.
    fn stored(origin: Point3<T>, axis: UnitVec3<T>, radius: T) -> Self {
        Self {
            origin,
            axis,
            radius,
            carry: Vec3::zero(),
        }
    }

    /// The point `p` of the face, as its loops are carried, read against
    /// the axis: its offset from its foot and its standing off the
    /// cylinder ([`Real::axis_foot`] of `(p − origin) + carry`).
    fn foot(self, p: Point3<T>) -> AxisFoot<T> {
        T::axis_foot(
            coords(p),
            [self.carry.x, self.carry.y, self.carry.z],
            coords(self.origin),
            [self.axis.get().x, self.axis.get().y, self.axis.get().z],
            self.radius,
        )
    }

    /// The point `p`'s offset from its foot on the axis.
    fn arm(self, p: Point3<T>) -> Vec3<T> {
        across(&self.foot(p))
    }

    /// Each edge read against the axis, once for the parse and the
    /// windings both, at the fewest points that say where it stands: a
    /// circle's centre, and any other edge's two ends.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn edges(self, edges: &[LoopEdge<T>]) -> Vec<AxisEdge<T>>
    where
        T: Decide,
    {
        edges
            .iter()
            .map(|e| {
                let at = e.traversal_ends();
                let read = match e.carrier {
                    Curve3::Circle(circle) => {
                        let centre = circle.frame().origin();
                        AxisRead::Rim(centre, self.arm(centre))
                    }
                    _ => AxisRead::Ends(self.foot(at.0), self.foot(at.1)),
                };
                AxisEdge { at, read }
            })
            .collect()
    }

    /// How far along the axis `p` stands from `from`, two points of the
    /// face: one difference of the two, read error-free
    /// ([`Real::difference_dot`]), so the axis origin is not read.
    fn rise(self, p: Point3<T>, from: Point3<T>) -> T {
        let k = self.axis.get();
        T::difference_dot(coords(p), coords(from), [k.x, k.y, k.z])
    }
}

fn coords<T: Real>(p: Point3<T>) -> [T; 3] {
    [p.x, p.y, p.z]
}

/// A foot's radial offset as a vector.
fn across<T: Real>(foot: &AxisFoot<T>) -> Vec3<T> {
    let [x, y, z] = foot.radial;
    Vec3::new(x, y, z)
}

impl<T: Real> IsoChart<T> {
    fn of(surface: &Surface<T>) -> Option<Self> {
        match *surface {
            Surface::Cylinder { frame, radius } => Some(Self::Ruled(RuledChart::Cylinder(
                CylinderRecord::stored(frame.origin(), frame.axis_unit(), radius.get()),
            ))),
            Surface::Cone(cone) => {
                let (sin_a, cos_a) = cone.slope().sin_cos();
                Some(Self::Ruled(RuledChart::Cone {
                    apex: cone.apex(),
                    axis: cone.axis(),
                    sin_a,
                    cos_a,
                }))
            }
            Surface::Sphere { frame, radius } => Some(Self::Round(RoundChart::Sphere {
                center: frame.origin(),
                radius: radius.get(),
            })),
            Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
                let (major_radius, minor_radius) = surface.revolved_radii();
                Some(Self::Round(RoundChart::Torus {
                    center: frame.origin(),
                    axis: frame.axis(),
                    major: major_radius,
                    minor: minor_radius,
                }))
            }
            Surface::Plane { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// Whether the chart reads `e`'s carrier, and its refusal if not.
    fn admits(self, e: &LoopEdge<T>, band: Band) -> Result<(), PropsError>
    where
        T: Decide,
    {
        match self {
            Self::Ruled(chart) => chart.read(e, band).map(drop),
            Self::Round(chart) => chart.read(e, band).map(drop),
        }
    }

    /// The point `p`'s distance from the surface ([`RuledChart::distance`],
    /// [`RoundChart::distance`]).
    #[cfg(test)]
    fn distance(self, p: Point3<T>) -> T {
        match self {
            Self::Ruled(chart) => chart.distance(p),
            Self::Round(chart) => chart.distance(p),
        }
    }
}

/// `p`'s offset from the line through `o` along `axis`, split into its
/// radial vector and its height along `axis`.
fn about_axis<T: Real>(p: Point3<T>, o: Point3<T>, axis: Vec3<T>) -> (Vec3<T>, T) {
    let w = p - o;
    let h = w.dot(axis);
    (w - axis * h, h)
}

/// `|‖w‖ − R|`, read through [`geom_core::radius_gap`] (the zero form
/// for a point built at the radius).
fn wall_gap<T: Real>(w: Vec3<T>, radius: T) -> T {
    w.radius_gap(radius).abs()
}

impl<T: Real> RuledChart<T> {
    /// The point `p`'s distance from the surface: from the cylinder its
    /// standing off it ([`CylinderRecord::foot`]); from the cone (both
    /// nappes), `|ρ·cos α − |h|·sin α|`, `ρ` and `h` the point's radius
    /// and height about the axis from the apex.
    fn distance(self, p: Point3<T>) -> T {
        match self {
            Self::Cylinder(record) => record.foot(p).offset.abs(),
            Self::Cone {
                apex,
                axis,
                sin_a,
                cos_a,
            } => {
                let (w, h) = about_axis(p, apex, axis);
                (w.norm() * cos_a - h.abs() * sin_a).abs()
            }
        }
    }

    /// `e`'s carrier as a generator or a rim candidate, or the refusal
    /// its kind gets ([`IsoChart`]).
    fn read(self, e: &LoopEdge<T>, band: Band) -> Result<Ruled<T>, PropsError>
    where
        T: Decide,
    {
        match e.carrier {
            Curve3::Line(line) => Ok(Ruled::Line(line)),
            Curve3::Circle(circle) => Ok(Ruled::Circle(circle)),
            Curve3::Ellipse(..) => Err(PropsError::NotIsoRectangle {
                what: match self {
                    Self::Cylinder(_) => {
                        "cylinder boundary carries an ellipse arc (curved cut) — route through \
                         topo::mass_properties, whose quadrature lane consumes the stored \
                         pcurves this key-free pass cannot see"
                    }
                    Self::Cone { .. } => {
                        "cone boundary carries an ellipse arc (a tilted-section cut) — not a \
                         rim or a generator, so this iso parse has no reading of it \
                         (`cone_face_contribution` measures such a face by its vector area)"
                    }
                },
            }),
            Curve3::Nurbs(_) | Curve3::Periodic(_) => Err(PropsError::Unimplemented),
            Curve3::Spiric { .. } => Err(off_surface_or(
                |p| self.distance(p),
                e,
                PropsError::Unimplemented,
                band,
            )),
        }
    }
}

impl<T: Real> RoundChart<T> {
    /// The point `p`'s distance from the surface: from the sphere
    /// `|‖w‖ − R|` for its offset `w` from the centre ([`wall_gap`]);
    /// from the torus `|√((ρ − R)² + h²) − r|`, `ρ` and `h` the point's
    /// radius and height about the axis.
    fn distance(self, p: Point3<T>) -> T {
        match self {
            Self::Sphere { center, radius } => wall_gap(p - center, radius),
            Self::Torus {
                center,
                axis,
                major,
                minor,
            } => {
                let (w, h) = about_axis(p, center, axis);
                (((w.norm() - major).powi(2) + h.powi(2)).sqrt() - minor).abs()
            }
        }
    }

    /// `e`'s carrier circle, or the refusal its kind gets ([`IsoChart`]).
    fn read(self, e: &LoopEdge<T>, band: Band) -> Result<geom::Circle<T>, PropsError>
    where
        T: Decide,
    {
        let not_circle = match self {
            Self::Sphere { .. } => "sphere boundary edge is not a circle",
            Self::Torus { .. } => "torus boundary edge is not a circle",
        };
        let class = match (self, &e.carrier) {
            (_, Curve3::Circle(circle)) => return Ok(*circle),
            (_, Curve3::Nurbs(_) | Curve3::Periodic(_)) => return Err(PropsError::Unimplemented),
            // A spiric rim of a hollowed torus wall lies on the torus and
            // is neither rim nor meridian.
            (Self::Torus { .. }, Curve3::Spiric { .. }) => {
                return Err(PropsError::NotIsoRectangle { what: not_circle });
            }
            (Self::Sphere { .. }, Curve3::Spiric { .. }) => PropsError::Unimplemented,
            (_, Curve3::Line(_) | Curve3::Ellipse(..)) => {
                PropsError::NotIsoRectangle { what: not_circle }
            }
        };
        Err(off_surface_or(|p| self.distance(p), e, class, band))
    }
}

/// `class` for an edge within band of its surface, by its greatest
/// distance from it (`distance`) over nine points of its span
/// (`FaceRead::CarrierOnSurface`): a decided miss is
/// [`PropsError::OffSurface`]; an edge the band cannot tell from the
/// surface escalates. Nine points are a lower bound on the distance, so
/// a miss is sound and a reading of zero is the kind's class. A sample
/// whose distance is poison poisons the margin ([`Real::max`] propagates
/// it), and the decision answers [`PropsError::Escalated`] with the
/// poisoned margin as its diagnostic: no reading of where the edge lies
/// is made of a carrier that names no finite point.
fn off_surface_or<T: Decide>(
    distance: impl Fn(Point3<T>) -> T,
    e: &LoopEdge<T>,
    class: PropsError,
    band: Band,
) -> PropsError {
    // Nine points of the span, `t0` and eight equal steps from it, stepped
    // in `T`.
    // work-bound: unspendable — every point is read, and whether a miss is said as the refusal turns on how many
    const STEPS: u32 = 8;
    let step = (e.t1 - e.t0) / T::integer(STEPS);
    let mut t = e.t0;
    let mut miss = T::zero();
    for _ in 0..=STEPS {
        miss = miss.max(distance(e.carrier.eval(t)));
        t = t + step;
    }
    match require_zero(
        FaceRead::CarrierOnSurface,
        Margin::of(miss),
        band,
        Premise::OnSurface,
    ) {
        Ok(()) => class,
        Err(off) => off,
    }
}

/// **The BRANCH predicate**: every boundary edge's traversed ARC lies
/// on ONE branch of the chart — its stored parameter span is monotone
/// in the chart and contains no chart singularity in its interior.
///
/// [`require_iso_rectangle`] certifies each edge's CARRIER as an iso
/// curve and the face's rim structure as a rectangle. Carrier
/// membership is not arc membership: a great circle contains both
/// poles, so a certified sphere meridian carrier can carry an arc that
/// runs over a pole, where the chart's `u` jumps by π mid-edge; a cone
/// generator is a line through the apex, so a certified generator
/// carrier can carry a segment that runs through the apex, where `u`
/// jumps to the mirror nappe. This predicate is the second question,
/// with its own home and its own name.
///
/// **Two predicates, not two answers — and the flux lane must not cite
/// this one.** The extent derivations FOLD the singularity in and are
/// right about the area of such a face: `geom-brep/tests/
/// cert1_sphere_polar.rs`'s `a_pole_crossing_meridian_arc_measures_
/// the_half_cap_exactly` and `the_rimless_hemisphere_split_off_its_
/// poles_still_measures` are faces whose meridian arcs contain a pole
/// in their interior and whose closed form is asserted EXACT. A pole
/// refusal placed in the shared parse, or in [`curved_face`], would
/// retract that. (What the parse DOES refuse, and this door with it,
/// is a span outside certification's per-edge bounds —
/// [`require_span_within_period`] — which is not an arc
/// either fold could stand on.) What such a face
/// breaks is a consumer that reads ONE chart coordinate per edge —
/// `mesh`'s boundary walk, whose `topo::chart_iso::mid_azimuth` reads
/// the carrier's midpoint through `Chart::u_of` and lands on the far
/// branch. So `mesh` cites this door and `mass_properties` does not,
/// and both are right about the same face.
///
/// **The quiet side is the walk's own inclusive pole rule.** Only a
/// definite `Positive` refuses. `Zero`, the indeterminate band and a
/// poisoned margin all ADMIT, because an arc that ENDS at a pole is
/// exactly the shape every sphere cap in the inventory has, and
/// because this door's disposition must not contradict the extent
/// fold's on the same margin ([`sphere_meridian_pole_margins`], the
/// one home): the fold takes everything but `Negative`, this takes
/// only `Positive`, and the gap between them is the arc that ends at
/// the singularity.
///
/// **The floor is [`Band::escalate`], not ε, and the distance is a
/// factor of K.** A definite sign needs `|m| ≥ escalate`, which at the
/// ratified `K = 10` is TEN coincidence widths; between `zero` and
/// `escalate` the classification is indeterminate and this door
/// admits. So the refusal begins at `10·ε` of point deviation at the
/// arc's own lever, not at `ε` — a singularity `5·ε` inside a span is
/// admitted, deliberately and by the rule above, and any statement of
/// this door's threshold that says "the band" or "ε" understates it by
/// K. The rows that pin it bracket `escalate` from both sides
/// (`0.99×` admits, `1.01×` refuses) and walk the ladder
/// `0.25·zero → zero → the indeterminate midpoint → escalate →
/// 4·escalate`.
///
/// **Per kind.**
///
/// * **cylinder — immune, and it is geometry, not a check.** The chart
///   has no singularity to cross: the axis is not on the surface, `v`
///   is the axial coordinate and a generator is a line parallel to the
///   axis (monotone in `v`, constant `u` at every parameter), and a
///   rim is a coaxial circle whose `v` is constant over the whole
///   circle however far the span runs. There is no branch to leave, so
///   this arm decides nothing rather than deciding `Ok` at a band.
/// * **cone — the apex.** A generator's stored span may contain the
///   apex; `ConeFaceRead::Apex` is the signed distance from the apex's
///   line parameter to the nearer span end, metered at the line's
///   speed. Rims are coaxial circles,
///   immune as the cylinder's are.
/// * **sphere — the poles.** Decided on
///   [`sphere_meridian_pole_margins`]. Rims are not measured against
///   the poles at all: a rim's `v` is constant over its whole circle,
///   and the pole-membership arithmetic is a MERIDIAN's (it reads the
///   great circle's own parameterization), so running it on a rim
///   would refuse an equatorial full circle for nothing. The
///   rim/meridian split is `FaceRead::CircleAxisClass`, the parse's own
///   name and the parse's own margin.
/// * **spheroid — the poles**, as its sphere's: the stretch between them
///   carries poles to poles and a meridian's span to itself
///   ([`spheroid`]).
/// * **torus — immune.** Rims are major circles at constant `v`;
///   meridians are minor circles in an axial plane, and on a ring torus
///   (`major > minor`, the kind's convention, which its ring holds,
///   [`geom::RingTorus`]) such a circle never meets the
///   axis, so its `u` is constant over the whole circle and no span
///   can leave the branch. A spindle sheet, whose meridian circle does
///   cross the axis, is its own kind and refuses
///   [`PropsError::Unimplemented`].
/// * **plane — not its question**, refused typed exactly as
///   [`require_iso_rectangle`] refuses it.
///
/// **Layering, and the one classify each arm repeats.** This door
/// decides ARC membership on carriers the per-kind parse has
/// certified; it does not re-certify them. A caller that has not run
/// [`require_iso_rectangle`] first is asking the second question
/// without the first, and on a carrier that is no iso curve at all the
/// answer here is not meaningful; a reader asks them in order.
///
/// Each arm nonetheless repeats the one parse classification it
/// cannot do without — `FaceRead::CircleAxisClass` on the sphere,
/// `MeridianRead::Apex` on the cone — because it must know WHICH
/// edges the per-kind question is about, and a public door may not
/// rest on a caller having run another one. The sphere's span bounds
/// are not repeated by this door at all: [`sphere_meridian_pole_margins`]
/// decides them itself before it forms a margin, so the fold and this
/// door cannot disagree about them. Each repeat is a duplicate of a
/// sample already in the stream, never a new margin VALUE, so the
/// large-K lint (which lints margins against K, not counts) cannot
/// move on it.
///
/// # Errors
///
/// [`PropsError::NotOneChartBranch`] naming the offending edge and the
/// branch boundary its span crosses (valid input, unbuilt lane — D2
/// addendum row 2: the recourse is to state the side as two edges
/// meeting at the singularity, which every consumer reads);
/// [`PropsError::SpanUncertified`] naming `MeridianRead::SpanForward`
/// or `MeridianRead::SpanWinding` for a sphere meridian span outside
/// certification's per-edge bounds `0 < Δt ≤ τ` (decided inside the
/// pole helper, so both doors answer one name);
/// [`PropsError::NotIsoRectangle`] on a plane; [`PropsError::Escalated`] when the rim/meridian
/// classification or the span bound lands in the ambiguity band
/// (escalate, never guess); [`PropsError::Unimplemented`] for a NURBS
/// surface.
pub fn require_one_chart_branch<T: Decide>(
    surface: &Surface<T>,
    outer: &[LoopEdge<T>],
    band: Band,
) -> Result<(), PropsError> {
    match *surface {
        Surface::Plane { .. } => Err(PropsError::Defect {
            what: "require_one_chart_branch called on a plane (a planar chart has no \
                   singularity and no branch for an arc to leave)",
        }),
        Surface::Cylinder { .. } => Ok(()),
        Surface::Cone(cone) => {
            let apex = cone.apex();
            // A definite crossing anywhere refuses; an apex the band cannot
            // place answers with its cause only where none is definite, so
            // the door's `Ok` means decided on one branch.
            let mut undecided = None;
            for (i, e) in outer.iter().enumerate() {
                let Some(line @ geom::Line { dir, .. }) = e.carrier.as_line() else {
                    continue;
                };
                // GENERATORS only, by the parse's own generator margin
                // — the cone's mirror of the sphere arm's
                // rim/meridian filter. A line that misses the apex is
                // no generator of this cone, has no apex in its span
                // to cross, and must not be refused here: without this
                // the arm read EVERY `Line` carrier as a generator and
                // answered `NotOneChartBranch` on a line the shape
                // door refuses.
                if classify_as(
                    MeridianRead::Apex,
                    cone_generator_miss(apex, dir, e),
                    band,
                    PropsCheck::Exact,
                )? != Sign::Zero
                {
                    continue;
                }
                // The apex's own parameter on the generator's line; the
                // margin is its signed distance to the nearer span end,
                // metered at the line's speed, positive exactly when the
                // apex is interior to the span.
                let t_apex = line.param(apex);
                let m = (t_apex - e.t0).min(e.t1 - t_apex);
                match classify_as(
                    ConeFaceRead::Apex,
                    Margin::metered(m, InfSpeed::new(dir.get().norm())),
                    band,
                    PropsCheck::Inventory,
                ) {
                    Ok(Sign::Positive) => {}
                    Ok(_) => continue,
                    Err(cause) => {
                        undecided.get_or_insert(cause);
                        continue;
                    }
                }
                return Err(PropsError::NotOneChartBranch {
                    edge: i,
                    what: "a cone generator whose stored span runs through the apex, the \
                           chart singularity: the azimuth this edge holds constant flips to \
                           the mirror nappe there",
                });
            }
            undecided.map_or(Ok(()), Err)
        }
        Surface::Sphere { frame, radius, .. } => sphere_one_chart_branch(
            frame.origin(),
            radius.get(),
            crate::uniform_curvature_arm(surface),
            frame.axis(),
            outer,
            "a sphere meridian arc whose stored span contains a pole, the chart \
             singularity: the azimuth this edge holds constant jumps by π there",
            band,
        ),
        // A sheet's singular points end its `v` window, so no edge on
        // the sheet holds one inside its span.
        Surface::Torus { .. } | Surface::Spindle { .. } => Ok(()),
        // As the cylinder: no chart singularity.
        Surface::EllipticCylinder { .. } => Ok(()),
        Surface::Spheroid { frame, radii } => spheroid::Stretch::of(frame, radii)
            .carried(&[outer], &[], band)?
            .one_chart_branch(band),
        Surface::Nurbs(_) | Surface::Approx(_) => Err(PropsError::Unimplemented),
    }
}

/// [`require_one_chart_branch`] on a sphere: no meridian's stored span
/// holds a pole. One that does is refused with `over_a_pole`, which names
/// the face's kind.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn sphere_one_chart_branch<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    outer: &[LoopEdge<T>],
    over_a_pole: &'static str,
    band: Band,
) -> Result<(), PropsError> {
    // As on a cone: a definite crossing anywhere refuses first.
    let mut undecided = None;
    for (i, e) in outer.iter().enumerate() {
        let Curve3::Circle(the_circle @ geom::Circle { .. }) = e.carrier else {
            continue;
        };
        let frame = the_circle.frame();
        let n_c = frame.axis();
        // Meridians only (see the fn docs): the parse's own
        // rim/meridian split, on the parse's own margin.
        if classify_as(
            FaceRead::CircleAxisClass,
            Margin::levered(n_c.dot(axis), carrier_lever(e)),
            band,
            PropsCheck::Inventory,
        )? != Sign::Zero
        {
            continue;
        }
        // The helper decides the span against certification's
        // bounds before it forms a margin, so this door — which
        // does not run the parse — refuses such a span under
        // the parse's own names.
        for (m, _) in sphere_meridian_pole_margins(e, center, radius, axis, n_c, band)? {
            match classify_as(
                MeridianRead::Pole,
                Margin::levered(m, arm),
                band,
                PropsCheck::Inventory,
            ) {
                Ok(Sign::Positive) => {
                    return Err(PropsError::NotOneChartBranch {
                        edge: i,
                        what: over_a_pole,
                    });
                }
                Ok(_) => {}
                Err(cause) => {
                    undecided.get_or_insert(cause);
                }
            }
        }
    }
    undecided.map_or(Ok(()), Err)
}

/// The shape door's predicate on a linearly-leveled parse: the face's
/// extremes from `min_max` over every level the boundary touches,
/// lifted into the rims' own representation, with **every rim required
/// to encode the same material side** ([`unanimous_rim_side`]).
///
/// The second half needs no sense bit: it says the rims agree with
/// EACH OTHER, which is a fact about the boundary alone, and catches a
/// face whose rims contradict one another — where reading any one rim
/// would answer a ±1 decided by which rim the owning body's loop walk
/// handed over first. A one-rim face has nothing to compare, so the
/// L-shaped complement of a half-cap passes as the half-cap does.
///
/// **Vacuous where it has nothing to decide**, in the door's own two
/// senses of that word. A rimless parse (the sphere band) has no rim
/// to place and none to compare. A ZERO-EXTENT parse has no extreme
/// for a rim to sit at, so "which extreme is this rim at" — and with
/// it "do the rims agree" — is undefined rather than violated:
/// [`rim_side`] answers that with `DegenerateFace`, and this door
/// admits it, because extent is not a shape question (a degenerate
/// rectangle is a rectangle) and the flux lanes refuse a face of no
/// area on their own terms.
fn linear_rims_at_extremes<T: Decide, L: RimLevel<T>>(
    b: &LinearBoundary<T, L>,
    band: Band,
) -> Result<(), PropsError> {
    match unanimous_rim_side(b, L::extremes(&b.levels)?, band) {
        Ok(_) | Err(PropsError::DegenerateFace) => Ok(()),
        Err(e) => Err(e),
    }
}

/// A torus face's parse with the anchor meridian's chart orientation,
/// the prologue of [`require_iso_rectangle`]'s torus arm (the flux and
/// side readers take the Green form instead, [`torus_chart`]). The
/// anchor is the FIRST meridian in loop
/// order after [`torus_boundary`] has folded the pieces of a split
/// edge into the meridian they carry, so its span is the meridian's
/// whole span however many edges carry it.
struct TorusParse<T: Real> {
    rims: Vec<Rim<T, UnitLevel<T>>>,
    anchor: TorusMeridian<T>,
    orient: NonzeroSign,
    /// Each edge's iso family, in loop order, as [`torus_classify`]
    /// certified it.
    sides: Vec<IsoFamily>,
}

fn torus_parse<T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<TorusParse<T>, PropsError> {
    let ((rims, mut meridians), sides) =
        torus_boundary(center, axis, major, minor, tube_arm, edges, band)?;
    if meridians.is_empty() {
        return Err(PropsError::NotIsoRectangle {
            what: "torus face without a meridian",
        });
    }
    let anchor = meridians.swap_remove(0);
    let orient = torus_meridian_orient((anchor.n_c, anchor.c_c), center, axis, major, minor, band)?;
    Ok(TorusParse {
        rims,
        anchor,
        orient,
        sides,
    })
}

/// The torus's two extreme minor angles from the anchor meridian's
/// stored span ([`torus_ends`]) with the iso-rectangle premise decided
/// against them.
fn torus_rims_at_extremes<T: Decide>(
    p: &TorusParse<T>,
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    band: Band,
) -> Result<(), PropsError> {
    let (s0, c0, s1, c1) = torus_ends(&p.anchor, center, axis, major, minor, p.orient);
    require_rims_at_extremes(
        &p.rims,
        (UnitLevel(s0, c0), UnitLevel(s1, c1)),
        torus_arms(major, tube_arm),
        band,
    )?;
    Ok(())
}

// ---------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------

/// The rim's discrete `u`-traversal direction: a definite circle
/// axis class, reversed when the loop traverses the edge backward.
fn rim_dir(s: NonzeroSign, forward: bool) -> NonzeroSign {
    if forward { s } else { s.flip() }
}

/// Funnel wrapper: classify, mapping an escalation to the typed
/// [`PropsError::Escalated`] under the `check` whose ending it carries.
///
/// `name` is the recording channel (the K stream, and
/// `docs/predicate-dimension-audit.md`'s rows); `check` is what the
/// decision was, which is what the refusal's recourse follows. Two
/// arguments and not one: the same name is one check on one surface and
/// another on another, so a table keyed by name could not say which.
///
/// `check` comes LAST, after the decide's own `(name, margin, band)`,
/// because it is about the REFUSAL and not the decision.
fn classify_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
    check: PropsCheck,
) -> Result<Sign, PropsError> {
    decide(name, margin, band).map_err(|cause| PropsError::Escalated {
        cause: N::erase(cause),
        check,
    })
}

/// **Which premise a consistency residual checks** — the split
/// [`require_zero`] takes at every raising site, because the two
/// readings of a nonzero residual are not one fact and no consumer can
/// tell them apart from the variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Premise {
    /// The edge lies on the face's own surface. No valid body violates
    /// it, so a miss is [`PropsError::OffSurface`] — a defect.
    OnSurface,
    /// The face's boundary is one the closed-form inventory folds. A
    /// valid face can violate it, so a miss is
    /// [`PropsError::NotIsoRectangle`] — a lane not built.
    Inventory,
}

impl Premise {
    /// The refusal a definitely-nonzero residual of this premise is.
    fn refusal(self, what: &'static str) -> PropsError {
        match self {
            Self::OnSurface => PropsError::OffSurface { what },
            Self::Inventory => PropsError::NotIsoRectangle { what },
        }
    }

    /// The check an escalation of this residual names.
    fn check(self) -> PropsCheck {
        match self {
            Self::OnSurface => PropsCheck::Exact,
            Self::Inventory => PropsCheck::Inventory,
        }
    }
}

/// Require a consistency residual of `premise` to be coincident with
/// zero.
fn require_zero<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
    premise: Premise,
) -> Result<(), PropsError> {
    match classify_as(name, margin, band, premise.check())? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(premise.refusal(name.predicate().name())),
    }
}

/// Require a definitely-positive extent (degenerate ⇒ typed error).
fn require_extent<T: Decide>(margin: Margin<T>, band: Band) -> Result<(), PropsError> {
    match classify_as(FaceRead::Extent, margin, band, PropsCheck::Extent)? {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(PropsError::DegenerateFace),
    }
}

/// The lever a direction of `e`'s carrier turns at: its whole carrier's
/// extent.
fn carrier_lever<T: Decide>(e: &LoopEdge<T>) -> Lever<T> {
    crate::ExtentBall::of_covered(e.carrier.cover().as_ref().ok()).lever()
}

/// **Whether an on-surface circle is the iso rim** the parse reads a
/// level off its centre, with `w` the rim centre minus the surface's
/// axis origin:
///
/// - carrier axis **parallel** to the surface axis
///   (`RimRead::AxisParallel`): `‖n_c × â‖·r_c`, the tilt levered over
///   the rim circle (`rim`);
/// - rim centre **on the axis line** (`RimRead::CenterOnAxis`):
///   its distance across the axis ([`across_axis`]).
///
/// These are the circle's deviation from the iso rim, not its distance
/// from the surface, so a miss is the inventory's: every caller has
/// decided incidence at the true distance first, and an oblique sphere
/// section, a torus Villarceau circle, or a circle tilted within band
/// of a cylinder or cone lies on the surface and is not iso.
fn require_rim_incidence<T: Decide>(
    w: Vec3<T>,
    n_c: Vec3<T>,
    rim: Lever<T>,
    axis: Vec3<T>,
    band: Band,
) -> Result<(), PropsError> {
    require_rim_parallel(n_c, rim, axis, band)?;
    require_zero(
        RimRead::CenterOnAxis,
        Margin::of(across_axis(w, axis)),
        band,
        Premise::Inventory,
    )
}

/// [`require_rim_incidence`]'s first premise: the rim circle's axis
/// parallel to the surface's.
fn require_rim_parallel<T: Decide>(
    n_c: Vec3<T>,
    rim: Lever<T>,
    axis: Vec3<T>,
    band: Band,
) -> Result<(), PropsError> {
    require_zero(
        RimRead::AxisParallel,
        Margin::levered(n_c.cross(axis).norm(), rim),
        band,
        Premise::Inventory,
    )
}

/// **`w`'s distance across an axis along `axis`**, `‖w × â‖ / ‖â‖`, for
/// any nonzero `axis` ([`geom::Line::distance`]'s reading of `w` from a
/// point of the axis). Where `w` carries width along the axis this
/// cancels it to first order where the subtractive `w − â(w·â)` keeps
/// it at full size, but only as far as the scalar can see the width
/// lies along the axis: at `Interval` a box keeps a width along an
/// oblique axis in every coordinate, and the cross product does not
/// cancel that. A cylinder, whose axis point may stand far from the rim,
/// reads its rims' centres by their feet instead
/// ([`CylinderRecord::foot`]).
fn across_axis<T: Real>(w: Vec3<T>, axis: Vec3<T>) -> T {
    w.cross(axis).norm() / axis.norm()
}

/// A rim's iso-level, carrying its own DIMENSION so every grouping
/// comparand is metered per kind rather than by one uniform
/// expression. The ratified ε semantics (D4) make every `classify`
/// comparand a LENGTH — the point deviation the difference induces —
/// and the level payload's dimension varies by surface kind, so the
/// metering choice is forced here at the type, not left to
/// convention at the comparison site. (The uniform `× arm` this
/// replaces turned a cone's already-length level difference into an
/// AREA — two lengths multiplied — and shrank the mm-scale
/// `cone_trunc` rim separation into the ambiguity band of the sweep
/// leg that found it (`CAD_TOLERANCE_EPS=1e-7`, not the compiled
/// default): the project's first in-band K landing, #89.)
///
/// **One type per kind's dimension**, [`LengthLevel`] and
/// [`UnitLevel`]: a face's rims, its extremes and its lever arms are
/// all typed by the one level type its surface parses to, so a rim and
/// an extreme of two representations is no value of any type here.
trait RimLevel<T: Real>: Copy {
    /// The kind's lever arms, whose [`RimArms::level`] is the lever a
    /// level difference turns about: none for a length, which is
    /// already the point deviation.
    type Arms: Copy;

    /// How far apart two levels are, **in the level's own units**:
    /// meters for a [`LengthLevel`], the dimensionless direction CHORD
    /// for a [`UnitLevel`].
    fn gap(self, other: Self) -> T;

    /// The level's primary coordinate, the one the face's extent
    /// `(lo, hi)` is folded over: `v` for a length, `sin v` for a
    /// direction pair.
    fn primary(self) -> T;

    /// A difference in the level's own units as a point deviation.
    fn meter(d: T, arms: Self::Arms) -> Margin<T>;

    /// The face's two extreme levels in this representation, their
    /// primaries the extent `(lo, hi)` folded over `levels`'.
    fn extremes(levels: &[Self]) -> Result<(Self, Self), PropsError>;
}

/// Cylinder/cone: the level is the axial/slant arc length `v` itself,
/// in meters — a difference is ALREADY the point deviation and reaches
/// `classify` bare.
#[derive(Clone, Copy)]
struct LengthLevel<T>(T);

/// Sphere/torus: the dimensionless direction pair `(sin v, cos v)`.
/// Two of them are compared by the CHORD `√(Δs² + Δc²)` at the level
/// lever arm ([`RimArms::level`], meters) — on both kinds that chord IS
/// the point deviation, everywhere on the surface (an axial-only pair
/// would shrink by `cos v̄` toward the sphere's poles and merge
/// genuinely distinct rims). **That claim is the chord's**, not every
/// sphere margin's: the side test in [`rim_side`] reads the primary
/// component alone (`lo + hi − 2s`, at the same arm), and still shrinks
/// by `cos v̄` near the poles, in the REFUSING direction only (audit
/// note N8).
#[derive(Clone, Copy)]
struct UnitLevel<T>(T, T);

impl<T: Real> RimLevel<T> for LengthLevel<T> {
    type Arms = RimArms<T, ()>;

    fn gap(self, other: Self) -> T {
        (self.0 - other.0).abs()
    }

    fn primary(self) -> T {
        self.0
    }

    fn meter(d: T, _: RimArms<T, ()>) -> Margin<T> {
        Margin::of(d)
    }

    fn extremes(levels: &[Self]) -> Result<(Self, Self), PropsError> {
        let (lo, hi) = min_max(levels.iter().map(|l| l.0))?;
        Ok((Self(lo), Self(hi)))
    }
}

impl<T: Real> RimLevel<T> for UnitLevel<T> {
    type Arms = RimArms<T, Lever<T>>;

    fn gap(self, other: Self) -> T {
        // powi(2), not x*x: the interval square is tight and
        // nonnegative, so the sqrt stays fully in-domain even when the
        // difference encloses zero (an x*x interval product has a
        // negative lower bound there, and the domain-clamped sqrt's
        // decoration would poison the margin — found live on the
        // interval-lane donut).
        ((self.0 - other.0).powi(2) + (self.1 - other.1).powi(2)).sqrt()
    }

    fn primary(self) -> T {
        self.0
    }

    fn meter(d: T, arms: RimArms<T, Lever<T>>) -> Margin<T> {
        Margin::levered(d, arms.level)
    }

    /// Each extreme's cosine is the one its level carries, selected by
    /// sine; the interval scalar hulls the cosines of levels its sines
    /// cannot tell apart, which near a pole are one latitude's.
    fn extremes(levels: &[Self]) -> Result<(Self, Self), PropsError> {
        let Some((&first, rest)) = levels.split_first() else {
            return Err(empty_boundary());
        };
        let (lo, hi) = min_max(levels.iter().map(|l| l.0))?;
        let at = |toward: T| {
            rest.iter()
                .fold(first, |at, &l| {
                    // `≤ 0` when `l` is at least as far toward the extreme.
                    let d = (l.0 - at.0) * toward;
                    Self(d.select_le_zero(l.0, at.0), d.select_le_zero(l.1, at.1))
                })
                .1
        };
        Ok((Self(lo, at(T::one())), Self(hi, at(-T::one()))))
    }
}

/// A classified rim: `u`-traversal direction (`d_u_sign`), parameter
/// span (`dt`, the face's `Δu` candidate), and its iso-level payload.
struct Rim<T: Real, L> {
    /// The traversal direction in `u` as a **discrete** definite sign:
    /// sign(carrier axis · surface axis) × the stored traversal bool,
    /// both discrete at origin (a definite `classify` outcome and a
    /// bool), so every consumer of it compares exact ±1s rather than
    /// scalars — [`unanimous_rim_side`]'s agreement and
    /// [`unanimous_rim_dir`]'s alike. The direction has ONE representation here: a
    /// `T` copy beside it fed a `Margin` over two values that are ±1
    /// by construction, which is a discrete comparison wearing a
    /// tolerance's costume.
    d_u_sign: NonzeroSign,
    /// Carrier parameter span `t1 − t0` (angle-true; `Δu`), decided
    /// within certification's per-edge bound ([`Rim::decided`]).
    dt: Extent<T>,
    /// The rim's iso-level, its dimension carried by its type (see
    /// [`RimLevel`] and the per-surface call sites).
    level: L,
}

impl<T: Decide, L> Rim<T, L> {
    /// **The one door a rim is minted through, on every kind**: the
    /// stored span is decided ([`require_rim_span`], at the rim
    /// circle's radius `r_c` — certification's lever), so every reader
    /// of [`Rim::dt`] — the cylinder and torus charts' `Δu` sums,
    /// `du_of_rims`, [`span_sum`] — rests on that bound. A
    /// full-period rim sits AT it and is admitted.
    fn decided(
        e: &LoopEdge<T>,
        d_u_sign: NonzeroSign,
        level: L,
        r_c: T,
        band: Band,
    ) -> Result<Self, PropsError> {
        let dt = require_rim_span(e, r_c, band)?;
        Ok(Self {
            d_u_sign,
            dt,
            level,
        })
    }
}

/// The two lever arms a rim decision meters at, kept apart because on
/// the torus they are different radii — `minor` and `major`, ~4× apart
/// on a real donut and 1000× apart on a gasket.
///
/// A [`UnitLevel`] difference is a difference of DIRECTIONS; the
/// point deviation it induces is that difference at the radius the
/// direction turns about, which is the **level** arm (the sphere's `R`,
/// the torus's `minor`). A Δu angle difference is azimuthal, and the
/// point deviation it induces is at the **azimuthal** arm (the
/// sphere's `R`, the torus's `major`). The two coincide on every kind
/// but the torus, which is why one scalar was enough until it was not.
/// A [`LengthLevel`] kind (the cylinder and cone) has no level arm:
/// `A` is `()` there.
#[derive(Clone, Copy)]
struct RimArms<T, A> {
    /// The lever a level difference turns about: the surface's radius
    /// of curvature across the rims.
    level: A,
    /// The rate (metres per radian) an azimuthal difference (Δu) is
    /// metered at.
    azimuth: T,
}

impl<T> RimArms<T, ()> {
    /// The cylinder and cone, whose levels are lengths and read no
    /// arm; the azimuth is the cylinder's radius, and the cone's first
    /// rim's own radius ([`cone_arm`]).
    fn lengths(azimuth: T) -> Self {
        Self { level: (), azimuth }
    }
}

impl<T> RimArms<T, Lever<T>> {
    /// The sphere, whose level and azimuth turn about the same radius
    /// `R`.
    fn uniform(r: T, arm: Lever<T>) -> Self {
        Self {
            level: arm,
            azimuth: r,
        }
    }

    /// The torus: a minor-circle direction pair moves a point at
    /// `minor`, an azimuthal angle moves one at `major`.
    fn split(level: Lever<T>, azimuth: T) -> Self {
        Self { level, azimuth }
    }
}

/// **Whether a rim level is one of the face's two extremes**, for
/// [`require_rims_at_extremes`]: the gap to the NEARER extreme
/// ([`RimLevel::gap`]), metered per kind ([`RimLevel::meter`]) and
/// decided as `RimRead::Level`, so a rim sitting exactly on one extreme
/// is not made to escalate by the other. A [`UnitLevel`] gap is the
/// direction chord at [`RimArms::level`] (the sphere's `R`, the torus's
/// `minor`), which on both kinds is the distance a point moves.
fn level_coincides_as<T: Decide, L: RimLevel<T>>(
    level: L,
    (lo, hi): (L, L),
    arms: L::Arms,
    band: Band,
) -> Result<bool, PropsError> {
    let margin = L::meter(level.gap(lo).min(level.gap(hi)), arms);
    Ok(classify_as(RimRead::Level, margin, band, PropsCheck::Inventory)? == Sign::Zero)
}

/// **The iso-rectangle predicate**: every rim sits at one of the
/// face's two extreme `v`-levels.
///
/// This is the one named test of *"this face's domain is an
/// iso-parameter rectangle"* — the premise the closed forms in this
/// module integrate against (`super`'s module docs; `cylinder()`'s
/// `area = r·Δu·(hi − lo)`). Before S58 it existed on **one** arm,
/// inside `torus()`, for a periodicity reason rather than as a
/// decision about how the property should be tested; the other three
/// kinds tested rim-group span SUMS instead, and a sum is not a shape
/// (#649: a cross-shaped domain passed, and `topo::mass_properties`
/// certified a 19%-low volume with `volume_pad = 0.0`).
///
/// **Why the level rule gives `w ≡ Δu`.** Let `w(v)` be the total
/// `u`-measure of the domain at height `v`. Between consecutive rim
/// levels the boundary consists of meridians only — iso-`u` curves,
/// which move no `u`-endpoint — so `w` is constant there, and it can
/// change ONLY at a level carrying a rim. If every rim sits at `lo` or
/// at `hi`, then `w` is constant on the whole open interval
/// `(lo, hi)`: `w ≡ Δu`, which is what the closed forms assume ABOUT
/// `w`.
///
/// **What this does NOT establish.** The rule gives `w ≡ Δu` on
/// `(lo, hi)` and nothing more. `area = r·Δu·(hi − lo)` needs a
/// SECOND premise, which is not this one: that the `(lo, hi)` handed
/// in really is the face's `v`-extent. That premise is each kind's
/// own derivation: the torus's ends are the anchor meridian's STORED
/// span; the cylinder's and cone's are `min_max` over edge ENDPOINT
/// levels, exact because their meridians are lines — monotone in `v`,
/// with no interior extremum to miss; the sphere's meridians are
/// great-circle arcs whose latitude peaks at a pole the arc may
/// contain in its INTERIOR, so its fold also carries each arc's
/// span-derived pole extremes ([`sphere_meridian_span_levels`] — the
/// torus's stored-span move, in fold form). A face whose extent were
/// understated would still pass THIS predicate correctly, at margin
/// 0; do not read a pass here as "the closed form's preconditions are
/// checked".
///
/// **Deliberately a little stricter than necessary.** An interior
/// level carrying matching `+`/`−` groups would leave `w` unchanged
/// and is refused here anyway. Erring strict is the right direction
/// for a precondition: the refusal is D2-addendum row 2 (valid input,
/// lane not built — [`PropsError::NotIsoRectangle`]), and the
/// capability answer for such a domain is the certified-quadrature
/// lane, not a wider closed form.
///
/// `ends` are the two extreme levels in the SAME representation the
/// rims carry ([`RimLevel`]) — the torus's from its anchor meridian's
/// stored span, the linearly-leveled kinds' from
/// [`RimLevel::extremes`]. Every
/// decision below is [`level_coincides_as`].
///
/// **The margin is not always exactly zero.** On the ordinary
/// [`LengthLevel`] domain it is: [`RimLevel::extremes`] folds the rim
/// levels among the rest, so each rim's own level IS one of the
/// extremes and the difference is bitwise 0. A [`UnitLevel`] margin can
/// carry a rounding-scale cosine residual even then: the extreme
/// carries the cosine of the level the sine fold selected, which may be
/// a meridian end's reading of the rim's latitude rather than the rim's
/// own. It is a different expression whenever a
/// MERIDIAN endpoint sets `lo` or `hi` — then the margin is the rim's
/// disagreement with that endpoint, a real quantity this predicate
/// decides. That case is subsumed upstream: a rim wobbled a nanometre
/// off the vertex its meridian starts at is already refused by
/// `certify`'s `CertifyRead::EndpointStart`, a length residual at the
/// same band.
fn require_rims_at_extremes<T: Decide, L: RimLevel<T>>(
    rims: &[Rim<T, L>],
    ends: (L, L),
    arms: L::Arms,
    band: Band,
) -> Result<(), PropsError> {
    for rim in rims {
        if !level_coincides_as(rim.level, ends, arms, band)? {
            return Err(PropsError::NotIsoRectangle {
                what: RimRead::Level.key(),
            });
        }
    }
    Ok(())
}

/// A linearly-leveled face's boundary, parsed once — **and the
/// metering choice that goes with it**.
///
/// The rims and levels are the parse; `arms` and the level type `L`
/// are the decisions about *how a level is compared*, and they live
/// here so no two callers choose a kind's metering apart: change a
/// kind's arms here and every reader moves.
struct LinearBoundary<T: Real, L: RimLevel<T>> {
    /// The face's rims, in traversal order.
    rims: Vec<Rim<T, L>>,
    /// Every level the face's boundary touches — rim levels, meridian
    /// ENDPOINT levels and, on the sphere, each meridian arc's
    /// span-derived pole extremes — the list [`RimLevel::extremes`]
    /// folds. A sphere level carries the latitude cosine read where the
    /// level is found (a rim's `r_c/R`, a meridian end's distance from
    /// the axis over `R`, a pole's zero): a cosine completed from the
    /// sine as `√(1 − s²)` carries `√(2u)` near a pole.
    levels: Vec<L>,
    /// The kind's lever arms ([`RimArms`]).
    arms: L::Arms,
    /// Each edge's iso family, in loop order: what the parse certified
    /// it to be, a meridian (`U`) or a rim (`V`).
    sides: Vec<IsoFamily>,
}

/// `s_f` from `rim`'s level and the face's level range: the interior
/// lies toward the opposite extreme, read off the signed offset
/// `lo + hi − 2v` (positive when the rim sits at `lo`), `v` the level's
/// primary coordinate. Metered by the level's own dimension
/// ([`RimLevel::meter`]) — bare for a [`LengthLevel`] (meters already),
/// `× arms.level` for a [`UnitLevel`]'s dimensionless sine. The offset reads ONE rim and the face's own extent, so
/// nothing about which rim a loop walk hands over first reaches it.
///
/// Returns the **discrete** sign, definite by construction: a definite
/// `RimRead::Side` outcome × the rim's definite traversal direction.
///
/// **Not a door.** It carries no premise of its own; its one home is
/// [`unanimous_rim_side`], which reads every rim under
/// `RimRead::Level`.
fn rim_side<T: Decide, L: RimLevel<T>>(
    rim: &Rim<T, L>,
    lo: T,
    hi: T,
    arms: L::Arms,
    band: Band,
) -> Result<Sign, PropsError> {
    let v = rim.level.primary();
    let margin = L::meter(lo + hi - v - v, arms);
    match classify_as(RimRead::Side, margin, band, PropsCheck::Inventory)? {
        Sign::Positive => Ok(rim.d_u_sign.into()),
        Sign::Negative => Ok(rim.d_u_sign.flip().into()),
        Sign::Zero => Err(PropsError::DegenerateFace),
    }
}

/// **The side EVERY rim encodes, required unanimous** — the iso
/// shape door's sense-free companion ([`linear_rims_at_extremes`]).
///
/// `s_f` is one fact about a face, so every rim's reading of it must
/// be the same fact. Reading the first rim alone answers a DEFINITE ±1
/// on a face whose rims disagree, and which one depends on where the
/// owning body's loop walk started: executed on a sphere face carrying
/// a rim at `lo` and a rim at `hi` traversed the SAME way, the lower
/// rim first read `Positive` and the upper rim first `Negative` (the
/// staircase face of `r2_sph_probes`). Requiring unanimity answers an
/// EXEMPTION there instead. It needs no sense bit: it says the rims
/// agree with EACH OTHER, not that they agree with the face's stored
/// orientation.
fn unanimous_rim_side<T: Decide, L: RimLevel<T>>(
    b: &LinearBoundary<T, L>,
    ends: (L, L),
    band: Band,
) -> Result<Option<Sign>, PropsError> {
    require_rims_at_extremes(&b.rims, ends, b.arms, band)?;
    let (lo, hi) = (ends.0.primary(), ends.1.primary());
    // Every rim's side, read as one ladder that checks its answers agree
    // ([`climb_agreeing`]). Agreement is symmetric, so "every rim agrees
    // with some rim" is one statement about the SET and does not depend
    // on which rim the walk hands over first. A rim read in band is
    // kept, and refuses only where no other rim decides; a degenerate
    // face stops the read.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let climbed = climb_agreeing::<T, _, _, _>(
        &b.rims,
        |rim| match rim_side(rim, lo, hi, b.arms, band) {
            Ok(s) => Rung::Answers(Ok(s)),
            Err(e) => Rung::refused(e, PropsError::refusal, Err),
        },
        |a, b| matches!((a, b), (Ok(x), Ok(y)) if x == y),
    );
    match climbed {
        Ok(Climb::Answered { answer, .. }) => answer.map(Some),
        Ok(Climb::Passed) => Ok(None),
        Ok(Climb::Undecided(e)) => Err(e),
        Err(_) => Err(PropsError::NotIsoRectangle {
            what: RimRead::Side.key(),
        }),
    }
}

// ---------------------------------------------------------------------
// Cylinder
// ---------------------------------------------------------------------

/// **A cylinder face's flux and area over ALL its loops**, read at the
/// face (`[geom-brep.face-anchored.shape]`): its flux about the world
/// origin `c` is `(a − c)·A⃗ + S(a)`, `a` the face's anchor ([`super::face_anchor`]
/// over its vertices' stored points), `A⃗` its boundary's vector area summed about
/// the anchor's lever ([`loops_vector_area`]), and `S(a) = ∫(x − a)·n dA`
/// the face's own shape term ([`cylinder_shape`]); its area is `R·|A|`,
/// `A` the chart area ([`cylinder_chart`]). Each loop is summed with its own
/// winding and no sense bit is read: the traversal carries the side. The
/// axis origin is no lever of any term: it enters only through the
/// offsets of the face's own points from the axis, read error-free
/// ([`CylinderRecord::foot`]; the anchor's, `foot`,
/// [`cylinder_anchor_foot`]), so a face's reading is its own wherever its
/// record is anchored. `anchor` is `loops`' own ([`cylinder_anchor`]).
fn cylinder_face<T: Decide>(
    record: CylinderRecord<T>,
    foot: &AxisFoot<T>,
    loops: &[&[LoopEdge<T>]],
    anchor: FaceAnchor<T>,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let chart = cylinder_chart(record, loops, anchor, band)?;
    let va = loops_vector_area(loops, anchor.lever)?;
    let shape = cylinder_shape(record.axis.get(), record.radius, foot, &chart.rims, va);
    Ok(FaceContribution {
        flux: anchor.from(Point3::origin()).dot(va) + shape,
        area: record.radius * chart.area.abs(),
    })
}

/// **A cylinder face's anchor read against its record as stored**: the
/// foot [`cylinder_shape`] takes. It moves with no carry of the face, so
/// a face read about another point reads it before its loops are carried
/// there ([`cylinder_face_about`]).
fn cylinder_anchor_foot<T: Real>(
    origin: Point3<T>,
    axis: Vec3<T>,
    radius: T,
    anchor: &FaceAnchor<T>,
) -> AxisFoot<T> {
    let arr = |v: Vec3<T>| [v.x, v.y, v.z];
    T::axis_foot(
        coords(anchor.lever),
        arr(anchor.offset),
        coords(origin),
        arr(axis),
        radius,
    )
}

/// **A cylinder face's flux about the point `about`, and its area**, from
/// its record and its `loops` as stored. Everything the closed form sums
/// is read off the loops carried by `−about` ([`LoopEdge::carried`]), so
/// its width is the face's own size's wherever the body sits; the record
/// is not carried, since its axis origin may stand far from the face and
/// would round at that distance
/// (`[geom-brep.face-anchored.shape]`). The same reading a plane's record
/// takes ([`super::planar_face_about`]).
fn cylinder_face_about<T: Decide>(
    origin: Point3<T>,
    axis: UnitVec3<T>,
    radius: T,
    loops: &[&[LoopEdge<T>]],
    band: Band,
    about: Point3<T>,
) -> Result<FaceContribution<T>, PropsError> {
    let foot = cylinder_anchor_foot(origin, axis.get(), radius, &cylinder_anchor(loops)?);
    let carried: Vec<Vec<LoopEdge<T>>> = loops
        .iter()
        .map(|edges| edges.iter().map(|e| e.carried(about)).collect())
        .collect();
    let carried: Vec<&[LoopEdge<T>]> = carried.iter().map(Vec::as_slice).collect();
    let record = CylinderRecord {
        carry: about - Point3::origin(),
        ..CylinderRecord::stored(origin, axis, radius)
    };
    cylinder_face(record, &foot, &carried, cylinder_anchor(&carried)?, band)
}

/// **A cylinder or cone face's boundary vector area**, `Σ_loops
/// (1/2)∮(p − l)×dp` about `l`, its anchor's lever, as [`loop_vector_area`] reads it: the
/// loops closed through their vertices' stored points
/// (`[geom-brep.face-anchored.closed]`), whose closing segments take a
/// whole rim's chord, a turn on, back to its vertex, leaving only the
/// product of the two ends' offsets from it. A loop that states no
/// vertex points has no closing segments, so there each rim's chord is
/// run to its end as [`rim_end`] reads it: a whole rim's chord is then
/// exactly zero where its stored span is the period bit for bit. Its
/// stored end, a turn on, rounds to about `ε·R` off its start, and
/// crossed with the lever (as far as the face's own extent) that would
/// leave `ε·R·h` in the flux of a band whose vector area is zero: a
/// needle's `R²·h` to `ε·h/R`.
pub(super) fn loops_vector_area<T: Decide>(
    loops: &[&[LoopEdge<T>]],
    lever: Point3<T>,
) -> Result<Vec3<T>, PropsError> {
    let half = T::from_f64(0.5);
    let mut va = Vec3::new(T::zero(), T::zero(), T::zero());
    for edges in loops {
        for e in edges.iter() {
            // Any other edge, and every edge of a loop closed through
            // its vertices, is [`loop_vector_area`]'s own, its
            // traversal's sign and closing segments taken there.
            let term = match e.carrier {
                Curve3::Circle(circle) if e.closure_path().is_none() => {
                    let term = super::loop_area::arc_vector_area_to(
                        e,
                        rim_end(e),
                        lever,
                        circle.axis(),
                        circle.radius().powi(2),
                    ) * half;
                    if e.forward { term } else { -term }
                }
                _ => loop_vector_area(core::slice::from_ref(e), lever)?,
            };
            va = va + term;
        }
    }
    Ok(va)
}

/// **A rim's end at `t1`, read a turn back where it makes a whole
/// turn**: where its stored span is at least the period `τ` as the
/// scalar reads it, the point `τ` short of its stored end, which is its
/// start bit for bit at `f64` where the stored span is `τ` bit for bit;
/// its stored end elsewhere. The choice is not a count of turns: a span
/// short of `τ` keeps its stored end, and at an enclosure only a span at
/// the turn itself reads both, which stand an `ε·R` apart. The face's
/// vector area reads it where its loop states no vertex points
/// ([`loops_vector_area`]); its chart's rims read
/// their stored ends, where the two differ only by `τ`'s rounding times
/// the radius, under an ulp of the curvature term.
fn rim_end<T: Decide>(e: &LoopEdge<T>) -> Point3<T> {
    let past = e.t1 - e.t0 - T::tau();
    let back = e.carrier.eval(e.t0 + past);
    let stored = e.carrier.eval(e.t1);
    let pick = |s: T, b: T| (-past).select_le_zero(b, s);
    Point3::new(
        pick(stored.x, back.x),
        pick(stored.y, back.y),
        pick(stored.z, back.z),
    )
}

/// A cylinder face's anchor: its loops' ([`super::loops_anchor`]).
fn cylinder_anchor<T: Decide>(loops: &[&[LoopEdge<T>]]) -> Result<FaceAnchor<T>, PropsError> {
    super::loops_anchor(loops).ok_or(PropsError::DegenerateFace)
}

/// **A cylinder face's shape term about its anchor `a`**, `S(a) = ∫(x −
/// a)·n dA` over the face: with `f` the anchor's foot on the axis, `ρ`
/// its distance from it, `e` the direction from `f` to it and `u` the
/// azimuth from `e`, a point of the wall stands `(x − a)·n = R·(1 − cos u)
/// − d·cos u` off the anchor's tangent plane, `d = ρ − R` the anchor's
/// offset from the cylinder. So
///
/// `S = R²·∬(1 − cos u) du dv − d·(A⃗·e)`,
///
/// neither a difference of terms at the radius' scale: the first is of
/// one sign over the face, the second the anchor's own stand-off. The
/// first is a curvature term read by Green on the chart, `−R²·Σ_rims (v −
/// v_a)·(Δu − Δsin u)`, `Δu` the rim's signed turn, `Δsin u` the change
/// of `sin u` between its ends and `v − v_a` its level less the anchor's
/// ([`ChartRim::rise`]); a ruling has no `du` and adds nothing, and the
/// loops' zero total winding makes the sum free of the anchor's level.
/// [`turn_less_sine`] reads `Δu − Δsin u` to its own digits. The second
/// term reads `d` error-free at `f64` ([`Real::axis_foot`]): the anchor stands
/// within the vertices' rounding of the wall, and `d` is read to its own
/// digits wherever the axis origin lies. An enclosure reads `d` as wide
/// as the anchor, the radius, and the axis's direction levered by the
/// axis origin's distance along it.
///
/// This form serves an anchor more than half the radius from the axis,
/// a wall spanning little of its circle, where `R²·A` and `ρ·(A⃗·e)`
/// agree in their leading digits. Nearer the axis the plain `S = R²·A −
/// w⊥·A⃗` (`w⊥` the anchor's offset across the axis) is read instead: its
/// integrand `R − w⊥·n` stays above `R/2`, and it needs no `e`, which an
/// anchor on the axis does not have.
fn cylinder_shape<T: Decide>(
    axis: Vec3<T>,
    radius: T,
    foot: &AxisFoot<T>,
    rims: &[ChartRim<T>],
    va: Vec3<T>,
) -> T {
    let radial = across(foot);
    let rho = radial.norm();
    // On the axis the far form below goes unread, but is still
    // evaluated: the first rim's direction from its centre stands for
    // the anchor's there, so it reads no zero direction
    // ([`cylinder_chart`] refuses a face with no rim).
    let fallback = rims.first().map_or(radial, |rim| rim.start - rim.centre);
    let from = pick(rho, fallback, radial);
    let along = rho.select_le_zero(va.dot(fallback) / fallback.norm(), va.dot(radial) / rho);
    let curvature = rims.iter().fold(T::zero(), |sum, rim| {
        let ends = (rim.start - rim.centre, rim.end - rim.centre);
        sum - rim.rise * turn_less_sine(axis, from, ends, rim.du)
    });
    let far = radius.powi(2) * curvature - foot.offset * along;
    // An anchor within half the radius of the axis (a wall spanning
    // much of its circle) reads the plain form: `(x − a)·n = R − w⊥·n`
    // with `|w⊥| = ρ ≤ R/2` keeps the integrand above `R/2`, so
    // `R²·A − w⊥·A⃗` loses nothing to cancellation, and its direction
    // `e` is read nowhere.
    let swept = rims
        .iter()
        .fold(T::zero(), |sum, rim| sum - rim.rise * rim.du);
    let near = radius.powi(2) * swept - radial.dot(va);
    (rho + rho - radius).select_le_zero(near, far)
}

/// A rim's carrier centre and its traversal ends, as a loop's edges
/// give them.
type RimCircle<T> = (Point3<T>, (Point3<T>, Point3<T>));

/// A cylinder face's edge read against the axis ([`CylinderRecord::edges`]):
/// its traversal ends, and where it stands.
struct AxisEdge<T: Real> {
    at: (Point3<T>, Point3<T>),
    read: AxisRead<T>,
}

/// Where a cylinder face's edge stands against the axis.
enum AxisRead<T: Real> {
    /// A circle, by its centre and the centre's offset from the axis.
    Rim(Point3<T>, Vec3<T>),
    /// Any other edge, by its traversal ends' feet.
    Ends(AxisFoot<T>, AxisFoot<T>),
}

impl<T: Real> AxisEdge<T> {
    /// Its traversal end's offset from a point of the axis. A rim's is
    /// its offset from the rim's centre and the centre's from the axis,
    /// each at the face's own scale.
    fn end_arm(&self) -> Vec3<T> {
        match &self.read {
            AxisRead::Rim(centre, off) => (self.at.1 - *centre) + *off,
            AxisRead::Ends(_, foot) => across(foot),
        }
    }
}

/// One rim of a cylinder face as its chart reads it ([`cylinder_chart`]).
#[derive(Clone, Copy)]
struct ChartRim<T: Real> {
    /// The rim's level less the face anchor's, `(c − a)·k`: its level from
    /// the anchor's lever ([`CylinderRecord::rise`]) less the anchor's
    /// short offset along `k`. So a short face's height carries its own
    /// digits wherever the face lies.
    rise: T,
    /// Its signed turn `Δu` about the axis, in its traversal.
    du: T,
    /// Its traversal start.
    start: Point3<T>,
    /// Its traversal end.
    end: Point3<T>,
    /// Its centre on the axis.
    centre: Point3<T>,
}

/// A cylinder face's signed chart area and boundary length
/// ([`cylinder_chart`]).
struct CylinderChart<T: Real> {
    /// `A = −Σ∮ (v − v_a) du`, in rad·m: positive exactly when the stored
    /// traversal winds the region about the chart normal `+r̂`.
    area: T,
    /// The boundary's length in metres: `R·|Δu|` per rim, the length of
    /// each ruling.
    length: T,
    /// Every rim of every loop, in loop order.
    rims: Vec<ChartRim<T>>,
}

/// **The one home of a cylinder face's chart Green form.**
///
/// `v du` is a global 1-form on the cylinder (the azimuth is periodic,
/// its differential is not), so the face's signed chart area is
/// `A = −Σ_loops ∮ v du` whatever the region's shape: a notched wall, a
/// wall with holes, a full-period band bounded by two whole rims. A
/// rim at level `v` traversed through `Δu` contributes `−v·Δu`; a
/// ruling has no `du` and contributes nothing. The stored traversal is
/// interior-left about the outward normal and the chart is right-handed
/// about the outward radial (`∂u × ∂v = R·r̂`), so `A` is positive
/// exactly when the outward normal is `+r̂`.
///
/// **Closure is checked, not assumed** ([`cylinder_windings`]): every
/// loop closes on the chart and the loops wind it as a face's boundary
/// does — each at most once, all of them zero times together. That
/// catches a face handed without a ring that WINDS the cylinder (a
/// band's second rim); a contractible ring left out leaves a closed
/// boundary of its own and cannot be seen here — the callers hand every
/// loop. A contractible ring wound the same way as its face refuses
/// (`FaceRead::RingWinding`, [`require_holes_wound_against`]). The zero
/// total winding is what makes the sum free of where levels are counted
/// from, and the sum is formed against the face's `anchor`, each rim's
/// level less the anchor's ([`ChartRim::rise`]) — `−Σ (v − v_a)·Δu` —
/// so a short face keeps the conditioning of `Δu·(v₁ − v₀)`, read from
/// the face's own points, however far along the axis it lies and
/// however far its record's origin lies from it.
///
/// Every edge is admitted by [`cylinder_boundary`]'s decisions (an
/// axial line on the surface, a rim on it); the level extent must be
/// definite, and a face with no rim bounds no area.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn cylinder_chart<T: Decide>(
    record: CylinderRecord<T>,
    loops: &[&[LoopEdge<T>]],
    anchor: FaceAnchor<T>,
    band: Band,
) -> Result<CylinderChart<T>, PropsError> {
    let radius = record.radius;
    let below = anchor.offset.dot(record.axis.get());
    let mut rims: Vec<ChartRim<T>> = Vec::new();
    let mut levels = Vec::new();
    let mut length = T::zero();
    // Per loop: its first rim's index in `rims`, and its line length.
    let mut spans: Vec<(usize, T)> = Vec::with_capacity(loops.len());
    let reads: Vec<Vec<AxisEdge<T>>> = loops.iter().map(|l| record.edges(l)).collect();
    for (edges, reads) in loops.iter().zip(&reads) {
        let first_rim = rims.len();
        let length_before = length;
        // The carriers first: an edge off the surface, or one this
        // closed form has no arm for, refuses as itself.
        let b = cylinder_boundary(record, anchor.lever, edges, reads, band)?;
        for e in edges.iter() {
            if !e.carrier.is_curved() {
                length = length + (e.p1() - e.p0()).norm();
            }
        }
        // The parse mints one rim per circle in loop order, so the loop's
        // circles and its parsed rims pair one to one; a count that
        // disagrees refuses ([`cylinder_windings`] names it the same way).
        let circles: Vec<RimCircle<T>> = edges
            .iter()
            .filter_map(|e| match e.carrier {
                Curve3::Circle(circle) => Some((circle.frame().origin(), e.traversal_ends())),
                _ => None,
            })
            .collect();
        if circles.len() != b.rims.len() {
            return Err(PropsError::NotIsoRectangle {
                what: "a cylinder loop whose circles and parsed rims differ in number",
            });
        }
        for (rim, (centre, (start, end))) in b.rims.iter().zip(circles) {
            rims.push(ChartRim {
                rise: rim.level.0 - below,
                du: rim.d_u_sign.unit::<T>() * rim.dt.get(),
                start,
                end,
                centre,
            });
        }
        levels.extend(b.levels.iter().map(|l| l.0));
        spans.push((first_rim, length - length_before));
    }
    let turns: Vec<(T, T)> = rims.iter().map(|r| (r.rise, r.du)).collect();
    let windings = cylinder_windings(record, loops, &reads, &turns, &spans, band)?;
    let (lo, hi) = min_max(levels.iter().copied())?;
    require_extent(Margin::of(hi - lo), band)?;
    if rims.is_empty() {
        return Err(PropsError::NotIsoRectangle {
            what: "curved face without a rim (non-sphere)",
        });
    }
    // One loop's chart area about the anchor's level, and boundary length.
    let loop_chart = |rims: &[(T, T)], lines: T| {
        (
            strip_area(rims.iter().copied(), T::zero()),
            rims.iter().fold(lines, |l, &(_, du)| l + radius * du.abs()),
        )
    };
    let (area, length) = loop_chart(&turns, length);
    if spans.len() > 1 {
        let holes = cylinder_holes(&turns, &spans, &windings, loop_chart, radius);
        require_holes_wound_against(FaceRead::AreaSide, (radius * area, length), &holes, band)?;
    }
    Ok(CylinderChart { area, length, rims })
}

/// **The strip form of a chart's Green area**, `−Σ (v − v_m)·Δu`: each
/// of `runs` a level `v` and the advance `Δu` taken at it, about the
/// `anchor` `v_m`. Over runs whose advances sum to zero (a face's
/// boundary, each loop closed or winding the closed channel `u`) the sum
/// is the area the boundary bounds, the same about any anchor in the
/// reals; the anchor is the conditioning, a level among the runs' own,
/// and where the advances' sum rounds off zero by `δ` the area leans on
/// it by `δ` times the anchor's distance from the levels.
pub fn strip_area<T: Real>(runs: impl IntoIterator<Item = (T, T)>, anchor: T) -> T {
    runs.into_iter()
        .fold(T::zero(), |a, (v, du)| a - (v - anchor) * du)
}

/// **A cylinder face's loops close on its chart and wind it as a face's
/// boundary does** ([`closure::closed_form_windings`]): per loop, the
/// azimuth each edge turns between its own ends, and at each junction the turn about the axis
/// from the edge before's end to the edge after's start, metered at the
/// radius, beside the gap in level. Returns each loop's turns.
fn cylinder_windings<T: Decide>(
    record: CylinderRecord<T>,
    loops: &[&[LoopEdge<T>]],
    reads: &[Vec<AxisEdge<T>>],
    rims: &[(T, T)],
    spans: &[(usize, T)],
    band: Band,
) -> Result<Vec<[i64; 1]>, PropsError> {
    let (axis, radius) = (record.axis.get(), record.radius);
    // The axis inside each rim carried to it, read at the rim's own
    // radius (the least of them decides for all): the surface's may be
    // up to `ε` less, and a cylinder narrower than `Kε` whose rims the
    // axis class admits holds no such premise in doubt.
    let least_rim = loops
        .iter()
        .flat_map(|l| l.iter())
        .filter_map(|e| match e.carrier {
            Curve3::Circle(circle) => {
                let r = circle.radius();
                Some(r)
            }
            _ => None,
        })
        .reduce(T::min);
    if let Some(r) = least_rim {
        closure::require_axis_inside(r, band)?;
    }
    let chart_loops: Vec<ChartLoop<T, 1>> = reads
        .iter()
        .enumerate()
        .map(|(i, reads)| -> Result<ChartLoop<T, 1>, PropsError> {
            let start = spans[i].0;
            let end = spans.get(i + 1).map_or(rims.len(), |&(next, _)| next);
            // Every edge's turn about the axis between its own ends: a
            // ruling's short turn, which a ruling certified axial may still
            // make by `ε/R`; a rim's stored turn carried to the axis. The
            // parse mints one rim per circle in loop order, so the loop's
            // circles and its parsed rims pair one to one, and a count that
            // disagrees either way refuses.
            let mismatch = PropsError::NotIsoRectangle {
                what: "a cylinder loop whose circles and parsed rims differ in number",
            };
            let mut rim_turns = rims[start..end].iter().map(|&(_, du)| du);
            let pieces = reads
                .iter()
                .map(|AxisEdge { at, read }| {
                    Ok([match read {
                        AxisRead::Rim(centre, off) => {
                            let du = rim_turns.next().ok_or(mismatch.clone())?;
                            let from = (at.0 - *centre, at.1 - *centre);
                            EdgeTurn::carried_over(axis, du, from, *off, radius)
                        }
                        AxisRead::Ends(a, b) => EdgeTurn::short(axis, across(a), across(b), radius),
                    }])
                })
                .collect::<Result<Vec<_>, PropsError>>()?;
            if rim_turns.next().is_some() {
                return Err(mismatch);
            }
            let joints = reads
                .iter()
                .zip(reads.iter().cycle().skip(1))
                .map(|(before, after)| {
                    let (a, b) = (before.at.1, after.at.0);
                    Joint {
                        turn: [(turn_over(axis, before.end_arm(), b - a), radius)],
                        flat: record.rise(b, a),
                    }
                })
                .collect();
            Ok(ChartLoop {
                edges: pieces,
                joints,
            })
        })
        .collect::<Result<_, _>>()?;
    closure::closed_form_windings(&chart_loops, band)
}

/// A cylinder face's holes: each ring that does not wind the cylinder
/// ([`cylinder_windings`]), as its chart area in m² (`R·A`) and
/// boundary length. A ring that winds it is a band's rim, whose chart
/// area alone depends on the anchor, so it is no hole and is passed
/// over: the face's loops winding zero times together makes the face's
/// whole anchor-free. On such a band the first loop stored is a hole
/// too when it does not wind, so it is read as one.
fn cylinder_holes<T: Decide>(
    rims: &[(T, T)],
    spans: &[(usize, T)],
    windings: &[[i64; 1]],
    loop_chart: impl Fn(&[(T, T)], T) -> (T, T),
    radius: T,
) -> Vec<(T, T)> {
    let hole = |i: usize| {
        let (start, lines) = spans[i];
        let end = spans.get(i + 1).map_or(rims.len(), |&(next, _)| next);
        let (a, l) = loop_chart(&rims[start..end], lines);
        (radius * a, l)
    };
    let contractible = |i: &usize| windings[*i] == [0];
    let band_face = (1..spans.len()).any(|i| !contractible(&i));
    // On a band every loop that does not wind is a hole, the first one
    // stored included.
    (1..spans.len())
        .chain(band_face.then_some(0))
        .filter(contractible)
        .map(hole)
        .collect()
}

/// **Every hole winds against its face**, the meter the cylinder's,
/// the torus's and the cone's ringed faces share. A hole's boundary is
/// traversed opposite to the region it is cut from, so each hole's
/// signed area must have the sign opposite to the face's `whole`
/// (`FaceRead::RingWinding`), each read as its mean width `2·A/P`: an
/// `(area, length)` pair in m² and m, the length an upper bound on the
/// boundary's. A hole wound the same way would be ADDED to the face's
/// area, silently ([`PropsError::RingWoundWithFace`]); a whole or a
/// hole of no width is a degenerate face.
///
/// The rotational lane reads its rings through this same decision at
/// the interval scalar (`quad::rotational_cut_face_rounds`), where an
/// enclosure that
/// straddles the band escalates rather than takes a side.
///
/// Which rings are holes is the caller's to say, and the kinds differ
/// on purpose: the cylinder passes over a ring that winds it
/// ([`cylinder_holes`]), whose face is guarded by its zero-winding
/// check, and so does the cone, as a band's rim ([`require_cone_holes`]);
/// the torus's every loop already closes in its lift. The whole is
/// read under `whole_name`, the predicate its kind meters a side with.
pub(super) fn require_holes_wound_against<N: geom_core::decision::Names, T: Decide>(
    whole_name: N,
    whole: (T, T),
    holes: &[(T, T)],
    band: Band,
) -> Result<(), PropsError> {
    require_holes_against(mean_width_side(whole_name, whole, band)?, holes, band)
}

/// [`require_holes_wound_against`] for a whole whose side is already
/// decided.
fn require_holes_against<T: Decide>(
    whole: Sign,
    holes: &[(T, T)],
    band: Band,
) -> Result<(), PropsError> {
    for &hole in holes {
        let side = mean_width_side(FaceRead::RingWinding, hole, band)?;
        if side == Sign::Zero || whole == Sign::Zero {
            return Err(PropsError::DegenerateFace);
        }
        if side == whole {
            return Err(PropsError::RingWoundWithFace);
        }
    }
    Ok(())
}

/// The sign of a region's mean width `2·A/P` under `name`: its signed
/// `area` (m²) over its boundary `length`.
pub(super) fn mean_width_side<N: geom_core::decision::Names, T: Decide>(
    name: N,
    (area, length): (T, T),
    band: Band,
) -> Result<Sign, PropsError> {
    classify_as(
        name,
        Margin::over_lever(area * T::from_f64(2.0), length),
        band,
        PropsCheck::Inventory,
    )
}

/// The material side a cylinder face's loops encode: the sign of its
/// chart area ([`cylinder_chart`]), metered as the mean width `2·R·A/P`.
fn cylinder_material_sign<T: Decide>(
    origin: Point3<T>,
    axis: UnitVec3<T>,
    radius: T,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    let record = CylinderRecord::stored(origin, axis, radius);
    let chart = cylinder_chart(record, loops, cylinder_anchor(loops)?, band)?;
    chart_area_side(radius * chart.area, chart.length, band)
}

/// The material side a chart Green form's area encodes: its sign,
/// metered as the mean width `2·A/P` of the face's `area` (in m²)
/// over its boundary `length`. A face of no width encodes no side.
pub(super) fn chart_area_side<T: Decide>(
    area: T,
    length: T,
    band: Band,
) -> Result<MaterialSign, PropsError> {
    match mean_width_side(FaceRead::AreaSide, (area, length), band)? {
        Sign::Zero => Err(PropsError::DegenerateFace),
        side => Ok(MaterialSign::Encoded(side)),
    }
}

/// The flux and area of a curved face over its outer loop AND its
/// rings, dispatched on the surface kind: a cylinder or torus face takes
/// every loop into its chart Green form ([`cylinder_face`],
/// [`torus_face`]), a cone face into its boundary's vector area and its
/// chart's Green sums ([`cone_face_contribution`]), and a sphere face
/// into each loop's own region ([`sphere_face`]).
///
/// # Errors
///
/// As [`curved_face`].
pub fn curved_face_loops<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    curved_face_holding(surface, loops, &[], sense, band)
}

/// [`curved_face_loops`] of a face that holds the points `held`, the
/// tips its loops' chart images drop: the sphere arm's cross-check of
/// the bit reads its side with them, as
/// [`boundary_material_sign_holding`] does.
///
/// # Errors
///
/// As [`curved_face`].
pub fn curved_face_holding<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    curved_face_read(surface, loops, held, None, sense, band, Point3::origin())
}

/// [`curved_face_holding`] of a sphere face given its anchor's `offset`
/// from the sphere ([`sphere_offset`]) rather than read from its centre.
/// The offset does not move with the point the face is read about, so a
/// caller that carries the face to another point reads it from the
/// record as stored, before the carry, and the centre is never rounded
/// at its own distance from that point.
///
/// # Errors
///
/// As [`curved_face_holding`]; [`PropsError::Defect`] for a surface that
/// is not a sphere.
pub fn sphere_face_at_offset<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    offset: T,
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let Surface::Sphere { .. } = surface else {
        return Err(PropsError::Defect {
            what: "an anchor's offset from a sphere given for a face on another surface",
        });
    };
    let about = Point3::origin();
    curved_face_read(surface, loops, held, Some(offset), sense, band, about)
}

/// [`curved_face_holding`], a cylinder's, a torus's or a spindle sheet's
/// flux read about `about`, every other kind's closed form about the world
/// origin; and a sphere's anchor offset read from its record where
/// `sphere_offset` is `None` ([`sphere_face_at_offset`]).
fn curved_face_read<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sphere_offset: Option<T>,
    sense: crate::FaceSense,
    band: Band,
    about: Point3<T>,
) -> Result<FaceContribution<T>, PropsError> {
    // The empty rule's one dispatch: no loop bounds area. A closed
    // surface's flux is the same about every point.
    if !loops.iter().any(|l| crate::chart_image::bounds_area(l)) {
        return whole_surface(surface, sense);
    }
    match *surface {
        Surface::Plane { .. } => Err(PropsError::Defect {
            what: "curved_face called on a plane (planar faces take the loop route)",
        }),
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            cylinder_face_about(origin, axis, radius.get(), loops, band, about)
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            cone_face_contribution(surface, apex, axis, slope, loops, band)
        }
        Surface::Sphere { frame, radius, .. } => {
            let (center, axis) = (frame.origin(), frame.axis());
            sphere_face(
                center,
                radius.get(),
                crate::uniform_curvature_arm(surface),
                axis,
                loops,
                held,
                sphere_offset,
                sense,
                band,
            )
        }
        Surface::Torus {
            ref frame,
            ref ring,
        } => torus_face(
            frame.origin(),
            frame.axis_unit(),
            ring.major_radius(),
            ring.minor_radius(),
            crate::uniform_curvature_arm(surface),
            loops,
            Tube::Ring(sense),
            &[],
            band,
            about,
        ),
        // Its passes through an apex are read with the face on the side
        // its bit says ([`ApexSide`]).
        Surface::Spindle {
            ref frame,
            ref sheet,
        } => {
            let side = if sense.same_sense() {
                ApexSide::Left
            } else {
                ApexSide::Right
            };
            let (major, minor) = sheet.radii();
            torus_face(
                frame.origin(),
                frame.axis_unit(),
                major,
                minor,
                crate::uniform_curvature_arm(surface),
                loops,
                Tube::Sheet(side),
                held,
                band,
                about,
            )
        }
        Surface::EllipticCylinder { frame, section } => {
            super::elliptic::face(surface, &frame, section, loops, band)
        }
        Surface::Spheroid { frame, radii } => {
            let by = spheroid::Stretch::of(frame, radii);
            spheroid::face(by, surface, loops, held, sense, band)
        }
        // The volume/area inventory is closed-form per analytic kind;
        // a spline has no entry and neither does an offset description
        // over one. `Approx` refuses here rather than answer as its
        // fitted kind would.
        Surface::Nurbs(_) | Surface::Approx(_) => Err(PropsError::Unimplemented),
    }
}

/// **[`curved_face_holding`] of a face whose kind is read about any
/// point with its record as stored**, its flux about `about`: a cylinder,
/// a torus or a spindle sheet (`None` for every other kind, whose closed form reads
/// about the world origin and is carried there). The record of a face
/// carried to `about` rounds its datum (an axis origin, a ring's centre) at
/// the datum's distance from the face, which the error-free standing off it
/// would then read; read here,
/// `about` meets only the face's own points.
///
/// # Errors
///
/// As [`curved_face`].
pub fn curved_face_about<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sense: crate::FaceSense,
    band: Band,
    about: Point3<T>,
) -> Option<Result<FaceContribution<T>, PropsError>> {
    match surface {
        Surface::Cylinder { .. } | Surface::Torus { .. } | Surface::Spindle { .. } => Some(
            curved_face_read(surface, loops, held, None, sense, band, about),
        ),
        Surface::Plane { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => None,
    }
}

/// The whole ring torus as a face of this sense ([`whole_surface`]). The
/// quadrature lane's is `torus_whole`: at `Interval` alone, where `π` is a
/// bracket and the two slopes that it is the whole turn of are the lane's.
fn whole_torus<T: Decide>(major: T, minor: T, sense: crate::FaceSense) -> FaceContribution<T> {
    let ring = T::pi().powi(2) * major * minor;
    FaceContribution {
        flux: sense.signed(T::from_f64(6.0) * ring * minor),
        area: T::from_f64(4.0) * ring,
    }
}

/// **The empty rule**: a face whose chart image is empty (every loop of
/// it all spurs, `topo::surface_boundary`) is the whole of its surface
/// where that surface is closed, its flux signed by the face's sense:
/// the outward normal is the chart normal's exactly when the bit is set,
/// and a closed surface's flux is three times the volume it encloses,
/// wherever the origin lies. The one rule for an empty chart image, read
/// at one dispatch ([`curved_face_read`], where no loop bounds area,
/// [`crate::chart_image::bounds_area`]), so no integrator sums an empty
/// boundary to a flux of zero.
///
/// - a sphere of radius `R`: area `4πR²`, flux `±4πR³`;
/// - a spheroid of radii `a`, `c`: flux `±4πa²c`, and its area `4πa²`
///   times its mean stretch ([`spheroid`]);
/// - a torus of radii `R`, `r`: area `4π²Rr`, flux `±6π²Rr²`.
///
/// # Errors
///
/// [`PropsError::DegenerateFace`] on a surface that is not closed (a
/// plane, a cylinder, a cone), where an empty chart image bounds nothing;
/// [`PropsError::Unimplemented`] on a spline or offset surface, which
/// has no closed form here.
pub fn whole_surface<T: Decide>(
    surface: &Surface<T>,
    sense: crate::FaceSense,
) -> Result<FaceContribution<T>, PropsError> {
    let pi = T::pi();
    let (enclosed, area) = match closed_surface(surface)? {
        Some(ClosedSurface::Sphere { radius }) => {
            let area = T::from_f64(4.0) * pi * radius.powi(2);
            (area * radius, area)
        }
        Some(ClosedSurface::Spheroid { equatorial, polar }) => spheroid::whole(equatorial, polar),
        Some(ClosedSurface::Torus { major, minor }) => {
            return Ok(whole_torus(major, minor, sense));
        }
        Some(ClosedSurface::Sheet { major, minor }) => {
            // The region the sheet's meridian arc bounds with the axis:
            // the arc of half angle `v*` (the sheet's own closed `v`
            // range, `cos v* = −R/r`) and its chord on the axis, at the
            // apexes' height `h = r·sin v*` ([`geom::sheet_apex`]):
            //
            // - area  `4πr²·g(v*)`,  `g(v) = sin v − v cos v
            //                                = 2v·sin²(v/2) − (v − sin v)`;
            // - volume `2πr³·(g(v*) − sin³v*/3)`, by Pappus over the
            //   region (area `r²v* + R·h`, moment `R·(r²v* + R·h) + 2h³/3`
            //   about the axis), rewritten in `v*`.
            //
            // One form for the lemon (`R < 0`), the apple and the horn
            // (`v* = π`). `v*` and `h` are the apex's, read off
            // `(r − R)(r + R)`, which keeps its digits where the lemon is
            // thin (`R → −r`), and `v − sin v` is `less_sin`'s
            // conditioned reading: the three terms are each of order
            // `v*³` while the volume is of order `v*⁵`, so a thin lemon
            // keeps `ε/v*²` of its volume's digits, where the Pappus
            // terms as written (each of order `v*`) kept `ε/v*⁴`.
            let two = T::from_f64(2.0);
            let apex = geom::sheet_apex(major, minor);
            let v_star = apex.v;
            let g = two * v_star * (v_star / two).sin().powi(2) - v_star.less_sin();
            let sin_v = apex.height / minor;
            let volume = two * pi * minor.powi(3) * (g - sin_v.powi(3) / T::from_f64(3.0));
            let area = T::from_f64(4.0) * pi * minor.powi(2) * g;
            (T::from_f64(3.0) * volume, area)
        }
        None => return Err(PropsError::DegenerateFace),
    };
    Ok(FaceContribution {
        flux: sense.signed(enclosed),
        area,
    })
}

/// A closed surface the empty rule reads whole ([`closed_surface`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClosedSurface<T> {
    /// A sphere of this radius.
    Sphere {
        /// Its radius.
        radius: T,
    },
    /// A torus of these radii.
    Torus {
        /// Its major radius.
        major: T,
        /// Its minor radius.
        minor: T,
    },
    /// A spindle or horn torus's sheet ([`Surface::Spindle`]), closed
    /// between its two apexes.
    Sheet {
        /// Its major radius, signed.
        major: T,
        /// Its minor radius.
        minor: T,
    },
    /// A spheroid of these radii.
    Spheroid {
        /// Its equator's.
        equatorial: T,
        /// Its centre's distance from each pole.
        polar: T,
    },
}

/// **Whether `surface` is closed**, with what [`whole_surface`] reads of
/// it: a sphere, a spheroid, a torus or a spindle sheet is, a plane, a cylinder or a
/// cone is not (`None`).
///
/// # Errors
///
/// [`PropsError::Unimplemented`] on a spline or offset surface, whose
/// closure no closed form here reads.
pub fn closed_surface<T: Real>(
    surface: &Surface<T>,
) -> Result<Option<ClosedSurface<T>>, PropsError> {
    Ok(match *surface {
        Surface::Sphere { radius, .. } => Some(ClosedSurface::Sphere {
            radius: radius.get(),
        }),
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            Some(ClosedSurface::Torus {
                major: major_radius,
                minor: minor_radius,
            })
        }
        Surface::Spindle { sheet, .. } => {
            let (major_radius, minor_radius) = sheet.radii();
            Some(ClosedSurface::Sheet {
                major: major_radius,
                minor: minor_radius,
            })
        }
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_) => None,
        Surface::Spheroid { radii, .. } => Some(ClosedSurface::Spheroid {
            equatorial: radii.equatorial_radius(),
            polar: radii.polar_radius(),
        }),
        Surface::Nurbs(_) | Surface::Approx(_) => return Err(PropsError::Unimplemented),
    })
}

/// **A segment's greatest distance from a cylinder**, `foot0` and
/// `foot1` its ends read against it: the ends' standings (zero forms for
/// ends built on the wall), and how far the segment sags inside between
/// them ([`radial_sag`]).
fn segment_off_cylinder<T: Real>(foot0: &AxisFoot<T>, foot1: &AxisFoot<T>) -> T {
    let (f0, f1) = (foot0.offset, foot1.offset);
    f0.abs()
        .max(f1.abs())
        .max(radial_sag(across(foot0), across(foot1)) - f0.min(f1))
}

/// Classify a cylinder face's boundary into (rims, iso-levels) — the
/// shared parse consumed by both the flux closed form and
/// [`boundary_material_sign`]. Its levels are counted from `level_from`,
/// a point of the face ([`CylinderRecord::rise`]), so a short face's
/// height keeps its own digits wherever its record's origin stands.
/// `reads` are the edges read against the record
/// ([`CylinderRecord::edges`]).
fn cylinder_boundary<T: Decide>(
    record: CylinderRecord<T>,
    level_from: Point3<T>,
    edges: &[LoopEdge<T>],
    reads: &[AxisEdge<T>],
    band: Band,
) -> Result<LinearBoundary<T, LengthLevel<T>>, PropsError> {
    let mut rims = Vec::new();
    let mut levels = Vec::new();
    let mut sides = Vec::with_capacity(edges.len());
    let CylinderRecord { axis, radius, .. } = record;
    let chart = RuledChart::Cylinder(record);
    for (e, AxisEdge { read, .. }) in edges.iter().zip(reads) {
        match (chart.read(e, band)?, read) {
            (Ruled::Line(line), AxisRead::Ends(foot0, foot1)) => {
                // Incidence at the true distance from the cylinder over
                // the span: the ends' radial residuals, and how far the
                // segment sags inside between them ([`radial_sag`]).
                let (p0, p1) = (e.p0(), e.p1());
                require_zero(
                    MeridianRead::OnSurface,
                    Margin::of(segment_off_cylinder(foot0, foot1)),
                    band,
                    Premise::OnSurface,
                )?;
                // Whether the on-surface line is a ruling, the mint's own
                // reading anchored at the span's start: a line tipped in
                // the tangent plane leaves the ruling through its start to
                // first order while it leaves the cylinder to second.
                let start = geom::Line {
                    origin: p0,
                    dir: line.dir,
                };
                require_zero(
                    MeridianRead::Axial,
                    ruling_miss(&start, (T::zero(), e.t1 - e.t0), Ruling::Axis(axis.get())),
                    band,
                    Premise::Inventory,
                )?;
                levels.push(LengthLevel(record.rise(p0, level_from)));
                levels.push(LengthLevel(record.rise(p1, level_from)));
                sides.push(IsoFamily::U);
            }
            (Ruled::Circle(conic_k), &AxisRead::Rim(center, off)) => {
                let (n_c, u_c) = (conic_k.axis(), conic_k.u_ref());
                let r_c = conic_k.radius();
                let rim = carrier_lever(e);
                let s = classify_as(
                    FaceRead::CircleAxisClass,
                    Margin::levered(n_c.dot(axis.get()), rim),
                    band,
                    PropsCheck::Inventory,
                )?;
                // No rim by its axis class: either the circle's plane holds
                // the axis direction, and it lies on no cylinder about that
                // axis, or the circle is too small for the class to read.
                // Which, is decided on this path alone, by the circle's
                // distance from the cylinder at four of its points, a
                // quarter turn apart: a circle whose plane holds the axis
                // reaches at least `R·(1 − 1/√2)` off it at one of them,
                // whatever its radius, and a rim too small to read is
                // within rounding of it at all four.
                let Some(s) = s.nonzero() else {
                    let v_c = n_c.cross(u_c);
                    let seat = chart;
                    let miss = [u_c, v_c, -u_c, -v_c]
                        .into_iter()
                        .map(|d| seat.distance(center + d * r_c))
                        .fold(T::zero(), T::max);
                    require_zero(RimRead::Fit, Margin::of(miss), band, Premise::OnSurface)?;
                    return Err(PropsError::NotIsoRectangle {
                        what: "cylinder boundary circle is not a rim",
                    });
                };
                require_zero(
                    RimRead::Fit,
                    Margin::of(r_c - radius),
                    band,
                    Premise::OnSurface,
                )?;
                // Incidence at the true distance from the cylinder: a
                // circle tilted by `θ` is off it by `r·(1 − cos θ)`, and
                // one whose centre is `o` off the axis by `o`.
                require_zero(
                    CylinderFaceRead::CircleTilt,
                    Margin::levered(T::one() - n_c.dot(axis.get()).abs(), rim),
                    band,
                    Premise::OnSurface,
                )?;
                // The centre on the axis is the rim's second premise too
                // ([`require_rim_incidence`]), decided here once.
                require_zero(
                    CylinderFaceRead::CircleOffAxis,
                    Margin::of(off.norm()),
                    band,
                    Premise::OnSurface,
                )?;
                require_rim_parallel(n_c, rim, axis.get(), band)?;
                let v = record.rise(center, level_from);
                // The axial arc length itself — meters.
                rims.push(Rim::decided(
                    e,
                    rim_dir(s, e.forward),
                    LengthLevel(v),
                    r_c,
                    band,
                )?);
                levels.push(LengthLevel(v));
                sides.push(IsoFamily::V);
            }
            (Ruled::Line(_), AxisRead::Rim(..)) | (Ruled::Circle(_), AxisRead::Ends(..)) => {
                return Err(PropsError::Defect {
                    what: "a cylinder edge read against the axis as another carrier's kind",
                });
            }
        }
    }
    // The cylinder's levels are axial arc length, already meters; its
    // azimuth turns about its radius.
    Ok(LinearBoundary {
        rims,
        levels,
        arms: RimArms::lengths(radius),
        sides,
    })
}

/// Fold a nonempty level list to (min, max).
fn min_max<T: Real>(levels: impl IntoIterator<Item = T>) -> Result<(T, T), PropsError> {
    let mut levels = levels.into_iter();
    let Some(first) = levels.next() else {
        return Err(empty_boundary());
    };
    Ok(levels.fold((first, first), |(lo, hi), l| (lo.min(l), hi.max(l))))
}

/// The refusal a face whose boundary holds no level gets.
fn empty_boundary() -> PropsError {
    PropsError::NotIsoRectangle {
        what: "curved face with an empty boundary",
    }
}

// ---------------------------------------------------------------------
// Cone
// ---------------------------------------------------------------------

/// **A cone face's flux and area, off its boundary alone** — the one home
/// of both for every cone face on one nappe that lines, circles and
/// ellipses bound, whatever its boundary's shape, with or without rings.
///
/// It is read at the face (`[geom-brep.face-anchored.shape]`): its flux
/// about the world origin `c` is `(a − c)·A⃗ + S(a)`, `a` the face's
/// anchor ([`super::face_anchor`]), `A⃗` its boundary's vector area summed
/// about the anchor's lever ([`loops_vector_area`]), and `S(a) =
/// ∫(x − a)·n dA` the face's shape term; its area is the chart's. Both of
/// those are read by Green on the cone's chart ([`cone_shape`]), and the
/// apex levers no term. Every edge's part is a closed form but an ellipse
/// arc's far from the apex, which is a fixed rule whose remainder is bounded
/// and stated. The traversal's winding orients every one, so no
/// sense bit is read.
///
/// They read the boundary and nothing else, so the form holds for any
/// region on one nappe — a notched or stepped wall as much as a
/// rectangle, and a region whose closure holds the apex, where `n` is
/// undefined on a set of no area. What it needs, each decided by name:
///
/// - **edges on the cone** — generators through the apex, coaxial
///   sections, plane sections (the incidence premises,
///   [`require_on_cone`]), each conic's span within a period
///   ([`require_cone_conic_spans`]);
/// - **one nappe** — the boundary does not cross the apex
///   (`ConeFaceRead::Nappe`, in [`cone_loops`]);
/// - **closed loops** that bound the region **once**, decided as on the
///   periodic charts ([`closure`]): every junction closes, its gap read
///   in space (in [`cone_loops`]); each loop off the apex
///   winds a whole number of turns, read off its edges' own turns about
///   the axis ([`cone_loop_winding`]), and the face's loops wind as a
///   boundary does, the apex winding back the balance of a face that
///   holds it — a cap, a band of two rims, never two turns; a loop
///   through the apex sweeps at most a turn
///   (`ConeFaceRead::ApexLoopSweep`) and its rings wind nothing; no loop
///   meets itself at a vertex ([`require_cone_loop_vertices_distinct`])
///   but at the apex, where a loop that passes it more than once, at
///   one vertex, is lobes that cover the face's side there once
///   ([`require_apex_lobes`]);
///   and every loop that does not bound the face (a cap's rim, a
///   band's two, a loop through the apex) is a hole, wound against
///   those that do (`FaceRead::RingWinding`) and, together, inside them
///   ([`require_cone_holes`]);
/// - **a side** — the area `A⃗` encodes is not zero
///   (`ConeFaceRead::AreaSide`, in [`cone_loops`]), the side tier 3's
///   check 6 compares with `Face::sense`.
///
/// **Not decided: a loop that crosses itself between vertices.** Two
/// edges of one loop that cross at interior points bound lobes of
/// opposite sign, and the vector area is their difference. No closed
/// form here decides edge-edge crossing — the sphere's Gauss–Bonnet
/// shares the residual — so it is the body validity's; nor is a hole
/// decided to lie inside the loops that bound the face, beyond the sum
/// of the holes.
///
/// # Errors
///
/// [`PropsError::Unimplemented`] for a spline or spiric edge;
/// [`PropsError::OffSurface`] for an edge off the cone;
/// [`PropsError::NappeSpanning`] for a face on both nappes;
/// [`PropsError::DegenerateFace`] for a face of no area;
/// [`PropsError::ChartLoopOpen`] for a loop that does not close;
/// [`PropsError::LoopsWindChart`] for loops that wind as no boundary
/// does;
/// [`PropsError::ConeLoop`] naming the decide for a loop through the
/// apex sweeping past a turn, one that meets itself at a vertex off the
/// apex, one that passes the apex at two vertices, lobes that meet off
/// the apex or cover its side there other than once, a ring
/// that reaches the apex, and an ellipse arc's span not forward or past
/// a period;
/// [`PropsError::RingWoundWithFace`] for a ring wound with the face;
/// [`PropsError::HolesExceedFace`] for holes that cover more than the
/// loops that bound the face; [`PropsError::Escalated`] for an in-band
/// decision.
pub fn cone_face_contribution<T: Decide>(
    cone: &Surface<T>,
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let (read, turns) = cone_face_read(cone, apex, axis, slope, loops, band)?;
    let edges = loops.iter().flat_map(|lp| lp.iter());
    assert_eq!(
        edges.clone().count(),
        turns.edges.len(),
        "a cone face's turns are its edges', one each"
    );
    let measured = cone_shape::shape_and_area(&cone_shape::ConeFace {
        apex,
        axis: axis.get(),
        slope,
        nappe: read.nappe,
        anchor: read.anchor,
        edges: edges.zip(turns.edges).collect(),
        holds_apex: turns.holds_apex,
        va: read.va,
    })
    .ok_or(PropsError::DegenerateFace)?;
    Ok(FaceContribution {
        flux: read.anchor.from(Point3::origin()).dot(read.va) + measured.shape,
        area: measured.area.abs(),
    })
}

/// **A loop through the apex sweeps at most a turn**: its net azimuth
/// `total` (signed, in the loop's sense) at the arm `arm`, decided
/// definitely nonzero (`ConeFaceRead::ApexLoopNet`; a loop sweeping none
/// bounds nothing and refuses) and not over a turn
/// (`ConeFaceRead::ApexLoopSweep`, the turn rule), each refusing as
/// [`PropsError::ConeLoop`]. Its answer is the sweep's decided sense.
fn apex_loop_sweep<T: Decide>(total: T, arm: T, band: Band) -> Result<NonzeroSign, PropsError> {
    let escalated = |cause| PropsError::Escalated {
        cause,
        check: PropsCheck::Inventory,
    };
    let (sense, extent) =
        Extent::decide_signed(ConeFaceRead::ApexLoopNet, total, InfSpeed::new(arm), band).map_err(
            |e: geom_core::decision::Escalation<ConeFaceRead>| match e
                .source()
                .margin
                .rejected_sign()
            {
                Some(Sign::Zero) => PropsError::ConeLoop {
                    what: ConeFaceRead::ApexLoopNet.key(),
                },
                _ => escalated(e.erased()),
            },
        )?;
    let sweep = ConeFaceRead::ApexLoopSweep;
    match Period::angle().not_over(TurnRows::exact(sweep), extent, Exact::new(arm), band) {
        Ok(true) => Ok(sense),
        Ok(false) => Err(PropsError::ConeLoop { what: sweep.key() }),
        Err(undecided) => Err(escalated(undecided.diag.erased())),
    }
}

/// **A cone face's loops, read and decided to bound its region once** —
/// the one reading the flux arm ([`cone_face_contribution`]) and the
/// material sign ([`cone_material_sign`]) share, so the side the gate
/// answers is one the flux lane would measure: [`cone_loops`], then the
/// loops' windings as a boundary's (a loop through the apex sweeping
/// once round, and the apex the puncture the others wind on balance),
/// every loop's vertices apart, and every loop that does not bound the
/// face a hole within those that do ([`require_cone_holes`]).
fn cone_face_read<T: Decide>(
    cone: &Surface<T>,
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<(ConeLoops<T>, ConeTurns<T>), PropsError> {
    let Some((&outer, rings)) = loops.split_first() else {
        return Err(PropsError::NotIsoRectangle {
            what: "curved face with an empty boundary",
        });
    };
    let read = cone_loops(apex, axis, slope, loops, band)?;
    let w = cone_loop_winding(cone, apex, axis, outer, AtApex::AlongGenerator, band)?;
    let rings = rings
        .iter()
        .map(|ring| cone_loop_winding(cone, apex, axis, ring, AtApex::Refuse, band))
        .collect::<Result<Vec<_>, _>>()?;
    let ring_charts = || rings.iter().map(|r| &r.chart);
    let mut holds_apex = w.through_apex;
    let windings = if w.through_apex {
        // A loop through the apex has no winding: the azimuth it sweeps
        // is a sector's, a slit cap's whole turn admitted. One that
        // passes the apex more than once is lobes pinched there.
        if w.apex_starts.len() > 1 {
            require_apex_lobes(cone, apex, axis, outer, &w.apex_starts, band)?;
        } else {
            apex_loop_sweep(w.total, w.arm, band)?;
            require_cone_loop_vertices_distinct(apex, axis, &w, band)?;
        }
        let mut windings = vec![[0]];
        windings.extend(closure::closed_loop_turns(ring_charts(), band)?);
        // A ring that winds the axis beside a loop through the apex is not
        // read: such a face can bound one region (a band whose inner
        // boundary is a slit cap, a cap less a sector at the apex), but
        // these windings are no closed boundary's on the chart, and the
        // closed form refuses them rather than read them
        // (`work/spiricarm/cone-apex-loop-beside-a-winding-rim-refuses-a-region-it-bounds`).
        if windings.iter().any(|&k| k != [0]) {
            return Err(PropsError::LoopsWindChart);
        }
        windings
    } else {
        let windings =
            closure::closed_loop_turns(core::iter::once(&w.chart).chain(ring_charts()), band)?;
        // The apex is the chart's puncture: a face whose loops wind it on
        // balance holds it, and it winds back.
        let total: i64 = windings.iter().map(|k| k[0]).sum();
        let mut with_apex = windings.clone();
        if total != 0 {
            with_apex.push([-total]);
            holds_apex = true;
        }
        closure::require_boundary_windings(&with_apex)?;
        require_cone_loop_vertices_distinct(apex, axis, &w, band)?;
        windings
    };
    for r in &rings {
        require_cone_loop_vertices_distinct(apex, axis, r, band)?;
    }
    require_cone_holes(&read, &windings, band)?;
    let edges = core::iter::once(&w)
        .chain(&rings)
        .flat_map(|w| w.turns.iter().copied())
        .collect();
    Ok((read, ConeTurns { edges, holds_apex }))
}

/// How a cone face's edges turn about its axis ([`cone_face_read`]).
struct ConeTurns<T> {
    /// Each edge's turn, loop by loop ([`ConeWinding::turns`]).
    edges: Vec<T>,
    /// Whether the face's closure holds the apex: a loop passes it, or
    /// the loops wind it on balance.
    holds_apex: bool,
}

/// A cone face's loops, read once for its flux and its side.
struct ConeLoops<T: Real> {
    /// The face's anchor ([`super::face_anchor`]).
    anchor: FaceAnchor<T>,
    /// The nappe the face lies on, `±1` along the stored axis.
    nappe: T,
    /// The vector area of every loop, summed about the anchor's lever.
    va: Vec3<T>,
    /// The side the loops encode, definite.
    side: Sign,
    /// Each loop's signed area and an upper bound on its length, the
    /// area signed as `side` reads the whole's, in the order stored.
    per_loop: Vec<(T, T)>,
}

/// **The material side a cone face's loops encode**, and the vector
/// area its flux reads ([`cone_face_contribution`]): the sign of its
/// area against the chart normal, off the axial vector area.
///
/// Every edge must lie on the cone, decided as incidence
/// ([`PropsError::OffSurface`], [`require_on_cone`]), and a line must be
/// a generator besides, the inventory's question. Every circle and ellipse span is decided within a period
/// ([`require_cone_conic_spans`]) before any reader takes it.
///
/// The chart normal makes `n·axis = −sin α` on the `v > 0` nappe and
/// `+sin α` on the other, so a face whose traversal places it left of
/// its loops under the chart normal has `axis·A⃗ = ∓sin α·Area`. The
/// encoded side is therefore the sign of `−ν·axis·A⃗ / sin α`, with `ν`
/// the nappe's sign, metered as the mean width over an upper bound on
/// the boundary length (`ConeFaceRead::AreaSide`); a face of no width
/// encodes none and is degenerate.
///
/// The nappe is read off the edges' endpoint slants
/// (`ConeFaceRead::Nappe`), which bound each edge for the carriers a cone
/// face carries: a generator runs between its ends, a rim holds one
/// height, and a plane section that is an ellipse lies on one nappe
/// whole. A spline or spiric edge could cross the apex between its
/// ends, so it refuses. A boundary with ends on both nappes crosses the
/// apex; one whose ends are all on it bounds nothing.
///
/// A vector area is the region's only for a closed loop, so every loop
/// must close, under the periodic charts' closure decision with its gap
/// read in space ([`PropsError::ChartLoopOpen`] otherwise).
fn cone_loops<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<ConeLoops<T>, PropsError> {
    let (sin_a, cos_a) = slope.sin_cos();
    let slant = |p: Point3<T>| (p - apex).dot(axis.get()) / cos_a;
    for &edges in loops {
        for e in edges {
            require_on_cone(apex, axis, slope, e, band)?;
        }
        require_cone_conic_spans(edges, band)?;
    }
    let anchor = super::loops_anchor(loops).ok_or_else(empty_boundary)?;
    let (mut ends, mut length, mut axial, mut va) =
        (Vec::new(), T::zero(), T::zero(), Vec3::zero());
    let mut per_loop = Vec::with_capacity(loops.len());
    for &edges in loops {
        // The cone's chart is periodic only in how its azimuth is read:
        // in space a junction's gap has no period to take off, and is
        // read there, the apex with it.
        for (e, next) in edges.iter().zip(edges.iter().cycle().skip(1)) {
            closure::require_gap_closed(
                (e.traversal_ends().1 - next.traversal_ends().0).norm(),
                band,
            )?;
        }
        let mut loop_length = T::zero();
        for e in edges {
            let l = cone_edge_length(e)?;
            length = length + l;
            loop_length = loop_length + l;
            ends.push(slant(e.p0()));
            ends.push(slant(e.p1()));
        }
        let loop_va = loops_vector_area(&[edges], anchor.lever)?;
        let loop_axial = axis.get().dot(loop_va);
        axial = axial + loop_axial;
        va = va + loop_va;
        per_loop.push((loop_axial, loop_length));
    }
    let nappe = cone_nappe(&ends, band)?;
    let side = match mean_width_side(
        ConeFaceRead::AreaSide,
        (-(nappe * axial) / sin_a, length),
        band,
    )? {
        Sign::Zero => return Err(PropsError::DegenerateFace),
        side => side,
    };
    Ok(ConeLoops {
        anchor,
        nappe,
        va,
        side,
        per_loop: per_loop
            .iter()
            .map(|&(a, l)| (-(nappe * a) / sin_a, l))
            .collect(),
    })
}

/// **The nappe a cone face's boundary lies on**, `±1`, off the slants
/// `ends` that bound it (`ConeFaceRead::Nappe`): slants decided on both
/// sides of the apex cross it ([`PropsError::NappeSpanning`]), and slants
/// all at the apex bound nothing ([`PropsError::DegenerateFace`]).
fn cone_nappe<T: Decide>(ends: &[T], band: Band) -> Result<T, PropsError> {
    let (lo, hi) = min_max(ends.iter().copied())?;
    match (
        classify_as(ConeFaceRead::Nappe, Margin::of(lo), band, PropsCheck::Exact)?,
        classify_as(ConeFaceRead::Nappe, Margin::of(hi), band, PropsCheck::Exact)?,
    ) {
        (Sign::Negative, Sign::Positive) => Err(PropsError::NappeSpanning),
        (_, Sign::Positive) => Ok(T::one()),
        (Sign::Negative, _) => Ok(-T::one()),
        _ => Err(PropsError::DegenerateFace),
    }
}

/// **The gates a cone cap passes before the cap quadrature reads it**
/// (`topo`'s curved-rim lane, for a cone face a spiric or a spline
/// bounds), on the cone of `apex`, `axis` and `slope`, the closed
/// form's (`cone_loops`) where they apply to the
/// carrier:
/// a line, a circle or an ellipse lies on the cone (`require_on_cone`)
/// with its conic span decided (`require_cone_conic_spans`), and every
/// edge's slant range, read off its cover over its span along the axis
/// (`Curve3::cover_over`, a spline's its control hull's), lies on one
/// nappe (`cone_nappe`). A spline's or a
/// spiric's distance off the cone is not decided here, nor charged
/// (`work/sectcone/the-cone-cap-lane-charges-no-pad-for-a-fitted-edge-off-the-cone.md`).
///
/// # Errors
///
/// [`PropsError::NappeSpanning`], [`PropsError::DegenerateFace`],
/// `require_on_cone`'s and `require_cone_conic_spans`'s refusals.
pub fn require_cone_cap<T: Decide>(
    (apex, axis, slope): (Point3<T>, UnitVec3<T>, geom::ConeSlope<T>),
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<(), PropsError> {
    let cos_a = slope.cos();
    let mut ends = Vec::new();
    for &edges in loops {
        for e in edges {
            if !e.carrier.is_curved() || e.carrier.conic().is_some() {
                require_on_cone(apex, axis, slope, e, band)?;
            }
            let (lo, hi) = e
                .carrier
                .cover_over(geom::cover::ParamWindow::new(e.t0, e.t1))
                .map_err(|_| PropsError::QuadratureUnsupported {
                    what: "a cone cap edge with no cover over its span",
                })?
                .range_along(apex, axis.get());
            ends.extend([lo / cos_a, hi / cos_a]);
        }
        require_cone_conic_spans(edges, band)?;
    }
    cone_nappe(&ends, band).map(|_| ())
}

/// **An edge lies on the cone**, each incidence decided at the true
/// distance from the cone of the edge's farthest point, every one
/// through the cone's residual ([`cone_offset`]):
///
/// - a line lies on it, and is a generator as the inventory's question
///   ([`require_cone_generator`]), under the iso parse's names;
/// - a circle is coaxial (`FaceRead::CircleAxisClass`) at the cone's
///   radius for its height (`RimRead::Fit`, the residual at the radius
///   and the centre's axial height), and neither tilted
///   (`ConeFaceRead::CircleTilt`) nor off the axis
///   (`ConeFaceRead::CircleOffAxis`) by more than the band. With the
///   other two exact, a circle tilted by `θ` is off the cone by at most
///   `r·(sin θ·sin α + (1 − cos θ)·cos α)` and one whose centre is `o`
///   off the axis by at most `o·cos α`, both attained. The iso parse
///   asks besides whether it is the iso rim ([`require_rim_incidence`]);
/// - an ellipse arc is bounded off the cone over its whole span
///   ([`require_cone_ellipse`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn require_on_cone<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    e: &LoopEdge<T>,
    band: Band,
) -> Result<(), PropsError> {
    match e.carrier {
        Curve3::Line(geom::Line { dir, .. }) => {
            require_cone_generator(apex, axis, slope, dir, e, band)
        }
        Curve3::Circle(circle) => {
            let (center, n_c) = (circle.frame().origin(), circle.axis());
            let r_c = circle.radius();
            require_cone_circle(apex, axis, slope, (center, n_c, r_c), &e.carrier, band).map(|_| ())
        }
        Curve3::Ellipse(conic_k) => require_cone_ellipse(apex, axis, slope, conic_k, e, band),
        Curve3::Nurbs(_) | Curve3::Spiric { .. } | Curve3::Periodic(_) => {
            Err(PropsError::Unimplemented)
        }
    }
}

/// [`require_on_cone`]'s circle arm, shared with the iso parse
/// ([`cone_boundary`]), which reads the returned axis class as the
/// rim's sense.
#[allow(clippy::too_many_arguments)]
fn require_cone_circle<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    (center, n_c, r_c): (Point3<T>, Vec3<T>, T),
    circle: &Curve3<T>,
    band: Band,
) -> Result<NonzeroSign, PropsError> {
    let (sin_a, cos_a) = slope.sin_cos();
    let axis = axis.get();
    let rim = crate::ExtentBall::of_covered(circle.cover().as_ref().ok()).lever();
    let s = classify_as(
        FaceRead::CircleAxisClass,
        Margin::levered(n_c.dot(axis), rim),
        band,
        PropsCheck::Inventory,
    )?;
    let Some(s) = s.nonzero() else {
        return Err(PropsError::OffSurface {
            what: FaceRead::CircleAxisClass.key(),
        });
    };
    let w = center - apex;
    require_zero(
        RimRead::Fit,
        Margin::of(cone_offset(r_c, w.dot(axis).abs(), slope)),
        band,
        Premise::OnSurface,
    )?;
    let cos_t = n_c.dot(axis).abs();
    require_zero(
        ConeFaceRead::CircleTilt,
        Margin::levered(
            n_c.cross(axis).norm() * sin_a + (T::one() - cos_t) * cos_a,
            rim,
        ),
        band,
        Premise::OnSurface,
    )?;
    require_zero(
        ConeFaceRead::CircleOffAxis,
        // The rim centre's offset from the axis, projected onto the
        // cone's normal: the rim's elevation off the cone.
        Margin::of((w - axis * w.dot(axis)).norm() * cos_a),
        band,
        Premise::OnSurface,
    )?;
    Ok(s)
}

/// **An ellipse arc lies on the cone over its whole span**, bounded,
/// not sampled (`ConeFaceRead::EllipseOnCone`).
///
/// With `w` a point's offset from the apex, `h = w·axis` and `ρ` its
/// distance from the axis, the cone's quadric residual
/// `Q = ρ²·cos²α − h²·sin²α` — formed from the radial and axial parts
/// apart, which do not cancel against each other toward a needle as
/// `cos²α·|w|² − h²` does — factors as
/// `(ρ·cos α − |h|·sin α)·(ρ·cos α + |h|·sin α)`: the elevation times a
/// second factor. So the elevation is at most `|Q|` over a lower bound
/// on that factor, metres, and that bound is taken over the
/// span in 128 equal pieces, each about its midpoint `t_m`, and decided
/// once at its largest.
///
/// On a piece, with `δ = t − t_m`, the carrier is
/// `W + A·x + B·y`, where `x = cos δ − 1`, `y = sin δ`, `W` the
/// midpoint's offset from the apex, read from the point the ellipse
/// stores ([`geom::Conic::point_at`]), and `A = −P″(t_m)`,
/// `B = P′(t_m)` the ellipse's axis vectors turned to `t_m`, which read
/// no position. Since `x² + 2x + y² = 0`, `Q` is
/// `k₀ + k_x·x + k_y·y + k_xx·x² + k_xy·x·y`, whose five coefficients are
/// unique — all zero for an ellipse on the cone — and are read off the
/// quadratic form at the midpoint, so they carry the rounding of points
/// near the face, not of a carrier that may reach far past it; `k₀`,
/// which no small factor scales, is `Q` at the midpoint taken as its
/// two factors, the first the midpoint's own elevation. Over the
/// piece `|x| ≤ X = 1 − cos δ_max` and `|y| ≤ Y = sin δ_max`, which
/// bound `|Q|`. The piece's `|h|` is bounded below by the larger of
/// `|h_m| − |A·axis|·X − |B·axis|·Y` and the whole carrier's minimum,
/// `|h_m − A·axis| − ‖(A·axis, B·axis)‖`; its least over the pieces is
/// decided positive first (`ConeFaceRead::EllipseNappe`), since an
/// ellipse on the cone lies on one nappe clear of the apex.
///
/// The pieces are many because the parameter is slow where a section
/// is sharp: near the vertex nearest the apex an eccentric section's
/// `A` is its major semi-axis while `|h|` is small, so a piece must be
/// short for `|A|·X` — and the rounding the coefficients carry at that
/// scale — to stay small against `|h|`.
///
/// The second factor is bounded below on a piece by
/// `ρ_low·cos α + |h|_low·sin α`, `ρ_low` the midpoint's distance from
/// the axis less what `A` and `B` can move it over the piece. The bound
/// over-reads the elevation by the spread of `ρ` and `|h|` across a
/// piece and by the triangle inequality over the five terms.
fn require_cone_ellipse<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    conic_k: geom::Ellipse<T>,
    e: &LoopEdge<T>,
    band: Band,
) -> Result<(), PropsError> {
    use geom::Conic;
    let (sin_a, cos_a) = slope.sin_cos();
    let axis = axis.get();
    let (sin2, cos2) = slope.squares();
    let perp = |p: Vec3<T>| p - axis * p.dot(axis);
    let m = |p: Vec3<T>, q: Vec3<T>| perp(p).dot(perp(q)) * cos2 - p.dot(axis) * q.dot(axis) * sin2;
    let piece = (e.t1 - e.t0) / T::from_f64(128.0);
    let half = (piece / T::from_f64(2.0)).abs();
    let x_max = T::one() - half.min(T::pi()).cos();
    let y_max = half.min(T::pi() / T::from_f64(2.0)).sin();
    let mut middle = T::from_f64(0.5);
    let (mut h_low, mut elevation) = (T::zero(), T::zero());
    for k in 0..128 {
        let t_m = e.t0 + piece * middle;
        let (am, bm) = (
            -conic_k.second_derivative_at(t_m),
            conic_k.derivative_at(t_m),
        );
        let w = conic_k.point_at(t_m) - apex;
        let (hm, ha, hb) = (w.dot(axis), am.dot(axis), bm.dot(axis));
        let h = (hm.abs() - ha.abs() * x_max - hb.abs() * y_max)
            .max((hm - ha).abs() - (ha.powi(2) + hb.powi(2)).sqrt());
        let mbb = m(bm, bm);
        let rho = perp(w).norm();
        let q_max = (cone_offset(rho, hm.abs(), slope) * (rho * cos_a + hm.abs() * sin_a)).abs()
            + (m(w, am) - mbb).abs() * T::from_f64(2.0) * x_max
            + m(w, bm).abs() * T::from_f64(2.0) * y_max
            + (m(am, am) - mbb).abs() * x_max.powi(2)
            + m(am, bm).abs() * T::from_f64(2.0) * x_max * y_max;
        let rho_low = (rho - perp(am).norm() * x_max - perp(bm).norm() * y_max).max(T::zero());
        let piece_elevation = q_max / (rho_low * cos_a + h * sin_a);
        (h_low, elevation) = if k == 0 {
            (h, piece_elevation)
        } else {
            (h_low.min(h), elevation.max(piece_elevation))
        };
        middle = middle + T::one();
    }
    if classify_as(
        ConeFaceRead::EllipseNappe,
        Margin::of(h_low),
        band,
        PropsCheck::Inventory,
    )? != Sign::Positive
    {
        return Err(PropsError::OffSurface {
            what: ConeFaceRead::EllipseNappe.key(),
        });
    }
    require_zero(
        ConeFaceRead::EllipseOnCone,
        Margin::of(elevation),
        band,
        Premise::OnSurface,
    )?;
    Ok(())
}

/// **A line segment lies on the cone, and is a generator.**
///
/// Incidence first (`MeridianRead::OnSurface`), at an upper bound on
/// the segment's distance from the cone, which at a point is `|f|`,
/// `f = ρ·cos α − |h|·sin α` ([`cone_offset`]), with `ρ` its distance
/// from the axis and `h` its height above the apex. Along the segment
/// `h` is affine and `ρ` convex, so on each piece of it either side of
/// the apex's plane `f` is convex: greatest at the piece's ends — the
/// segment's, and where it crosses the plane, `f = ρ·cos α` — and below
/// the chord of theirs by at most `cos α` times the radial sag
/// ([`radial_sag`]). The ends and the crossing are exact.
///
/// Then whether the on-surface line is a generator, the inventory's
/// question (`MeridianRead::Generator`, [`cone_generator_miss`]): how far
/// it leaves the line through the apex and its farther end. A line on the
/// cone through the apex is a generator, and a line tipped in the tangent
/// plane misses the apex to first order while it leaves the cone to
/// second.
fn require_cone_generator<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    dir: UnitVec3<T>,
    e: &LoopEdge<T>,
    band: Band,
) -> Result<(), PropsError> {
    let cos_a = slope.cos();
    let radial = |p: Point3<T>| {
        geom::Line {
            origin: apex,
            dir: axis,
        }
        .offset(p)
    };
    let (q0, q1) = (radial(e.p0()), radial(e.p1()));
    let (h0, h1) = (
        (e.p0() - apex).dot(axis.get()),
        (e.p1() - apex).dot(axis.get()),
    );
    let f0 = cone_offset(q0.norm(), h0.abs(), slope);
    let f1 = cone_offset(q1.norm(), h1.abs(), slope);
    // Over a piece on one side of the apex's plane: the larger end, and
    // the depth inside.
    let piece = |qa: Vec3<T>, fa: T, qb: Vec3<T>, fb: T| {
        fa.max(fb).max(radial_sag(qa, qb) * cos_a - fa.min(fb))
    };
    let whole = piece(q0, f0, q1, f1);
    // Split where the segment crosses the plane, at radial `qc`.
    let qc = (q0 * h1 - q1 * h0) * (T::one() / (h1 - h0));
    let fc = qc.norm() * cos_a;
    let split = piece(q0, f0, qc, fc).max(piece(qc, fc, q1, f1));
    let span = h0.abs() + h1.abs();
    let worst = (h0 * h1).select_le_zero(span.select_le_zero(whole, split), whole);
    require_zero(
        MeridianRead::OnSurface,
        Margin::of(worst),
        band,
        Premise::OnSurface,
    )?;
    require_zero(
        MeridianRead::Generator,
        cone_generator_miss(apex, dir, e),
        band,
        Premise::Inventory,
    )
}

/// **How far a cone edge leaves the generator through its farther end**,
/// the one ruling reading ([`ruling_miss`]) against the line from the
/// apex through whichever end of the span is farther from it (the
/// well-conditioned one: a span end near the apex names its generator's
/// direction poorly). Zero on a line through the apex; with the edge on
/// the cone, Zero on a generator alone. The end is chosen by
/// [`Real::select_le_zero`], decided nowhere: either choice is a sound
/// reading, and an unread candidate's NaN (an end at the apex) is not
/// read.
fn cone_generator_miss<T: Decide>(apex: Point3<T>, dir: UnitVec3<T>, e: &LoopEdge<T>) -> Margin<T> {
    // The far end lies on the line through the apex and itself, so the
    // reading is the near end's distance: read at the stored point, a
    // span of none, with no `dir·Δt` rounding to re-derive the far end.
    let through = |near: Point3<T>, far: Vec3<T>| {
        ruling_miss(
            &geom::Line { origin: near, dir },
            (T::zero(), T::zero()),
            Ruling::Generator {
                through: apex,
                g: far.normalize(),
            },
        )
        .value()
    };
    let (q0, q1) = (e.p0() - apex, e.p1() - apex);
    Margin::of((q1.norm() - q0.norm()).select_le_zero(through(e.p1(), q0), through(e.p0(), q1)))
}

/// **How far a segment sags inside the chord of its ends' radii**, with
/// `q0`, `q1` the ends' radial vectors from an axis and `ρ = ‖q‖`: its
/// radius at `λ ∈ [0, 1]` is at least `(1 − λ)·ρ0 + λ·ρ1` less this.
///
/// That chord `c` meets `c² − ρ(λ)² = λ(1 − λ)·N`, with
/// `N = (ℓ − δ)(ℓ + δ)`, `ℓ = ‖q1 − q0‖`, `δ = |ρ1 − ρ0|`, so the sag is
/// `λ(1 − λ)·N / (c + ρ(λ)) ≤ λ(1 − λ)·N / c ≤ N / (√ρ0 + √ρ1)²`, the
/// last the greatest over `λ` of the one before, and so within a factor
/// 2 of the greatest sag. Read as the least of that, `2·N / (ℓ + δ)`
/// and `2·(ℓ − δ)` (equal in reals; `(ℓ + δ) / (√ρ0 + √ρ1)² ≤ 2`, as
/// `ℓ + δ ≤ 2·max ρ`): the last has no denominator to vanish on a piece
/// of a generator that ends at the apex, whose ends both read on the
/// axis.
///
/// `N` is formed without the cancellation `ℓ − δ` carries:
/// `N = ℓ² − δ² = 2·(ρ0·ρ1 − q0·q1)`, and where `q0·q1 ≥ 0` that is
/// also `2·‖q0 × q1‖² / (ρ0·ρ1 + q0·q1)` (Lagrange's identity), the
/// lesser of the two read. A generator's
/// ends are radially parallel, so its `N` is rounding squared; read as
/// the difference of two norms, the interval scalar loses their
/// dependence and encloses a sag of the norms' own width (`≈ 1e-12` on
/// a wall 410 out, past `ε = 1e-12`).
fn radial_sag<T: Real>(q0: Vec3<T>, q1: Vec3<T>) -> T {
    let (r0, r1) = (q0.norm(), q1.norm());
    let (l, d) = ((q1 - q0).norm(), (r1 - r0).abs());
    let two = T::one() + T::one();
    let (rr, dot) = (r0 * r1, q0.dot(q1));
    let tiny = T::from_f64(f64::MIN_POSITIVE);
    // Both forms enclose `N`, so the lesser does: the second is tight
    // where the first cancels, and the first holds the second where an
    // end within rounding of the axis leaves its denominator, floored,
    // near nothing.
    let direct = two * (rr - dot);
    let n = dot.select_le_zero(
        direct,
        direct.min(two * q0.cross(q1).norm_squared() / (rr + dot).max(tiny)),
    );
    let roots = (r0.sqrt() + r1.sqrt()).powi(2).max(tiny);
    // Three bounds on the one sag, the least taken: `2·(ℓ − δ)`, which
    // has no denominator to vanish where both ends are on the axis but
    // carries the cancellation, and the two quotients of `N`.
    (n / roots)
        .min(two * n / (l + d).max(tiny))
        .min(two * (l - d))
}

/// **Every conic span the cone reads, decided.** The cone's flux lane
/// and material sign integrate each edge's stored span through
/// [`loop_vector_area`] and [`cone_edge_length`], and its winding reads
/// it through [`cone_loop_winding`], on every loop, rings included,
/// and none of them mints a [`Rim`]. A circle
/// on a cone is a coaxial section, so its span is a rim's and is decided
/// under the rim's names at its own radius ([`require_rim_span`]). An
/// ellipse arc is no rim: its span is decided under its own names,
/// `FaceRead::EllipseSpanForward` / `FaceRead::EllipseSpanWinding`,
/// at certification's ellipse rates (the speed floor forward, and the inf
/// and sup over the turn's defect for the turn), refusing as
/// [`PropsError::ConeLoop`].
fn require_cone_conic_spans<T: Decide>(
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<(), PropsError> {
    for e in edges {
        match e.carrier {
            Curve3::Circle(circle) => {
                let radius = circle.radius();
                require_rim_span(e, radius, band)?;
            }
            Curve3::Ellipse(..) => {
                require_ellipse_span(e, band, |what| PropsError::ConeLoop { what })?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// **An ellipse arc's span, decided** at certification's ellipse rates:
/// forward at the speed floor, its turn at the inf and the sup over the
/// turn's defect. Asked by the cone ([`require_cone_conic_spans`]) and by
/// an elliptic cylinder's face ([`super::elliptic`]), each refusing in its
/// own variant.
pub(super) fn require_ellipse_span<T: Decide>(
    e: &LoopEdge<T>,
    band: Band,
    refuse: fn(&'static str) -> PropsError,
) -> Result<Extent<T>, PropsError> {
    let Some(floor) = geom::carrier_speed::speed_floor(&e.carrier) else {
        unreachable!("`speed_floor` answers an ellipse")
    };
    let rows = crate::rows::PROPS_ELLIPSE_SPAN_WINDING;
    require_span_within_period(
        (e.t0, e.t1),
        floor,
        |extent| {
            let rate = geom::carrier_speed::turn_defect_rate(&e.carrier, e.t0, extent);
            (rate, rows)
        },
        FaceRead::EllipseSpanForward,
        band,
        refuse,
    )
}

/// An upper bound on a cone boundary edge's length: a conic's speed is
/// at most its major semi-axis.
fn cone_edge_length<T: Decide>(e: &LoopEdge<T>) -> Result<T, PropsError> {
    match e.carrier {
        Curve3::Line(_) => Ok((e.p1() - e.p0()).norm()),
        Curve3::Circle(_) | Curve3::Ellipse(_) => match e.carrier.conic() {
            Some(k) => Ok(k.speed_hi() * (e.t1 - e.t0).abs()),
            None => unreachable!("a circle or an ellipse is a conic"),
        },
        Curve3::Nurbs(_) | Curve3::Spiric { .. } | Curve3::Periodic(_) => {
            Err(PropsError::Unimplemented)
        }
    }
}

/// The material side a cone face's loops encode, read by the flux
/// lane's own decides ([`cone_face_read`]), so the side it answers is
/// one the flux lane measures. No iso premise: a notched or trimmed face encodes its side as a
/// rectangle does.
fn cone_material_sign<T: Decide>(
    cone: &Surface<T>,
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    Ok(MaterialSign::Encoded(
        cone_face_read(cone, apex, axis, slope, loops, band)?.0.side,
    ))
}

/// **A ringed cone face's holes lie inside it.** The face lies inside
/// the loops that bound it — a band's two rims, which wind the axis
/// opposite ways; the one loop that winds the axis about the apex the
/// face holds; or else the first loop stored — and every other loop is
/// a hole. Each hole is wound against those loops together
/// (`FaceRead::RingWinding` against their side, `ConeFaceRead::OuterSide`,
/// read off their signed areas summed), and the face's side
/// (`ConeFaceRead::AreaSide`) is theirs: holes that cover more than they
/// do — overlapping one another or leaving the face — turn the whole's
/// sign, and that is [`PropsError::HolesExceedFace`], not a ring wound
/// with the face.
///
/// Tier 3 reads a cone face's side off its outer loop alone
/// ([`boundary_material_sign_loops`]), so this is the one check of a
/// cone ring's orientation a body at rest gets.
fn require_cone_holes<T: Decide>(
    read: &ConeLoops<T>,
    windings: &[[i64; 1]],
    band: Band,
) -> Result<(), PropsError> {
    let wound: Vec<usize> = (0..windings.len())
        .filter(|&i| windings[i] != [0])
        .collect();
    let bounds = if wound.is_empty() { vec![0] } else { wound };
    let holes: Vec<(T, T)> = (0..windings.len())
        .filter(|i| !bounds.contains(i))
        .map(|i| read.per_loop[i])
        .collect();
    if holes.is_empty() {
        return Ok(());
    }
    let outer = bounds.iter().fold((T::zero(), T::zero()), |(a, l), &i| {
        let (ai, li) = read.per_loop[i];
        (a + ai, l + li)
    });
    let outer = match mean_width_side(ConeFaceRead::OuterSide, outer, band)? {
        Sign::Zero => return Err(PropsError::DegenerateFace),
        side => side,
    };
    require_holes_against(outer, &holes, band)?;
    if read.side == outer {
        Ok(())
    } else {
        Err(PropsError::HolesExceedFace)
    }
}

/// **A cone loop that passes its apex more than once is one face
/// pinched there**, its lobes covering the face's side at the apex once.
/// `apex_starts` are the edges that leave the apex; between two of them
/// the loop is a lobe, a loop through the apex once. The vector area is
/// the lobes' sum ([`cone_loops`]), which is the face's when:
///
/// - **every pass is at one vertex** (`ConeFaceRead::ApexVertices`): the
///   edges that leave the apex start at one vertex tag. Two distinct
///   vertices at the apex are two cones of material meeting there, the
///   pinch `topo::loop_points` names (two distinct vertices on one point
///   key); a face pinched at one vertex is that vertex met twice. The
///   tags identify vertices ([`LoopEdge`]'s trust boundary), so the two
///   readings agree on a body's flattening.
/// - **each lobe is a loop through the apex once**, decided as one
///   ([`cone_loop_winding`], [`apex_loop_sweep`],
///   [`require_cone_loop_vertices_distinct`]);
/// - **no two lobes meet off the apex** (`ConeFaceRead::ApexLobeVertex`,
///   in space, at every vertex, a passage across a cut included):
///   azimuths read lobe by lobe cannot tell a seam's two copies from one
///   vertex met twice, so any such meeting refuses;
/// - **at the apex the lobes cover the face's side once**
///   (`ConeFaceRead::ApexLobes`). Near the apex a lobe holds the wedge its
///   sweep turns through from the ruling it leaves along, on the face's
///   side for one sense of sweep and off it (a notch) for the other.
///   The wedges' sides, read as azimuths and grouped where they are
///   decided one ruling, part the turn
///   into arcs; on every arc the signed count of wedges must be `0` or
///   one sign's `1`, and `1` on some arc.
///
/// The last is decided at the apex only. With no two edges crossing
/// between vertices — the closed form's premise, decided by none of its
/// readings ([`cone_face_contribution`]) — lobes that cover the apex once
/// bound the face once. Two meters stand at the apex, each its
/// question's: a lobe's sweep at its own widest radius, and a pair of
/// wedge sides at the shorter of its two rulings, where both exist.
/// Sides group into rulings only where the grouping is an equivalence
/// (`ConeFaceRead::ApexLobeSide` otherwise).
fn require_apex_lobes<T: Decide>(
    cone: &Surface<T>,
    apex: Point3<T>,
    axis: UnitVec3<T>,
    edges: &[LoopEdge<T>],
    apex_starts: &[usize],
    band: Band,
) -> Result<(), PropsError> {
    let refuse = |what| PropsError::ConeLoop { what };
    let tag = edges[apex_starts[0]].start;
    if apex_starts.iter().any(|&k| edges[k].start != tag) {
        return Err(refuse(ConeFaceRead::ApexVertices.key()));
    }
    let radial = |p: Point3<T>| {
        geom::Line {
            origin: apex,
            dir: axis,
        }
        .offset(p)
    };
    let n = edges.len();
    // Each lobe: its decided sense, its off-apex vertices, the ruling it
    // leaves the apex along and the one it returns along.
    let mut lobes = Vec::with_capacity(apex_starts.len());
    for (i, &from) in apex_starts.iter().enumerate() {
        let to = apex_starts[(i + 1) % apex_starts.len()];
        let len = (to + n - from - 1) % n + 1;
        let lobe: Vec<LoopEdge<T>> = (0..len).map(|k| edges[(from + k) % n].clone()).collect();
        let w = cone_loop_winding(cone, apex, axis, &lobe, AtApex::AlongGenerator, band)?;
        let sense = apex_loop_sweep(w.total, w.arm, band)?;
        require_cone_loop_vertices_distinct(apex, axis, &w, band)?;
        let (Some(first), Some(last)) = (lobe.first(), lobe.last()) else {
            unreachable!("a lobe holds the edge that leaves the apex")
        };
        let off: Vec<Point3<T>> = w
            .vertices
            .iter()
            .filter_map(|&(p, a, _)| a.map(|_| p))
            .collect();
        lobes.push((
            (sense, w.total, w.arm),
            off,
            radial(first.traversal_ends().1),
            radial(last.traversal_ends().0),
        ));
    }
    for (i, (_, pi, ..)) in lobes.iter().enumerate() {
        for (_, pj, ..) in &lobes[i + 1..] {
            for &p in pi {
                for &q in pj {
                    if classify_as(
                        ConeFaceRead::ApexLobeVertex,
                        Margin::of((p - q).norm()),
                        band,
                        PropsCheck::Inventory,
                    )? != Sign::Positive
                    {
                        return Err(refuse(ConeFaceRead::ApexLobeVertex.key()));
                    }
                }
            }
        }
    }
    // Two rulings are compared where both exist: metered at the shorter
    // of their own reaches from the apex, never at a third lobe's. A
    // lobe's own two sides are so read at its own reach, as its sweep
    // was decided at its own (`apex_loop_sweep`).
    let apart = |x: T, (u, v): (Vec3<T>, Vec3<T>)| {
        classify_as(
            ConeFaceRead::ApexLobeSide,
            Margin::metered(x, InfSpeed::new(u.norm().min(v.norm()))),
            band,
            PropsCheck::Inventory,
        )
    };
    // Every wedge side's ruling. Sides `2k` and `2k + 1` are lobe `k`'s
    // leaving and returning rulings.
    let sides: Vec<Vec3<T>> = lobes
        .iter()
        .flat_map(|&(_, _, leave, back)| [leave, back])
        .collect();
    let n_sides = sides.len();
    // Whether two rulings are one, decided between the two alone: the
    // sine of the turn between them within the band at the pair's reach,
    // on the same side of the apex.
    let mut one = vec![vec![true; n_sides]; n_sides];
    for i in 0..n_sides {
        for j in i + 1..n_sides {
            let (u, v) = (sides[i], sides[j]);
            let (dot, cross) = turn_arms(axis.get(), u, v);
            let lengths = u.norm() * v.norm();
            let same = apart(cross / lengths, (u, v))? == Sign::Zero
                && apart(dot / lengths, (u, v))? == Sign::Positive;
            one[i][j] = same;
            one[j][i] = same;
        }
    }
    // The rulings are the connected components of that relation, each
    // of which must be one where every pair is one ruling. Three sides
    // chained within the band, the ends decided apart, have no grouping
    // that does not hang on the order read, and refuse.
    let mut ruling = vec![usize::MAX; n_sides];
    let mut reps = Vec::new();
    for seed in 0..n_sides {
        if ruling[seed] != usize::MAX {
            continue;
        }
        let m = reps.len();
        let mut component = vec![seed];
        ruling[seed] = m;
        let mut next = 0;
        while next < component.len() {
            let i = component[next];
            next += 1;
            for j in 0..n_sides {
                if ruling[j] == usize::MAX && one[i][j] {
                    ruling[j] = m;
                    component.push(j);
                }
            }
        }
        if component
            .iter()
            .any(|&i| component.iter().any(|&j| !one[i][j]))
        {
            return Err(refuse(ConeFaceRead::ApexLobeSide.key()));
        }
        reps.push(seed);
    }
    let m = reps.len();
    // Each ruling's azimuth from the first side's, in `[0, τ)`, to rank
    // them: the side of that ruling's line it lies on picks the branch,
    // a quarter turn or three, so no reading meets its cut; one on the
    // line is the first side's own ruling at `0`, or half a turn off.
    let origin = sides[0];
    let mut azimuths = Vec::with_capacity(m);
    for (r, &i) in reps.iter().enumerate() {
        let u = sides[i];
        let (dot, cross) = turn_arms(axis.get(), origin, u);
        let read = geom::Azimuth::of(cross, dot);
        let lengths = origin.norm() * u.norm();
        azimuths.push(if r == 0 {
            T::zero()
        } else {
            match apart(cross / lengths, (origin, u))? {
                Sign::Positive => read.about(geom::Quarter(1)),
                Sign::Negative => read.about(geom::Quarter(3)),
                Sign::Zero => read.about(geom::Quarter(2)),
            }
        });
    }
    // Each ruling's rank in ascending azimuth: the count of rulings
    // decided below it. Two rulings decided apart whose azimuths are not
    // refuse.
    let mut rank = vec![0; m];
    for r in 0..m {
        for q in 0..m {
            if r == q {
                continue;
            }
            match apart(azimuths[r] - azimuths[q], (sides[reps[r]], sides[reps[q]]))? {
                Sign::Positive => rank[r] += 1,
                Sign::Negative => {}
                Sign::Zero => return Err(refuse(ConeFaceRead::ApexLobeSide.key())),
            }
        }
    }
    // Arc `j` runs from the ruling of rank `j` to the next. A wedge runs
    // with its sense from the ruling it leaves along to the one it
    // returns on. Where those are one ruling at the lobe's own reach, its
    // sweep must be past half a turn, decided at the lobe's own arm: it
    // is then the whole turn (definite, at most a turn, and congruent to
    // the turn between its sides). A sweep not so decided refuses: a
    // lobe whose two sides are within the band of each other at its
    // shorter side's reach is a whole turn or a typed refusal, never a
    // sliver, by design.
    let mut count = vec![0i32; m];
    for (k, &((sense, total, lobe_arm), ..)) in lobes.iter().enumerate() {
        let (leave, back) = (rank[ruling[2 * k]], rank[ruling[2 * k + 1]]);
        let (start, end) = match sense {
            NonzeroSign::Positive => (leave, back),
            NonzeroSign::Negative => (back, leave),
        };
        let arcs = if start == end {
            if classify_as(
                ConeFaceRead::ApexLobes,
                Margin::metered(total.abs() - T::pi(), InfSpeed::new(lobe_arm)),
                band,
                PropsCheck::Inventory,
            )? != Sign::Positive
            {
                return Err(refuse(ConeFaceRead::ApexLobes.key()));
            }
            m
        } else {
            (end + m - start) % m
        };
        for j in (0..arcs).map(|j| (start + j) % m) {
            count[j] += match sense {
                NonzeroSign::Positive => 1,
                NonzeroSign::Negative => -1,
            };
        }
    }
    let held: Vec<i32> = count.into_iter().filter(|&c| c != 0).collect();
    match held.first() {
        Some(&k @ (1 | -1)) if held.iter().all(|&c| c == k) => Ok(()),
        _ => Err(refuse(ConeFaceRead::ApexLobes.key())),
    }
}

/// **A cone loop meets itself at no vertex**
/// (`ConeFaceRead::LoopVertex`). A loop that passes a vertex twice — a
/// pinched figure-eight, whose vector area is the difference of its
/// lobes, or a loop stated twice, whose is double — bounds no region
/// once. Every two non-adjacent vertices (each edge's traversal start)
/// are decided apart in space; two that coincide are the same vertex
/// unless the loop has gone round the axis between them, which is a
/// seam's two copies of one vertex, a period apart on the chart
/// (`ConeFaceRead::LoopVertexSheet`: the azimuth the loop turns between
/// them, a whole number of turns, against half a turn, metered at the
/// vertex's radius). A vertex on the apex has no azimuth: a loop that
/// passes the apex more than once is read lobe by lobe
/// ([`require_apex_lobes`]), each passing it once.
///
/// The vertices read are those of the face's surface boundary: a vertex
/// the loop leaves along an edge it also walks back
/// ([`crate::chart_image::walked_both_ways`], a seam or wrap edge the
/// face lies on both sides of) is a passage across that cut, not a
/// visit of the boundary. A hole whose corner lies on the seam is
/// passed twice there, once on each side of the cut, and bounds one
/// region.
fn require_cone_loop_vertices_distinct<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    w: &ConeWinding<T>,
    band: Band,
) -> Result<(), PropsError> {
    let refuse = || PropsError::ConeLoop {
        what: ConeFaceRead::LoopVertex.key(),
    };
    let n = w.vertices.len();
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let ((p, a, on_i), (q, b, on_j)) = (w.vertices[i], w.vertices[j]);
            if !(on_i && on_j) {
                continue;
            }
            if classify_as(
                ConeFaceRead::LoopVertex,
                Margin::of((p - q).norm()),
                band,
                PropsCheck::Inventory,
            )? == Sign::Positive
            {
                continue;
            }
            let (Some(a), Some(b)) = (a, b) else {
                return Err(refuse());
            };
            let rho = geom::Line {
                origin: apex,
                dir: axis,
            }
            .distance(p);
            if classify_as(
                ConeFaceRead::LoopVertexSheet,
                Margin::metered((a - b).abs() - T::pi(), InfSpeed::new(rho)),
                band,
                PropsCheck::Inventory,
            )? != Sign::Positive
            {
                return Err(refuse());
            }
        }
    }
    Ok(())
}

/// **A cone loop's junctions on the cone's chart**, for its winding: the
/// turn about the axis from the edge before's end to the edge after's
/// start, metered at the after's distance from the axis. Read only for a
/// loop whose ends are all decided off the axis; its junctions' gaps are
/// decided in space ([`cone_loops`]).
fn cone_joints<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    edges: &[LoopEdge<T>],
) -> Vec<Joint<T, 1>> {
    let radial = |p: Point3<T>| {
        geom::Line {
            origin: apex,
            dir: axis,
        }
        .offset(p)
    };
    edges
        .iter()
        .zip(edges.iter().cycle().skip(1))
        .map(|(e, next)| {
            let (a, b) = (
                radial(e.traversal_ends().1),
                radial(next.traversal_ends().0),
            );
            Joint {
                turn: [(turn_about(axis.get(), a, b), b.norm())],
                flat: T::zero(),
            }
        })
        .collect()
}

/// What [`cone_loop_winding`] does with an edge end on the apex, where
/// the azimuth is undefined.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AtApex {
    /// Refuse (`ConeFaceRead::RingOffApex`): a ring is read off the apex.
    Refuse,
    /// Read a generator's azimuth at its apex end off its other end
    /// (`ConeFaceRead::LoopOffApex`): an outer loop may reach the apex.
    AlongGenerator,
}

/// A cone loop's turn about the axis ([`cone_loop_winding`]).
struct ConeWinding<T: Real> {
    /// The azimuth the loop turns through, summed.
    total: T,
    /// Each edge's own turn in the loop's sense, in the loop's order: a
    /// rim's stored span, an ellipse's thirds summed, nothing for a
    /// generator.
    turns: Vec<T>,
    /// Its widest radius.
    arm: T,
    /// Whether an edge end lies on the apex.
    through_apex: bool,
    /// The edges, by index in the loop's order, whose traversal start
    /// is decided on the apex point: one for each time the loop passes
    /// that point, at whichever vertex it is.
    apex_starts: Vec<usize>,
    /// Each edge's traversal start, with the azimuth the loop has
    /// turned from its first vertex to it — `None` on the apex — and
    /// whether the edge leaving it is on the face's surface boundary
    /// (not walked both ways, [`crate::chart_image::walked_both_ways`]).
    vertices: Vec<(Point3<T>, Option<T>, bool)>,
    /// The loop on the cone's chart, for the closure decision
    /// ([`closure::closed_loop_turns`]): each edge's turn about the axis
    /// and the angle by which it misses its end, metered at its nearest
    /// radius — none for a generator's short turn or an ellipse's
    /// thirds, which agree with their ends by construction, and a rim's
    /// read about its own centre ([`closure::EdgeTurn::carried`]); each
    /// junction's turn, metered at the after's radius. Its
    /// junctions' gaps are decided in space ([`cone_loops`]), so they
    /// carry none. Empty for a loop through the apex, which has no
    /// winding.
    chart: ChartLoop<T, 1>,
}

/// **The azimuth a cone loop turns through about the axis**: the sum,
/// piece by piece over the cycle of its edges' ends in traversal order,
/// of each edge's turn and each joint's:
///
/// - a segment on the cone is a generator, turning through nothing;
/// - a joint closes within the band ([`cone_loops`]) between ends
///   off the axis, so it turns through less than a quarter turn — the
///   principal angle between its ends' radial directions; a joint at
///   the apex, where the azimuth is undefined, is skipped;
/// - a circle on a cone is a rim, whose parameter IS the azimuth about
///   its own centre, in the sense its axis makes with the cone's
///   (`ConeFaceRead::ArcSense`): it turns through its stored span, a whole
///   turn or more included, carried to the axis at each end
///   ([`closure::EdgeTurn::carried`]: its centre is within the band of the axis and its
///   ends are decided off it, so the axis passes inside it);
/// - an ellipse on a cone is a plane section that meets every generator
///   of its nappe once, so its azimuth is monotone along it, in that
///   sense too — but its parameter is not the azimuth. It is read in
///   thirds of its parameter span, so a whole turn closed by one edge is
///   no principal angle of zero; each third turns through the principal
///   angle between its ends, taken the long way round when that angle
///   runs against its sense (`ConeFaceRead::ArcTurn`). The long way is
///   reachable: a third of a tilted section's parameter near the vertex
///   the axis pierces closest to subtends more than half a turn.
///
/// Every step is congruent, mod a whole turn, to the azimuth change
/// between its ends, and the ends close up, so the sum over a loop off
/// the apex is a whole number of turns up to the rounding of a few
/// angles, far below half a turn: its winding, which the closure
/// decision reads ([`closure::closed_loop_turns`]) off the loop's chart
/// ([`ConeWinding::chart`]).
///
/// A loop through the apex has no winding — the apex joint is skipped —
/// and sums the azimuth its edges sweep: a sector's angle, a whole turn
/// for the slit cap that goes round to its own generator, and more only
/// for a loop that covers part of the nappe twice. Its caller decides
/// that sweep against a whole turn, admitting the turn itself
/// (`ConeFaceRead::ApexLoopSweep`).
///
/// **Through the apex.** The vertices' azimuths ([`ConeWinding::vertices`],
/// which [`require_cone_loop_vertices_distinct`] reads) are accumulated
/// from the edge that leaves the apex, not from the loop's first edge.
/// The apex joint is skipped, so the turn across it is lost, and two
/// vertices with the apex between them in accumulation order would be
/// compared by an azimuth difference that misses it: a seam vertex's two
/// copies, a period apart, would then read as one vertex met twice, and
/// the loop's verdict would depend on where it happened to start. Read
/// from the apex, a loop that passes it once has no two vertices off it
/// with the apex between them. A loop that passes the apex more than
/// once is lobes meeting there ([`ConeWinding::apex_starts`]), each read
/// on its own ([`require_apex_lobes`]). The summed sweep is the same
/// from every start: every joint off the apex is still read, cyclically.
#[expect(
    clippy::disallowed_methods,
    reason = "a rim's turn is carried to the axis about the centre a circle stores: owed a reading as a datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn cone_loop_winding<T: Decide>(
    cone: &Surface<T>,
    apex: Point3<T>,
    axis: UnitVec3<T>,
    edges: &[LoopEdge<T>],
    at_apex: AtApex,
    band: Band,
) -> Result<ConeWinding<T>, PropsError> {
    let refuse = |what| Err(PropsError::ConeLoop { what });
    let radial = |p: Point3<T>| {
        geom::Line {
            origin: apex,
            dir: axis,
        }
        .offset(p)
    };
    let off_as = |name, rho: T| {
        classify_as(name, Margin::of(rho), band, PropsCheck::Inventory).map(|s| s == Sign::Positive)
    };
    let mut arm = T::zero();
    let mut through_apex = false;
    // An edge's turn about the axis: a rim's carried in its traversal's
    // sense, or a turn read in the stored sense, which the traversal
    // flips.
    enum Turn<T> {
        Carried(EdgeTurn<T>),
        Stored(T),
    }
    // Each edge's step, and its radial directions (and whether on the
    // apex) at its traversal start and end.
    let mut steps = Vec::with_capacity(edges.len());
    let mut pieces = Vec::with_capacity(edges.len());
    let mut turns = Vec::with_capacity(edges.len());
    for e in edges {
        let (mut a, mut b) = (radial(e.p0()), radial(e.p1()));
        let (mut a_apex, mut b_apex) = (false, false);
        let rho = a.norm().min(b.norm());
        match at_apex {
            AtApex::Refuse => {
                if !off_as(ConeFaceRead::RingOffApex, rho)? {
                    return refuse(ConeFaceRead::RingOffApex.key());
                }
            }
            AtApex::AlongGenerator => {
                let line = !e.carrier.is_curved();
                match (
                    off_as(ConeFaceRead::LoopOffApex, a.norm())?,
                    off_as(ConeFaceRead::LoopOffApex, b.norm())?,
                ) {
                    (true, true) => {}
                    (false, true) if line => (a, a_apex) = (b, true),
                    (true, false) if line => (b, b_apex) = (a, true),
                    _ => return refuse(ConeFaceRead::LoopOffApex.key()),
                }
            }
        }
        through_apex = through_apex || a_apex || b_apex;
        arm = arm.max(a.norm()).max(b.norm());
        // The cone's curvature arm at the edge's nearer end to the axis.
        let arm_at = |p: Point3<T>| crate::curvature_lever_arm(cone, p);
        let ends_arm = arm_at(e.p0()).min(arm_at(e.p1()));
        let sense = |n: Vec3<T>, rho: Lever<T>| -> Result<T, PropsError> {
            classify_as(
                ConeFaceRead::ArcSense,
                Margin::levered(n.dot(axis.get()), rho),
                band,
                PropsCheck::Inventory,
            )?
            .nonzero()
            .map(NonzeroSign::unit)
            .ok_or(PropsError::ConeLoop {
                what: ConeFaceRead::ArcSense.key(),
            })
        };
        let mut lever = rho;
        let step = match e.carrier {
            // The stored turn about the rim's own centre, carried to the
            // axis at each end.
            Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                let (n, center) = (the_circle.axis(), the_circle.frame().origin());
                let own = sense(n, ends_arm)? * (e.t1 - e.t0);
                let own = if e.forward { own } else { -own };
                turns.push(own);
                Turn::Carried(EdgeTurn::carried(
                    axis.get(),
                    apex,
                    center,
                    own,
                    e.traversal_ends(),
                    lever,
                ))
            }
            Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) => {
                let n = the_ellipse.axis();
                let third = (e.t1 - e.t0) / T::from_f64(3.0);
                let (q1, q2) = (e.carrier.eval(e.t0 + third), e.carrier.eval(e.t1 - third));
                let (m1, m2) = (radial(q1), radial(q2));
                let rho = rho.min(m1.norm()).min(m2.norm());
                lever = rho;
                let sense = sense(n, ends_arm.min(arm_at(q1)).min(arm_at(q2)))?;
                let mut thirds = T::zero();
                for (x, y) in [(a, m1), (m1, m2), (m2, b)] {
                    let principal = turn_about(axis.get(), x, y);
                    thirds = thirds
                        + match classify_as(
                            ConeFaceRead::ArcTurn,
                            Margin::metered(principal * sense, InfSpeed::new(rho)),
                            band,
                            PropsCheck::Inventory,
                        )? {
                            Sign::Positive => principal,
                            // A turn about the axis is an angle by
                            // construction: one turn is its period.
                            Sign::Negative => principal + sense * Period::<T>::angle().length(),
                            Sign::Zero => return refuse(ConeFaceRead::ArcTurn.key()),
                        };
                }
                turns.push(if e.forward { thirds } else { -thirds });
                Turn::Stored(thirds)
            }
            _ => {
                turns.push(T::zero());
                Turn::Stored(turn_about(axis.get(), a, b))
            }
        };
        let ends = ((a, a_apex), (b, b_apex));
        let ends = if e.forward { ends } else { (ends.1, ends.0) };
        // A generator's short turn and an ellipse's thirds agree with
        // their ends by construction; a rim's carried turn misses them by
        // what its own turn misses them about its centre.
        let turn = match step {
            Turn::Carried(turn) => turn,
            Turn::Stored(step) => EdgeTurn::exact(if e.forward { step } else { -step }, lever),
        };
        pieces.push([turn]);
        steps.push((turn.sweep, ends));
    }
    // A loop through the apex has no winding, and no chart to read.
    let joints = if through_apex {
        Vec::new()
    } else {
        cone_joints(apex, axis, edges)
    };
    // The azimuths are read from the edge that leaves the apex, where the
    // loop passes it, so that no two vertices off the apex have it
    // between them in that order (the docs above, "Through the apex").
    let first = steps
        .iter()
        .position(|&(_, ((_, start_apex), _))| start_apex)
        .unwrap_or(0);
    let both_ways = crate::chart_image::walked_both_ways(edges);
    let mut total = T::zero();
    let mut vertices = Vec::with_capacity(edges.len());
    for k in (0..edges.len()).map(|i| (first + i) % edges.len()) {
        let e = &edges[k];
        let (step, ((_, start_apex), (end, end_apex))) = steps[k];
        vertices.push((
            e.traversal_ends().0,
            if start_apex { None } else { Some(total) },
            !both_ways[k],
        ));
        total = total + step;
        let ((start, next_apex), _) = steps[(k + 1) % steps.len()].1;
        if !end_apex && !next_apex {
            total = total + turn_about(axis.get(), end, start);
        }
    }
    let apex_starts = (0..steps.len()).filter(|&k| (steps[k].1).0.1).collect();
    Ok(ConeWinding {
        total,
        turns,
        arm,
        through_apex,
        apex_starts,
        vertices,
        chart: ChartLoop {
            edges: pieces,
            joints,
        },
    })
}

/// Classify a cone face's boundary into (rims, signed slant levels) —
/// the iso parse [`require_iso_rectangle`] reads — **with the apex
/// folded in where the boundary needs it** ([`cone_apex_level`]): an
/// apex cap is the rectangle `[0, v] × [0, 2π)`.
///
/// **A folded extent carries its guard with it**, so there is no flag
/// to return and no caller that can forget one: the fold refuses a rim
/// that does not close around the apex ([`require_rim_only_closed`])
/// rather than folding and leaving the check to whoever asked.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn cone_boundary<T: Decide>(
    apex: Point3<T>,
    axis: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<LinearBoundary<T, LengthLevel<T>>, PropsError> {
    let (sin_a, cos_a) = slope.sin_cos();
    let mut rims = Vec::new();
    let mut levels = Vec::new();
    let mut generators = false;
    let mut sides = Vec::with_capacity(edges.len());
    let chart = RuledChart::Cone {
        apex,
        axis: axis.get(),
        sin_a,
        cos_a,
    };
    for e in edges {
        match chart.read(e, band)? {
            Ruled::Line(geom::Line { dir, .. }) => {
                generators = true;
                require_cone_generator(apex, axis, slope, dir, e, band)?;
                levels.push(LengthLevel((e.p0() - apex).dot(axis.get()) / cos_a));
                levels.push(LengthLevel((e.p1() - apex).dot(axis.get()) / cos_a));
                sides.push(IsoFamily::U);
            }
            Ruled::Circle(circle) => {
                let (center, n_c) = (circle.frame().origin(), circle.axis());
                let r_c = circle.radius();
                let s =
                    require_cone_circle(apex, axis, slope, (center, n_c, r_c), &e.carrier, band)?;
                require_rim_incidence(center - apex, n_c, carrier_lever(e), axis.get(), band)?;
                let v = (center - apex).dot(axis.get()) / cos_a;
                // The signed slant arc length itself — meters.
                rims.push(Rim::decided(
                    e,
                    rim_dir(s, e.forward),
                    LengthLevel(v),
                    r_c,
                    band,
                )?);
                levels.push(LengthLevel(v));
                sides.push(IsoFamily::V);
            }
        }
    }
    // Cone levels are the signed SLANT arc length, bare; the azimuth is
    // metered at the first rim's own radius ([`cone_arm`]).
    let arms = RimArms::lengths(cone_arm(&rims, sin_a));
    let mut b = LinearBoundary {
        rims,
        levels,
        arms,
        sides,
    };
    if !generators && !b.rims.is_empty() {
        cone_apex_level(&mut b, edges, band)?;
    }
    Ok(b)
}

/// **A generator-free cone boundary's missing extreme is the APEX** —
/// level `0`, pushed into the levels so the face has the extent its
/// rims alone cannot state.
///
/// A cone face bounded by one rim circle and nothing else: the levels
/// hold one slant, `min_max` answers `lo == hi` and [`require_extent`]
/// would refuse `DegenerateFace` for a face that plainly has an area.
/// A cone is bounded on the apex side ONLY, so there is a single
/// candidate for the missing extreme and no bit to read. (A cylinder
/// is unbounded both ways along its axis and has no candidate at all,
/// which is why it has no fold.)
///
/// **Unanimous traversal direction is required** ([`unanimous_rim_dir`]).
/// What it excludes is the true zero-extent patch — rims at one level
/// traversed opposite ways, which point at opposite sides and contain
/// no apex — and that face keeps its `DegenerateFace`.
///
/// The extent question is [`require_extent`]'s own comparand asked one
/// step earlier, under `ConeFaceRead::RimOnlyExtent`: the bare slant
/// difference, as `require_extent`'s cone call reads it.
fn cone_apex_level<T: Decide>(
    b: &mut LinearBoundary<T, LengthLevel<T>>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<(), PropsError> {
    let (LengthLevel(lo), LengthLevel(hi)) = LengthLevel::extremes(&b.levels)?;
    if classify_as(
        ConeFaceRead::RimOnlyExtent,
        Margin::of(hi - lo),
        band,
        PropsCheck::Extent,
    )? != Sign::Zero
    {
        return Ok(());
    }
    if unanimous_rim_dir(&b.rims).is_none() {
        return Ok(());
    }
    let Some(du) = span_sum(&b.rims) else {
        unreachable!("a unanimous direction is read off at least one rim")
    };
    require_rim_only_closed(edges, du, b.arms.azimuth, band)?;
    b.levels.push(LengthLevel(T::zero()));
    Ok(())
}

/// **The apex is interior to a rim only if the rim CLOSES around it**
/// (`ConeFaceRead::RimOnlyClosed`), decided on the `Δu` the rim spans sum to
/// — [`cone_apex_level`]'s fold reads a traversal DIRECTION, which
/// says nothing about how far the rim goes. Without it a lone half rim
/// answered half the cap's area, and the
/// same full rim stated twice double.
///
/// **A SUM is not a COVER.** The question is the turn rule's whole turn
/// ([`geom_core::period`]), the headroom `(τ − Δu)` at the rim radius
/// ([`RimArms::azimuth`]): the arc the spans fail to total a turn by.
/// It admits any multiset of same-direction arcs whose spans
/// total `τ` — the same HALF rim stated twice covers half the circle —
/// so the arcs must also TILE: `ConeFaceRead::RimOnlyJoin` decides, for each
/// edge in the loop's own order, that its traversal END is the next
/// one's traversal START, a point deviation in metres. Every arc runs
/// the same way and its span is non-negative, so arcs that chain and
/// total a turn cover the circle exactly once; three arcs of `2τ/3`
/// chain and double-cover (the sum refuses them), and a half rim
/// stated twice totals a turn and covers half (the joins refuse it).
/// The joins are asked cyclically, so the verdict does not move under
/// a re-anchoring of the loop.
///
/// The cone's other traversal of the rim bounds the rest of the nappe,
/// which runs to infinity and is no finite face; what catches that face
/// is tier 3's check 6, against the side [`cone_material_sign`] reads.
///
/// **Its precondition is the fold's own**: every edge of `edges` is a
/// rim of the one group, in loop order.
fn require_rim_only_closed<T: Decide>(
    edges: &[LoopEdge<T>],
    du: Extent<T>,
    arm: T,
    band: Band,
) -> Result<(), PropsError> {
    let name = ConeFaceRead::RimOnlyClosed;
    match Period::angle().whole_turn(TurnRows::exact(name), du, Exact::new(arm), band) {
        Ok(true) => {}
        Ok(false) => return Err(Premise::Inventory.refusal(name.key())),
        Err(undecided) => {
            return Err(PropsError::Escalated {
                cause: undecided.diag.erased(),
                check: Premise::Inventory.check(),
            });
        }
    }
    // The joins, in the loop's own order: edge `i`'s traversal END is
    // edge `i + 1`'s traversal START, cyclically. A point deviation in
    // metres.
    for (i, e) in edges.iter().enumerate() {
        let next = &edges[(i + 1) % edges.len()];
        require_zero(
            ConeFaceRead::RimOnlyJoin,
            Margin::norm3(e.traversal_ends().1 - next.traversal_ends().0),
            band,
            Premise::Inventory,
        )?;
    }
    Ok(())
}

/// The traversal direction EVERY rim of a boundary shares, or `None`
/// where the set is empty or divided.
fn unanimous_rim_dir<T: Real, L>(rims: &[Rim<T, L>]) -> Option<NonzeroSign> {
    let (first, rest) = rims.split_first()?;
    rest.iter()
        .all(|r| r.d_u_sign == first.d_u_sign)
        .then_some(first.d_u_sign)
}

/// The `Δu` a one-group rim set spans — the plain sum of the stored
/// spans, asked only where a fold has already established one group
/// (one level, one direction); `None` for no rims. It decides nothing
/// and records nothing; the deciding is [`require_rim_only_closed`]'s.
fn span_sum<T: Real, L>(rims: &[Rim<T, L>]) -> Option<Extent<T>> {
    rims.iter().map(|r| r.dt).reduce(|acc, dt| acc + dt)
}

/// The cone's azimuthal lever arm: the first rim's own radius
/// `|v|·sin α` (cone levels are lengths and read no arm, so this meters
/// only the `Δu` margin of [`require_rim_only_closed`]).
///
/// **The `T::one()` fallback is never metered against.** It is
/// reachable — [`cone_boundary`] computes the arm before it knows
/// whether there is a rim — but the fold that reads it runs only on a
/// non-empty rim list.
fn cone_arm<T: Real>(rims: &[Rim<T, LengthLevel<T>>], sin_a: T) -> T {
    rims.first()
        .map_or(T::one(), |rim| rim.level.0.abs() * sin_a)
}

// ---------------------------------------------------------------------
// Sphere
// ---------------------------------------------------------------------

/// **A sphere face bounded by circle arcs, holes included**, read at the
/// face (`[geom-brep.face-anchored.shape]`) in closed form, with no
/// chart: its flux about the world origin `c₀` is `(a − c₀)·A⃗ + S(a)`, `a`
/// the face's anchor ([`super::loops_anchor`]), `A⃗` its boundary's vector
/// area and `S(a) = ∫(x − a)·n dA` the face's own shape term. The centre
/// levers no term of a face short against the radius: it enters through
/// the anchor's `offset` from the sphere, read error-free
/// ([`sphere_offset`]), and each circle's plane.
///
/// With `N = (x − c)/R`, `w = a − c`, `e = w/|w|` and `d = |w| − R` the
/// anchor's offset, a point of the sphere stands `(x − a)·N = R·(1 − e·N) −
/// d·(e·N)` off the anchor, so
///
/// ```text
/// S(a)  =  R³·K − d·(A⃗·e),     Area  =  R²·K + A⃗·e,     K = ∫(1 − e·N) dΩ
/// ```
///
/// where `K` is of one sign over the face, of the fourth order in its
/// extent over the radius, and read from the boundary alone
/// ([`sphere_curvature`]). `K` and `A⃗` follow the traversal, and the area
/// is signed by the sense bit `σ`. This is the reading of a face
/// [`SphereShape::near`] its anchor, where `R·Area` and `w·A⃗` agree in
/// their leading digits. Any other spans a share of its sphere, its extent
/// is the radius's own scale, and it is read as `S(a) = σ·R·Area − w·A⃗`,
/// its area by Gauss–Bonnet ([`solid_angle`]).
///
/// **Two forms, one real on the sphere.** The first reads the boundary
/// carried to the sphere along its rays, but for its vector area, which
/// is the stored one's; the second reads each circle's plane over the
/// stored `R` as it stands. With `Areaₛ` and `A⃗ₛ` those of the carried
/// boundary, they part by
///
/// ```text
/// R·(Areaₛ − Area₂)  +  R·e·(A⃗ − A⃗ₛ),
/// ```
///
/// zero for a boundary on the sphere. For a cap of height `h` whose
/// plane stands `δ` off, the second term is about `2δ·Area`, and the
/// first about `(R/h)·δ·Area` where [`solid_angle`] answers with
/// Gauss–Bonnet's value: for a region of more than [`FAN_REGION_SR`], or
/// one whose fan stands farther from that value than twice
/// [`FAN_AGREEMENT_SR`]. A region it reads by the fan alone is the
/// carried boundary's, and there the first term is zero. A stored
/// boundary may stand within the band off its sphere, so there the form
/// is a choice between two readings of the record. *Not yet* ruled is
/// which one a face reads:
/// `work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`.
///
/// **The area is the outer region's less its holes'**, each region's read
/// about its own loop ([`loop_areas`], [`claimed_area`]), so a hole far
/// smaller than its face, or a face far smaller than its sphere, is read
/// at its own scale. By Gauss–Bonnet it is
///
/// ```text
/// Area / R²  =  2π(1 − r)  −  Σ_loops ( Σ_arcs ∫κ_g ds  +  Σ_vertices ε )
/// ```
///
/// for a face of one outer loop and `r` rings (`χ = 1 − r`), with `κ_g`
/// the geodesic curvature against the outward normal and `ε` the signed
/// turning angle at each vertex, both read by [`sphere_loop`].
///
/// Every face the sphere carries is bounded by circles — a rim, a
/// meridian great circle, a section tilted against the chart — so this
/// one form measures the lune, the zone, the cap, a face no chart
/// rectangle describes (the L-shaped complement of a half-cap), and a
/// meridian that arrives in lineage pieces, which turns by zero at each
/// joint and needs no fold.
///
/// The premises are Gauss–Bonnet's own, each a named decide: every edge
/// is a circle on the sphere, every loop closes and no junction is a
/// cusp ([`sphere_loop`]); the region left of the outer loop and its
/// complement both have positive area (`SphereFaceRead::LoopArea`, the
/// smaller of the two); each ring's hole has positive area
/// (`SphereFaceRead::HoleArea`); and the face's own area is positive
/// (`SphereFaceRead::FaceArea`, decided once, by [`sphere_loop_side`],
/// for a face with holes — a one-loop face's is its region's). Each is
/// the area the face is measured by, read as the region's width
/// ([`region_width_side`]). Those see degeneracy only: a loop read under
/// the wrong bit measures a complement, which is in range too. What reads
/// the bit against the boundary is [`sphere_loop_side`], first; a bit it
/// contradicts refuses, because the area reads the bit.
///
/// # Errors
///
/// [`PropsError::SphereLoop`] naming the failed premise,
/// [`PropsError::SenseContradicted`] for a bit a one-loop face's
/// boundary contradicts and [`PropsError::SenseInverted`] for one a
/// holed face's does ([`sphere_loop_side`]),
/// [`PropsError::Unimplemented`] for a spline or spiric edge,
/// [`PropsError::Escalated`] in the band.
#[allow(clippy::too_many_arguments)]
fn sphere_face<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    offset: Option<T>,
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let own = SphereMetre::OWN;
    let region = sphere_region(
        center, radius, own, arm, axis, loops, held, offset, sense, band,
    )?;
    let position = region.anchor.from(Point3::origin()).dot(region.vector_area);
    Ok(FaceContribution {
        flux: position + region.shape_term,
        area: region.area,
    })
}

/// What a sphere face is measured by ([`sphere_region`]).
struct SphereRegion<T: Real> {
    area: T,
    /// Its shape term about its anchor.
    shape_term: T,
    /// The anchor its loops are read at ([`super::loops_anchor`]).
    anchor: FaceAnchor<T>,
    /// Its loops' vector area.
    vector_area: Vec3<T>,
    /// Its loops' length.
    length: T,
    /// The straight pieces that close its loops ([`SphereLoop::gaps`]).
    gaps: Vec<(Point3<T>, Point3<T>)>,
}

/// **A sphere face's area and its shape term about its anchor**, under
/// every premise of [`sphere_face`], which adds the position term. A
/// spheroid's face reads its image here ([`spheroid`]).
///
/// # Errors
///
/// As [`sphere_face`].
#[allow(clippy::too_many_arguments)]
fn sphere_region<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    arm: Lever<T>,
    axis: Vec3<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    offset: Option<T>,
    sense: crate::FaceSense,
    band: Band,
) -> Result<SphereRegion<T>, PropsError> {
    let empty = PropsError::SphereLoop {
        what: "sphere face with an empty boundary",
    };
    let gauss = sphere_loops(center, radius, metre, loops, band)?;
    let Some((outer, rings)) = gauss.split_first() else {
        return Err(empty);
    };
    if let MaterialSign::Encoded(side) =
        side_of_sphere_loops(center, radius, arm, axis, &gauss, held, band)?
        && (side == Sign::Positive) != sense.same_sense()
    {
        // A holed face's side is its area's sign, which no pole enters.
        return Err(if rings.is_empty() {
            PropsError::SenseContradicted
        } else {
            PropsError::SenseInverted
        });
    }
    // The face lies left of its loops under the OUTWARD normal, which
    // is the chart normal's left exactly when the bit is set.
    let left = sense.same_sense();
    let areas = loop_areas(center, radius, &gauss);
    let whole = [true, false].map(|side| areas[0].on(side).total(radius));
    require_region(
        SphereFaceRead::LoopArea,
        whole[0].min(whole[1]),
        outer,
        radius,
        band,
    )?;
    for (ring, hole) in rings.iter().zip(&areas[1..]) {
        let hole = hole.on(!left).total(radius);
        require_region(SphereFaceRead::HoleArea, hole, ring, radius, band)?;
    }
    let area = claimed_area(radius, &areas, left);
    let anchor = super::loops_anchor(loops).ok_or(empty)?;
    let offset = offset.unwrap_or_else(|| sphere_offset(&anchor, center, radius));
    let shape = SphereShape::new(center, radius, anchor, offset, &gauss);
    let shape_term = shape.near(area).select_le_zero(
        shape.shape_term(),
        sense.signed(radius * area) - anchor.from(center).dot(shape.vector_area),
    );
    Ok(SphereRegion {
        area,
        shape_term,
        anchor,
        vector_area: shape.vector_area,
        length: gauss.iter().fold(T::zero(), |sum, lp| sum + lp.length()),
        gaps: gauss.iter().flat_map(SphereLoop::gaps).collect(),
    })
}

/// **A face anchor's offset from a sphere**, `d = |a − center| − radius`,
/// read without rounding at the centre's distance: the vertex corner
/// `l`'s own offset `d₀` error-free ([`Real::sphere_offset`], over two
/// stored points), and the anchor's short offset `o` from it through
///
/// ```text
/// |a − c|² − R²  =  d₀·(d₀ + 2R) + (2(l − c) + o)·o
/// ```
///
/// whose terms are of the size `R` times the face's extent and are
/// divided by about `2R`. So `d` is off by the rounding of the face's
/// extent, wherever the centre stands.
///
/// A caller that carries the face to another point reads the `d` of the
/// shape term before the carry, since the centre would round at its own
/// distance from it ([`sphere_face_at_offset`]). An area takes its loop's
/// `d` from the carried centre ([`loop_areas`]), where that rounding
/// moves it by no more than the rounding times the area over the radius.
/// The carried loops' anchor then stands off
/// the one `d` was read at by the carry's rounding of a vertex, at the
/// face's distance from that point. That moves the shape term by this
/// rounding times the area, as the carried vertices' own rounding does.
pub fn sphere_offset<T: Real>(anchor: &FaceAnchor<T>, center: Point3<T>, radius: T) -> T {
    let (l, o) = (anchor.lever, anchor.offset);
    let d = T::sphere_offset([l.x, l.y, l.z], [center.x, center.y, center.z], radius);
    let w = l - center;
    let stand = d * (d + radius + radius) + (w + w + o).dot(o);
    stand / ((w + o).norm() + radius)
}

/// A region of a sphere read at an anchor of its boundary
/// ([`sphere_face`]): a face about its own, or one loop's region about
/// that loop's ([`loop_areas`]). Its readings follow the traversal: they
/// are positive where the region lies left of it under the chart normal.
struct SphereShape<T: Real> {
    radius: T,
    /// The anchor's offset from the sphere ([`sphere_offset`]).
    offset: T,
    /// The boundary's vector area `A⃗`.
    vector_area: Vec3<T>,
    /// `A⃗` along the anchor's direction from the centre.
    along: T,
    /// `K` ([`sphere_curvature`]).
    curvature: T,
    /// How far from the anchor the boundary reaches, from above.
    reach: T,
}

impl<T: Decide> SphereShape<T> {
    fn new(
        center: Point3<T>,
        radius: T,
        anchor: FaceAnchor<T>,
        offset: T,
        loops: &[SphereLoop<T>],
    ) -> Self {
        let e = anchor.from(center).normalize();
        let vector_area = loops
            .iter()
            .fold(Vec3::zero(), |va, lp| va + lp.vector_area);
        let half = T::from_f64(0.5);
        let reach = loops
            .iter()
            .flat_map(|lp| &lp.arcs)
            .fold(T::zero(), |reach, arc| {
                // Past its two ends an arc's third runs no farther than
                // half its own length.
                let run = arc.radius * arc.third() * half;
                arc.about(anchor.lever).iter().fold(reach, |reach, &p| {
                    reach.max((p - anchor.offset).norm() + run)
                })
            });
        Self {
            radius,
            offset,
            vector_area,
            along: vector_area.dot(e),
            curvature: sphere_curvature(center, radius, &anchor, offset, e, loops),
            reach,
        }
    }

    /// The region's area, `R²·K + A⃗·e`.
    fn area(&self) -> T {
        self.radius.powi(2) * self.curvature + self.along
    }

    /// The region's shape term about its anchor, `R³·K − d·(A⃗·e)`.
    fn shape_term(&self) -> T {
        self.radius.powi(3) * self.curvature - self.offset * self.along
    }

    /// **Whether the boundary lies about its anchor**, `≤ 0` where it
    /// does: every point of it within a radius of the anchor's foot on the
    /// sphere, a chord of a sixth of a turn. It then bounds a region inside
    /// that cap, of at most `π` sr, and one that holds the rest of the
    /// sphere. It reads the anchor's offset and no direction, so an anchor
    /// at the centre, which has none, is not near.
    fn about_anchor(&self) -> T {
        (self.reach + self.offset.abs()) / self.radius - T::one()
    }

    /// **Whether the region of `area` is the one about its anchor**, `≤ 0`
    /// where it is: [`Self::about_anchor`], and `area` under a
    /// hemisphere's. On a boundary that lies on the sphere both forms read
    /// one real at this threshold, so it is a value's choice; off it the
    /// two part ([`sphere_face`]).
    fn near(&self, area: T) -> T {
        self.about_anchor()
            .max(area / self.radius.powi(2) - T::tau())
    }
}

/// **An area of a sphere as its own and whole spheres**, `own +
/// spheres·4πR²`, so areas that differ by whole spheres are taken off each
/// other at their own scale ([`claimed_area`]); and the same real read as
/// one number, `whole`. An enclosure that holds both arms of a choice of
/// form encloses `own` and `spheres` each over both, so their sum spans a
/// sphere where `whole` holds one area read twice: [`Self::total`] meets
/// the two.
#[derive(Clone, Copy)]
struct SplitArea<T> {
    own: T,
    spheres: T,
    whole: T,
}

impl<T: Real> SplitArea<T> {
    /// The area of `own` and this many `spheres` of `radius`.
    fn new(own: T, spheres: T, radius: T) -> Self {
        let whole = own + spheres * T::from_f64(2.0) * T::tau() * radius.powi(2);
        Self {
            own,
            spheres,
            whole,
        }
    }

    /// This area where `at` is at most zero, `other`'s elsewhere.
    fn or(self, at: T, other: Self) -> Self {
        Self {
            own: at.select_le_zero(self.own, other.own),
            spheres: at.select_le_zero(self.spheres, other.spheres),
            whole: at.select_le_zero(self.whole, other.whole),
        }
    }

    fn less(self, other: Self) -> Self {
        Self {
            own: self.own - other.own,
            spheres: self.spheres - other.spheres,
            whole: self.whole - other.whole,
        }
    }

    fn total(self, radius: T) -> T {
        T::meet_readings(Self::new(self.own, self.spheres, radius).whole, || {
            self.whole
        })
    }
}

/// The areas on the two sides of a sphere loop ([`loop_areas`]).
struct LoopAreas<T> {
    left: SplitArea<T>,
    right: SplitArea<T>,
}

impl<T: Copy> LoopAreas<T> {
    /// The area left of the loop under the chart normal when `left`, right
    /// of it otherwise.
    fn on(&self, left: bool) -> SplitArea<T> {
        if left { self.left } else { self.right }
    }
}

/// **The areas either side of each of `loops`.** A loop about its anchor
/// ([`SphereShape::about_anchor`]) is read there, whatever the centre's
/// distance: `own` is the small region's area, and its negative on the
/// other side, which holds a whole sphere besides. Any other loop's side
/// is `R²` times its [`solid_angle`].
fn loop_areas<T: Decide>(
    center: Point3<T>,
    radius: T,
    loops: &[SphereLoop<T>],
) -> Vec<LoopAreas<T>> {
    loops
        .iter()
        .map(|lp| {
            let offset = sphere_offset(&lp.anchor, center, radius);
            let one = core::slice::from_ref(lp);
            let shape = SphereShape::new(center, radius, lp.anchor, offset, one);
            let (about, own) = (shape.about_anchor(), shape.area());
            let side = |left: bool| {
                let solid = solid_angle(center, lp, left);
                let own = if left { own } else { -own };
                let spheres = (solid - T::tau()).select_le_zero(T::zero(), T::one());
                SplitArea::new(own, spheres, radius).or(
                    about,
                    SplitArea::new(radius.powi(2) * solid, T::zero(), radius),
                )
            };
            LoopAreas {
                left: side(true),
                right: side(false),
            }
        })
        .collect()
}

/// **`K = ∫(1 − e·N) dΩ` over a sphere region**, signed by its loops'
/// traversal, with `e` the direction of its anchor from the centre
/// ([`SphereShape`]): its solid angle less its vector area along `e`,
/// both of the second order in its extent `s·R` over the radius, where
/// `K` is of the fourth. Every term of its sum is formed from offsets of
/// the region's points from `q = c + R·e`, the anchor's foot on the
/// sphere, so none is levered by the radius. Each is at most of the third
/// order, so the sum is off by about `u·s³`, and `S(a)` by `u` times the
/// cube of the region's extent: what moving its boundary by the rounding
/// of its own points moves it by.
///
/// Per piece of arc from `A` to `B`, with `a = A − e` and `b = B − e` in
/// radii, `K` is the sum of
///
/// * the triangle `(q, A, B)`'s ([`triangle_curvature`]);
/// * the segment between the arc and the geodesic `AB`, read about `A`
///   ([`segment_curvature`]);
/// * that reading carried from `A` to `q`: `(A − e)·n̂` times the vector
///   area the arc cuts off its chord, `ρ²/2·(Δt − sin Δt)` along its unit
///   axis `n̂`. The geodesic's own segment is not in it: `A` is normal to
///   its axis, and its part along `e` meets the triangle's
///   ([`triangle_curvature`]).
///
/// The boundary is the one [`solid_angle`] fans over: each arc in thirds
/// ([`SphereArc::about`]), so no piece runs a half turn, each loop closed
/// over its junctions' gaps ([`SphereLoop::gaps`]). The two fans stay
/// apart because `K` is what is left of a solid angle once the vector
/// area is taken off it, which has to be done piece by piece, before
/// either is summed. Each point is read at its place on the sphere
/// ([`on_sphere`]).
fn sphere_curvature<T: Decide>(
    center: Point3<T>,
    radius: T,
    anchor: &FaceAnchor<T>,
    offset: T,
    e: Vec3<T>,
    loops: &[SphereLoop<T>],
) -> T {
    let (l, by) = (anchor.lever, anchor.offset);
    // A point of the region from the anchor's foot, in radii, given its
    // offset from the anchor's lever.
    let rise = e * offset;
    let from_foot = |p: Vec3<T>| on_sphere(e, (p - by + rise) / radius);
    let mut sum = T::zero();
    for lp in loops {
        for arc in &lp.arcs {
            let points = arc.about(l).map(from_foot);
            let third = arc.third();
            let (d, fit) = arc.plane(center);
            // `(A − e)·n̂`, one number along the arc.
            let lean = points[0].dot(arc.axis);
            // Odd in `d`, in two forms that are each smooth through the
            // centre's own plane, where a dual reads the slope of either.
            let segment = |d: T| segment_curvature(fit / (T::one() + d), third);
            let stored = points
                .windows(2)
                .fold(T::zero(), |k, ab| k + triangle_curvature(e, ab[0], ab[1]))
                + T::from_f64(3.0)
                    * (lean * fit * T::from_f64(0.5) * third.less_sin()
                        + d.select_le_zero(-segment(-d), segment(d)));
            sum = if arc.forward {
                sum + stored
            } else {
                sum - stored
            };
        }
        for (p, q) in lp.gaps() {
            sum = sum + triangle_curvature(e, from_foot(p - l), from_foot(q - l));
        }
    }
    sum
}

/// **The offset from the unit `e` of the point of the unit sphere in the
/// direction `e + a`**, for `a` short of a radius: `T − e·|T|²/(1 + √(1 −
/// |T|²))` with `T` the part of `a` across `e` over `|e + a|`. The part of
/// `a` along `e` is read only there, so an `a` off the sphere by `δ` moves
/// the point by `δ·|a|`, across `e`.
fn on_sphere<T: Real>(e: Vec3<T>, a: Vec3<T>) -> Vec3<T> {
    let along = a.dot(e);
    let across = a - e * along;
    let across = across / ((T::one() + along).powi(2) + across.norm_squared()).sqrt();
    let square = across.norm_squared();
    // Held off a negative radicand past a quarter turn from `e`, where no
    // near face has a point.
    let up = (T::one() - square).max(T::zero()).sqrt();
    across - e * (square / (T::one() + up))
}

/// **`∫(1 − e·N) dΩ` over the geodesic triangle `(e, A, B)`, less the
/// part along `e` of the vector area between its side `AB` and the chord**:
/// its solid angle `2·atan(E/D)` less half of `E = e·(A × B)`, with `a = A −
/// e` and `b = B − e` given. On the unit sphere `D = 1 + e·A + e·B + A·B` is
/// `4 − q`, `q` half the sum of the triangle's squared chords, so with `w
/// = E/D` it is
///
/// ```text
/// 2·atan w − E/2  =  E·q/(2D) − 2·(w − atan w)
/// ```
///
/// the first term of the fourth order in the sides and the second of the
/// sixth, `E` read as `e·(a × (b − a))`. `D` is at least `1` for the points a near face has
/// ([`SphereShape::near`]), and is held there, so a face read by the other
/// form divides by no zero here.
fn triangle_curvature<T: Real>(e: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> T {
    let side = b - a;
    let volume = e.dot(a.cross(side));
    let chords = (a.norm_squared() + b.norm_squared() + side.norm_squared()) * T::from_f64(0.5);
    let across = (T::from_f64(4.0) - chords).max(T::one());
    volume * chords / (across + across) - twice_less_atan(volume, across)
}

/// **`∫(1 − A·N) dΩ` over the segment between an arc of a circle on the
/// unit sphere and the geodesic between its ends**, about the arc's own
/// end `A`: the arc turns by `delta` (at most a third of a turn) about
/// its axis, whose plane stands `1 − k` off the centre, `0 ≤ k ≤ 1`.
///
/// With `h = 1 − k` and `r² = k(2 − k)` the segment's solid angle is
/// `2·atan(h·tan(Δ/2)) − h·Δ` and its vector area along `A` is
/// `h·r²/2·(Δ − sin Δ)`. For `s, c` the sine and cosine of `Δ/2` and `v =
/// k·s·c/(1 − k·s²)`, their difference is
///
/// ```text
/// k²(3 − k)/2·(Δ − sin Δ) + 2(v − atan v) − 2·k·s²·v
/// ```
///
/// each term at most about `k²·Δ³`, of the third order in the arc's length
/// over the radius (about `√(2k)·Δ`), so none is levered by the radius on
/// a small circle or a great one. On a short arc of a wide circle they
/// cancel, to about `k²·Δ⁵`, so the reading keeps the digits of an arc's
/// cube and not all of its own ([`sphere_curvature`]'s budget).
fn segment_curvature<T: Real>(k: T, delta: T) -> T {
    let two = T::from_f64(2.0);
    let (s, c) = (delta / two).sin_cos();
    let (num, den) = (k * s * c, T::one() - k * s.powi(2));
    k.powi(2) * (T::from_f64(3.0) - k) / two * delta.less_sin() + twice_less_atan(num, den)
        - two * k * s.powi(2) * num / den
}

/// `2·(w − atan w)` at `w = num/den`, `den > 0`: as `2w³/(1 + w²) − (φ − sin
/// φ)` with `φ = 2·atan w`, whose terms are of its own order
/// ([`Real::less_sin`]).
fn twice_less_atan<T: Real>(num: T, den: T) -> T {
    let two = T::from_f64(2.0);
    let w = num / den;
    // atan2: chart — the chart's own closed form
    let turn = two * num.atan2(den);
    two * w.powi(3) / (T::one() + w.powi(2)) - turn.less_sin()
}

/// **The solid angle of the region on one side of a loop**, left of it
/// under the chart normal when `left`, right of it otherwise — read
/// without the cancellation Gauss–Bonnet suffers on a small region.
///
/// Gauss–Bonnet gives the left region as `2π − turning` (the right as
/// `2π + turning`), whose error is a few ulps of `2π` however small
/// the region: a cap of height `h` keeps only `h/R` of the digits. The
/// same region is also a fan about an apex `o` inside it, one piece
/// per arc: the geodesic triangle `(o, A, B)` over the arc's ends
/// (Van Oosterom–Strackee, [`triangle_solid_angle`]), plus the segment
/// between that geodesic and the arc — the sector the arc sweeps about
/// its left pole `Q`, `Δt·(1 − d)` with `d` the carrier plane's offset
/// along `Q` over `R`, less the triangle `(Q, A, B)`. Every term is the
/// size of the region, so the fan keeps the region's own digits, and
/// `1 − d` is read without cancellation as `ρ²/R²/(1 + d)` where `d`
/// is positive. Each arc is fanned in thirds, so no triangle spans a
/// half-turn about its apex, where its sign would be undecided. The
/// apex is the region's own vector area `∫n dA` ([`SphereLoop`]'s, or
/// its negation for the right region), which points into a small
/// region; triangle solid angles are homogeneous in their apex, so it
/// needs no normalising.
///
/// The fan is exact modulo `4π` for an apex anywhere off the loop, so
/// it is read against Gauss–Bonnet's value: shifted by the whole turns
/// that bring it nearest, and taken where it then agrees to within
/// [`FAN_AGREEMENT_SR`]. Where it does not (an apex at the loop, or at
/// the centre for a loop whose vector area vanishes), the answer
/// fades to Gauss–Bonnet's by twice that. The blend is the fan less a
/// residue `r(gap)` of the gap between the two forms, built from
/// `min`/`max` so that it is EXACTLY zero while the gap is inside the
/// agreement band: an enclosure then carries the fan's own width, not
/// Gauss–Bonnet's, and a value carries the fan's bits. It is taken
/// only for a region of at most [`FAN_REGION_SR`]
/// ([`Real::select_le_zero`], the door that picks the well-conditioned
/// candidate).
///
/// The fan's error has an absolute floor, a few ulps of each
/// triangle's own size: on a region far smaller than a steradian it
/// keeps a few ulps of the region where the fan's apex sits on an
/// axis the region is symmetric about, and some `1e-17` sr in a
/// general pose. So it is the area of a region as wide as its radius, and
/// a smaller one's is read about its own loop ([`loop_areas`]).
fn solid_angle<T: Decide>(center: Point3<T>, lp: &SphereLoop<T>, left: bool) -> T {
    let tau = T::tau();
    let gauss = if left {
        tau - lp.turning()
    } else {
        tau + lp.turning()
    };
    // Each arc's points at its thirds, from the sphere's centre.
    let thirds: Vec<[Vec3<T>; 4]> = lp.arcs.iter().map(|arc| arc.about(center)).collect();
    // The apex: the centroid of those points, a sum of vectors of the
    // sphere's radius that leans into a small region, so its direction
    // is read to the points' own precision.
    let apex = thirds
        .iter()
        .flat_map(|ends| ends.iter())
        .fold(Vec3::zero(), |sum, &p| sum + p);
    let mut fan = T::zero();
    for (arc, ends) in lp.arcs.iter().zip(&thirds) {
        let delta = arc.third();
        let (d, fit) = arc.plane(center);
        // `1 − d`, accurate for either sign of `d`, and in two forms that
        // are each smooth through zero. No row would show a wrong slope
        // there: `segment` takes this times `g`, and `f` times `d`, and
        // each of those is nothing where `d` is.
        let one_less = |d: T| d.select_le_zero(fit + d.powi(2) - d, fit / (T::one() + d));
        // The side the stored axis points into is left of the stored
        // direction; the region's side of a traversed arc is that one
        // when its traversal and the region's side agree.
        let stored_left = arc.forward == left;
        let d = if stored_left { d } else { -d };
        let k = one_less(d);
        let (s, c) = (delta / T::from_f64(2.0)).sin_cos();
        // The segment `Δt·(1 − d) − tri(Q, A, B)` per third, as
        // `2(1 − d)·g − d·f` with `g = atan2(d·sin(Δt/2), cos(Δt/2))`
        // and `f = tri(Q, A, B) = 2·atan2(k·s·c, 1 − k·s²)`: each term
        // carries the factor that vanishes with the segment, `d` on a
        // near-great circle and `1 − d` on a small one, so neither
        // cancels across the region's own size.
        // atan2: chart — the chart's own closed form
        let g = (d * s).atan2(c);
        // atan2: chart — the chart's own closed form
        let f = T::from_f64(2.0) * (k * s * c).atan2(T::one() - k * s.powi(2));
        let segment = T::from_f64(2.0) * k * g - d * f;
        for k in 0..3 {
            let wedge = triangle_solid_angle(apex, ends[k], ends[k + 1]);
            fan = fan + segment + if stored_left { wedge } else { -wedge };
        }
    }
    // Close the fan across the rounding gap at each vertex, where one
    // edge's evaluated end is not quite the next one's start.
    for (p, q) in lp.gaps() {
        let gap = triangle_solid_angle(apex, p - center, q - center);
        fan = if left { fan + gap } else { fan - gap };
    }
    let four_pi = tau + tau;
    // The fan's branch, by floor, and deliberately not decided: no
    // decision and no identity reads `turns`, only the numeric blend
    // below. Where `gauss − fan` straddles a half period — the interval
    // scalar's enclosure of the solid-angle sum can be wider than one —
    // the floor's enclosure spans both branches and the blend encloses
    // the true value, where a decision would fail on an enclosure wider
    // than a period. At an `f64` tie either branch leaves a gap of `±2π`,
    // far past the agreement band, so either blends to Gauss–Bonnet's
    // value exactly. At `Sym` the blend is numeric whatever `turns` is.
    // (`props-torus-lift-and-gauss-bonnet-fan-pick-a-branch-by-floor`, closed by PR 5375.)
    let turns = ((gauss - fan) / four_pi + T::from_f64(0.5)).floor();
    let fixed = fan + four_pi * turns;
    let gap = fixed - gauss;
    // The residue the fan gives up to Gauss–Bonnet: zero for
    // `|gap| ≤ reach` ([`FAN_AGREEMENT_SR`]), the whole gap for
    // `|gap| ≥ 2·reach`, linear between — `shrink + clamp(shrink)`, with
    // `shrink` the gap less `reach` toward zero. Both halves are
    // `min`/`max` of the gap against constants, so an enclosure inside
    // the band yields `[0, 0]` exactly.
    let reach = T::from_f64(FAN_AGREEMENT_SR);
    let shrink = (gap - reach).max(T::zero()) + (gap + reach).min(T::zero());
    let residue = shrink + shrink.max(-reach).min(reach);
    let blended = fixed - residue;
    (gauss - T::from_f64(FAN_REGION_SR)).select_le_zero(blended, gauss)
}

/// **How far the fan form may stand from Gauss–Bonnet's value and
/// still be taken** ([`solid_angle`]), in steradians: far wider than
/// either form's rounding (a few ulps of `2π`, `~1e-15`, summed over a
/// loop's terms) and far narrower than any region. A fan further off
/// than this is one whose apex sits at the loop or at the centre, and
/// the answer fades to Gauss–Bonnet's by twice it.
const FAN_AGREEMENT_SR: f64 = 1e-12;

/// **The largest region the fan form serves** ([`solid_angle`]), in
/// steradians. Below it Gauss–Bonnet's `2π ∓ turning` cancels to a
/// region whose own digits it cannot keep; above it Gauss–Bonnet's
/// rounding is already a few ulps of the region, and the region's
/// vector area — the fan's apex — can vanish (a hemisphere's does),
/// where an enclosure's triangles are undefined.
const FAN_REGION_SR: f64 = 1.0;

/// The signed solid angle of the geodesic triangle `(q, a, b)` seen
/// from the sphere's centre, positive when the three run
/// counterclockwise seen from outside (Van Oosterom–Strackee). The
/// form is homogeneous in each vertex, so none needs normalising.
fn triangle_solid_angle<T: Real>(q: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> T {
    let (nq, na, nb) = (q.norm(), a.norm(), b.norm());
    let across = nq * na * nb + q.dot(a) * nb + q.dot(b) * na + a.dot(b) * nq;
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    T::from_f64(2.0) * q.dot(a.cross(b)).atan2(across)
}

/// The sign of a sphere region's width under `name`: [`mean_width_side`] of
/// its `area` over its boundary's `length`, or over `2R` where that is the
/// shorter. A region whose boundary runs far round the sphere, a lune of
/// `θ` between two meridians, so reads its greatest width, `2θ·R`, and not
/// its mean, `1/π` of that.
fn region_width_side<N: geom_core::decision::Names, T: Decide>(
    name: N,
    area: T,
    length: T,
    radius: T,
    band: Band,
) -> Result<Sign, PropsError> {
    mean_width_side(name, (area, length.min(radius + radius)), band)
}

/// Require the region of `area` that `lp` bounds to have definitely
/// positive width ([`region_width_side`]); a refusal is
/// [`PropsError::SphereLoop`] named by the predicate.
fn require_region<N: geom_core::decision::Names, T: Decide>(
    name: N,
    area: T,
    lp: &SphereLoop<T>,
    radius: T,
    band: Band,
) -> Result<(), PropsError> {
    match region_width_side(name, area, lp.length(), radius, band)? {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(PropsError::SphereLoop {
            what: name.predicate().name(),
        }),
    }
}

/// One loop of a sphere face read against the CHART normal
/// `(p − c)/R`: its arcs in traversal order, the geodesic curvature
/// they integrate, the turning at its vertices, and its vector area read
/// at its own anchor.
struct SphereLoop<T: Real> {
    arcs: Vec<SphereArc<T>>,
    /// Its anchor ([`super::loops_anchor`]).
    anchor: FaceAnchor<T>,
    /// `(1/2)∮(p − l)×dp` about the anchor's lever ([`loop_vector_area`]).
    vector_area: Vec3<T>,
    curvature: T,
    corners: T,
}

impl<T: Real> SphereLoop<T> {
    /// `Σ∫κ_g ds + Σε` against the chart normal.
    fn turning(&self) -> T {
        self.curvature + self.corners
    }

    /// The loop's length.
    fn length(&self) -> T {
        self.arcs
            .iter()
            .fold(T::zero(), |l, arc| l + arc.radius * arc.extent.get())
    }

    /// The straight pieces that close the loop
    /// (`[geom-brep.face-anchored.closed]`), each from its start to its
    /// end: from each arc's evaluated ends to its vertices' stored points,
    /// or across to the next arc's start where the loop states none.
    fn gaps(&self) -> impl Iterator<Item = (Point3<T>, Point3<T>)> + '_ {
        self.arcs.iter().enumerate().flat_map(|(i, arc)| {
            let pieces = match arc.vertices {
                Some((start, end)) => [Some((start, arc.from)), Some((arc.at, end))],
                None => {
                    let next = &self.arcs[(i + 1) % self.arcs.len()];
                    [Some((arc.at, next.from)), None]
                }
            };
            pieces.into_iter().flatten()
        })
    }
}

/// One circle arc of a sphere face's loop: its carrier, its stored
/// start and span, and its traversal ends with the unit traversal
/// tangent at each.
struct SphereArc<T: Real> {
    centre: Point3<T>,
    axis: Vec3<T>,
    radius: T,
    /// The arc's circle's curvature arm.
    arm: Lever<T>,
    start: Point3<T>,
    extent: Extent<T>,
    forward: bool,
    from: Point3<T>,
    depart: Vec3<T>,
    at: Point3<T>,
    arrive: Vec3<T>,
    /// The arc's reach from its traversal start and from its end, each
    /// read from below ([`crate::span_reach_bounds`]): the arms its
    /// junctions' turn is levered at ([`require_cusps_free`]).
    reach_from: Lever<T>,
    reach_at: Lever<T>,
    /// The edge's carrier and stored span, which its junctions' gap is
    /// read on ([`require_cusps_free`]).
    carrier: Curve3<T>,
    span: (T, T),
    /// The stored points of its traversal's start and end vertices, where
    /// its loop states them ([`LoopEdge::vertex_points`]).
    vertices: Option<(Point3<T>, Point3<T>)>,
}

impl<T: Real> SphereArc<T> {
    /// A third of its span.
    fn third(&self) -> T {
        self.extent.get() / T::from_f64(3.0)
    }

    /// Its plane's offset from `center` along its axis over the sphere's
    /// radius, and `ρ²/R²`, both with the radius its carrier states.
    fn plane(&self, center: Point3<T>) -> (T, T) {
        let offset = (self.centre - center).dot(self.axis);
        let reach = offset.powi(2) + self.radius.powi(2);
        (offset / reach.sqrt(), self.radius.powi(2) / reach)
    }

    /// Its points at its thirds in its stored direction, each its offset
    /// from `at`: its two ends as its edge evaluates them, so the faces
    /// either side of an edge read the same points, and between them its
    /// stored start and a chord of its own length.
    fn about(&self, at: Point3<T>) -> [Vec3<T>; 4] {
        let (first, last) = if self.forward {
            (self.from, self.at)
        } else {
            (self.at, self.from)
        };
        let u = self.start - self.centre;
        let w = self.axis.cross(u);
        let third = self.third();
        let first = first - at;
        let step = |phi: T| {
            let half = (phi * T::from_f64(0.5)).sin().powi(2);
            first + w * phi.sin() - u * (half + half)
        };
        [first, step(third), step(third + third), last - at]
    }
}

/// **What a length on a sphere is where the face stands**: itself, on a
/// face of the sphere's own; or, on one carried there by a stretch
/// ([`spheroid`]), at least this many times itself. A premise that asks a
/// length to be nothing reads it here, so it asks no more of a carried face
/// than the face's own metres do.
#[derive(Clone, Copy)]
struct SphereMetre<T>(Option<T>);

impl<T: Real> SphereMetre<T> {
    const OWN: Self = Self(None);

    fn read(self, length: T) -> Margin<T> {
        Margin::of(match self.0 {
            None => length,
            Some(least) => length * least,
        })
    }
}

/// [`sphere_loop`] over every loop of a face.
fn sphere_loops<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    loops: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<Vec<SphereLoop<T>>, PropsError> {
    loops
        .iter()
        .map(|edges| sphere_loop(center, radius, metre, edges, band))
        .collect()
}

/// **One loop's Gauss–Bonnet terms**, against the chart normal
/// `N = (p − c)/R`. A circle arc on the sphere has constant geodesic
/// curvature: with carrier centre `C`, unit axis `â` and a traversal of
/// `Δt` in the direction `s = ±1` (the `forward` bit),
///
/// ```text
/// ∫κ_g ds  =  s·((C − c)·â / R)·Δt
/// ```
///
/// (the circle's curvature vector is `−(p − C)/ρ²`, and its component
/// along `N × T` is `s·((C − c)·â)/(ρR)` since `p − C ⊥ â`). The
/// turning angle at a vertex is the angle from the arriving traversal
/// tangent to the departing one about `N` there, in `(−π, π)`. Every
/// quantity is stored data: the arcs' certified spans and carriers.
///
/// Verified first: each edge is a circle ON the sphere — its centre
/// offset parallel to its axis (`SphereFaceRead::CircleOn`) and its
/// radius fitting (`SphereFaceRead::CircleFit`) — whose stored span is
/// one certification produces, `0 < Δt ≤ τ`
/// ([`require_span_within_period`], at the circle's radius);
/// each arc ends where the next begins
/// (`SphereFaceRead::LoopClosed`, refused as [`PropsError::SphereLoop`]:
/// Gauss–Bonnet reads a closed curve, so closure is checked rather
/// than trusted from the vertex tags). It is decided in space, not as
/// the periodic-chart closure ([`closure`]): the sphere has no global
/// chart whose periods a loop can wind, since its azimuth is undefined
/// at the poles, and Gauss–Bonnet needs only the curve closed; and no
/// junction is a cusp ([`require_cusps_free`]). Gauss–Bonnet reads a
/// SIMPLE loop, and simplicity is not decided here: a loop that
/// crosses itself, or visits a vertex twice (two whole circles joined
/// at a point), answers the formula's value for it.
fn sphere_loop<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<SphereLoop<T>, PropsError> {
    let lp = sphere_loop_uncusped(center, radius, metre, edges, band)?;
    require_cusps_free(&lp, band).map_err(|refused| match refused {
        CuspRefused::Banded { cause, .. } => PropsError::Escalated {
            cause,
            check: PropsCheck::Exact,
        },
        CuspRefused::Zero { what, .. } => PropsError::SphereLoop { what },
    })?;
    Ok(lp)
}

/// [`sphere_loop`] short of its cusp premise ([`require_cusps_free`]),
/// which the chart-singularity reading refuses on rather than handing to
/// the walk ([`sphere_pole_left`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn sphere_loop_uncusped<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<SphereLoop<T>, PropsError> {
    if edges.is_empty() {
        return Err(PropsError::SphereLoop {
            what: "sphere face with an empty boundary",
        });
    }
    let normal = |p: Point3<T>| (p - center) / radius;
    let mut curvature = T::zero();
    let mut arcs = Vec::with_capacity(edges.len());
    for e in edges {
        let Curve3::Circle(conic_k) = e.carrier else {
            return Err(match e.carrier {
                Curve3::Nurbs(_) | Curve3::Spiric { .. } | Curve3::Periodic(_) => {
                    PropsError::Unimplemented
                }
                _ => PropsError::SphereLoop {
                    what: "sphere boundary edge is not a circle",
                },
            });
        };
        let frame = conic_k.frame();
        let (c_c, n_c) = (frame.origin(), frame.axis());
        let r_c = conic_k.radius();
        let w = c_c - center;
        require_on_loop(
            SphereFaceRead::CircleOn,
            metre.read(w.cross(n_c).norm()),
            band,
        )?;
        require_on_loop(
            SphereFaceRead::CircleFit,
            metre.read((w.norm_squared() + r_c.powi(2)).sqrt() - radius),
            band,
        )?;
        let extent = require_circle_span(
            (e.t0, e.t1),
            r_c,
            band,
            [
                SphereFaceRead::ArcSpanForward,
                SphereFaceRead::ArcSpanWinding,
            ],
            |what| PropsError::SphereLoop { what },
        )?;
        let (from, at) = e.traversal_ends();
        let span = extent.get();
        // `N·â` is the same at every point of the arc.
        let k = normal(from).dot(n_c) * span;
        curvature = if e.forward {
            curvature + k
        } else {
            curvature - k
        };
        let tangent = |p: Point3<T>| {
            let d = n_c.cross(p - c_c);
            let d = d.normalize();
            if e.forward { d } else { -d }
        };
        // cover-reader: two-sided — each arc's reach from its two ends, read from below, levers the junction's turn, whose definite sign is read and whose Zero or in-band reading refuses: a circle arc's cover is exact, so the one reading is both bounds
        let reach = |pivot| crate::span_reach_bounds(&e.carrier, (e.t0, e.t1), pivot).below();
        arcs.push(SphereArc {
            centre: c_c,
            axis: n_c,
            radius: r_c,
            arm: crate::circle_curvature_arm(&conic_k),
            start: e.p0(),
            extent,
            forward: e.forward,
            from,
            depart: tangent(from),
            at,
            arrive: tangent(at),
            reach_from: reach(from),
            reach_at: reach(at),
            carrier: e.carrier.clone(),
            span: (e.t0, e.t1),
            vertices: e.vertex_points(),
        });
    }
    let mut corners = T::zero();
    for (i, arc) in arcs.iter().enumerate() {
        let next = &arcs[(i + 1) % arcs.len()];
        require_on_loop(
            SphereFaceRead::LoopClosed,
            metre.read((next.from - arc.at).norm()),
            band,
        )?;
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        corners = corners
            + normal(arc.at)
                .dot(arc.arrive.cross(next.depart))
                .atan2(arc.arrive.dot(next.depart));
    }
    let anchor = super::loops_anchor(&[edges]).ok_or(PropsError::SphereLoop {
        what: "sphere face with an empty boundary",
    })?;
    Ok(SphereLoop {
        arcs,
        anchor,
        vector_area: loop_vector_area(edges, anchor.lever)?,
        curvature,
        corners,
    })
}

/// Require a premise of [`sphere_loop`] to read zero, refusing as
/// [`PropsError::SphereLoop`] named by the predicate.
fn require_on_loop<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<(), PropsError> {
    match classify_as(name, margin, band, PropsCheck::Inventory)? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(PropsError::SphereLoop {
            what: name.predicate().name(),
        }),
    }
}

/// Why a junction of a sphere loop refuses its turn ([`require_cusps_free`]),
/// with the kind of junction its premise reads: its two arcs lie within
/// the band of each other's ends (`SphereFaceRead::LoopCuspReach`) or of
/// each other beyond the vertex they share (`SphereFaceRead::LoopCusp`), a
/// sliver; or they leave the vertex along one direction
/// (`SphereFaceRead::LoopTurn`), a tangent junction.
enum CuspRefused {
    /// A premise of the junction is in band.
    Banded {
        /// The junction the premise reads.
        kind: crate::chart_singularity::CuspKind,
        /// Its escalation.
        cause: Indeterminate,
    },
    /// A premise of the junction decided zero.
    Zero {
        /// The premise that decided zero.
        what: &'static str,
        /// The junction the premise reads.
        kind: crate::chart_singularity::CuspKind,
        /// Its margin and band.
        zero: crate::recourse::Classified,
    },
}

/// **No junction of the loop is a cusp**: a junction whose arriving and
/// departing tangents are antiparallel turns by ±π, which no signed
/// angle decides. Two premises, each at the band, for each junction of
/// two arcs:
///
/// * **`SphereFaceRead::LoopCusp`**, DESIGN `[topology.census]`'s number for
///   two cells that share a vertex: the largest distance from the shorter
///   arc to the other beyond what they share, read from below as the
///   lesser of the two arcs' readings against each other
///   ([`crate::span_gap_from_below`]), each a reading from below of the
///   largest distance over its own arc, past the band's escalation from
///   what they share: near a shared point every pair is within the band,
///   and the census reads no number there. A pair narrower than the band
///   is within it of its mirror image, which runs the other way round, so
///   a lens the census refuses has no side to read: Zero or in band
///   refuses. An arc that lies within the band's escalation of the
///   other's ends has no sample the census reads, so it gives no reading
///   (`SphereFaceRead::LoopCuspReach`, its farthest sample from those
///   ends): the number is the other arc's reading alone, and where
///   neither arc reaches past the band the two are a sliver the band
///   holds, under twice its escalation across, and refuse.
/// * **`SphereFaceRead::LoopTurn`**, the chord between the departing
///   tangent and the reversed arriving one, levered at the lesser of the
///   two arcs' reaches from the junction: a turn whose first-order angle
///   the band holds (two arcs leaving the vertex along one ray, apart
///   only at second order) has no sign, and refuses.
///
/// A loop of one arc joins it to itself, a turn of nothing.
fn require_cusps_free<T: Decide>(lp: &SphereLoop<T>, band: Band) -> Result<(), CuspRefused> {
    use crate::chart_singularity::CuspKind;
    let passes = |kind: CuspKind, what: SphereFaceRead, margin: Margin<T>| match decide_reported(
        what, margin, band,
    ) {
        Ok(Decided {
            sign: Sign::Positive,
            ..
        }) => Ok(()),
        Ok(Decided {
            margin, predicate, ..
        }) => Err(CuspRefused::Zero {
            what: what.key(),
            kind,
            zero: crate::recourse::Classified {
                margin,
                band,
                predicate,
            },
        }),
        Err(cause) => Err(CuspRefused::Banded {
            kind,
            cause: cause.erased(),
        }),
    };
    if lp.arcs.len() < 2 {
        return Ok(());
    }
    for (i, arc) in lp.arcs.iter().enumerate() {
        let next = &lp.arcs[(i + 1) % lp.arcs.len()];
        let gap = |a: &SphereArc<T>, b: &SphereArc<T>| {
            crate::span_gap_from_below(
                &a.carrier,
                a.span,
                &b.carrier,
                b.span,
                band.escalate_width().at(),
            )
        };
        let (ab, ba) = (gap(arc, next), gap(next, arc));
        // Neither arc reaching past the band from the other's ends is a
        // sliver the band holds.
        passes(
            CuspKind::Sliver,
            SphereFaceRead::LoopCuspReach,
            Margin::of(ab.past_ends.max(ba.past_ends)),
        )?;
        // An arc within the band of the other's ends gives no reading;
        // at least one does, past the check above.
        let reads = |g: &crate::SpanGap<T>| {
            decide(SphereFaceRead::LoopCuspReach, Margin::of(g.past_ends), band)
                == Ok(Sign::Positive)
        };
        let number = match (reads(&ab), reads(&ba)) {
            (true, true) => ab.gap.min(ba.gap),
            (true, false) => ab.gap,
            (false, _) => ba.gap,
        };
        passes(
            CuspKind::Sliver,
            SphereFaceRead::LoopCusp,
            Margin::of(number),
        )?;
        passes(
            CuspKind::Tangent,
            SphereFaceRead::LoopTurn,
            Margin::levered(
                (next.depart + arc.arrive).norm(),
                arc.reach_at.min(next.reach_from),
            ),
        )?;
    }
    Ok(())
}

/// **Which side of its loops a sphere face lies on, read without its
/// sense bit** — the boundary's own encoding of the side, which the
/// flux arm ([`sphere_face`]) and tier 3's check 6
/// ([`boundary_material_sign_loops`]) both hold the bit against.
/// `Encoded(Positive)` says the face is the region left of its loops
/// under the CHART normal, the side a `sense: true` face claims.
///
/// * **A face with holes** is read by which side of its loops has
///   positive area, with no chart pole involved
///   (`SphereFaceRead::FaceArea`, the face's width under each reading,
///   [`claimed_area`]). Under the true side that area is the
///   face's, positive; under the other it is `4π(1 − r)R² − Area`,
///   negative for any `r ≥ 1`, so at most one reading is positive.
///   Neither is when the holes overlap or reach past the outer loop's
///   region, and the loops then bound no face: that is the one home of
///   the premise that the face's area is positive, which a one-loop
///   face meets through `SphereFaceRead::LoopArea` ([`sphere_face`]).
/// * **A one-loop face** has no such asymmetry — a loop bounds the face
///   and its complement alike — and is read as the side of its loop
///   that holds no chart pole ([`pole_free_side`]).
///
/// # Errors
///
/// [`sphere_loop`]'s premises; [`PropsError::SphereLoop`] for a ringed
/// face of positive area under neither reading.
#[allow(clippy::too_many_arguments)] // the sphere, its metre, its loops and what the face holds
fn sphere_loop_side<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    arm: Lever<T>,
    axis: Vec3<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    let gauss = sphere_loops(center, radius, metre, loops, band)?;
    side_of_sphere_loops(center, radius, arm, axis, &gauss, held, band)
}

/// [`sphere_loop_side`] over loops already read, the face holding the
/// points `held` ([`boundary_material_sign_holding`]).
fn side_of_sphere_loops<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    gauss: &[SphereLoop<T>],
    held: &[Point3<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    match gauss {
        [] => Err(PropsError::SphereLoop {
            what: "sphere face with an empty boundary",
        }),
        [one] => pole_free_side(center, radius, arm, axis, one, held, band),
        [_, _, ..] => {
            let areas = loop_areas(center, radius, gauss);
            for (left, side) in [(true, Sign::Positive), (false, Sign::Negative)] {
                if region_width_side(
                    SphereFaceRead::FaceArea,
                    claimed_area(radius, &areas, left),
                    gauss.iter().fold(T::zero(), |l, lp| l + lp.length()),
                    radius,
                    band,
                )? == Sign::Positive
                {
                    return Ok(MaterialSign::Encoded(side));
                }
            }
            Err(PropsError::SphereLoop {
                what: SphereFaceRead::FaceArea.key(),
            })
        }
    }
}

/// **The area that the loops of `areas` bound on their `left` side** under
/// the chart normal: the first loop's side less each other's opposite side
/// (`A₀ − Σ (4πR² − Aᵢ)`), the Gauss–Bonnet area of a sphere with that many
/// holes. Under the wrong side of a face with holes it is `4π(1 − r)R² −
/// Area`, negative for `r ≥ 1` holes. No loop at all bounds the whole
/// sphere. The one home of the reading, for a face's area
/// ([`sphere_face`]), its side ([`side_of_sphere_loops`]) and a seam
/// region's claims ([`sphere_region_cover`]) alike.
fn claimed_area<T: Real>(radius: T, areas: &[LoopAreas<T>], left: bool) -> T {
    let Some((outer, rings)) = areas.split_first() else {
        return SplitArea::new(T::zero(), T::one(), radius).total(radius);
    };
    rings
        .iter()
        .fold(outer.on(left), |sum, ring| sum.less(ring.on(!left)))
        .total(radius)
}

/// **The side of a one-loop sphere face's loop that holds its own
/// singular vertices and no other chart pole.** A chart singularity
/// inside a face is a vertex of it, so a face lies on the side of its
/// loop that holds no pole but those it holds as vertices. Its loop is
/// its chart image, so a vertex it keeps is on the loop and reads no
/// side; a vertex the image dropped, a wrap edge's tip, is one of
/// `held`, the face's own and off the loop. Each pole off the loop says
/// which side the face is on ([`pole_side`]): the side that holds it
/// where it is at one of `held`, by the one reading of that incidence
/// ([`crate::chart_singularity::vertex_at_singular_point`], a distance
/// in band leaving the pole unread), and the other side where not.
///
/// The answer is `Encoded` when the poles that read agree on a side,
/// and `Unencoded` when both poles lie on the loop (a lune, a hemisphere
/// split at its poles: the loop alone does not say), when neither
/// reading is decided, or when the poles read on OPPOSITE sides. That
/// last face holds a pole that is not its vertex under either sense,
/// so the reading says nothing about the bit; it is not this reader's
/// to refuse ([`MaterialSign`]).
fn pole_free_side<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    lp: &SphereLoop<T>,
    held: &[Point3<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    agreed_side(axis, |pole| {
        let p = center + pole * radius;
        let mut own = false;
        for &tip in held {
            match crate::chart_singularity::vertex_at_singular_point(tip, p, band) {
                Ok(at) => own |= at,
                Err(_) => return Ok(None),
            }
        }
        let side = pole_side(center, radius, arm, pole, lp, band)?;
        Ok(if own { side.map(Sign::flip) } else { side })
    })
}

/// **The side the poles' readings agree on.** `read` reads the side at
/// the pole in direction `pole`, or `None` for a pole it does not read;
/// an in-band reading leaves that pole unread too, and never refuses.
/// `Encoded` when the readings made agree, `Unencoded` when none is made
/// or two disagree.
fn agreed_side<T: Decide>(
    axis: Vec3<T>,
    read: impl Fn(Vec3<T>) -> Result<Option<Sign>, PropsError>,
) -> Result<MaterialSign, PropsError> {
    let up = UnitVec3::along(axis);
    let mut reading: Option<Sign> = None;
    // The sphere's singular points, from their one home, as directions.
    let origin = Point3::new(T::zero(), T::zero(), T::zero());
    for (_, pole) in
        crate::chart_singularity::sphere_poles(geom::Line { origin, dir: up }, T::one())
    {
        let pole = pole - origin;
        let side = match read(pole) {
            Ok(side) => side,
            Err(PropsError::Escalated { .. }) => None,
            Err(other) => return Err(other),
        };
        match (reading, side) {
            (Some(a), Some(b)) if a != b => return Ok(MaterialSign::Unencoded),
            (None, side) => reading = side,
            _ => {}
        }
    }
    Ok(reading.map_or(MaterialSign::Unencoded, MaterialSign::Encoded))
}

/// **A sphere seam region's loops, read once** for both region reads
/// ([`sphere_region_material_sign`], [`sphere_region_cover`]): its
/// boundary, chained into loops, and every loop of every member, each
/// parsed by [`sphere_loop`] against the sphere's chart. A spheroid's are
/// its sphere's ([`spheroid`]): the stretch between them keeps which side
/// of a loop a face is on, and how many faces lie over a point.
pub struct SeamLoops<T: Real> {
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    boundary: Vec<SphereLoop<T>>,
    members: Vec<SphereLoop<T>>,
}

/// [`SeamLoops`] of the region on `surface` whose boundary is `boundary`
/// and whose members' loops are `members`, each its chart image
/// ([`crate::chart_image`]).
///
/// # Errors
///
/// [`sphere_loop`]'s premises over the boundary and the members;
/// [`PropsError::SphereLoop`] for a surface that is no sphere and no
/// spheroid; [`PropsError::KindUnbuilt`] for a spheroid's edge that is no
/// parallel and no meridian.
pub fn seam_loops<T: Decide>(
    surface: &Surface<T>,
    boundary: &[&[LoopEdge<T>]],
    members: &[&[LoopEdge<T>]],
    band: Band,
) -> Result<SeamLoops<T>, PropsError> {
    let (frame, radius, arm, [boundary, members]) = match *surface {
        Surface::Sphere { frame, radius, .. } => {
            let (center, radius) = (frame.origin(), radius.get());
            let read = |loops| sphere_loops(center, radius, SphereMetre::OWN, loops, band);
            let arm = crate::uniform_curvature_arm(surface);
            (frame, radius, arm, [read(boundary)?, read(members)?])
        }
        Surface::Spheroid { frame, radii } => {
            let by = spheroid::Stretch::of(frame, radii);
            let read = |loops| by.face(loops, &[], band)?.gauss(band);
            (
                frame,
                radii.equatorial_radius(),
                by.arm(),
                [read(boundary)?, read(members)?],
            )
        }
        _ => {
            return Err(PropsError::SphereLoop {
                what: "a seam region read on a surface that is no sphere and no spheroid",
            });
        }
    };
    Ok(SeamLoops {
        center: frame.origin(),
        radius,
        arm,
        axis: frame.axis(),
        boundary,
        members,
    })
}

/// **The side of a seam region of one sphere's faces**, read off the
/// region's own boundary. A face whose loop holds both chart poles
/// encodes no side alone ([`pole_free_side`]), but the faces on its
/// surface that it reaches across shared edges tile one region, the
/// loops' traversals agree across every edge they share, and that
/// region encodes a side wherever its boundary does.
///
/// * **No boundary**: the members close the sphere. `Unencoded`: covered
///   once, they are a shell whose orientation tier 3's volume checks
///   read; their overlap is the cover census's ([`sphere_region_cover`]),
///   not the side's.
/// * **Two or more boundary loops**: the sign of the region's
///   Gauss–Bonnet area, as for a face with holes.
/// * **One boundary loop**: read at each pole on an edge interior to
///   the region, on some member's loop and off the boundary. The region
///   holds that pole, so it is the side of the boundary that holds it.
///   A pole on no member's loop is not read: the region is the side
///   without it only where no face holds a chart singularity off its
///   loop, which tier 3 refuses ([`crate::chart_singularity`]) and this
///   reader does not assume. Nor is a pole at a member's wrap tip, which
///   its chart image drops: the face that holds the tip puts that pole off
///   every other member's loop, so each member encodes its side alone and
///   none asks the region's. `Unencoded` when no pole
///   is read, among them a boundary carrying both poles: that region
///   and its complement are both legal, and for a region of one face,
///   flipping its bit describes the other one, a valid body and not a
///   defect. For a region of two faces or more, all flipped, the faces
///   overlap, which the cover census refuses.
///
/// # Errors
///
/// As [`boundary_material_sign_loops`].
pub fn sphere_region_material_sign<T: Decide>(
    region: &SeamLoops<T>,
    band: Band,
) -> Result<MaterialSign, PropsError> {
    let SeamLoops {
        center,
        radius,
        arm,
        axis,
        ..
    } = *region;
    let [one] = region.boundary.as_slice() else {
        return if region.boundary.is_empty() {
            Ok(MaterialSign::Unencoded)
        } else {
            side_of_sphere_loops(center, radius, arm, axis, &region.boundary, &[], band)
        };
    };
    agreed_side(axis, |pole| {
        let p = center + pole * radius;
        // A pole on any member's arc, whichever: one question, and an arc read
        // in band refuses only where no other arc holds the pole.
        // any-climb: pin — a_member_arc_holding_the_pole_answers_past_one_in_band
        let held = climb_any(
            SphereFaceRead::PoleHeld,
            region.members.iter().flat_map(|m| &m.arcs),
            |arc| pole_against_arc(center, radius, arc, p, band).map(|at| at == AgainstArc::On),
            PropsError::refusal,
        )?;
        if !held {
            return Ok(None);
        }
        Ok(pole_side(center, radius, arm, pole, one, band)?.map(Sign::flip))
    })
}

/// **How many times a seam region's faces cover it**, as their sense
/// bits claim ([`sphere_region_cover`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeamCover {
    /// The members claim the region once: no overlap.
    Once,
    /// The members claim the region `times` times (`times ≥ 2`): their
    /// faces overlap. A region whose members all carry the wrong bit
    /// claims it `times = Σ χ_f − χ_R + 1` times
    /// ([`sphere_region_cover`]'s count), among them:
    ///
    /// * three or more faces covering the sphere twice over, with no
    ///   boundary (`times = 2`);
    /// * `n ≥ 2` one-loop faces bounded by `m ≥ 1` loops, all flipped
    ///   (`times = n + m − 1`): a both-poles pair is `2`;
    /// * `n ≥ 3` lunes of a whole ball, all flipped (`times = n − 1`):
    ///   an inside-out ball of two lunes claims the sphere once and is
    ///   the volume checks', one of three lunes or more is refused here.
    Over {
        /// How many times the members claim the region.
        times: usize,
    },
    /// A threshold read in the band: the cover cannot be certified, so
    /// the census refuses rather than read `Once`. A whole census
    /// stands `2πR` metres from both thresholds, past every span read
    /// its loops passed ([`sphere_region_cover`]), so no region of a
    /// body whose loops read reaches it: it is the census's loud end.
    Unresolved,
    /// The members' sense bits disagree, so the claims are no cover
    /// and the census says nothing. A member whose bit differs from a
    /// neighbour's across a shared edge is a lamina there, check 4's to
    /// refuse; the census does not read it.
    MixedSense,
}

impl SeamCover {
    /// The cover of a region claimed `times` times, at least once.
    #[must_use]
    pub(super) fn claimed(times: usize) -> Self {
        if times < 2 {
            Self::Once
        } else {
            Self::Over { times }
        }
    }
}

/// **The cover census of a seam region**: how many times its members
/// claim it under their sense bits. `claims` pairs each member's sense
/// bit with the run of `region`'s member loops that are its own.
///
/// **The census.** Each member claims the side of its loops its bit
/// names, of area [`claimed_area`]. The members' half-edges agree across
/// every edge they share, so the number of claims over a point jumps by
/// one across the region's boundary and nowhere else: it is the
/// boundary's claimed side plus a whole number `c` of spheres, and the
/// census `S = Σ claims − boundary's claim` is `4π·c` steradians exactly
/// (with no boundary, the boundary's claim is the whole sphere, `4π`).
/// The members claim the region `c + 1` times. Read under its true bits
/// a region reads `c = 0`, whatever its poles and whatever its boundary
/// carries; no pole is read.
///
/// **The count under the wrong bits.** A member of `L` loops and true
/// area `A` claims `4π(2 − L) − A` under its flipped bit, and a boundary
/// of `m` loops likewise claims `4π(2 − m) − A_R`, so with every
/// member's bit wrong
/// `c = Σ_f (2 − L_f) − (2 − m) = Σ_f χ_f − χ_R`, the Euler
/// characteristics of the members and the region as spheres with holes.
/// For `n` one-loop members, `c = n + m − 2`. It is never negative:
/// counting the region's cells, `χ_R = Σ_f χ_f + V − E` over its
/// vertices and edges, and its boundary loops hold as many of each, so
/// `c = E° − V°` over those off the boundary; each vertex off it ends
/// two such edges or more, so `2E° ≥ 2V°`. Under any bits, then, a seam
/// region's census is `0` or `Σ χ_f − χ_R ≥ 0`.
///
/// **Reading `c`.** `c` is read against the half-sphere thresholds
/// `(c ± ½)·4π` with the band's decide (`SphereFaceRead::RegionCover`),
/// each a solid angle levered by the radius `R`: a count of whole
/// spheres, so of the first order in `R`. A whole census stands
/// `2πR` metres from both thresholds. Every arc of the region's loops
/// passed its own span read (`SphereFaceRead::ArcSpanForward`), a span
/// levered by the arc's radius `ρ ≤ R`, so `2πR ≥ span·ρ` exceeds a
/// band each of them cleared: where the loops read, a whole census is
/// never in the band, and a sphere too small for it refuses at its
/// loops first. A threshold read in the band refuses
/// [`SeamCover::Unresolved`].
///
/// What it does not read:
///
/// * a ringed member whose bit contradicts its own area reading claims
///   a negative "area" (`4π(1 − r) − Area`). Signed Gauss–Bonnet area
///   is additive, so that claim can keep `c = 0`; the member's own face
///   read ([`sphere_loop_side`]) refuses it;
/// * members whose bits disagree ([`SeamCover::MixedSense`]).
///
/// # Errors
///
/// [`PropsError::SphereLoop`] for a region with no member, and for a
/// census decided below `−½` or past `members + ½`
/// (`SphereFaceRead::RegionCoverUntiled`): no seam region's count lies
/// there (the count above), so the loops handed in tile no region, an
/// internal error rather than a reading of a body.
pub fn sphere_region_cover<T: Decide>(
    region: &SeamLoops<T>,
    claims: &[(bool, core::ops::Range<usize>)],
    band: Band,
) -> Result<SeamCover, PropsError> {
    let untiled = PropsError::SphereLoop {
        what: SphereFaceRead::RegionCoverUntiled.key(),
    };
    let Some((sense, _)) = claims.first() else {
        return Err(PropsError::SphereLoop {
            what: "a seam region with no member",
        });
    };
    if claims.iter().any(|(s, _)| s != sense) {
        return Ok(SeamCover::MixedSense);
    }
    let radius = region.radius;
    let sphere = T::from_f64(2.0) * T::tau();
    let claimed = |loops: &[SphereLoop<T>]| {
        claimed_area(radius, &loop_areas(region.center, radius, loops), *sense)
    };
    let mut census = -claimed(&region.boundary);
    for (_, run) in claims {
        let loops = region
            .members
            .get(run.clone())
            .ok_or(PropsError::SphereLoop {
                what: "a seam region's claim names loops it does not hold",
            })?;
        census = census + claimed(loops);
    }
    let census = census / radius.powi(2);
    // Above the threshold `c` spheres, below it, or in its band.
    // `c` is a count and a half, given as the integer of half spheres it is.
    let half = T::lit(geom_core::lit!(0.5));
    let above = |halves: i64| match classify_as(
        SphereFaceRead::RegionCover,
        Margin::levered(census - T::integer(halves) * half * sphere, region.arm),
        band,
        PropsCheck::Inventory,
    ) {
        Ok(Sign::Positive) => Some(true),
        Ok(Sign::Negative) => Some(false),
        Ok(Sign::Zero) | Err(_) => None,
    };
    match above(-1) {
        Some(true) => {}
        Some(false) => return Err(untiled),
        None => return Ok(SeamCover::Unresolved),
    }
    // Each member's claim is at most the whole sphere, so the members
    // claim the region at most `members + 1` times.
    for (c, halves) in (0..=claims.len()).zip((1_i64..).step_by(2)) {
        match above(halves) {
            Some(false) => return Ok(SeamCover::claimed(c + 1)),
            Some(true) => {}
            None => return Ok(SeamCover::Unresolved),
        }
    }
    Err(untiled)
}

/// Where a point of the sphere stands against an arc ([`pole_against_arc`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum AgainstArc {
    /// Off the arc's circle past the band: the arc's image circulates
    /// about it this way ([`circulation`]).
    Circulates(NonzeroSign),
    /// Within the band of the arc's circle and clear of the arc: the
    /// circulation is unread.
    Clear,
    /// On the arc.
    On,
}

/// **Where the point `p` on the sphere stands against `arc`**, from its
/// signed distance to the arc's carrier circle along the sphere
/// (`SphereFaceRead::PoleCircle`, in metres, positive in the cap the
/// circle's axis points into):
///
/// * definite: [`AgainstArc::Circulates`], the distance's sign;
/// * Zero or in band: whether the arc itself holds the point. Whether the
///   point is on the circle's axis is decided first, an exact sign
///   (`SphereFaceRead::PoleOffAxis`): a point on the axis is equidistant
///   from every point of the circle, its foot anywhere, so the arc stands
///   from it as the circle does. Off the axis its foot on the circle is
///   in the arc's span or clear of it (`SphereFaceRead::PoleOnArc`,
///   [`arc_point_margin`]). Clear: [`AgainstArc::Clear`]. In the span: on
///   the arc for a Zero distance, and the distance's escalation for one
///   in band, since the arc stands from the point as its circle does.
///   Each escalation reported is the decision that was in band.
///
/// [`AgainstArc::Clear`] leaves nothing on the record: the arc is a part of
/// its circle, and where it does not hold the circle's nearest point to `p`,
/// decided, it is clear of `p` however near the circle runs. What the
/// distance would have added, the circulation, `Clear` says is unread. No
/// other answer looks the same there: an arc that holds `p` leaves its
/// span's reading or its refusal, and one that circulates its distance's
/// sign.
///
/// The distance is `R·(∠(ρ, h) − ∠(|â × w|, â·w))`, the cap's angular
/// radius less the point's angle from the axis (`w = p − c`,
/// `h = (C − c)·â`), each angle read from two lengths with nothing
/// subtracted first and nothing divided. A point's height over the
/// arc's plane is this distance times `ρ/R` near the circle, so a band on
/// the height reads a point many bands off a small circle as in its
/// plane.
fn pole_against_arc<T: Decide>(
    center: Point3<T>,
    radius: T,
    arc: &SphereArc<T>,
    p: Point3<T>,
    band: Band,
) -> Result<AgainstArc, PropsError> {
    geom_core::k_stats::step(
        "an arc whose span is decided not to hold the nearest point of its circle is clear of the \
         pole, whatever the pole's distance from the circle",
        || read_against_arc(center, radius, arc, p, band),
        |read| matches!(read, Ok(AgainstArc::Clear)),
    )
}

/// [`pole_against_arc`]'s readings.
fn read_against_arc<T: Decide>(
    center: Point3<T>,
    radius: T,
    arc: &SphereArc<T>,
    p: Point3<T>,
    band: Band,
) -> Result<AgainstArc, PropsError> {
    let w = p - center;
    // Both angles' sines are lengths, so both lie in `[0, π]`.
    let from_axis = |sine: T, cosine: T| geom::Azimuth::of(sine, cosine).about(geom::Quarter(0));
    let distance = (from_axis(arc.radius, (arc.centre - center).dot(arc.axis))
        - from_axis(arc.axis.cross(w).norm(), arc.axis.dot(w)))
        * radius;
    let circle = classify_as(
        SphereFaceRead::PoleCircle,
        Margin::of(distance),
        band,
        PropsCheck::Inventory,
    );
    let in_span = match circle {
        Ok(Sign::Positive) => return Ok(AgainstArc::Circulates(NonzeroSign::Positive)),
        Ok(Sign::Negative) => return Ok(AgainstArc::Circulates(NonzeroSign::Negative)),
        // The f64 sign of a norm is enough: a point off the axis only by
        // rounding reads a foot of noise, and every point of the circle is
        // then a nearest point, so the foot read is as good as any.
        Ok(Sign::Zero) | Err(_) => match decide(
            SphereFaceRead::PoleOffAxis,
            Margin::sign_of(arc.axis.cross(p - arc.centre).norm()),
            Band::enclosure_sign(),
        ) {
            Ok(Sign::Zero) | Err(_) => true,
            Ok(Sign::Positive | Sign::Negative) => {
                classify_as(
                    SphereFaceRead::PoleOnArc,
                    arc_point_margin(arc, p),
                    band,
                    PropsCheck::Inventory,
                )? != Sign::Negative
            }
        },
    };
    match (circle, in_span) {
        (_, false) => Ok(AgainstArc::Clear),
        (Err(banded), true) => Err(banded),
        (_, true) => Ok(AgainstArc::On),
    }
}

/// **Which side of the loop the pole in direction `pole` lies on**:
/// `Some(Positive)` when it is right of the loop under the chart
/// normal (so the pole-free side is the left one), `Some(Negative)`
/// when it is left, `None` when the pole lies on the loop.
///
/// The pole is on the loop when it lies on some arc's carrier circle
/// (`SphereFaceRead::PoleCircle`, in metres) and within that arc's span
/// (`SphereFaceRead::PoleOnArc`, [`arc_point_margin`]).
///
/// Otherwise the loop is projected stereographically from the pole onto
/// the plane through the centre normal to it, oriented by `−pole` so
/// the projection preserves the chart normal's orientation. The pole
/// goes to infinity, so the region left of the loop is the bounded one
/// exactly when the pole is not in it, and that is when the image turns
/// by `+2π` rather than `−2π`. The image's turning is the sum of:
///
/// * the vertex turning angles, which the projection keeps (conformal
///   and orientation-preserving): [`SphereLoop::corners`] as read;
/// * each arc's image, an arc of a circle (or of a line, when the pole
///   is on its carrier but off the arc), whose sweep is twice the angle
///   from its tangent at the start to its chord. That angle lies in
///   `(0, π)` along the image's circulation, which is positive exactly
///   when the cap left of the arc's carrier does not hold the pole; it
///   is read through a quarter-turn shift so its branch cut sits half a
///   turn from both ends of that range. A whole circle
///   (`SphereFaceRead::PoleArcFull`) sweeps a whole turn along its
///   circulation. A pole within the band of an arc's circle and clear
///   of the arc leaves its circulation unread ([`pole_turning`]).
///
/// The sum is a whole turn up to rounding and is decided by its sign,
/// levered by `R` (`SphereFaceRead::PoleWinding`). It is a winding about a
/// point, which side of the loop the pole is on, and not a loop's turns
/// about a periodic direction: [`closure`]'s face-boundary facts have no
/// sphere analogue to check.
///
/// The whole is one question (`SphereFaceRead::PoleSide`,
/// [`geom_core::k_stats::asked`]): the arcs' circulations are read on the
/// way to it and go nowhere else, so its record is the side alone.
fn pole_side<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    pole: Vec3<T>,
    lp: &SphereLoop<T>,
    band: Band,
) -> Result<Option<Sign>, PropsError> {
    let side = geom_core::k_stats::asked_bare(SphereFaceRead::PoleSide, || {
        read_pole_side(center, radius, arm, pole, lp, band).map(|side| side.unwrap_or(Sign::Zero))
    })?;
    Ok((side != Sign::Zero).then_some(side))
}

/// [`pole_side`]'s readings: the side, or `None` for a pole on the loop.
fn read_pole_side<T: Decide>(
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    pole: Vec3<T>,
    lp: &SphereLoop<T>,
    band: Band,
) -> Result<Option<Sign>, PropsError> {
    let p = center + pole * radius;
    let mut circulations = Vec::with_capacity(lp.arcs.len());
    // The pole on any arc leaves its side unread ([`climb`],
    // [`Answering::Any`]: a theorem, whichever arc holds it), so an arc
    // read in band is kept and refuses only where no other arc holds the
    // pole; every arc off it adds its circulation.
    // any-climb: pin — an_arc_holding_the_pole_answers_past_an_arc_in_band
    let on_an_arc = climb(Answering::Any, &lp.arcs, |arc| {
        let on = pole_against_arc(center, radius, arc, p, band).map(|at| match at {
            AgainstArc::Circulates(side) => {
                circulations.push(Some(circulation(arc, side)));
                false
            }
            AgainstArc::Clear => {
                circulations.push(None);
                false
            }
            AgainstArc::On => true,
        });
        Rung::holds(on, (), PropsError::refusal)
    });
    match on_an_arc {
        Climb::Answered { answer, .. } => return answer.map(|()| None),
        Climb::Undecided(e) => return Err(e),
        Climb::Passed => {}
    }
    // `pole_turning` is `None` only for a whole arc whose circulation is
    // unread. A whole arc reads `ρ·gap` Zero, so its span's margin to any
    // foot is at least `−ρ·gap/2`, Zero: the foot is in span, and the pole
    // is on the arc or escalated, never clear of it. Posed by
    // `pole_climb_rows::a_whole_arcs_span_holds_the_foot_of_a_pole_in_band_of_its_circle`.
    let Some(turning) = pole_turning(center, pole, lp, &circulations, band)? else {
        unreachable!(
            "a whole arc's span holds every foot, so its circulation is read or the pole is on it"
        )
    };
    Ok(
        match classify_as(
            SphereFaceRead::PoleWinding,
            Margin::levered(turning, arm),
            band,
            PropsCheck::Inventory,
        )? {
            Sign::Positive => Some(Sign::Positive),
            Sign::Negative => Some(Sign::Negative),
            Sign::Zero => None,
        },
    )
}

/// An arc's image's circulation about the pole, `+1` or `−1`, from the
/// side of its carrier circle the pole lies on, `side` (`Positive` in
/// the cap the circle's axis points into): `−1` exactly where the cap
/// left of the arc holds the pole.
fn circulation<T: Real>(arc: &SphereArc<T>, side: NonzeroSign) -> T {
    // The cap left of a forward arc is the one its axis points into.
    let left_holds_pole = if arc.forward { side } else { side.flip() };
    left_holds_pole.flip().unit()
}

/// **The turning of a sphere loop's stereographic image from the pole
/// in direction `pole`** ([`pole_side`]'s sum), each arc's circulation
/// given, or `None` where it is not read. An arc's sweep is twice the
/// signed angle from its image's start tangent to its chord,
/// `2·atan2(cross, lead)`, exact for any sweep short of a whole turn,
/// where the chord vanishes; the circulation only places that reading's
/// cut half a turn from both ends of the range a circulation allows. An
/// arc whose circulation is unread stands with the pole within the band
/// of its circle and clear of it, the pole's distance `d` to the circle
/// under its foot's chord `m` to the arc's nearer end, which keeps the
/// image under `4π/3`: the bound is approached at a small circle's
/// centre, where the image sweeps the arc's own span and `d < m` leaves
/// at least `60°` clear on either side of the foot
/// (`pole_climb_rows::an_arc_whose_circulation_is_unread_sweeps_under_four_thirds_of_a_turn`
/// re-takes it). `Ok(None)` for a
/// whole arc whose circulation is not read: a whole circle's image has
/// no chord, and its circulation is its turn's sign.
///
/// A point's image divides by `1 − w·pole`, which for `w` near the pole
/// is the difference of two numbers near one; it is read as
/// `|w − pole|² / 2`, its value for unit vectors, `w` normalized, so a
/// loop passing near the pole keeps its image's digits.
///
/// # Errors
///
/// [`pole_arc_full`]'s escalation.
fn pole_turning<T: Decide>(
    center: Point3<T>,
    pole: Vec3<T>,
    lp: &SphereLoop<T>,
    circulations: &[Option<T>],
    band: Band,
) -> Result<Option<T>, PropsError> {
    let unit = |x: Point3<T>| {
        let w = x - center;
        w.normalize()
    };
    let half = T::from_f64(0.5);
    let image = |x: Point3<T>| {
        let w = unit(x);
        (w - pole * w.dot(pole)) / ((w - pole).norm_squared() * half)
    };
    // The image of a tangent `t` at `x`, up to a positive factor.
    let push = |x: Point3<T>, t: Vec3<T>| {
        let w = unit(x);
        (t - pole * t.dot(pole)) * ((w - pole).norm_squared() * half)
            + (w - pole * w.dot(pole)) * t.dot(pole)
    };
    let mut turning = lp.corners;
    for (arc, c) in lp.arcs.iter().zip(circulations) {
        // question-mark: not-a-search — pole_turning sums every arc's turning.
        let full = pole_arc_full(arc.extent, arc.radius, band)?;
        let sweep = match (full, *c) {
            // Whole circulations of a turning, an angle by construction.
            (true, Some(c)) => c * Period::<T>::angle().length(),
            (true, None) => return Ok(None),
            (false, c) => {
                let d = push(arc.from, arc.depart);
                let chord = image(arc.at) - image(arc.from);
                let cross = -pole.dot(d.cross(chord));
                let lead = d.dot(chord);
                match c {
                    Some(c) => {
                        // atan2: turn — the angle between two directions, atan2(cross, dot)
                        let half = T::pi() * T::from_f64(0.5) + (-lead).atan2(c * cross);
                        c * (half + half)
                    }
                    None => {
                        // atan2: turn — the angle between two directions, atan2(cross, dot)
                        let a = cross.atan2(lead);
                        a + a
                    }
                }
            }
        };
        turning = turning + sweep;
    }
    Ok(Some(turning))
}

/// What [`sphere_pole_left`] reads of one loop.
pub(crate) enum PoleLeft {
    /// Whether the loop's left side, under the chart normal, holds the
    /// pole.
    Read(bool),
    /// The loop is not one this closed form reads: an edge that is not
    /// a circle on the sphere, or an open loop ([`sphere_loop`]'s
    /// premises short of the cusp, refused past the band).
    NoClosedForm,
    /// The turning does not clear its own bound: an arc whose
    /// circulation is unread sweeping half a turn or more, or a turning
    /// that is no whole turn.
    Straddle,
    /// The pole's distance to an arc's circle, over the arc, is in band.
    Banded(Indeterminate),
    /// A premise of the loop ([`sphere_loop`]'s short of the cusp, or an
    /// arc's span within the band of a whole turn, [`pole_arc_full`]) or of
    /// one of its junctions is in band: which, and its escalation.
    Held(crate::chart_singularity::InBand, Indeterminate),
    /// A junction's cusp premise decided zero: two arcs form a sliver the
    /// band holds, or leave the junction along one direction to within
    /// the band, so its turn has no sign.
    Cusp(
        crate::chart_singularity::CuspKind,
        crate::recourse::Classified,
    ),
}

/// **Whether the left side of one sphere loop holds the pole `p`**, for
/// a pole its caller has decided OFF the loop past its band
/// (`crate::chart_singularity`, on the pole's distance to each vertex and
/// edge): [`pole_side`]'s turning with no on-loop test, on [`sphere_loop`]'s
/// premises with each arc's circulation read as [`pole_against_arc`]
/// reads it. A premise of the loop in band, a junction whose cusp
/// premise is in band or Zero, and a pole in band of an arc, are this
/// reading's answer ([`PoleLeft::Held`], [`PoleLeft::Banded`],
/// [`PoleLeft::Cusp`]); only a
/// loop that is not one of circle arcs on the sphere, or is refused past
/// the band ([`PoleLeft::NoClosedForm`]), is left to another reading. The
/// turning, a whole turn, is read against half a turn: positive leaves
/// the pole right of the loop.
pub(crate) fn sphere_pole_left<T: Decide>(
    center: Point3<T>,
    radius: T,
    p: Point3<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> PoleLeft {
    let lp = match sphere_loop_uncusped(center, radius, SphereMetre::OWN, edges, band) {
        Ok(lp) => lp,
        // A premise in band holds a reading this one cannot take, and the
        // walk would read past it.
        Err(PropsError::Escalated { cause, .. }) => {
            return PoleLeft::Held(crate::chart_singularity::InBand::Loop, cause);
        }
        Err(_) => return PoleLeft::NoClosedForm,
    };
    match require_cusps_free(&lp, band) {
        Ok(()) => {}
        Err(CuspRefused::Banded { kind, cause }) => {
            return PoleLeft::Held(crate::chart_singularity::InBand::Junction(kind), cause);
        }
        Err(CuspRefused::Zero { kind, zero, .. }) => return PoleLeft::Cusp(kind, zero),
    }
    let mut circulations = Vec::with_capacity(lp.arcs.len());
    for arc in &lp.arcs {
        match pole_against_arc(center, radius, arc, p, band) {
            Ok(AgainstArc::Circulates(side)) => circulations.push(Some(circulation(arc, side))),
            Ok(AgainstArc::Clear) => circulations.push(None),
            // The caller decided the pole off the loop past the band, so
            // an arc holding it is a reading this one cannot take.
            Ok(AgainstArc::On) => return PoleLeft::Straddle,
            Err(PropsError::Escalated { cause, .. }) => return PoleLeft::Banded(cause),
            Err(_) => return PoleLeft::NoClosedForm,
        }
    }
    let pole = (p - center) / radius;
    let turning = match pole_turning(center, pole, &lp, &circulations, band) {
        Ok(Some(turning)) => turning,
        Ok(None) => return PoleLeft::Straddle,
        // An arc's span in band of a whole turn: a premise of the loop.
        Err(PropsError::Escalated { cause, .. }) => {
            return PoleLeft::Held(crate::chart_singularity::InBand::Loop, cause);
        }
        Err(_) => return PoleLeft::NoClosedForm,
    };
    let whole = decide(
        SphereFaceRead::PoleTurning,
        Margin::sign_of(turning.abs() - T::pi()),
        Band::enclosure_sign(),
    );
    let sign = decide(
        SphereFaceRead::PoleTurning,
        Margin::sign_of(turning),
        Band::enclosure_sign(),
    );
    match (whole, sign) {
        (Ok(Sign::Positive), Ok(Sign::Positive)) => PoleLeft::Read(false),
        (Ok(Sign::Positive), Ok(Sign::Negative)) => PoleLeft::Read(true),
        _ => PoleLeft::Straddle,
    }
}

/// Whether a sphere arc of `extent` on a circle of `radius` is a whole
/// circle (`SphereFaceRead::PoleArcFull`, the turn rule's whole turn).
fn pole_arc_full<T: Decide>(extent: Extent<T>, radius: T, band: Band) -> Result<bool, PropsError> {
    let rows = TurnRows::exact(SphereFaceRead::PoleArcFull);
    Period::angle()
        .whole_turn(rows, extent, Exact::new(radius), band)
        .map_err(|undecided| PropsError::Escalated {
            cause: undecided.diag.erased(),
            check: PropsCheck::Inventory,
        })
}

/// Whether the foot of the point `p` on `arc`'s carrier circle (its
/// direction from the circle's centre, in the circle's plane) lies
/// within the arc's stored span, as a margin ([`span_membership`],
/// levered by the circle radius). [`span_membership`] reads a direction
/// on the circle; a point off it is read at its foot.
fn arc_point_margin<T: Decide>(arc: &SphereArc<T>, p: Point3<T>) -> Margin<T> {
    let w0 = arc.start - arc.centre;
    let q = p - arc.centre;
    let (ps, pc) = (q.dot(w0), q.dot(arc.axis.cross(w0)));
    let foot = (ps.powi(2) + pc.powi(2)).sqrt();
    Margin::levered(
        span_membership(ps / foot, pc / foot, arc.extent.get()),
        arc.arm,
    )
}

/// **The rim span door**: [`require_circle_span`] at a coaxial
/// circle's own radius `r_c`, as `RimRead::SpanForward` /
/// `RimRead::SpanWinding`, refusing [`PropsError::SpanUncertified`].
/// Asked by [`Rim::decided`] at every rim mint, and by
/// [`require_cone_conic_spans`] wherever the cone reads a circle's span
/// without minting a rim.
pub(super) fn require_rim_span<T: Decide>(
    e: &LoopEdge<T>,
    r_c: T,
    band: Band,
) -> Result<Extent<T>, PropsError> {
    require_circle_span(
        (e.t0, e.t1),
        r_c,
        band,
        [RimRead::SpanForward, RimRead::SpanWinding],
        |what| PropsError::SpanUncertified { what },
    )
}

/// **The meridian span door**: [`require_circle_span`] at the
/// meridian circle's radius — the sphere's `R`, the torus's minor
/// radius — as `MeridianRead::SpanForward` /
/// `MeridianRead::SpanWinding`, refusing
/// [`PropsError::SpanUncertified`]. Asked by
/// [`sphere_meridian_pole_margins`] and by [`torus_classify`] on every
/// torus meridian edge.
fn require_meridian_span<T: Decide>(
    e: &LoopEdge<T>,
    radius: T,
    band: Band,
) -> Result<(), PropsError> {
    require_circle_span(
        (e.t0, e.t1),
        radius,
        band,
        [MeridianRead::SpanForward, MeridianRead::SpanWinding],
        |what| PropsError::SpanUncertified { what },
    )
    .map(|_| ())
}

/// [`require_span_within_period`] on a circle of radius `radius`, whose
/// speed is its radius everywhere: the forward half at it, the turn at
/// [`Exact`].
fn require_circle_span<N: geom_core::decision::Names, T: Decide>(
    span: (T, T),
    radius: T,
    band: Band,
    [forward, winding]: [N; 2],
    refuse: fn(&'static str) -> PropsError,
) -> Result<Extent<T>, PropsError> {
    require_span_within_period(
        span,
        InfSpeed::new(radius),
        |_| (Exact::new(radius), TurnRows::exact(winding)),
        forward,
        band,
        refuse,
    )
}

/// **Certification's per-edge span bounds, re-decided at the parse**:
/// the stored span is definitely forward and does not definitely
/// exceed one period, certification's check 2 (`IntervalSpan::Forward`,
/// then the turn rule, [`geom_core::period`]) at the linear band. Every
/// span read here rests on that bound; a loop built without a body
/// ([`LoopEdge::hand_built`]) can state any span, so both halves are
/// decided under the asker's own names with certification's rates and
/// band, hence its dispositions: the forward half admits only a
/// definite `Positive` span (certification's `IntervalNotForward`), the
/// turn is asked "not over" ([`Period::not_over`]), refusing an extent
/// over a turn; an undecided reading escalates. The rate is the asker's,
/// read off the decided extent (a bounded rate's sup is over the turn's
/// defect); the extent is returned for the asker that reads it again.
///
/// Each asker brings its own rates and names:
///
/// * a meridian, through [`require_meridian_span`];
/// * a rim of any kind, and every circle the cone reads, through
///   [`require_rim_span`];
/// * every ellipse arc the cone and the elliptic cylinder read, forward at certification's speed
///   floor and turned between it and the sup over the turn's defect,
///   `FaceRead::EllipseSpanForward` /
///   `FaceRead::EllipseSpanWinding` (straddle
///   `FaceRead::EllipseSpanWindingStraddle`), refusing in each
///   kind's own variant ([`require_ellipse_span`]);
/// * every arc of the sphere's flux lane ([`sphere_loop`]) at the arc's
///   own radius, `SphereFaceRead::ArcSpanForward` /
///   `SphereFaceRead::ArcSpanWinding`, refusing as
///   [`PropsError::SphereLoop`].
///
/// The torus decides the same pair for a span it reconstructs across
/// pieces (`MeridianRead::PiecesForward`,
/// `MeridianRead::PiecesWinding`, [`fold_chain`]).
fn require_span_within_period<N: geom_core::decision::Names, T: Decide, R: TurnRate<T>>(
    (t0, t1): (T, T),
    forward_rate: InfSpeed<T>,
    rate: impl FnOnce(Extent<T>) -> (R, TurnRows<R::Straddle<N>, N>),
    forward: N,
    band: Band,
    refuse: fn(&'static str) -> PropsError,
) -> Result<Extent<T>, PropsError> {
    let escalated = |cause| PropsError::Escalated {
        cause,
        check: PropsCheck::Inventory,
    };
    let extent = Extent::forward(forward, t0, t1, forward_rate, band).map_err(|n| match n {
        NotForward::Undecided(cause) => escalated(N::erase(cause)),
        NotForward::Zero(_) | NotForward::Reversed(_) => refuse(forward.predicate().name()),
    })?;
    let (rate, rows) = rate(extent);
    if Period::angle()
        .not_over(rows, extent, rate, band)
        .map_err(|undecided| escalated(N::erase(undecided.diag)))?
    {
        Ok(extent)
    } else {
        Err(refuse(rows.turn().predicate().name()))
    }
}

/// The two poles' span-membership margins for a sphere meridian arc,
/// each with the latitude sine it would carry — **one home for the
/// test, two dispositions**.
///
/// [`sphere_meridian_span_levels`] FOLDS on this margin (everything
/// but a definite `Negative` pushes the pole's latitude into the
/// face's extent, so the closed form measures a pole-crossing arc
/// exactly); [`require_one_chart_branch`] REFUSES on it (a definite
/// `Positive` is a pole strictly inside the span, where the chart's
/// `u` jumps by π mid-edge). The two answers differ only on the
/// `Positive` side, which is exactly the arc that crosses; an arc
/// ENDING at a pole is `Zero` and both doors admit it. Both doors
/// decide the margin `Margin::levered(m, radius)` — metres — through
/// the funnel under the same name, because it is the same quantity.
///
/// Along the meridian the latitude sine is `λ(θ) = sa·cosθ + ca·sinθ`
/// for `θ` measured from `t0`, with `sa = λ(t0)` and `ca = dλ/dt(t0)`
/// read off stored data (`dP/dt = n_c × (P − center)` for the stored
/// circle parameterization). Over the full circle the extremes are
/// `±r0` with `r0 = √(sa² + ca²)` (= 1 up to the certified
/// `MeridianRead::Great` / `FaceRead::CircleAxisClass` residuals),
/// attained at the two poles; the arc attains one exactly when that
/// pole's angular offset from `t0` lands inside the span.
///
/// The margin is `MeridianRead::Pole`: the chord from the pole's
/// span-relative direction to the nearer span endpoint, carrying the
/// membership sign, levered at the sphere radius — the point
/// deviation of moving the pole onto the span boundary.
///
/// **The span is forward and at most one period, decided here before
/// any margin is formed** ([`require_span_within_period`],
/// the reason this helper takes the band and can refuse). The
/// membership test below ([`span_membership`]) has the two span
/// endpoints as its zero set for `0 < dt ≤ 2π`; an admitted span exceeds
/// `2π` by at most `zero/R` radians, certification's own coincidence
/// band, and on such a span the gap's half-chord is negative, so every
/// direction reads in the span and the pole folds
/// (`tests/mesh12_saturated_span.rs`,
/// `an_admitted_span_folds_every_pole`).
///
/// The pole is located relative to the STORED span, as directions —
/// no chart inversion at all, so this is not the wedge-unwrap trap
/// the module docs forbid (two endpoint inversions differenced,
/// which loses the winding); the interval stays the stored
/// `t1 − t0`.
fn sphere_meridian_pole_margins<T: Decide>(
    e: &LoopEdge<T>,
    center: Point3<T>,
    radius: T,
    axis: Vec3<T>,
    n_c: Vec3<T>,
    band: Band,
) -> Result<[(T, T); 2], PropsError> {
    require_meridian_span(e, radius, band)?;
    let w0 = e.p0() - center;
    let sa = w0.dot(axis) / radius;
    let ca = n_c.cross(w0).dot(axis) / radius;
    // powi(2), not x*x (the one argument lives at `UnitLevel::gap`).
    let r0 = (sa.powi(2) + ca.powi(2)).sqrt();
    let dt = e.t1 - e.t0;
    // The north pole (λ = +r0) sits at the span-relative direction
    // `(sa, ca)` on the parameter circle; the south pole (λ = −r0)
    // at its antipode.
    Ok([(sa, ca, r0), (-sa, -ca, -r0)]
        .map(|(ps, pc, extreme)| (span_membership(ps, pc, dt), extreme)))
}

/// **Whether a point on a circle lies in an arc's span, as a signed
/// chord.** `(ps, pc)` is the point's direction on the unit circle
/// relative to the span's start (`ps` along the start, `pc` a quarter
/// turn on), and `dt` the span, which its caller has decided is one
/// certification produces, `0 < dt ≤ τ`.
///
/// Sign: for a span of at most half a turn, the point is in it iff its
/// chord to the span's midpoint is at most the half-span's chord,
/// `2·sin(dt/4)`; for a longer span, iff its chord to the gap's
/// midpoint is at least the half-gap's, `2·sin((τ − dt)/4)`. Each zero
/// set on the circle is exactly the two span endpoints, where the chord
/// moves at least `cos(π/4)` per radian, so the sign is read to the
/// direction's own precision however near a whole turn the span is.
/// Magnitude: the CHORD to the nearer span endpoint, the point
/// deviation of moving the point onto the span boundary once levered by
/// the radius. Direction arithmetic, no `atan2` and no range reduction:
/// an angle extraction is wide at its branch cut (an arc anchored at a
/// pole put an interval enclosure exactly there, live on the die-fillet
/// corpus) and a mod-2π `floor` spans its integer step at a period
/// boundary, either widening the margin to the whole period and forcing
/// an escalation the scalar lane does not have.
fn span_membership<T: Real>(ps: T, pc: T, dt: T) -> T {
    let quarter = T::from_f64(0.25);
    let (sm, cm) = (dt * T::from_f64(0.5)).sin_cos();
    let (sdt, cdt) = dt.sin_cos();
    // powi(2), not x*x (see `UnitLevel::gap`).
    let to_middle = ((ps - cm).powi(2) + (pc - sm).powi(2)).sqrt();
    let to_gap = ((ps + cm).powi(2) + (pc + sm).powi(2)).sqrt();
    let two = T::from_f64(2.0);
    let f = (dt - T::pi()).select_le_zero(
        two * (dt * quarter).sin() - to_middle,
        to_gap - two * ((T::tau() - dt) * quarter).sin(),
    );
    let chord_a = ((ps - T::one()).powi(2) + pc.powi(2)).sqrt();
    let chord_b = ((ps - cdt).powi(2) + (pc - sdt).powi(2)).sqrt();
    // `copysign` transfers the membership sign onto the chord; at an
    // interval scalar a sign enclosure straddling zero yields the
    // two-sided hull `±chord`, which is tight exactly where it happens
    // — the point at a span endpoint, chord ≈ 0.
    // copysign-mint: asked — the arc span membership: the sphere-meridian pole margins and the
    // sphere side reader's pole on an arc, one helper
    chord_a.min(chord_b).copysign(f)
}

/// Push the latitude-sine extremes a sphere meridian arc attains over
/// its **stored parameter span** — the span-derived `v`-extent, the
/// torus's own derivation carried to the sphere. Endpoint latitudes
/// alone are not the arc's extent: a great circle contains both poles,
/// so an arc whose span crosses one reaches latitude ±1 in its
/// INTERIOR, where an endpoint fold never looks.
///
/// The membership test is [`sphere_meridian_pole_margins`]; what is
/// here is this lane's DISPOSITION of it. `Negative` = outside,
/// nothing to push; **everything else folds** — `Positive`, `Zero`,
/// and the indeterminate band alike. At or near a span end the
/// endpoint latitude already sits within band² of the pole's (the
/// latitude is quadratic at its extremum), so the fold choices agree
/// far inside any honest tolerance, the folded extent is continuous
/// across the decision, and an indeterminate margin carries no
/// information a refusal could honestly report. The margin still
/// records through the funnel like any decide.
#[allow(clippy::too_many_arguments)]
fn sphere_meridian_span_levels<T: Decide>(
    e: &LoopEdge<T>,
    center: Point3<T>,
    radius: T,
    arm: Lever<T>,
    axis: Vec3<T>,
    n_c: Vec3<T>,
    levels: &mut Vec<UnitLevel<T>>,
    band: Band,
) -> Result<(), PropsError> {
    for (m, extreme) in sphere_meridian_pole_margins(e, center, radius, axis, n_c, band)? {
        // Decided through the funnel — the margin is RECORDED like
        // any other — but the indeterminate outcome FOLDS instead of
        // escalating. In-band, the pole sits within the band of a
        // span end, where the two fold choices differ by ~band²/2 in
        // latitude — sub-band in every downstream quantity — so an
        // indeterminate carries no information about the answer, and
        // refusing on it would refuse a solid whose area is not in
        // doubt (executed: a split vertex 1e-6 rad off the pole
        // flipped certify-exactly into an import refusal). A POISONED
        // margin lands in the same arm and folding stays loud: sa/ca
        // poison makes the folded `±r0` poison too, which the extent
        // and level decides downstream refuse typed; a poisoned span
        // is refused upstream by certification before this parse.
        match decide(MeridianRead::Pole, Margin::levered(m, arm), band) {
            Ok(Sign::Positive | Sign::Zero) | Err(_) => {
                levels.push(UnitLevel(extreme, T::zero()));
            }
            Ok(Sign::Negative) => {}
        }
    }
    Ok(())
}

/// Classify a sphere face's boundary into rims and latitude-sine levels
/// — [`require_iso_rectangle`]'s sphere parse. A sphere's flux and side
/// read circles by Gauss–Bonnet instead ([`sphere_face`]) and do not parse;
/// a spheroid's flux reads its image's latitudes here ([`spheroid`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn sphere_boundary<T: Decide>(
    center: Point3<T>,
    radius: T,
    metre: SphereMetre<T>,
    arm: Lever<T>,
    axis: UnitVec3<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<LinearBoundary<T, UnitLevel<T>>, PropsError> {
    let mut rims = Vec::new();
    let mut levels = Vec::new();
    // A point's latitude, its sine and cosine each off its own offset
    // from the centre: along the axis, and out from it.
    let latitude = |p: Point3<T>| {
        let (h, rho) = geom::Line {
            origin: center,
            dir: axis,
        }
        .height_and_distance(p);
        (h / radius, rho / radius)
    };
    let mut sides = Vec::with_capacity(edges.len());
    for e in edges {
        let conic_k = RoundChart::Sphere { center, radius }.read(e, band)?;
        let frame = conic_k.frame();
        let (c_c, n_c) = (frame.origin(), frame.axis());
        let r_c = conic_k.radius();
        let rim = carrier_lever(e);
        let s = classify_as(
            FaceRead::CircleAxisClass,
            Margin::levered(n_c.dot(axis.get()), rim),
            band,
            PropsCheck::Inventory,
        )?;
        match s.nonzero() {
            Some(s) => {
                let w = c_c - center;
                require_zero(
                    RimRead::Fit,
                    metre.read((w.norm_squared() + r_c.powi(2)).sqrt() - radius),
                    band,
                    Premise::OnSurface,
                )?;
                // Incidence: the fit above only fixes ‖w‖; the offset
                // must also point ALONG the axis (w ∥ â) with the
                // carrier axis parallel — together they place the
                // circle on the sphere as the iso-v rim.
                require_rim_incidence(w, n_c, rim, axis.get(), band)?;
                let sin_v = w.dot(axis.get()) / radius;
                let cos_v = r_c / radius;
                // Dimensionless latitude DIRECTION pair, both
                // components from stored data (`w·â/R`, `r_c/R`). The
                // chord between two of these is the geodesic separation
                // at R everywhere on the sphere; the axial component
                // alone shrinks by `cos v̄` toward the poles and merges
                // distinct near-polar rims.
                let level = UnitLevel(sin_v, cos_v);
                // question-mark: not-a-search — sphere_boundary decides every edge's rim.
                rims.push(Rim::decided(e, rim_dir(s, e.forward), level, r_c, band)?);
                levels.push(level);
                sides.push(IsoFamily::V);
            }
            None => {
                // Meridian great circle: centered at the sphere center
                // with the sphere's radius.
                // A circle whose plane holds the axis direction and that is
                // no great circle is either a small circle ON the sphere,
                // which is no iso curve of the chart, or a circle off it:
                // the incidence is decided on that path only.
                // reader_door: refusal — any miss ends in a refusal; a decided one is read on only to name the better one
                if let Err(miss) = require_zero(
                    MeridianRead::Great,
                    metre.read((c_c - center).norm().max((r_c - radius).abs())),
                    band,
                    Premise::Inventory,
                ) {
                    if matches!(miss, PropsError::NotIsoRectangle { .. }) {
                        // On the sphere exactly when its points are at `R`
                        // from the centre: `‖w‖² + r² = R²` with the offset
                        // `w` along the circle's normal. The norm alone
                        // passes a circle whose centre is off its own
                        // normal; `‖w × n‖` is how far off, a length.
                        let w = c_c - center;
                        require_zero(
                            RimRead::Fit,
                            metre.read(
                                ((w.norm_squared() + r_c.powi(2)).sqrt() - radius)
                                    .abs()
                                    .max(w.cross(n_c).norm()),
                            ),
                            band,
                            Premise::OnSurface,
                        )?;
                    }
                    return Err(miss);
                }
                for p in [e.p0(), e.p1()] {
                    let (sin_p, cos_p) = latitude(p);
                    levels.push(UnitLevel(sin_p, cos_p));
                }
                // The arc's extent is its stored span's, not its
                // endpoints': fold in the pole latitude(s) the span
                // contains (see `sphere_meridian_span_levels`); the
                // pole helper decides first that the span is one the
                // fold may read.
                sphere_meridian_span_levels(
                    e,
                    center,
                    radius,
                    arm,
                    axis.get(),
                    n_c,
                    &mut levels,
                    band,
                )?;
                sides.push(IsoFamily::U);
            }
        }
    }
    // Metered at the sphere radius, which is also its azimuthal arm.
    Ok(LinearBoundary {
        rims,
        levels,
        arms: RimArms::uniform(radius, arm),
        sides,
    })
}

// ---------------------------------------------------------------------
// Torus
// ---------------------------------------------------------------------

/// The torus's two lever arms. The ONE kind whose level and azimuth
/// turn about different radii, which is what [`RimArms`] exists for:
/// `minor` is the exact lever for a minor-circle direction pair,
/// `major` for the `Δu` angle and the ±1 traversal difference.
fn torus_arms<T: Real>(major: T, tube_arm: Lever<T>) -> RimArms<T, Lever<T>> {
    RimArms::split(tube_arm, major)
}

/// The face's two extreme minor angles as `(s0, c0, s1, c1)` — the
/// INCREASING interval `[v0, v1]`, from the anchor meridian's stored
/// span and its chart orientation, never from endpoint `atan2`.
///
/// The torus's `v` is periodic, so its extremes cannot come from
/// `min_max` over endpoint levels the way the linearly-leveled kinds'
/// do; the sphere's fold carries the same stored-span derivation per
/// meridian arc ([`sphere_meridian_span_levels`]).
fn torus_ends<T: Real>(
    m0: &TorusMeridian<T>,
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    orient: NonzeroSign,
) -> (T, T, T, T) {
    // Anchor latitude from the meridian's t0 endpoint.
    let (ha, rho_a) = geom::Line {
        origin: center,
        dir: axis,
    }
    .height_and_distance(m0.anchor);
    let (sin_a, cos_a) = (ha / minor, (rho_a - major) / minor);
    // Rotate the anchor latitude by the signed span where needed.
    let (sd, cd) = m0.dt.sin_cos();
    match orient {
        // orient Negative ⇒ dv/dt = +1: anchor is v0.
        NonzeroSign::Negative => {
            let s1 = sin_a * cd + cos_a * sd;
            let c1 = cos_a * cd - sin_a * sd;
            (sin_a, cos_a, s1, c1)
        }
        // orient Positive ⇒ dv/dt = −1: anchor is v1.
        NonzeroSign::Positive => {
            let s0 = sin_a * cd - cos_a * sd;
            let c0 = cos_a * cd + sin_a * sd;
            (s0, c0, sin_a, cos_a)
        }
    }
}

/// **Whether a face of a ring torus is what is left outside its loops**,
/// by the bit `sense`: all of the torus less what they bound in the chart.
/// Its measure ([`curved_face_holding`]) is the whole torus's less theirs,
/// by the same decision, and refuses where that leaves next to nothing,
/// which this does not ask. `Ok(false)` for any other surface, and for a face
/// with no loop that bounds area, which is the whole torus.
///
/// What the loops bound is a disc of the torus, or a band that a seam cuts
/// open. These loops hold the seam and do not say which: the windings of the
/// face's boundary without it do.
///
/// Two others ask near it, and neither answers it. The cover census
/// ([`super::quad::region_cover_by_area`]) asks how much of the torus a face
/// claims, which is as good a number whichever of the two the face is.
/// `topo::cover`'s `is_bounded_side` reads one loop of any closed
/// chart, and an unread sign there costs a tighter window and no more.
///
/// # Errors
///
/// Where the closed form does not read the loops: a band's with no seam,
/// which wind the torus, or an edge that is not an arc along the chart.
pub fn is_rest_of_torus<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    sense: crate::FaceSense,
    band: Band,
) -> Result<bool, PropsError> {
    let Surface::Torus { frame, .. } = *surface else {
        return Ok(false);
    };
    let (major_radius, minor_radius) = surface.revolved_radii();
    if !loops.iter().any(|l| crate::chart_image::bounds_area(l)) {
        return Ok(false);
    }
    torus_chart(
        frame.origin(),
        frame.axis_unit(),
        major_radius,
        minor_radius,
        crate::uniform_curvature_arm(surface),
        loops,
        Tube::Ring(sense),
        &[],
        band,
    )?
    .is_the_rest(sense, band)
}

/// A torus face's chart Green form ([`torus_chart`]).
struct TorusChart<T: Real> {
    /// The chart area, in m², positive exactly when the stored traversal
    /// winds the region about the chart normal.
    area: T,
    /// The boundary's length in metres.
    length: T,
    /// Each loop read about a point of its own, in loop order.
    loops: Vec<TorusLoop<T>>,
}

impl<T: Real> TorusChart<T> {
    /// **Whether a ring torus's face of this chart is what is left outside
    /// its loops**, under the bit `sense`: all of the torus less what they
    /// bound. [`torus_chart`] has refused a loop that ends off where it
    /// starts, so each loop here bounds a region of the chart, and which way
    /// it runs round that says which side the bit gives. The one decision of
    /// [`torus_face`], which adds the whole torus there, and of
    /// [`is_rest_of_torus`].
    fn is_the_rest(&self, sense: crate::FaceSense, band: Band) -> Result<bool, PropsError>
    where
        T: Decide,
    {
        let along = (sense.signed(self.area), self.length);
        match mean_width_side(FaceRead::AreaSide, along, band)? {
            Sign::Positive => Ok(false),
            Sign::Zero => Err(PropsError::DegenerateFace),
            Sign::Negative => Ok(true),
        }
    }

    /// Refuses where next to nothing of the torus, `whole` its area, is left
    /// outside the loops: the rest read by its own mean width, as what they
    /// bound is.
    fn require_a_rest(&self, whole: T, band: Band) -> Result<(), PropsError>
    where
        T: Decide,
    {
        let left = (whole - self.area.abs(), self.length);
        match mean_width_side(FaceRead::AreaSide, left, band)? {
            Sign::Positive => Ok(()),
            Sign::Zero | Sign::Negative => Err(PropsError::DegenerateFace),
        }
    }
}

/// One loop of a torus face read about a point `q` of the torus, beside
/// a point `p` of the loop ([`torus_loop`]).
struct TorusLoop<T: Real> {
    /// `p`: a stored vertex point, or, on a loop with no rim but at a
    /// sheet's apexes, a meridian's middle.
    from: Point3<T>,
    /// `q − p`, which is how far the stored loop stands off the torus.
    to_foot: Vec3<T>,
    /// The loop's signed chart area, inside its feet.
    area: T,
    /// The curvature term `∬ (x − q)·n dA` over the region the loop's feet
    /// bound and the strip from them to the loop, signed as `area` is.
    bend: T,
}

/// One torus boundary edge on the loop's lift: a rim turning `Δu`, or a
/// meridian turning `Δv`.
#[derive(Clone, Copy)]
enum TorusStep<T: Real> {
    Rim(TorusRim<T>),
    Meridian {
        dv: T,
        /// The circle it is stored as; `None` on the climb of a loop
        /// whose image dropped a tip ([`sheet_tip_closure`]).
        circle: Option<StoredMeridian<T>>,
    },
}

/// A torus meridian as its circle is stored.
#[derive(Clone, Copy)]
struct StoredMeridian<T: Real> {
    centre: Point3<T>,
    normal: Vec3<T>,
    radius: T,
    /// Its middle point.
    middle: Point3<T>,
}

/// **The way out from the axis along the half-plane a meridian lies in**:
/// across its circle's own `normal`, on the side that `at`, its middle
/// point's offset from the axis, is. The middle is a point rounded at the
/// size of its coordinates, and alone would read the azimuth to that over
/// its distance from the axis. Within the band the circle's plane holds the
/// axis, so this is a unit vector to the second order.
fn meridian_way<T: Real>(axis: Vec3<T>, normal: Vec3<T>, at: Vec3<T>) -> Vec3<T> {
    let out = normal.cross(axis);
    out * at.dot(out).select_le_zero(-T::one(), T::one())
}

/// A rim of a torus loop, or a loop's pass along a sheet's apex, which is
/// a rim of no length.
#[derive(Clone, Copy)]
struct TorusRim<T: Real> {
    /// The sine and cosine of its tube angle, read off its record against
    /// the torus's: the branch its level is lifted on.
    sin_v: T,
    cos_v: T,
    /// Its signed turn about the axis.
    du: T,
    /// Its distance from the axis.
    rho: T,
    /// The arms about the axis of its traversal's two ends, to a scale of
    /// their own.
    arms: (Vec3<T>, Vec3<T>),
    /// The circle it is stored as; `None` at an apex.
    circle: Option<StoredRim<T>>,
}

/// A torus rim as its circle is stored.
///
/// Its ends' directions are read off the circle's own frame at the edge's
/// parameters, and not from its ends less its centre: those are points
/// rounded at the size of their coordinates, which a small rim far from
/// the origin would read its azimuth to, over its radius.
#[derive(Clone, Copy)]
struct StoredRim<T: Real> {
    centre: Point3<T>,
    /// Its circle's own unit axis.
    normal: Vec3<T>,
    radius: T,
    /// Its traversal's two ends, each its vertex's stored point where its
    /// loop states one.
    ends: [Point3<T>; 2],
    /// The unit directions from its centre its traversal's two ends lie
    /// in.
    arms: (Vec3<T>, Vec3<T>),
}

impl<T: Decide> StoredRim<T> {
    fn of(e: &LoopEdge<T>, circle: &geom::Circle<T>, centre: Point3<T>) -> Self {
        let toward = |t: T| {
            let (sin, cos) = t.sin_cos();
            circle.u_ref() * cos + circle.v_ref() * sin
        };
        let (at_t0, at_t1) = (toward(e.t0), toward(e.t1));
        Self {
            centre,
            normal: circle.axis(),
            radius: circle.radius(),
            ends: e
                .vertex_points()
                .unwrap_or_else(|| e.traversal_ends())
                .into(),
            arms: if e.forward {
                (at_t0, at_t1)
            } else {
                (at_t1, at_t0)
            },
        }
    }
}

/// A point of a torus loop's boundary to read the loop about
/// ([`torus_loop`]), and the parallel it lies on: a point at the
/// parallel's height, its distance from the axis and its lifted level.
#[derive(Clone, Copy)]
struct ReadFrom<T: Real> {
    p: Point3<T>,
    height: Point3<T>,
    radius: T,
    level: T,
}

/// One boundary edge as [`torus_chart`] walks it: its step, and what
/// [`fold_torus_pieces`] needs to rejoin the pieces of one split edge —
/// the edge, and the ±1 its stored span turns into its step.
struct TorusPiece<'a, T: Real> {
    edge: &'a LoopEdge<T>,
    /// Its circle's own normal; a rim's is the axis.
    normal: Vec3<T>,
    step: TorusStep<T>,
    sign: T,
    /// The sheet's apex the loop passes at this piece's end, if it
    /// does ([`sheet_apex_jumps`]).
    apex_after: Option<ApexJump<T>>,
    /// Whether the loop passes an apex at this piece's start.
    apex_before: bool,
}

/// A loop's pass through a sheet's apex: the azimuth `Δu` its chart
/// image runs along the apex's level between the meridian it arrives on
/// and the one it leaves on, the apex level's sine and cosine, and the
/// radius the turn between the two meridians is read at.
#[derive(Clone, Copy)]
struct ApexJump<T: Real> {
    du: T,
    sin_v: T,
    cos_v: T,
    lever: T,
    /// The arms about the axis the turn runs between.
    arms: (Vec3<T>, Vec3<T>),
    /// Where the loop reaches the apex up a wrap edge its chart image
    /// dropped ([`sheet_tip_closure`]): the tube turn from the piece's
    /// level to the apex's, walked out before the apex's level and back
    /// after it. `None` where real meridians reach it.
    climb: Option<T>,
}

/// The loop's steps with the pieces of one split edge rejoined: loop-
/// adjacent pieces with one [`CarrierId`](super::CarrierId), one
/// traversal direction, and intervals that ABUT exactly (the split's
/// own `t`, decided at the exact-order band) are one step over the span
/// they assemble ([`loop_runs`]), so a split meridian's area and curvature
/// term are the whole edge's, bit for bit, and a split rim's are to its
/// parameters' rounding. The rejoin is for that stability alone: the Green
/// form is additive along a rim and along a meridian, so pieces left
/// apart sum to the same integral, and nothing here is refused or
/// re-decided. The loop's vector area is not rejoined: the face
/// across a split edge sums it in the same pieces, and a face that
/// rejoined them would sum the edge the two share another way
/// (`[geom-brep.face-anchored.closed]`). So a split face's flux is the
/// whole one's to a rounding.
fn fold_torus_pieces<T: Decide>(pieces: Vec<TorusPiece<'_, T>>, minor: T) -> Vec<TorusStep<T>> {
    let joins = |a: &TorusPiece<'_, T>, b: &TorusPiece<'_, T>| {
        let (ea, eb) = (a.edge, b.edge);
        // Never across an apex: there the two meridians are different
        // circles on a sheet, so `same` fails on its carriers too, and
        // this reads the structure rather than leaning on that.
        let same = a.apex_after.is_none()
            && ea.forward == eb.forward
            && matches!((ea.carrier_id, eb.carrier_id), (Some(x), Some(y)) if x == y)
            && matches!(
                (&a.step, &b.step),
                (TorusStep::Rim(_), TorusStep::Rim(_))
                    | (TorusStep::Meridian { .. }, TorusStep::Meridian { .. })
            );
        let gap = if ea.forward {
            eb.t0 - ea.t1
        } else {
            ea.t0 - eb.t1
        };
        same && matches!(
            decide(
                TorusFaceRead::PiecesMeet,
                Margin::metered(gap, InfSpeed::new(minor)),
                exact_band()
            ),
            Ok(Sign::Zero)
        )
    };
    // A loop's pass through an apex runs along the apex's level in the
    // chart: a rim of no length, read after the piece that reaches it.
    let apex = |jump: Option<ApexJump<T>>| {
        jump.into_iter().flat_map(|j| {
            let level = TorusStep::Rim(TorusRim {
                sin_v: j.sin_v,
                cos_v: j.cos_v,
                du: j.du,
                rho: T::zero(),
                arms: j.arms,
                circle: None,
            });
            let unstored = |dv| TorusStep::Meridian { dv, circle: None };
            let climb = j.climb.map(unstored);
            let back = j.climb.map(|dv| unstored(-dv));
            climb.into_iter().chain(core::iter::once(level)).chain(back)
        })
    };
    let runs = match loop_runs(pieces, joins) {
        Ok(runs) => runs,
        Err(pieces) => {
            return pieces
                .into_iter()
                .flat_map(|p| core::iter::once(p.step).chain(apex(p.apex_after)))
                .collect();
        }
    };
    runs.into_iter()
        .flat_map(|run| {
            let (first, last) = (&run[0], &run[run.len() - 1]);
            let after = apex(last.apex_after);
            if run.len() == 1 {
                return core::iter::once(first.step).chain(after);
            }
            let (t0, t1) = if first.edge.forward {
                (first.edge.t0, last.edge.t1)
            } else {
                (last.edge.t0, first.edge.t1)
            };
            let turn = first.sign * (t1 - t0);
            let step = match (first.step, last.step) {
                (TorusStep::Meridian { circle, .. }, _) => TorusStep::Meridian {
                    dv: turn,
                    circle: circle.map(|circle| StoredMeridian {
                        middle: first.edge.carrier.eval(geom::mid_param(t0, t1)),
                        ..circle
                    }),
                },
                (TorusStep::Rim(from), TorusStep::Rim(to)) => TorusStep::Rim(TorusRim {
                    du: turn,
                    arms: (from.arms.0, to.arms.1),
                    circle: from.circle.zip(to.circle).map(|(from, to)| StoredRim {
                        ends: [from.ends[0], to.ends[1]],
                        arms: (from.arms.0, to.arms.1),
                        ..from
                    }),
                    ..from
                }),
                (TorusStep::Rim(_), TorusStep::Meridian { .. }) => {
                    unreachable!("a run is joined from steps of one kind")
                }
            };
            core::iter::once(step).chain(after)
        })
        .collect()
}

/// **The one home of a loop's run grouping.** `items` is a boundary
/// loop in traversal order; `joins(a, b)` says `b` continues `a` (the
/// next piece of one split edge). The loop is walked from an item no
/// run continues into, so no run is cut at the seam of the `Vec`, and
/// handed back as its maximal runs in loop order, each non-empty.
/// A loop every item of which continues the one before has no such
/// start: it comes back whole as the `Err`, for the caller to decide
/// what a loop of one run is.
fn loop_runs<I>(mut items: Vec<I>, joins: impl Fn(&I, &I) -> bool) -> Result<Vec<Vec<I>>, Vec<I>> {
    let n = items.len();
    let Some(start) = (0..n).find(|&i| !joins(&items[(i + n - 1) % n], &items[i])) else {
        return if n == 0 { Ok(Vec::new()) } else { Err(items) };
    };
    items.rotate_left(start);
    let mut runs: Vec<Vec<I>> = Vec::new();
    for item in items {
        match runs.last_mut() {
            Some(run) if run.last().is_some_and(|last| joins(last, &item)) => run.push(item),
            _ => runs.push(vec![item]),
        }
    }
    Ok(runs)
}

/// The tube angle of `(cos v, sin v)`, within half a turn of `0` and
/// read clear of `atan2`'s cut ([`geom::Azimuth::near`]), so an interval
/// enclosure stays narrow. It depends on the rim alone. Any branch serves
/// [`torus_chart`], which reads each level against another of its loop's.
fn torus_angle<T: Decide>(sin_v: T, cos_v: T) -> T {
    geom::Azimuth::of(sin_v, cos_v).near(T::zero())
}

/// **The one home of a torus face's chart Green form.**
///
/// With the area element `r(R + r cos v) du dv`, every integral over the
/// face is `−∮ Φ du` over its boundary, `Φ` the integrand's primitive in
/// `v`, so only the rims are summed ([`torus_loop`]). No `Φ` is periodic,
/// so each loop is read on its **lift**: walked from its first rim, a meridian moves the running
/// `v` by its own signed span (`dv/dt = −orient`,
/// [`torus_meridian_orient`]), and each rim is placed on the branch of
/// its level that the running `v` reaches.
/// A wrap edge's two halves land a period apart that way, as the loop
/// walk places them.
///
/// **Each loop must close and wind the torus not at all**
/// ([`torus_chart_loop`]): then it bounds a region of the lifted chart
/// and the sums are exact. Loops that do not close, or wind as no
/// boundary does, are defects ([`closure`]); a loop that winds the torus
/// as a boundary may (a seamless band's rim) has no region under it,
/// and which way round the torus the face runs between two winding
/// loops is not a fact about either loop, so it refuses as the
/// inventory's. A ring wound the same way as its face refuses
/// (`FaceRead::RingWinding`).
///
/// Each loop's sums are formed about a point of its own, at its boundary's
/// feet, with the strip that joins them to it.
#[allow(clippy::too_many_arguments)]
fn torus_chart<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    loops: &[&[LoopEdge<T>]],
    tube: Tube,
    held: &[Point3<T>],
    band: Band,
) -> Result<TorusChart<T>, PropsError> {
    let mut total = TorusChart {
        area: T::zero(),
        length: T::zero(),
        loops: Vec::with_capacity(loops.len()),
    };
    let mut per_loop: Vec<(T, T)> = Vec::with_capacity(loops.len());
    let mut loop_pieces: Vec<Vec<TorusPiece<T>>> = Vec::with_capacity(loops.len());
    closure::require_axis_inside(minor, band)?;
    let mut chart_loops: Vec<ChartLoop<T, 2>> = Vec::with_capacity(loops.len());
    for edges in loops {
        // Every edge is certified rim or meridian first, so a face this
        // inventory has no arm for refuses as itself.
        let mut pieces: Vec<TorusPiece<T>> = Vec::with_capacity(edges.len());
        // The loop's first rim's level.
        let mut first_rim = None;
        let classified = torus_classify(center, axis.get(), major, minor, tube_arm, edges, band)?;
        for (edge, e) in classified.into_iter().zip(edges.iter()) {
            let step = match edge {
                TorusEdge::Rim(rim, circle) => {
                    let UnitLevel(sin_v, cos_v) = rim.level;
                    first_rim.get_or_insert(rim.level);
                    let sign = rim.d_u_sign.unit::<T>();
                    let step = TorusStep::Rim(TorusRim {
                        sin_v,
                        cos_v,
                        du: sign * rim.dt.get(),
                        rho: major + minor * cos_v,
                        arms: circle.arms,
                        circle: Some(circle),
                    });
                    (step, sign, axis.get())
                }
                TorusEdge::Arc(arc) => {
                    let orient = torus_meridian_orient(
                        (arc.n_c, arc.c_c),
                        center,
                        axis.get(),
                        major,
                        minor,
                        band,
                    )?;
                    let sign = orient.flip().unit::<T>()
                        * if arc.edge.forward {
                            T::one()
                        } else {
                            -T::one()
                        };
                    let step = TorusStep::Meridian {
                        dv: sign * (arc.edge.t1 - arc.edge.t0),
                        circle: Some(StoredMeridian {
                            centre: arc.c_c,
                            normal: arc.n_c.get(),
                            radius: arc.r_c,
                            middle: meridian_middle(e),
                        }),
                    };
                    (step, sign, arc.n_c.get())
                }
            };
            pieces.push(TorusPiece {
                edge: e,
                normal: step.2,
                step: step.0,
                sign: step.1,
                apex_after: None,
                apex_before: false,
            });
        }
        if let Tube::Sheet(side) = tube {
            sheet_apex_jumps(center, axis, major, minor, &mut pieces, side, band)?;
            let rims_alone = pieces.iter().all(|p| matches!(p.step, TorusStep::Rim(_)));
            if let (Some(first), true) = (first_rim, rims_alone) {
                sheet_tip_closure(
                    center,
                    axis.get(),
                    (major, minor),
                    &mut pieces,
                    first,
                    held,
                    band,
                )?;
            }
        }
        chart_loops.push(torus_chart_loop(
            center, axis, major, minor, edges, &pieces, band,
        )?);
        loop_pieces.push(pieces);
    }
    // The torus's real question, which lift a band's second rim takes,
    // is one this form does not answer: a winding loop refuses here as
    // the inventory's, once the closure decision has passed it as a
    // boundary.
    let windings = closure::closed_form_windings(&chart_loops, band)?;
    if windings.iter().any(|&k| k != [0, 0]) {
        return Err(PropsError::NotIsoRectangle {
            what: "a torus face whose loops wind the torus (a seamless band): its chart \
                   Green form folds no winding loop",
        });
    }
    let least = match tube {
        // No point of a ring is nearer its axis.
        Tube::Ring(_) => minor.min(major - minor),
        Tube::Sheet(_) => minor,
    };
    for (pieces, edges) in loop_pieces.into_iter().zip(loops) {
        let mut steps = fold_torus_pieces(pieces, minor);
        let Some(first) = steps.iter().position(|s| matches!(s, TorusStep::Rim(_))) else {
            return Err(PropsError::NotIsoRectangle {
                what: "curved face without a rim (non-sphere)",
            });
        };
        steps.rotate_left(first);
        // The lift. Each rim's level is its own branch-canonical angle
        // (`torus_angle`, read off its carrier alone) plus the whole
        // number of turns the walk reached it on.
        let mut walk: Vec<(T, TorusStep<T>)> = Vec::with_capacity(steps.len());
        let mut running = None;
        let mut length = T::zero();
        let mut least = least;
        // Where the loop may be read from: a stored rim's ends, or, on a
        // loop whose only rims are apexes, its meridians' middles.
        let mut from_rims: Vec<ReadFrom<T>> = Vec::new();
        let mut from_middles: Vec<ReadFrom<T>> = Vec::new();
        for step in &steps {
            match *step {
                TorusStep::Rim(rim) => {
                    let angle = torus_angle(rim.sin_v, rim.cos_v);
                    // The running `v` picks the branch, not the level.
                    let at = running.unwrap_or(angle);
                    let (_, v) = torus_lift_as(at, angle, minor, band)?;
                    running = Some(v);
                    if let Some(circle) = &rim.circle {
                        least = least.min(circle.radius);
                    }
                    length = length + rim.rho * rim.du.abs();
                    from_rims.extend(rim.circle.into_iter().flat_map(|circle| {
                        circle.ends.map(|p| ReadFrom {
                            p,
                            height: circle.centre,
                            radius: circle.radius,
                            level: v,
                        })
                    }));
                    walk.push((v, *step));
                }
                TorusStep::Meridian { dv, circle } => {
                    // The walk starts at a rim, so the lift has begun.
                    let at = running.unwrap_or_else(T::zero);
                    if let Some(StoredMeridian { middle: p, .. }) = circle {
                        let out = geom::Line {
                            origin: center,
                            dir: axis,
                        }
                        .offset(p);
                        from_middles.push(ReadFrom {
                            p,
                            height: p,
                            radius: out.norm(),
                            level: at + dv * T::from_f64(0.5),
                        });
                    }
                    walk.push((at, *step));
                    running = Some(at + dv);
                    length = length + minor * dv.abs();
                }
            }
        }
        // The one that comes first by its coordinates. Any reads the same
        // number, and the choice only keeps the loop's bits its own,
        // whichever edge it is stated from.
        let first = |points: Vec<ReadFrom<T>>| {
            points.into_iter().reduce(|a, b| {
                if super::first_by_coordinates(b.p, a.p) == Some(true) {
                    b
                } else {
                    a
                }
            })
        };
        let Some(from) = first(from_rims).or_else(|| first(from_middles)) else {
            return Err(PropsError::DegenerateFace);
        };
        let reach = LoopReach {
            length,
            least,
            gap: junction_path(edges),
            apex: steps
                .iter()
                .any(|step| matches!(step, TorusStep::Rim(TorusRim { circle: None, .. })))
                .then_some(minor),
        };
        let read = torus_loop(center, axis.get(), (major, minor), from, &walk, reach);
        per_loop.push((read.area, length));
        total.area = total.area + read.area;
        total.length = total.length + length;
        total.loops.push(read);
    }
    if per_loop.len() > 1 {
        // What a ring torus's face lies left of is its bit's to say. Where it
        // is the rest round its loops, its outer loop runs as its holes do.
        let face = match tube {
            Tube::Ring(sense) => sense.signed(total.area.abs()),
            Tube::Sheet(_) => total.area,
        };
        require_holes_wound_against(
            FaceRead::AreaSide,
            (face, total.length),
            &per_loop[1..],
            band,
        )?;
    }
    Ok(total)
}

/// **One loop of a torus face, read about a point of its own**
/// (`[geom-brep.face-anchored.shape]`), with its strip
/// (`[geom-brep.face-anchored.strip]`). `first` is a point `p` of the
/// loop's boundary on a parallel of its own ([`ReadFrom`]), an end of a rim
/// where the loop has one, and `walk` is the loop from a rim of its own on,
/// each rim with its lifted level and each meridian with the level it
/// starts at. Below, that parallel is the first rim.
///
/// The loop is read about the point `q` of the torus at `p`'s azimuth
/// `u_q` and the first rim's tube angle `v_q`, `ρ_q = R + r·cos v_q` off
/// the axis. A point of the torus at `(u, v)`, with `U = u − u_q` and
/// `s = v − v_q`, stands
///
/// `f = (x − q)·n = r·(1 − cos s) + ρ_q·cos v·(1 − cos U)`
///
/// off the tangent plane at `q`: a tube's term, of one sign, and a ring's,
/// of `cos v`'s, each of the size the face bends by. Neither radius levers
/// anything else. Over a region of the chart, `−∮` of the primitives in `s`
/// ([`TubeSums`]) along `du` gives the area and the curvature term, a rim
/// at `s` turning `Δu` adding `−r·one·Δu` and
/// `−r·(r·tube·Δu + ρ_q·ring·(ΔU − Δsin U))`.
///
/// **The feet and the strip.** The loop is read as a polygon of the chart,
/// each rim on the parallel of its circle's foot and each meridian on the
/// half-plane its circle's plane stands by ([`meridian_way`]), a rim turning
/// from the one meridian to the next ([`RimEnds`]); and as what joins that
/// polygon to the stored edges. An edge point `x` displaced by `d` from the
/// polygon's adds `(x − q)·(d × dx)` to the flux, whether `d` runs along the
/// torus, to the foot, or along its normal, which is the strip; only the
/// first adds to the area. To the first order in `d` both are elementary:
///
/// - **a rim**, its point `a` out from the axis and `b` along it from the
///   parallel's ([`RimFeet`]), at `ρ` with `Z` and `X` the parallel's rise
///   and reach from `q`'s: `ρ·∫(Z·a − X·b − ρ_q·(1 − cos U)·b) du`;
/// - **a meridian**, its point `w` across the half-plane and `h` off the
///   torus: `r·∫(w·f − h·ρ_q·sin U) dv`, `w` and `h` its circle's own
///   offset, lean and excess read along `(cos v, sin v)`.
///
/// So every point `q` and every cut of an edge reads one number. What is
/// left is of the second order, and [`LoopReach::missed`] bounds it.
///
/// A point of the core circle, or of the axis, has no one foot. No boundary
/// reaches the first: an edge stands within the band of a tube wider than
/// it. One reaches the second at a sheet's apex alone, where the loop runs
/// along the apex's level whichever foot is meant, a rim of no length.
///
/// What is read is differences of stored values. A rim's `s` is the angle
/// between its arm from the core circle and the first rim's, whose cross
/// product is taken over the rise and the reach between the two circles,
/// so a short face keeps its height's digits; the lifted level only names
/// the turn it is on. Its standing is the first rim's and what the two
/// circles differ by. `q − p` is `p`'s offset from the first rim and that
/// rim's standing off the torus, both error-free at `f64`
/// ([`Real::axis_foot`], [`Real::tube_stand`]).
fn torus_loop<T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    (major, minor): (T, T),
    first: ReadFrom<T>,
    walk: &[(T, TorusStep<T>)],
    reach: LoopReach<T>,
) -> TorusLoop<T> {
    let arr = |v: Vec3<T>| [v.x, v.y, v.z];
    let pt = |p: Point3<T>| [p.x, p.y, p.z];
    let (zero, k) = (T::zero(), arr(axis));
    // The first rim's arm from the core circle: out from the axis and
    // along it.
    let (x, y) = (
        first.radius - major,
        T::difference_dot(pt(first.height), pt(center), k),
    );
    let tube = (x.powi(2) + y.powi(2)).sqrt();
    let (cos_q, sin_q) = (x / tube, y / tube);
    let stand = T::tube_stand(first.radius, pt(first.height), pt(center), k, major, minor);
    let rho = first.radius - stand * cos_q;
    let foot = T::axis_foot(pt(first.p), [zero; 3], pt(center), k, first.radius);
    let [rx, ry, rz] = foot.radial;
    let from = Vec3::new(rx, ry, rz);
    let e = from / from.norm();
    let out = -foot.offset - stand * cos_q;
    let up = T::difference_dot(pt(first.height), pt(first.p), k) - stand * sin_q;

    let n = walk.len();
    let planes: Vec<Option<MeridianPlane<T>>> = walk
        .iter()
        .map(|(_, step)| match step {
            TorusStep::Meridian {
                circle: Some(circle),
                ..
            } => Some(MeridianPlane::of(center, axis, circle)),
            TorusStep::Meridian { circle: None, .. } | TorusStep::Rim(_) => None,
        })
        .collect();
    // Where on the tube each step starts, and a rim's reach and rise from
    // the first rim.
    let mut starts: Vec<(TubeSums<T>, (T, T))> = Vec::with_capacity(n);
    for (i, (level, step)) in walk.iter().enumerate() {
        let turned = *level - first.level;
        let (s, past) = match step {
            TorusStep::Rim(rim) => {
                let (cross, dot, past) = match &rim.circle {
                    Some(circle) => {
                        let reach = circle.radius - first.radius;
                        let rise = T::difference_dot(pt(circle.centre), pt(first.height), k);
                        (
                            x * rise - y * reach,
                            tube.powi(2) + (x * reach + y * rise),
                            (reach, rise),
                        )
                    }
                    None => (
                        x * rim.sin_v - y * rim.cos_v,
                        x * rim.cos_v + y * rim.sin_v,
                        (zero, zero),
                    ),
                };
                (geom::Azimuth::of(cross, dot).near(turned), past)
            }
            TorusStep::Meridian { .. } => match i.checked_sub(1).map(|i| (&walk[i].1, starts[i])) {
                // A meridian starts where the rim before it runs.
                Some((TorusStep::Rim(_), (sums, _))) => {
                    starts.push((sums, (zero, zero)));
                    continue;
                }
                _ => (turned, (zero, zero)),
            },
        };
        starts.push((TubeSums::to(s, (rho, minor), (cos_q, sin_q)), past));
    }

    let (mut area, mut bend) = (zero, zero);
    // How far each step's edge stands from the polygon, and its length.
    let mut stands: Vec<(T, T)> = walk
        .iter()
        .map(|(_, step)| match step {
            TorusStep::Rim(rim) => (zero, rim.rho * rim.du.abs()),
            TorusStep::Meridian { dv, .. } => (zero, minor * dv.abs()),
        })
        .collect();
    // A turn `du` along a parallel between two directions from the axis:
    // the polygon's part, and `ΔU − Δsin U`.
    let along = |sums: &TubeSums<T>, du: T, ways: (Vec3<T>, Vec3<T>)| {
        let versine = turn_less_sine(axis, from, ways, du);
        (
            minor * sums.one * du,
            minor * (minor * sums.tube * du + rho * sums.ring * versine),
            versine,
        )
    };
    // The loop's stored rims' turns: what an apex reached up a dropped
    // spur closes.
    let mut rims_turn = zero;
    for (i, (_, step)) in walk.iter().enumerate() {
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        let (sums, (reach, rise)) = &starts[i];
        match step {
            TorusStep::Rim(rim) => {
                let Some(circle) = &rim.circle else {
                    // Between two stored meridians its turn is theirs.
                    let du = if planes[before].is_some() {
                        rim.du
                    } else {
                        -rims_turn
                    };
                    let (one, curved, _) = along(sums, du, rim.arms);
                    (area, bend) = (area - one, bend - curved);
                    continue;
                };
                let ends = RimEnds {
                    own: circle.arms,
                    before: match &walk[before].1 {
                        TorusStep::Rim(rim) => Some(rim.arms.1),
                        TorusStep::Meridian { .. } => planes[before].as_ref().map(|m| m.way),
                    },
                    after: planes[after].as_ref().map(|m| m.way),
                };
                let du = ends.turn(axis, rim.du);
                rims_turn = rims_turn + du;
                let (one, curved, versine) = along(sums, du, ends.ways());

                let w = circle.centre - center;
                let aside = w - axis * w.dot(axis);
                let normal = pick(-circle.normal.dot(axis), circle.normal, -circle.normal);
                // What its normal leans by: read as the difference it is, so
                // that a rim's rounding is its own lean's and not a unit
                // vector's, which a short rim on a large torus levers.
                let lean = normal - axis;
                let chord = circle.arms.1 - circle.arms.0;
                // `∫p·ê du`: how far its centre's offset `p` carries it out
                // from the axis, along its own `ê`, over its turn; and
                // `∫(z − z_c) du`, how far its lean lifts it.
                let swung = axis.dot(aside.cross(chord));
                let lifted = circle.radius * chord.dot(lean.cross(axis));
                let feet = RimFeet::of(
                    axis,
                    normal,
                    (circle.radius, rim.du),
                    aside,
                    [circle.arms.0 * circle.radius, circle.arms.1 * circle.radius],
                );
                let (x1, y1) = (x + *reach, y + *rise);
                let wide = (x1.powi(2) + y1.powi(2)).sqrt();
                let (cos_v, sin_v) = (x1 / wide, y1 / wide);
                let off = stand + (*reach * (x + x1) + *rise * (y + y1)) / (wide + tube);
                let outward = swung + off * cos_v * du;
                let upward = lifted + off * sin_v * du;
                let (front, ahead) = lifted_past_cos(axis, e, lean, circle, rim.du);
                let tipped = front.select_le_zero(lifted - feet.lifted_cos(axis, e), ahead);
                let swept = tipped + off * sin_v * versine;
                let (out, rise) = (minor * sums.out, minor * sums.rise);
                let here = rho + out;
                area = area - one + here * (sin_v * swung - cos_v * lifted);
                bend = bend - curved + here * (rise * outward - out * upward - rho * swept);
                stands[i].0 = feet.stand(circle.radius) + off.abs();
            }
            TorusStep::Meridian { .. } => {
                let Some(plane) = &planes[i] else {
                    continue;
                };
                // Two meridians that meet stand on two half-planes, a turn
                // of the second order of nothing apart: a rim between them.
                if let Some(last) = &planes[before] {
                    let du = axis.cross(last.way).dot(plane.way - last.way);
                    let (one, curved, _) = along(sums, du, (last.way, plane.way));
                    (area, bend) = (area - one, bend - curved);
                }
                let (from, to) = (sums, &starts[after].0);
                let half = T::from_f64(0.5);
                let bulge = rho * (plane.way - e).norm_squared() * half;
                let sin_u = axis.cross(e).dot(plane.way);
                let (rise, out) = (to.rise - from.rise, to.out - from.out);
                let turned = to.turn - from.turn;
                let squares = (from.rise + to.rise + sin_q + sin_q) * half * rise;
                let by_one = minor * (to.less - from.less) + bulge * rise;
                let by_sine = minor * (to.swell - from.swell) + bulge * squares;
                let grown = plane.radius - minor;
                let reach = plane.out - major;
                let off = grown * turned + reach * rise - plane.up * out;
                let lean = plane.lean * minor;
                area = area + minor * (plane.aside * turned + lean * out);
                bend = bend + minor * (plane.aside * by_one - lean * by_sine - rho * sin_u * off);
                stands[i].0 =
                    plane.aside.abs() + lean.abs() + grown.abs() + reach.abs() + plane.up.abs();
            }
        }
    }
    let (area_missed, bend_missed) = reach.missed(&stands);
    TorusLoop {
        from: first.p,
        to_foot: e * out + axis * up,
        area: area + area_missed.left_out(),
        bend: bend + bend_missed.left_out(),
    }
}

/// **`∫(z − z_c)·(1 − cos U) du` of a torus rim that turns short of a half
/// before the unit `e`**, `z − z_c` what its tip lifts it by and `U` its
/// azimuth from `e` across `axis`, after what is positive where it does: both
/// its ends stand on `e`'s side and it turns under a half. With `lean` its
/// unit normal less the axis,
/// `z − z_c = −ρ·(lean·e·cos U + lean·(k × e)·sin U)`, whose primitives both
/// vanish to the third order in `U`. So a short rim's tip is weighed by how
/// little the rim sweeps. Elsewhere nothing cancels between the two integrals
/// that it is the difference of ([`RimFeet::lifted_cos`]).
fn lifted_past_cos<T: Decide>(
    axis: Vec3<T>,
    e: Vec3<T>,
    lean: Vec3<T>,
    circle: &StoredRim<T>,
    du: T,
) -> (T, T) {
    let (half, quarter) = (T::from_f64(0.5), T::from_f64(0.25));
    let (c0, s0) = turn_arms(axis, e, circle.arms.0);
    let (c1, s1) = turn_arms(axis, e, circle.arms.1);
    let front = c0.min(c1).min(T::pi() - du.abs());
    let (along, across) = (lean.dot(e), lean.dot(axis.cross(e)));
    let swept = |c: T, s: T| {
        // atan2: turn — an end arm's angle from `e`, atan2(cross, dot)
        let u = s.atan2(c);
        let vers = (u * half).sin_cos().0.powi(2) * T::from_f64(2.0);
        let squares = (u + u).less_sin() * quarter - u.less_sin();
        along * squares + across * vers.powi(2) * half
    };
    (front, circle.radius * (swept(c0, s0) - swept(c1, s1)))
}

/// **The corners a torus rim turns between** ([`torus_loop`]): the
/// directions out from the axis that the steps beside it stand by, each
/// `None` where that step reads the rim's own end.
struct RimEnds<T: Real> {
    /// The directions of the rim's own ends from its centre.
    own: (Vec3<T>, Vec3<T>),
    before: Option<Vec3<T>>,
    after: Option<Vec3<T>>,
}

impl<T: Real> RimEnds<T> {
    fn ways(&self) -> (Vec3<T>, Vec3<T>) {
        (
            self.before.unwrap_or(self.own.0),
            self.after.unwrap_or(self.own.1),
        )
    }

    /// The turn about `axis` between the corners, of a rim whose own is
    /// `own`. Its circle's offset from the axis is no part of it to the
    /// first order: a point of the circle stands from the parallel's in its
    /// own direction by what [`RimFeet`] reads.
    fn turn(&self, axis: Vec3<T>, own: T) -> T {
        let on = |from: Vec3<T>, to: Option<Vec3<T>>| {
            to.map_or_else(T::zero, |to| axis.cross(from).dot(to - from))
        };
        own + on(self.own.1, self.after) - on(self.own.0, self.before)
    }
}

/// **The half-plane from the axis that a torus meridian stands by**, and
/// how its circle stands from that half-plane's meridian.
struct MeridianPlane<T: Real> {
    /// The way out from the axis along it ([`meridian_way`]).
    way: Vec3<T>,
    /// The circle's centre from the torus's: out along `way`, along the
    /// axis, and across the half-plane.
    out: T,
    up: T,
    aside: T,
    /// How far its plane leans across the axis: the cosine between its
    /// normal and the axis. A point at the tube angle `v` stands
    /// `aside − lean·r·sin v` across the half-plane.
    lean: T,
    radius: T,
}

impl<T: Real> MeridianPlane<T> {
    fn of(center: Point3<T>, axis: Vec3<T>, circle: &StoredMeridian<T>) -> Self {
        let arr = |v: Vec3<T>| [v.x, v.y, v.z];
        let pt = |p: Point3<T>| [p.x, p.y, p.z];
        let w = circle.middle - center;
        let way = meridian_way(axis, circle.normal, w - axis * w.dot(axis));
        // The normal whose way out this is.
        let across = axis.cross(way);
        let side = across
            .dot(circle.normal)
            .select_le_zero(-T::one(), T::one());
        let normal = circle.normal * side;
        let along = |n: Vec3<T>| T::difference_dot(pt(circle.centre), pt(center), arr(n));
        Self {
            way,
            out: along(way),
            up: along(axis),
            aside: along(normal),
            lean: normal.dot(axis),
            radius: circle.radius,
        }
    }
}

/// **How far a torus loop reaches**: what bounds the second order that
/// [`torus_loop`] leaves out.
#[derive(Clone, Copy)]
struct LoopReach<T: Real> {
    /// The loop's length.
    length: T,
    /// The least radius it bends by: the tube's, and the distance from the
    /// axis of its parallels.
    least: T,
    /// The longest path that joins two of its edges at their vertex.
    gap: T,
    /// The tube's radius where the loop passes a sheet's apex.
    apex: Option<T>,
}

impl<T: Real> LoopReach<T> {
    /// **Bounds on what the first order leaves out of a loop's area and of
    /// its curvature term**, `steps` how far each edge stands from the
    /// polygon the loop is read by and how long it is.
    ///
    /// Both are sums over the edges, and each edge's displacement is read
    /// beside its own neighbours' alone. With `d` an edge's displacement at
    /// its longest, `l` its length and `b` the least radius, the area leaves
    /// out of the edge at most `7/2·d²·l/b`: a half for how the torus widens
    /// over the displacement, one for the displacement's own rate along the
    /// edge, and two for its being read at the circle's own angles. At the
    /// corner that it ends at it leaves out the region between the polygon's
    /// and the stored path, `4·d²` at most, `d` what the two edges and the
    /// path that joins them stand by together. So an edge leaves out at most
    /// `4·d²·(l/b + 1)` with that `d`, read with [`second_order`]'s divisor.
    /// The flux weighs each part by its distance from `q`, at most the loop's
    /// length, and adds three times the volume between the strip and the
    /// displacement's ruled surface, under `d²·l`: the area's bound times
    /// `L + b` holds both.
    ///
    /// **At an apex** the distance from the axis falls to nothing, and the
    /// feet of a meridian `d` aside go round it: what the polygon then
    /// misreads is the sheet within `d` of the axis. Its area is the most on a
    /// horn, whose cusp is `√(2·d·r)` long there, under `4·d·√(d·r)`.
    fn missed(&self, steps: &[(T, T)]) -> (T, T) {
        let (b, four) = (self.least, T::from_f64(4.0));
        let next = steps.iter().cycle().skip(1);
        let corners =
            steps
                .iter()
                .zip(next)
                .fold(T::zero(), |sum, (&(stand, length), &(beside, _))| {
                    sum + second_order(stand + beside + self.gap, b) * (length + b)
                });
        let corners = four * b * corners;
        let area = self.apex.map_or(corners, |minor| {
            let stands = steps.iter().fold(self.gap, |sum, &(stand, _)| sum + stand);
            corners + four * stands * (stands * minor).sqrt()
        });
        (area, area * (self.length + b))
    }
}

/// The longest path that joins two of a loop's edges at their vertex:
/// through the vertex's stored point where the loop states one
/// ([`LoopEdge::closure_path`]), and from an edge's end to the next one's
/// start where it does not.
fn junction_path<T: Decide>(edges: &[LoopEdge<T>]) -> T {
    let next = edges.iter().cycle().skip(1);
    edges
        .iter()
        .zip(next)
        .fold(T::zero(), |longest, (e, next)| {
            longest.max(match e.closure_path() {
                Some([from, start, end, to]) => (start - from).norm() + (to - end).norm(),
                None => (next.traversal_ends().0 - e.traversal_ends().1).norm(),
            })
        })
}

/// The primitives a torus loop is summed by ([`torus_loop`]):
/// integrals over the tube angle from `v_q` to `v_q + s` of the distance
/// from the axis, `R + r·cos v = ρ_q − r·(cos v_q − cos v)`, times each
/// integrand. Each is written in `ρ_q` and `r` over functions that vanish
/// as their integral does, so a short one keeps its digits however large
/// either radius is. One exception: `∫ (1 − cos)²`, of order `s⁵`, is
/// summed from terms of order `s³`, so `tube` loses digits where `ρ_q` is
/// far under `r` and that term is what is left (about three on a throat of
/// a 1 mm hole). Beside them, what a meridian's offsets are read by.
#[derive(Clone, Copy)]
struct TubeSums<T> {
    /// Of `1`: the area's.
    one: T,
    /// Of `1 − cos(v − v_q)`: the tube's curvature term.
    tube: T,
    /// Of `cos v`: the ring's.
    ring: T,
    /// `s` itself.
    turn: T,
    /// `sin v − sin v_q`.
    rise: T,
    /// `cos v − cos v_q`.
    out: T,
    /// `s − sin s`, `∫ (1 − cos(v − v_q)) dv`.
    less: T,
    /// `∫ sin v·(1 − cos(v − v_q)) dv`.
    swell: T,
}

impl<T: Real> TubeSums<T> {
    fn to(s: T, (rho, minor): (T, T), (cos_q, sin_q): (T, T)) -> Self {
        let half = T::from_f64(0.5);
        let sin_s = s.sin_cos().0;
        // `1 − cos s`, `s − sin s`, and `(2s − sin 2s)/4 = ∫ sin²`.
        let vers = (s * half).sin_cos().0.powi(2) * T::from_f64(2.0);
        let less = s.less_sin();
        let sines = (s + s).less_sin() * T::from_f64(0.25);
        // `∫ (1 − cos)·sin` and `∫ sin·cos`.
        let vers_sin = vers.powi(2) * half;
        let sin_cos = sin_s.powi(2) * half;
        let rise = cos_q * sin_s - sin_q * vers;
        Self {
            one: rho * s - minor * (cos_q * less + sin_q * vers),
            tube: rho * less - minor * (cos_q * (less + less - sines) + sin_q * vers_sin),
            ring: rho * rise
                - minor
                    * (cos_q.powi(2) * (sines - less) + cos_q * sin_q * (sin_cos - vers_sin)
                        - sin_q.powi(2) * sines),
            turn: s,
            rise,
            out: -(sin_q * sin_s + cos_q * vers),
            less,
            swell: sin_q * (sines - less) + cos_q * vers_sin,
        }
    }
}

/// **A rim's tube angle lifted onto a torus loop's running one**: the
/// whole turns `k` the running angle `at` is from the rim's own `angle`
/// (`TorusFaceRead::LiftTurns`), decided as structure — the branch of
/// `at − angle` through the half-turn marks, metered at the minor
/// radius ([`Period::decide`]), an integer and never a value's floor —
/// and the lifted level `angle + k·τ`, its shift a literal at every
/// scalar. Every junction of the loop is decided closed and every
/// edge's turn whole within its slack ([`closure::closed_form_windings`])
/// before the lift is read, so `at − angle` is a whole number of turns
/// to within `≈ Kε/minor`, half a turn clear of either mark, and the
/// marks decide; a gap on a mark is no rim's.
fn torus_lift_as<T: Decide>(at: T, angle: T, minor: T, band: Band) -> Result<(i32, T), PropsError> {
    let name = TorusFaceRead::LiftTurns;
    let period = Period::angle();
    period
        .decide(
            name,
            at - angle,
            |g| Margin::metered(g, InfSpeed::new(minor)),
            band,
        )
        .map(|k| (k, angle + period.times(k)))
        .map_err(|stop| match stop.miss {
            BranchMiss::Undecided(cause) => PropsError::Escalated {
                cause,
                check: PropsCheck::Inventory,
            },
            BranchMiss::OnMark(_) => PropsError::NotIsoRectangle { what: name.key() },
        })
}

/// **A sheet loop whose chart image dropped a wrap tip** (DESIGN
/// `[topology]`, tiers 2 and 3): a loop of rims alone, the meridian that
/// reached an apex out and back gone with its tip. Its region is the cap
/// between its rims and the apex the face reaches: the copy the stored
/// lift names at the dropped spur's tip ([`lifted_copy`]), which on a
/// horn is the only reading of which side of the rim the cap is. The
/// loop closes there along the apex's level, against the rims' whole
/// turn, climbing to it and back by the tube turn between the rims'
/// level and the apex's. That apex must be a tip the image dropped
/// (`held`): a reading whose apex holds none winds the chart as no
/// boundary does. The climb starts from the loop's first rim's level.
fn sheet_tip_closure<T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    (major, minor): (T, T),
    pieces: &mut [TorusPiece<'_, T>],
    UnitLevel(sin_v, cos_v): UnitLevel<T>,
    held: &[Point3<T>],
    band: Band,
) -> Result<(), PropsError> {
    let Some(last) = pieces.len().checked_sub(1) else {
        return Ok(());
    };
    if held.is_empty() {
        return Err(PropsError::LoopsWindChart);
    }
    if pieces.iter().any(|p| p.edge.lifted.is_none()) {
        return Err(UNREAD_LIFT);
    }
    let mut copies = pieces
        .iter()
        .filter_map(|p| p.edge.lifted.and_then(|lifted| lifted.tip));
    let Some(tip_v) = copies.next() else {
        return Err(PropsError::LoopsWindChart);
    };
    let up = lifted_copy(tip_v, minor, band)?;
    for other in copies {
        if lifted_copy(other, minor, band)? != up {
            return Err(PropsError::LoopsWindChart);
        }
    }
    let apex = geom::sheet_apex(major, minor);
    let tip = if up {
        center + axis * apex.height
    } else {
        center - axis * apex.height
    };
    let mut own = false;
    for &h in held {
        own |=
            crate::chart_singularity::vertex_at_singular_point(h, tip, band).map_err(|cause| {
                PropsError::Escalated {
                    cause,
                    check: PropsCheck::Inventory,
                }
            })?;
    }
    if !own {
        return Err(PropsError::LoopsWindChart);
    }
    let mut turn = T::zero();
    // From the last rim's end to the first's start.
    let mut arms = None;
    for p in pieces.iter() {
        if let TorusStep::Rim(rim) = p.step {
            turn = turn + rim.du;
            let (start, end) = rim.arms;
            arms = Some((end, arms.map_or(start, |(_, first)| first)));
        }
    }
    let Some(arms) = arms else {
        return Err(PropsError::LoopsWindChart);
    };
    let level = if up { apex.v } else { -apex.v };
    let (sin_apex, cos_apex) = apex_tube_angle(major, minor, up);
    pieces[last].apex_after = Some(ApexJump {
        du: -turn,
        sin_v: sin_apex,
        cos_v: cos_apex,
        lever: minor,
        arms,
        climb: Some(level - torus_angle(sin_v, cos_v)),
    });
    Ok(())
}

/// One torus loop for the closure decision ([`closure::closed_form_windings`]):
/// the azimuth and the tube angle each piece turns between its ends,
/// and at each junction the turn about the axis from the edge before's
/// end to the edge after's start, metered at the after's distance from
/// the axis, beside the turn about the tube, metered at the minor
/// radius.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn torus_chart_loop<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    edges: &[LoopEdge<T>],
    pieces: &[TorusPiece<T>],
    band: Band,
) -> Result<ChartLoop<T, 2>, PropsError> {
    // A point's place on the tube: its distance out from the core
    // circle and its height, the tube angle's cosine and sine arms.
    let core_axis = geom::Line {
        origin: Point3::origin(),
        dir: axis,
    };
    let tube = |w: Vec3<T>| {
        let (h, rho) = core_axis.height_and_distance(Point3::origin() + w);
        (rho - major, h)
    };
    // The tube angle's arms from `a` to `b`: their dot and cross.
    let tube_arms = |a: Vec3<T>, b: Vec3<T>| {
        let ((xa, ya), (xb, yb)) = (tube(a), tube(b));
        (xa * xb + ya * yb, xa * yb - ya * xb)
    };
    // The principal angle on a pair of arms.
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    let principal = |(dot, cross): (T, T)| cross.atan2(dot);
    // How much farther round the tube a point sits about the core circle
    // than about a meridian's own centre: the turn, in the meridian's
    // plane, from `d` (the point less the meridian's centre) to `w` (the
    // point less the torus's centre), read on the tube's arms. The plane
    // is the meridian's own, out from the axis toward its centre `m`,
    // not the point's: a point near the axis reads its own out-direction
    // to `u·|w|/ρ`, which the core circle would carry `major` times over.
    let about_core = |m: Vec3<T>, d: Vec3<T>, w: Vec3<T>| {
        let radial = m - axis.get() * m.dot(axis.get());
        // Toward the meridian's half-plane: across the axis from its
        // centre on a lemon (`geom::meridian_side`, decided at rest).
        let out = radial * (geom::meridian_side(major) / radial.norm());
        let (xd, yd) = (d.dot(out), d.dot(axis.get()));
        let (xw, yw) = tube(w);
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        (xd * yw - yd * xw).atan2(xd * xw + yd * yw)
    };
    // Each piece's turn between its own ends: a parallel's stored azimuth
    // turn carried to the axis ([`EdgeTurn::carried`], `du` this piece's
    // own span) and its short tube turn; a meridian's short azimuth turn
    // and its stored tube turn carried to the core circle. A meridian's
    // tube miss is read back about the core circle against its ends, so
    // it is charged their enclosures' width: about 1e-12 m a meridian on
    // a torus 990 m out at the interval scalar, whatever the minor radius.
    let turns = pieces.iter().map(|p| {
        let (a, b) = p.edge.traversal_ends();
        let Curve3::Circle(conic_k) = p.edge.carrier else {
            unreachable!(
                "every torus piece's edge passed `torus_classify`, which reads circles only"
            )
        };
        let frame = conic_k.frame();
        let centre = frame.origin();
        let r_c = conic_k.radius();
        let (wa, wb) = (a - center, b - center);
        let tube = tube_arms(wa, wb);
        Ok(match p.step {
            TorusStep::Rim(TorusRim { du, .. }) => {
                closure::require_axis_inside(r_c, band)?;
                [
                    EdgeTurn::carried(axis.get(), center, centre, du, (a, b), r_c),
                    EdgeTurn::exact(principal(tube), minor),
                ]
            }
            TorusStep::Meridian { dv, .. } => {
                let near = |w: Vec3<T>| (w - axis.get() * w.dot(axis.get())).norm();
                // An end at a sheet's apex has no azimuth: the turn is
                // read to the meridian's middle instead, the point the
                // apex's jump reads its half-plane at.
                let (ua, ub) = (
                    if p.apex_before {
                        meridian_middle(p.edge) - center
                    } else {
                        wa
                    },
                    if p.apex_after.is_some() {
                        meridian_middle(p.edge) - center
                    } else {
                        wb
                    },
                );
                [
                    EdgeTurn::short(axis.get(), ua, ub, near(ua).min(near(ub))),
                    EdgeTurn::new(
                        dv + about_core(centre - center, b - centre, wb)
                            - about_core(centre - center, a - centre, wa),
                        tube,
                        r_c,
                    ),
                ]
            }
        })
    });
    let mut edges_turns = turns.collect::<Result<Vec<_>, PropsError>>()?;
    // A pass through a sheet's apex turns the loop's azimuth by its jump
    // between the two meridians. The jump is exact, so it misses nothing
    // and no lever weighs a miss.
    edges_turns.extend(pieces.iter().filter_map(|p| p.apex_after).map(|j| {
        [
            EdgeTurn::exact(j.du, T::zero()),
            EdgeTurn::exact(T::zero(), T::zero()),
        ]
    }));
    let joints = edges
        .iter()
        .zip(edges.iter().cycle().skip(1))
        .zip(pieces)
        .map(|((e, next), piece)| {
            let (pa, pb) = (e.traversal_ends().1, next.traversal_ends().0);
            let (a, b) = (pa - center, pb - center);
            let tube = (principal(tube_arms(a, b)), minor);
            match piece.apex_after {
                // The apex junction has no azimuth gap to read. The loop's
                // turns about the axis need a positive meter there (one at
                // zero reads every football's loop open); any positive
                // one decides their whole number, and this is the radius
                // the jump's turn was read at. Its gap in space is the
                // tube turn's: a point on the sheet at the apex's tube
                // angle is the apex.
                Some(jump) => Joint {
                    turn: [(T::zero(), jump.lever), tube],
                    flat: T::zero(),
                },
                None => Joint {
                    turn: [
                        (
                            turn_about(axis.get(), a, b),
                            (b - axis.get() * b.dot(axis.get())).norm(),
                        ),
                        tube,
                    ],
                    flat: T::zero(),
                },
            }
        })
        .collect();
    Ok(ChartLoop {
        edges: edges_turns,
        joints,
    })
}

/// **A torus face's flux about `about` and its area, over all its
/// loops**, read at the face (`[geom-brep.face-anchored.shape]`). Each
/// loop bounds a region of its own on the chart ([`torus_chart`]), and
/// about the point `q` of the torus it is read from ([`torus_loop`]) that
/// region's flux is `(q − about)·A⃗ + ∬ (x − q)·n dA`. With `l` the face's
/// lever ([`super::FaceAnchor`]), about which every loop's vector area is
/// summed, and `p` the loop's stored point beside `q`:
///
/// `(l − about)·A⃗ + Σ_loops [(p − l)·A⃗ + (q − p)·A⃗ + bend]`.
///
/// So the face's shape term about its anchor is its offset from the
/// surface against the projected area, read as a difference of stored
/// points and the error-free `q − p`, and the curvature term at `q`. `q`
/// is a loop's own point and not the anchor's foot, because a torus face's
/// vertices often have their mean on the axis or on the core circle, where
/// it has no foot. Every such `q` reads the same number: a face whose loops
/// stand off the torus within the band is the torus inside their feet and
/// the strip that joins the two (`[geom-brep.face-anchored.strip]`), whose
/// boundary is the stored loops, so its vector area is theirs, and `bend`
/// is that face's. Its area is the torus's inside the feet.
///
/// **A ring torus's loops encode no side**, so the bit says which it is: a
/// face whose loops run against it is the rest of the torus round them, and
/// the whole torus is added to what they bound ([`whole_surface`]), under
/// the face's sense. The sign is read as the mean width `2·A/P`, and a face
/// or a rest too thin to have one refuses, since its area is nothing or the
/// whole torus. On a sheet the traversal carries the side.
#[allow(clippy::too_many_arguments)]
fn torus_face<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    loops: &[&[LoopEdge<T>]],
    tube: Tube,
    held: &[Point3<T>],
    band: Band,
    about: Point3<T>,
) -> Result<FaceContribution<T>, PropsError> {
    let chart = torus_chart(
        center, axis, major, minor, tube_arm, loops, tube, held, band,
    )?;
    let rest = match tube {
        Tube::Ring(sense) if chart.is_the_rest(sense, band)? => {
            let whole = whole_torus(major, minor, sense);
            chart.require_a_rest(whole.area, band)?;
            Some(whole)
        }
        Tube::Ring(_) | Tube::Sheet(_) => None,
    };
    let lever = super::loops_anchor(loops)
        .ok_or(PropsError::DegenerateFace)?
        .lever;
    let mut va = Vec3::zero();
    let mut shape = T::zero();
    for (edges, read) in loops.iter().zip(&chart.loops) {
        let own = loop_vector_area(edges, lever)?;
        va = va + own;
        shape = shape + ((read.from - lever).dot(own) + read.to_foot.dot(own) + read.bend);
    }
    let bounded = FaceContribution {
        flux: (lever - about).dot(va) + shape,
        area: chart.area.abs(),
    };
    Ok(match rest {
        None => bounded,
        Some(whole) => FaceContribution {
            flux: whole.flux + bounded.flux,
            area: whole.area - bounded.area,
        },
    })
}

/// The material side a spindle sheet face's loops encode. Off its
/// apexes both readings below are the chart area's own sign
/// and agree, and so do they at a dropped wrap tip, whose apex the
/// stored lift names on either side ([`sheet_tip_closure`]): a needle's
/// cap encodes its side. Where a loop passes an apex between two
/// meridians, the chart image's run along the apex's level is either
/// way round the axis between them, so the loops are read with the face
/// on each side ([`ApexSide`]), and the region is the reading that
/// closes as a boundary:
/// - one reading closes and the other's loops wind the chart as no
///   boundary does ([`PropsError::LoopsWindChart`]): that reading's
///   side;
/// - both close on opposite sides (a face between two meridians from
///   apex to apex, which parts the closed sheet in two, as a lune parts
///   a sphere): no side;
/// - any other refusal of either reading, an escalation in the band
///   among them, is the face's: what the other reading says is no
///   answer while this one is unread. No row reaches it: it needs a
///   face whose two readings both close and one of whose regions is in
///   the band of nothing (a lune between two meridians a hair apart),
///   and no door builds a lune of a sheet yet (the part-way revolve
///   refuses, `work/spiricarm/a-football-revolved-part-way-refuses-at-its-cap-meridians-certificate.md`).
fn sheet_material_sign<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    (major, minor): (T, T),
    tube_arm: Lever<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    band: Band,
) -> Result<MaterialSign, PropsError> {
    let read = |side| {
        torus_chart(
            center,
            axis,
            major,
            minor,
            tube_arm,
            loops,
            Tube::Sheet(side),
            held,
            band,
        )
        .and_then(|chart| chart_area_side(chart.area, chart.length, band))
    };
    let winds = |e: &PropsError| matches!(e, PropsError::LoopsWindChart);
    match (read(ApexSide::Left), read(ApexSide::Right)) {
        (Ok(left), Ok(right)) => Ok(if left == right {
            left
        } else {
            MaterialSign::Unencoded
        }),
        (Ok(side), Err(e)) | (Err(e), Ok(side)) if winds(&e) => Ok(side),
        (Err(e), Err(other)) if winds(&e) => Err(other),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}

/// A meridian's middle point, where its half-plane is read beside an
/// apex: off the axis, as its ends at an apex are not.
fn meridian_middle<T: Decide>(e: &LoopEdge<T>) -> Point3<T> {
    e.carrier.eval(geom::mid_param(e.t0, e.t1))
}

/// Which revolved circle a face's chart Green form reads
/// ([`torus_chart`]): the ring torus, whose loops pass no apex, or a
/// spindle sheet, whose passes through an apex are read with the face
/// on the side given. A ring torus's loops encode no side, so it carries the
/// face's bit, which says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tube {
    Ring(crate::FaceSense),
    Sheet(ApexSide),
}

/// Which side of its loops a spindle sheet face lies on in its chart,
/// the side its passes through an apex are read with
/// ([`sheet_apex_jumps`]): left of them under the chart normal (the
/// sense bit set), or right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ApexSide {
    Left,
    Right,
}

/// **A spindle sheet's apex in its tube angle `v`, its one home**: the
/// upper apex (`up`) at `sin v = h/r`, the lower at `−h/r`, both at
/// `cos v = −R/r`, with `h` the apex height ([`geom::sheet_apex`]). The
/// tip closure ([`sheet_tip_closure`]) and the apex jumps between two
/// meridians ([`sheet_apex_jumps`]) both land their piece there.
fn apex_tube_angle<T: Real>(major: T, minor: T, up: bool) -> (T, T) {
    let sin_v = geom::sheet_apex(major, minor).height / minor;
    (if up { sin_v } else { -sin_v }, -major / minor)
}

/// **Which apex of a sheet of minor radius `minor` a loop reaches**,
/// read off the stored lift's `v` there
/// ([`crate::chart_singularity::sheet_apex_copy`], the reading the joint
/// was decided by): `true` for the upper. A `v` that decides zero is no
/// apex's, against a junction or a tip decided at one: the stored data
/// contradicts itself.
fn lifted_copy<T: Decide>(v: T, minor: T, band: Band) -> Result<bool, PropsError> {
    match crate::chart_singularity::sheet_apex_copy(v, geom_core::SupSpeed::new(minor), band) {
        Ok(Some(copy)) => Ok(copy == NonzeroSign::Positive),
        Ok(None) => Err(PropsError::Defect {
            what: "ChartSingularityRead::SheetApexCopy: a stored lift's end at a sheet's apex reads `v = 0`",
        }),
        Err(cause) => Err(PropsError::Escalated {
            cause,
            check: PropsCheck::Inventory,
        }),
    }
}

/// The refusal of a sheet loop that passes an apex and whose edges do
/// not carry the stored lift there ([`super::LiftedEnd`]): a loop stated
/// without a body that did not state it. The copy is the lift's, and
/// read nowhere else.
const UNREAD_LIFT: PropsError = PropsError::Defect {
    what: "a spindle sheet loop passes an apex, and its edge there carries no stored lift \
           (`LoopEdge::lifted`)",
};

/// **A loop's passes through a sheet's apexes** ([`ApexJump`]). A
/// junction between two meridians at a point decided on the axis
/// (`TorusFaceRead::SheetApexJunction`) is an apex: there the chart image
/// leaves the arriving meridian's azimuth for the departing one's along
/// the apex's level, `v = ±v*`, which a rim of no length stands for.
/// Which apex is the copy the stored lift names at the arriving
/// meridian's end ([`lifted_copy`]): on a horn the two are one cusp, and
/// the copy the face reaches is the lift's, decided once where the joint
/// was. Which way round is the face's side: with the face left of the
/// loop, the image runs against `u` at the upper apex and with it at the
/// lower, and the other way with the face right of it. Its size is the
/// turn between the two meridians' half-planes, each read across its
/// circle's normal and on the side of the axis its middle point is, taken
/// the way the side says
/// and so in `(0, 2π)`, on the branch whose cut is the zero turn. The
/// unsigned turn, in `[0, π]` with no cut, decides that zero: a turn in
/// its band, two meridians on one half-plane, refuses
/// (`TorusFaceRead::SheetApexTurn`), the face pinched to nothing there. Half a
/// turn reads clear of both cuts, however its sine's sign rounds.
fn sheet_apex_jumps<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
    pieces: &mut [TorusPiece<'_, T>],
    side: ApexSide,
    band: Band,
) -> Result<(), PropsError> {
    let radial = |p: Point3<T>| {
        geom::Line {
            origin: center,
            dir: axis,
        }
        .offset(p)
    };
    let half_plane = |p: &TorusPiece<'_, T>, at: Vec3<T>| meridian_way(axis.get(), p.normal, at);
    let n = pieces.len();
    for j in 0..n {
        let next = (j + 1) % n;
        let meridian = |p: &TorusPiece<'_, T>| matches!(p.step, TorusStep::Meridian { .. });
        if !(meridian(&pieces[j]) && meridian(&pieces[next])) {
            continue;
        }
        let (into, out) = (pieces[j].edge, pieces[next].edge);
        let at = radial(into.traversal_ends().1).norm();
        if classify_as(
            TorusFaceRead::SheetApexJunction,
            Margin::of(at),
            band,
            PropsCheck::Inventory,
        )? != Sign::Zero
        {
            continue;
        }
        let (at_in, at_out) = (radial(meridian_middle(into)), radial(meridian_middle(out)));
        let lever = at_in.norm().min(at_out.norm());
        let (d_in, d_out) = (
            half_plane(&pieces[j], at_in),
            half_plane(&pieces[next], at_out),
        );
        let (dot, cross) = turn_arms(axis.get(), d_in, d_out);
        let apart = geom::Azimuth::of(cross.abs(), dot).about(geom::Quarter(1));
        if classify_as(
            TorusFaceRead::SheetApexTurn,
            Margin::metered(apart, InfSpeed::new(lever)),
            band,
            PropsCheck::Inventory,
        )? == Sign::Zero
        {
            return Err(PropsError::DegenerateFace);
        }
        let Some(lifted) = into.lifted else {
            return Err(UNREAD_LIFT);
        };
        let up = lifted_copy(lifted.exit, minor, band)?;
        // With `u` at the upper apex, against it at the lower; the
        // other way for a face on the right.
        let with_u = up != (side == ApexSide::Left);
        let du = geom::Azimuth::of(cross, dot).about(geom::Quarter(if with_u { 2 } else { -2 }));
        let (sin_v, cos_v) = apex_tube_angle(major, minor, up);
        pieces[next].apex_before = true;
        pieces[j].apex_after = Some(ApexJump {
            du,
            sin_v,
            cos_v,
            lever,
            arms: (d_in, d_out),
            climb: None,
        });
    }
    Ok(())
}

/// A torus minor-circle boundary meridian (iso-`u`) as the parse
/// consumes it: its carrier frame, the parameter span the meridian
/// covers on that carrier, and the anchor at the interval's `t0` end.
/// One meridian is carried by one edge, or by the pieces of one split
/// edge folded back into it ([`fold_torus_meridians`]).
struct TorusMeridian<T: Real> {
    n_c: UnitVec3<T>,
    c_c: Point3<T>,
    dt: T,
    anchor: Point3<T>,
}

/// One meridian ARC as one boundary edge carries it — the fold's
/// input: the edge itself, plus the facts about its carrier the
/// classification certified (the minor circle's axis, centre and radius).
struct TorusArc<'a, T: Real> {
    edge: &'a LoopEdge<T>,
    n_c: UnitVec3<T>,
    c_c: Point3<T>,
    r_c: T,
}

/// A torus boundary edge classified, in loop order, before the fold.
enum TorusEdge<'a, T: Real> {
    /// A rim, beside its circle as stored.
    Rim(Rim<T, UnitLevel<T>>, StoredRim<T>),
    Arc(TorusArc<'a, T>),
}

/// A torus face's boundary as the consumers read it: its rims, and
/// its meridians after the fold.
type TorusParts<T> = (Vec<Rim<T, UnitLevel<T>>>, Vec<TorusMeridian<T>>);

/// Classify a torus face's boundary into (rims, meridians) — the shape
/// door's parse, read by [`torus_parse`] (the flux and side readers
/// take the Green form instead, [`torus_chart`]) — beside each edge's
/// iso family in loop order. Every edge is certified rim-or-meridian in
/// loop order first; the arcs that carry one meridian are then folded
/// into it.
fn torus_boundary<T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    edges: &[LoopEdge<T>],
    band: Band,
) -> Result<(TorusParts<T>, Vec<IsoFamily>), PropsError> {
    let classified = torus_classify(center, axis, major, minor, tube_arm, edges, band)?;
    let sides = classified
        .iter()
        .map(|c| match c {
            TorusEdge::Rim(..) => IsoFamily::V,
            TorusEdge::Arc(_) => IsoFamily::U,
        })
        .collect();
    Ok((fold_torus_meridians(classified, minor, band)?, sides))
}

/// Certify every edge of a torus face's boundary as a rim or a meridian
/// arc, in loop order.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn torus_classify<'a, T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    major: T,
    minor: T,
    tube_arm: Lever<T>,
    edges: &'a [LoopEdge<T>],
    band: Band,
) -> Result<Vec<TorusEdge<'a, T>>, PropsError> {
    let mut classified: Vec<TorusEdge<T>> = Vec::with_capacity(edges.len());
    for e in edges {
        let conic_k = RoundChart::Torus {
            center,
            axis,
            major,
            minor,
        }
        .read(e, band)?;
        let frame = conic_k.frame();
        let (c_c, n_c) = (frame.origin(), frame.axis_unit());
        let r_c = conic_k.radius();
        let rim = carrier_lever(e);
        let s = classify_as(
            FaceRead::CircleAxisClass,
            Margin::levered(n_c.get().dot(axis), rim),
            band,
            PropsCheck::Inventory,
        )?;
        match s.nonzero() {
            Some(s) => {
                let h = (c_c - center).dot(axis);
                let sin_v = h / minor;
                let cos_v = (r_c - major) / minor;
                // A fit missed reads the circle as coaxial: decided coaxial,
                // it is off the torus; decided not (a Villarceau circle), on
                // it and no rim; undecided, the escalation is the answer.
                // reader_door: refusal — any miss ends in a refusal; a decided one is read on only to name the better one
                if let Err(miss) = require_zero(
                    RimRead::Fit,
                    Margin::levered((sin_v.powi(2) + cos_v.powi(2)).sqrt() - T::one(), tube_arm),
                    band,
                    Premise::Inventory,
                ) {
                    if matches!(miss, PropsError::NotIsoRectangle { .. }) {
                        match require_rim_incidence(c_c - center, n_c.get(), rim, axis, band) {
                            Ok(()) => {
                                return Err(PropsError::OffSurface {
                                    what: RimRead::Fit.key(),
                                });
                            }
                            Err(PropsError::NotIsoRectangle { .. }) => {}
                            Err(undecided) => return Err(undecided),
                        }
                    }
                    return Err(miss);
                }
                require_rim_incidence(c_c - center, n_c.get(), rim, axis, band)?;
                // Dimensionless minor-angle direction pair.
                let level = UnitLevel(sin_v, cos_v);
                // question-mark: not-a-search — torus_classify decides every edge's rim.
                let rim = Rim::decided(e, rim_dir(s, e.forward), level, r_c, band)?;
                classified.push(TorusEdge::Rim(rim, StoredRim::of(e, &conic_k, c_c)));
            }
            None => {
                // The axis is not yet decided nonzero here (the orient
                // that follows the classification decides it), so it is
                // read unit by convention, not through `geom::Line`,
                // whose readings divide by its length.
                let w = c_c - center;
                let h = w.dot(axis);
                let off = w - axis * h;
                let rho = off.norm();
                require_zero(
                    MeridianRead::Fit,
                    Margin::of(
                        (rho - major.abs())
                            .abs()
                            .max(h.abs())
                            .max((r_c - minor).abs()),
                    ),
                    band,
                    Premise::OnSurface,
                )?;
                // Incidence: the minor circle's plane must CONTAIN the
                // torus axis direction — its normal `n_c` has no radial
                // component (the definite `n_c·τ̂` orientation check
                // below only excludes n_c ⊥ τ̂). Margin
                // `n_c·(w − âh) = (n_c·ρ̂)·ρ`: the tilt metered at the
                // tube-center distance (lever arm ρ ≈ R, meters).
                require_zero(
                    MeridianRead::Plane,
                    Margin::of(n_c.get().dot(off)),
                    band,
                    Premise::OnSurface,
                )?;
                // Certification's per-edge bound, at the minor radius:
                // the chart's lift and the meridian fold read this span.
                require_meridian_span(e, minor, band)?;
                classified.push(TorusEdge::Arc(TorusArc {
                    edge: e,
                    n_c,
                    c_c,
                    r_c,
                }));
            }
        }
    }
    Ok(classified)
}

/// Fold the arcs that carry ONE meridian into it; rims pass through
/// in loop order.
///
/// Two loop-adjacent arcs are pieces of one meridian iff they carry
/// equal [`CarrierId`](super::CarrierId)s — pieces of one original edge, whose split
/// children keep its carrier and partition its interval — and are
/// traversed the same way. Identity is the whole membership test:
/// `None` matches nothing, and two arcs from distinct edges stay two
/// meridians however their stored circles compare as values (two
/// carriers meeting at a vertex are a corner, never a subdivision, and
/// the door then refuses the far rim as it always did). A meridian an
/// importer states as several edges on one curve entity carries no
/// split lineage and does not fold here.
///
/// **What the identity asserts is then enforced, not assumed**
/// ([`fold_chain`]): the pieces must MEET — adjacent pieces' intervals
/// abut exactly, `a.t1 == b.t0` in the traversal direction, which is a
/// structural fact of the split (one `t` is both children's boundary)
/// decided at the exact-order band rather than inferred at ε — and the
/// interval they assemble must be one certification could have
/// admitted, since this parse reads the span through `sin`/`cos`. A
/// loop of arcs that all continue one another (one closed minor circle
/// in pieces, no rim) has no run boundary ([`loop_runs`]) and refuses
/// by one name whatever rotation it arrives in.
///
/// The folded interval is `[lowest t0, highest t1]` over the chain —
/// on one parametrisation, the original edge's own stored interval,
/// bitwise, whatever the split fractions — and the anchor is the arc
/// at its `t0` end, so a meridian carried by one edge folds to exactly
/// the record that edge produces alone.
fn fold_torus_meridians<T: Decide>(
    edges: Vec<TorusEdge<'_, T>>,
    minor: T,
    band: Band,
) -> Result<TorusParts<T>, PropsError> {
    fn same_edge<T: Real>(a: &TorusArc<'_, T>, b: &TorusArc<'_, T>) -> bool {
        a.edge.forward == b.edge.forward
            && matches!((a.edge.carrier_id, b.edge.carrier_id), (Some(x), Some(y)) if x == y)
    }
    let joins = |a: &TorusEdge<'_, T>, b: &TorusEdge<'_, T>| match (a, b) {
        (TorusEdge::Arc(a), TorusEdge::Arc(b)) => same_edge(a, b),
        _ => false,
    };
    let Ok(runs) = loop_runs(edges, joins) else {
        return Err(PropsError::Defect {
            what: "torus meridian pieces close a loop with no rim",
        });
    };
    let mut rims = Vec::new();
    let mut meridians = Vec::new();
    for run in runs {
        let mut arcs = Vec::with_capacity(run.len());
        for e in run {
            match e {
                TorusEdge::Rim(r, _) => rims.push(r),
                TorusEdge::Arc(a) => arcs.push(a),
            }
        }
        if !arcs.is_empty() {
            meridians.push(fold_chain(arcs, minor, band)?);
        }
    }
    Ok((rims, meridians))
}

/// The exact-order band: the open interior `(min-subnormal,
/// 2·min-subnormal)` contains no representable `f64`, so a decision
/// against it is exact and total at `f64` — `Zero` means bit-level
/// coincidence — and at the interval scalar an enclosure straddling
/// the hairline escalates honestly. Profile's canonical-form band and
/// the split join's ordering decide against the same constants.
fn exact_band() -> Band {
    Band::least()
}

/// One chain of arcs — non-empty, loop-consecutive, one identity, one
/// traversal direction — as the meridian they carry. Traversal runs up
/// the parametrisation on a forward chain and down it on a reversed
/// one, so the `t0` end is the first arc or the last.
///
/// **Spans across edges are decided, never clamped — the class
/// statement, at its one home.** Certification bounds every EDGE's
/// stored span (`IntervalSpan::Forward`, `IntervalSpan::Winding`:
/// `0 < Δt ≤ τ`), and every per-edge span read in this module rests
/// on that bound — the sphere arm re-decides both halves per meridian
/// arc inside its pole helper ([`require_span_within_period`]),
/// because a hand-built loop can state a span no edge certifies. A
/// span this fold reconstructs
/// ACROSS edges was certified by nobody: a public door
/// (`set_edge_curve`) can restate one piece's interval on its own
/// carrier — shifted by a period, the identical arc, every piece
/// certifying — and the assembled interval then spans more than a
/// period, which `sin`/`cos` would silently fold back onto the
/// extremes and every consumer would answer for, twice over. So a
/// chain of two or more pieces re-decides three things, and refuses
/// typed on any of them, naming the decide — the pieces do not
/// partition one certified interval:
///
/// * `MeridianRead::PiecesMeet` — adjacent intervals abut exactly
///   (the exact-order band; a sub-ε shift is still not the split's
///   own `t`, and is refused, not absorbed);
/// * `MeridianRead::PiecesForward` — the assembled span is definitely
///   positive, as certification requires of one edge;
/// * `MeridianRead::PiecesWinding` — it does not definitely exceed a
///   period, certification's winding bound, at the same band and lever.
///
/// A single edge's span — and each piece's — was decided at
/// [`torus_classify`] against certification's own per-edge bound
/// ([`require_span_within_period`]), under the sphere doors' names for
/// that question (`MeridianRead::SpanForward`,
/// `MeridianRead::SpanWinding`) at the minor radius, so a chain of
/// one is already one certified interval.
fn fold_chain<T: Decide>(
    chain: Vec<TorusArc<'_, T>>,
    minor: T,
    band: Band,
) -> Result<TorusMeridian<T>, PropsError> {
    let (Some(first), Some(last)) = (chain.first(), chain.last()) else {
        unreachable!("a torus meridian chain is folded only when non-empty")
    };
    let forward = first.edge.forward;
    let pieces = chain.len() > 1;
    if pieces {
        let exact = exact_band();
        for pair in chain.windows(2) {
            let (a, b) = (pair[0].edge, pair[1].edge);
            let gap = if forward { b.t0 - a.t1 } else { a.t0 - b.t1 };
            if classify_as(
                MeridianRead::PiecesMeet,
                Margin::metered(gap, InfSpeed::new(minor)),
                exact,
                PropsCheck::Inventory,
            )? != Sign::Zero
            {
                return Err(PropsError::SpanUncertified {
                    what: MeridianRead::PiecesMeet.key(),
                });
            }
        }
    }
    let (lo, hi) = if forward {
        (first, last)
    } else {
        (last, first)
    };
    let dt = hi.edge.t1 - lo.edge.t0;
    if pieces {
        require_circle_span(
            (lo.edge.t0, hi.edge.t1),
            minor,
            band,
            [MeridianRead::PiecesForward, MeridianRead::PiecesWinding],
            |what| PropsError::SpanUncertified { what },
        )?;
    }
    Ok(TorusMeridian {
        n_c: lo.n_c,
        c_c: lo.c_c,
        dt,
        anchor: lo.edge.p0(),
    })
}

/// Chart orientation of the anchor meridian: `v` winds right-handed
/// about `−τ̂` at its minor center, so `dv/dt = −orient`. Definite by
/// construction (the `Zero` arm refuses typed).
///
/// `τ̂ = â × ρ̂` is the frame [`RigidMotion::from_aim_and_reference`]
/// mints about the torus axis with the meridian centre's offset as the
/// reference, so both lengths are decided before the orientation is:
/// the axis under `MeridianRead::TorusAxis`, the radial under
/// `MeridianRead::Radial`. A meridian centred on the axis has no
/// radial, and refuses as that. On a lemon (`R < 0`) the meridian's
/// centre lies across the axis from its half-plane, so the reading is
/// taken against `sgn R·ρ̂`.
fn torus_meridian_orient<T: Decide>(
    (n_c, c_c): (UnitVec3<T>, Point3<T>),
    center: Point3<T>,
    axis: Vec3<T>,
    major: T,
    minor: T,
    band: Band,
) -> Result<NonzeroSign, PropsError> {
    // The axis is a pure number, levered by the anchor meridian's reach
    // from the torus centre, where the frame it aims is consumed.
    let meridian = crate::ExtentBall::of_covered(
        geom::cover::Cover::circle(geom::cover::Core {
            axis: geom::Line {
                origin: c_c,
                dir: n_c,
            },
            radius: minor,
        })
        .as_ref(),
    );
    let reach = meridian.lever_from(center);
    let aim =
        UnitVec3::levered(axis, MeridianRead::TorusAxis, band, reach).map_err(|e| match e {
            LeveredUnitError::Direction(e) => torus_frame_refused(
                e,
                MeridianRead::TorusAxis.key(),
                "torus axis length not measurable",
            ),
            LeveredUnitError::Arm(Some(cause)) => PropsError::Escalated {
                cause,
                check: PropsCheck::Inventory,
            },
            LeveredUnitError::Arm(None) => PropsError::Defect {
                what: UnitDirection::Arm.key(),
            },
        })?;
    let frame =
        RigidMotion::from_aim_and_reference(center, aim, c_c - center, MeridianRead::Radial, band)
            .map_err(|e| {
                torus_frame_refused(
                    e.error,
                    MeridianRead::Radial.key(),
                    "torus meridian radial length not measurable",
                )
            })?;
    let tau = frame.linear().c1;
    let orient = classify_as(
        MeridianRead::Orient,
        Margin::levered(
            // Read against `sgn R·ρ̂` (`geom::meridian_side`, decided at
            // rest), the meridian's own out-direction on either kind.
            n_c.get().dot(tau) * geom::meridian_side(major),
            meridian.lever(),
        ),
        band,
        PropsCheck::Inventory,
    )?;
    orient.nonzero().ok_or(PropsError::Defect {
        what: "torus meridian orientation degenerate",
    })
}

/// A torus frame leg's refusal, [`PropsError::Defect`] under the name-only
/// convention: a length the funnel decided to zero is named by the
/// predicate that decided it (`decided`); a length refused before any
/// margin was decided — not a finite number, or underflowed out of the
/// format — gets the structural sentence (`unmeasured`).
fn torus_frame_refused(
    e: UnitVec3Error,
    decided: &'static str,
    unmeasured: &'static str,
) -> PropsError {
    match e {
        UnitVec3Error::Escalated(cause) => PropsError::Escalated {
            cause,
            check: PropsCheck::Inventory,
        },
        UnitVec3Error::Degenerate => PropsError::Defect { what: decided },
        UnitVec3Error::NonFiniteLength | UnitVec3Error::UnderflowedLength => {
            PropsError::Defect { what: unmeasured }
        }
    }
}

// ADVERSARIAL REVIEW PROBE (authored on branch review/rim-dim,
// adopted by merge — authorship kept).
/// The unit sphere's curvature arm, for the rows that meter at one.
#[cfg(test)]
fn unit_sphere_arm() -> Lever<f64> {
    crate::uniform_curvature_arm(&Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    })
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod rim_level_review_probe {
    use super::*;
    use geom_core::Tol;

    /// **The metric is the chord** (S81). A [`UnitLevel`] whose two
    /// components are each inside the coincidence band of an extreme but
    /// whose CHORD is not is not at that extreme.
    ///
    /// **The chord can only ever be `√2` × a component**, and the
    /// escalation multiplier K is larger than that on any sane run, so
    /// the honest outcome here is a **refusal, not a definite
    /// disagreement**: the pair lands in the ambiguity band and
    /// `classify` escalates. Both are errors, and that — *the component
    /// rule's answer is not this rule's answer* — is what the row
    /// asserts, so it holds at every ε and every K rather than at the
    /// one it was first written against.
    ///
    /// The offsets come from the run's own band, never from a literal.
    /// A literal here passed at ε = 1e-9 for the wrong reason (both
    /// components were outside the band too) and failed at ε = 1e-6.
    #[test]
    fn a_pair_the_component_rule_calls_one_level_is_not_one_level() {
        let band = Band::linear(Tol::witness()).expect("band");
        // Each component 0.8·zero (inside), chord 1.13·zero (outside).
        let d = band.zero() * 0.8;
        let rim = Rim {
            d_u_sign: NonzeroSign::Positive,
            dt: Extent::between(0.0, 1.0),
            level: UnitLevel(d, d),
        };
        let got = require_rims_at_extremes(
            std::slice::from_ref(&rim),
            (UnitLevel(0.0, 0.0), UnitLevel(1.0, 0.0)),
            RimArms::uniform(1.0, unit_sphere_arm()),
            band,
        );
        assert!(
            got.is_err(),
            "components inside the band but the chord outside it is not one level: {got:?}"
        );
    }

    /// The floor for the row above: a pair whose CHORD is inside the
    /// band **is** one level, so "the chord rule" is not "refuse
    /// everything". `0.1·zero` per component puts the chord at
    /// `0.14·zero`, inside at every ε and every K.
    #[test]
    fn a_pair_inside_the_band_by_its_chord_is_one_level() {
        let band = Band::linear(Tol::witness()).expect("band");
        let d = band.zero() * 0.1;
        assert!(
            level_coincides_as(
                UnitLevel(0.0, 0.0),
                (UnitLevel(d, d), UnitLevel(d, d)),
                RimArms::uniform(1.0, unit_sphere_arm()),
                band,
            )
            .expect("decides"),
            "a pair inside the band by its chord is one level"
        );
    }
}

/// **A torus rim's lift is its whole turns as a theorem over a box**
/// ([`torus_lift_as`]): at `Sym<Interval>`, a running angle `k` turns from
/// the rim's, both polynomials in a parameter over `[0.2, 0.4]` that are
/// not constants (`a = p² + p + k·τ`, `b = p·(p + 1)`, whose value
/// channels' difference is `≈ 0.64` rad wide with the dependency lost),
/// at `k ∈ {−1, 0, 1, 2}`: the lift decides `k`, and the lifted level
/// less `b + k·τ` is the zero polynomial, decided Zero by the symbolic
/// tier. A branch read off a floor carries an atom the tier cannot
/// fold, and a branch held constant misses every `k` but one.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod torus_lift_rows {
    use super::*;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget, Tol};

    #[test]
    fn a_rims_lift_is_its_whole_turns_as_a_theorem_over_a_box() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        for k in [-1, 0, 1, 2] {
            let (out, counts) = geom_core::sym::with_session(budget, || {
                let p = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("torus_lift_box")),
                    Interval::from_bounds(0.2, 0.4),
                    0.2,
                    0.4,
                );
                let a = p * p + p + Sym::from_f64(f64::from(k)) * Sym::tau();
                let b = p * (p + Sym::<Interval>::one());
                let (turns, level) = torus_lift_as(a, b, Sym::from_f64(0.5), band)
                    .unwrap_or_else(|e| panic!("k = {k}: {e:?}"));
                assert_eq!(turns, k, "k = {k}: the lift's whole turns");
                decide(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(level - (b + Sym::from_f64(f64::from(k)) * Sym::tau())),
                    band,
                )
            });
            assert!(
                matches!(out, Ok(Sign::Zero)),
                "k = {k}: the lifted level is the rim's plus {k} turns: {out:?}"
            );
            assert_eq!(
                counts.symbolic, 1,
                "k = {k}: the level less the rim's plus kτ is the zero polynomial"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod sphere_region_cover_rows {
    use super::*;
    use geom_core::Tol;

    /// The unit sphere about the origin, poled along `z`.
    fn sphere() -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// The circle of latitude at height `z` on a sphere of radius `r`
    /// about the origin, as one closed edge run counter-clockwise about
    /// `z` (`up`: the cap above it lies to its left) or clockwise.
    fn latitude(r: f64, z: f64, up: bool) -> LoopEdge<f64> {
        LoopEdge::hand_built(
            Curve3::circle(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture((r * r - z * z).sqrt()),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            0.0,
            f64::tau(),
            up,
            0,
            0,
        )
    }

    /// The census of a region of the sphere of radius `r` at ε = `eps`:
    /// `loops` are one-edge loops, `boundary` indexes them, and each
    /// member is a bit and the loops it holds.
    fn census(
        r: f64,
        eps: f64,
        loops: &[LoopEdge<f64>],
        boundary: &[usize],
        members: &[(bool, &[usize])],
    ) -> Result<SeamCover, PropsError> {
        let band = Band::linear_at(Tol::witness(), eps).expect("band");
        let surface = match sphere() {
            Surface::Sphere {
                frame: carrier_frame,
                ..
            } => Surface::Sphere {
                frame: carrier_frame,
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            },
            other => other,
        };
        let one = |i: &usize| core::slice::from_ref(&loops[*i]);
        let boundary: Vec<_> = boundary.iter().map(one).collect();
        let mut held = Vec::new();
        let mut claims = Vec::new();
        for (sense, of) in members {
            let first = held.len();
            held.extend(of.iter().map(one));
            claims.push((*sense, first..held.len()));
        }
        let region = seam_loops(&surface, &boundary, &held, band)?;
        sphere_region_cover(&region, &claims, band)
    }

    /// The equator, north- and south-facing, and two latitudes at
    /// `z = ±½`, each both ways.
    fn circles(r: f64) -> Vec<LoopEdge<f64>> {
        vec![
            latitude(r, 0.0, true),
            latitude(r, 0.0, false),
            latitude(r, 0.5 * r, true),
            latitude(r, 0.5 * r, false),
            latitude(r, -0.5 * r, true),
            latitude(r, -0.5 * r, false),
        ]
    }
    const NORTH: usize = 0;
    const SOUTH: usize = 1;
    const UP_HIGH: usize = 2;
    const DOWN_HIGH: usize = 3;
    const UP_LOW: usize = 4;
    const DOWN_LOW: usize = 5;

    /// Two hemispheres close the sphere once under either common bit:
    /// both flipped, `Σ χ_f − χ_R = 1 + 1 − 2 = 0`, an inside-out ball of
    /// two faces that the volume checks read. Four close it twice.
    #[test]
    fn hemispheres_cover_the_sphere_once_and_four_cover_it_twice() {
        let c = circles(1.0);
        for sense in [true, false] {
            let two = [(sense, &[NORTH][..]), (sense, &[SOUTH][..])];
            assert_eq!(census(1.0, 1e-9, &c, &[], &two), Ok(SeamCover::Once));
        }
        let n: &[usize] = &[NORTH];
        let s: &[usize] = &[SOUTH];
        let four = [(true, n), (true, s), (true, n), (true, s)];
        assert_eq!(
            census(1.0, 1e-9, &c, &[], &four),
            Ok(SeamCover::Over { times: 2 })
        );
    }

    /// A member of two loops: the band between `z = ±½` and its two caps
    /// close the sphere once under either common bit, as the count says
    /// (`Σ χ_f − χ_R = 1 + 0 + 1 − 2 = 0`); claimed twice over, they
    /// cover it twice. The band alone, bounded by its own two
    /// loops, reads once under either bit.
    #[test]
    fn a_band_of_two_loops_and_its_caps_cover_the_sphere_once() {
        let c = circles(1.0);
        let band: &[usize] = &[DOWN_HIGH, UP_LOW];
        let caps: [&[usize]; 2] = [&[UP_HIGH], &[DOWN_LOW]];
        for sense in [true, false] {
            let three = [(sense, caps[0]), (sense, band), (sense, caps[1])];
            assert_eq!(census(1.0, 1e-9, &c, &[], &three), Ok(SeamCover::Once));
            assert_eq!(
                census(1.0, 1e-9, &c, &[DOWN_HIGH, UP_LOW], &[(sense, band)]),
                Ok(SeamCover::Once)
            );
        }
        let twice = [
            (true, caps[0]),
            (true, band),
            (true, caps[1]),
            (true, caps[0]),
            (true, band),
            (true, caps[1]),
        ];
        assert_eq!(
            census(1.0, 1e-9, &c, &[], &twice),
            Ok(SeamCover::Over { times: 2 })
        );
    }

    /// A lone hemisphere covers the region its boundary bounds once
    /// under either bit: its flip is the complement, another valid body.
    #[test]
    fn a_lone_face_reads_once_under_either_bit() {
        let c = circles(1.0);
        for sense in [true, false] {
            assert_eq!(
                census(1.0, 1e-9, &c, &[NORTH], &[(sense, &[NORTH][..])]),
                Ok(SeamCover::Once)
            );
        }
    }

    /// A member every loop of which its chart image drops claims the whole
    /// sphere, and hands in no loop: a one-face ball, whose loop is its
    /// seam out and back. One reads once; two of them, or one beside a
    /// hemisphere, claim it twice.
    ///
    /// No body's region holds two such members: a face that shares no edge
    /// is a region alone, and two regions of one sphere are not counted
    /// together (`work/scalar/two-regions-of-one-surface-that-share-no-edge-are-not-counted-together.md`).
    #[test]
    fn a_member_of_no_loop_claims_the_whole_sphere() {
        let c = circles(1.0);
        for sense in [true, false] {
            let ball = (sense, &[][..]);
            assert_eq!(census(1.0, 1e-9, &[], &[], &[ball]), Ok(SeamCover::Once));
            assert_eq!(
                census(1.0, 1e-9, &[], &[], &[ball, ball]),
                Ok(SeamCover::Over { times: 2 })
            );
        }
        // The hemisphere bounds the region, so the ball's claim is over it.
        for hemisphere in [NORTH, SOUTH] {
            let two = [(true, &[][..]), (true, &[hemisphere][..])];
            assert_eq!(
                census(1.0, 1e-9, &c, &[hemisphere], &two),
                Ok(SeamCover::Over { times: 2 })
            );
        }
    }

    /// Members whose bits disagree are no cover: check 4's lamina.
    #[test]
    fn members_whose_bits_disagree_are_not_read() {
        let c = circles(1.0);
        let mixed = [(true, &[NORTH][..]), (false, &[SOUTH][..])];
        assert_eq!(
            census(1.0, 1e-9, &c, &[], &mixed),
            Ok(SeamCover::MixedSense)
        );
    }

    /// A census on a half-sphere threshold refuses rather than read: one
    /// hemisphere with no boundary claims half the sphere, `−½` of a
    /// cover, which no seam region of a body reads.
    #[test]
    fn a_census_on_a_threshold_refuses() {
        let c = circles(1.0);
        assert_eq!(
            census(1.0, 1e-9, &c, &[], &[(true, &[NORTH][..])]),
            Ok(SeamCover::Unresolved)
        );
    }

    /// A census decided below no cover is no tiling's: the cap above
    /// `z = ½` with no boundary claims a quarter of the sphere, `−¾` of a
    /// cover.
    #[test]
    fn a_census_below_no_cover_is_no_seam_region() {
        let c = circles(1.0);
        assert_eq!(
            census(1.0, 1e-9, &c, &[], &[(true, &[UP_HIGH][..])]),
            Err(PropsError::SphereLoop {
                what: SphereFaceRead::RegionCoverUntiled.key()
            })
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod apex_start_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod edge_turn_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pinched_apex_rows;
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod turn_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod ruling_scale_rows {
    //! Props' ruling readings are the line's, not its parametrisation's:
    //! a line read with its `dir` scaled and its span scaled back answers
    //! alike, on the cone (`MeridianRead::Generator`) and the cylinder
    //! (`MeridianRead::Axial`).
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A cone generator, and the same shifted `s` along the rim's tangent
    /// so it stands `zero/2` off the cone (`s²·cos α/2ρ`) and misses the
    /// apex by about `s/2`, far past the band; each read along `g` and
    /// run back: the generator passes and the shifted line refuses
    /// `MeridianRead::Generator`, either way. (The row read `dir` scaled
    /// `1e-3` and `1e3` while a line's direction could be; it is a
    /// `UnitVec3` now, and the scaled line that once passed is no line.)
    #[test]
    fn a_cone_generator_reads_alike_either_way() {
        let apex = Point3::new(0.0, 0.0, 0.0);
        let slope = geom::ConeSlope::fixture_half_angle(0.5f64);
        let (sin_a, cos_a) = slope.sin_cos();
        let g = Vec3::new(sin_a, 0.0, cos_a);
        let shift = (band().zero() * sin_a / cos_a / cos_a).sqrt();
        for (shift, generator) in [(0.0, true), (shift, false)] {
            for k in [1.0, -1.0] {
                let dir = geom_core::UnitVec3::along(g * k);
                let carrier = Curve3::line(apex + g + Vec3::new(0.0, shift, 0.0), dir);
                let span = if k > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
                let e = LoopEdge::hand_built(carrier, span.0, span.1, true, 0, 1);
                let read = require_cone_generator(
                    apex,
                    geom_core::UnitVec3::exact_z(),
                    slope,
                    dir,
                    &e,
                    band(),
                );
                match (generator, &read) {
                    (true, Ok(())) => {}
                    (false, Err(PropsError::NotIsoRectangle { what }))
                        if *what == MeridianRead::Generator.key() => {}
                    _ => panic!("shift {shift:e}, dir ×{k}: {read:?}"),
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pole_climb_rows {
    use super::*;

    /// An arc of the unit sphere's circle on `axis` through `centre`,
    /// from `start` over `extent` rad, forward; its traversal ends and
    /// reaches are not read by the pole's climb, and are set to its start
    /// and the sphere's radius.
    fn arc(
        centre: Point3<f64>,
        axis: Vec3<f64>,
        start: Point3<f64>,
        extent: f64,
    ) -> SphereArc<f64> {
        let radius = (start - centre).norm();
        let tangent = axis.cross(start - centre).normalize();
        SphereArc {
            centre,
            axis,
            radius,
            arm: crate::circle_curvature_arm(&geom::Circle::new(
                geom::Frame::new(centre, axis, (start - centre) / radius),
                geom_core::Size::fixture(radius),
            )),
            start,
            extent: Extent::between(0.0, extent),
            forward: true,
            from: start,
            depart: tangent,
            at: start,
            arrive: tangent,
            reach_from: unit_sphere_arm(),
            reach_at: unit_sphere_arm(),
            carrier: geom::Curve3::Circle(geom::Circle::new(
                geom::Frame::new(centre, axis, (start - centre) / radius),
                geom_core::Size::fixture(radius),
            )),
            span: (0.0, extent),
            vertices: None,
        }
    }

    fn sphere_loop(arcs: Vec<SphereArc<f64>>) -> SphereLoop<f64> {
        SphereLoop {
            // The pole's side reads neither.
            anchor: FaceAnchor {
                lever: arcs[0].from,
                offset: Vec3::zero(),
            },
            vector_area: Vec3::zero(),
            arcs,
            curvature: 0.0,
            corners: 0.0,
        }
    }

    /// The north pole `(0, 0, 1)` against two arcs: an arc of a circle
    /// of angular radius `0.3` that passes `3e-9` from it, over the
    /// pole's foot (read first: in band), then the great circle in the
    /// `xz` plane from `(−1, 0, 0)` over half a turn, through the pole (on
    /// it).
    fn in_band_then_through_the_pole() -> SphereLoop<f64> {
        let (beta, alpha) = (0.3_f64, 0.3 - 3e-9);
        let axis = Vec3::new(alpha.sin(), 0.0, alpha.cos());
        let centre = Point3::new(0.0, 0.0, 0.0) + axis * beta.cos();
        sphere_loop(vec![
            arc(centre, axis, centre + Vec3::new(0.0, beta.sin(), 0.0), 2.0),
            arc(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Point3::new(-1.0, 0.0, 0.0),
                core::f64::consts::PI,
            ),
        ])
    }

    /// **An arc holding the pole answers past an arc in band**
    /// ([`pole_side`]'s climb, `Any`): the pole is on the loop, so its
    /// side is unread (`None`). The arc in band alone refuses; a
    /// first-refusal loop refused with its escalation.
    #[test]
    fn an_arc_holding_the_pole_answers_past_an_arc_in_band() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (o, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let lp = in_band_then_through_the_pole();
        assert_eq!(pole_side(o, 1.0, unit_sphere_arm(), z, &lp, band), Ok(None));
        let alone = sphere_loop(vec![in_band_then_through_the_pole().arcs.remove(0)]);
        assert!(
            matches!(
                pole_side(o, 1.0, unit_sphere_arm(), z, &alone, band),
                Err(PropsError::Escalated { .. })
            ),
            "the arc in band alone refuses"
        );
    }

    /// **A pole against an arc reads its circulation off its distance to
    /// the arc's circle** ([`pole_against_arc`]): definite, its side;
    /// Zero or in band with its foot clear of the arc, clear, the
    /// circulation unread rather than defaulted; Zero with its foot in the
    /// span, on the arc; in band with its foot in the span, the
    /// distance's escalation; a foot in band of the arc's end, that
    /// decision's. A pole on a circle's axis is equidistant from the
    /// circle's points and reads as the circle does; one off the axis,
    /// however near, reads its foot.
    #[test]
    fn a_pole_against_an_arc_reads_its_circulation_off_the_circle() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (o, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let cap = 0.01_f64;
        let rim = arc(
            Point3::new(0.0, 0.0, cap.cos()),
            z,
            Point3::new(cap.sin(), 0.0, cap.cos()),
            1.0,
        );
        let at = |off: f64, azimuth: f64| {
            let polar = cap + off;
            Point3::new(
                polar.sin() * azimuth.cos(),
                polar.sin() * azimuth.sin(),
                polar.cos(),
            )
        };
        let read = |p| pole_against_arc(o, 1.0, &rim, p, band);
        let escalated = |got: Result<AgainstArc, PropsError>| match got {
            Err(PropsError::Escalated { cause, .. }) => Some(cause.predicate),
            _ => None,
        };
        use NonzeroSign::{Negative, Positive};
        assert_eq!(
            read(at(1e-6, -0.5)),
            Ok(AgainstArc::Circulates(Negative)),
            "definite outside"
        );
        assert_eq!(
            read(at(-1e-6, -0.5)),
            Ok(AgainstArc::Circulates(Positive)),
            "definite inside"
        );
        assert_eq!(
            read(at(3e-10, -0.5)),
            Ok(AgainstArc::Clear),
            "Zero, off the arc"
        );
        assert_eq!(read(at(3e-10, 0.5)), Ok(AgainstArc::On), "Zero, on the arc");
        assert_eq!(
            read(at(3e-9, -0.5)),
            Ok(AgainstArc::Clear),
            "in band, off the arc"
        );
        assert_eq!(
            escalated(read(at(3e-9, 0.5))),
            Some(SphereFaceRead::PoleCircle.erased()),
            "in band, over the arc"
        );
        assert_eq!(
            escalated(read(at(3e-10, 1.0 + 5e-9 / cap.sin()))),
            Some(SphereFaceRead::PoleOnArc.erased()),
            "Zero, its foot in band of the arc's end"
        );
        // A circle about the pole: the pole on its axis, its foot anywhere.
        let about = |r: f64| {
            arc(
                Point3::new(0.0, 0.0, r.cos()),
                z,
                Point3::new(r.sin(), 0.0, r.cos()),
                1.0,
            )
        };
        let pole = |r: f64, off: f64| {
            pole_against_arc(
                o,
                1.0,
                &about(r),
                Point3::new(off.sin(), 0.0, off.cos()),
                band,
            )
        };
        assert_eq!(
            pole(3e-10, 0.0),
            Ok(AgainstArc::On),
            "on the axis of a circle within ε"
        );
        assert_eq!(
            escalated(pole(3e-9, 0.0)),
            Some(SphereFaceRead::PoleCircle.erased()),
            "on the axis of a circle in band"
        );
        assert_eq!(
            escalated(pole(2e-10, 3e-9)),
            Some(SphereFaceRead::PoleCircle.erased()),
            "a band off the axis of a circle within ε, its foot in the span"
        );
    }

    /// **A whole arc's span holds its pole's foot** ([`pole_side`]'s
    /// `unreachable!`): an arc is whole (`SphereFaceRead::PoleArcFull`)
    /// only where `ρ·gap` reads Zero, and the foot of a pole in band of
    /// its circle is then in its span or in band of it
    /// (`SphereFaceRead::PoleOnArc`), never clear, so a whole arc never
    /// leaves its circulation unread. Posed at the corner a probe aimed
    /// at it: a small circle notched about the north pole's foot, the
    /// notch's half-width just under `ε/2`, the pole a few `ε` either
    /// side of the circle, its foot at the notch's middle and at its
    /// edge, at ε `1e-9` and `1e-12`. Each arc reads whole, each pole
    /// reads off it or on it, and the pole's side is read without
    /// reaching the `unreachable!`.
    #[test]
    fn a_whole_arcs_span_holds_the_foot_of_a_pole_in_band_of_its_circle() {
        let (o, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let beta = 0.01_f64;
        let rho = beta.sin();
        for eps in [1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for half in [0.499 * eps, 0.45 * eps, 0.2 * eps] {
                for inset in [-9.0, -3.0, -0.5, 0.5, 3.0, 9.0].map(|k| k * eps) {
                    // The circle's rim passes `inset` from the pole; the
                    // foot is at parameter zero, from the cap's centre
                    // toward the pole.
                    let alpha = beta - inset;
                    let axis = Vec3::new(alpha.sin(), 0.0, alpha.cos());
                    let centre = o + axis * beta.cos();
                    let toward = Vec3::new(-alpha.cos(), 0.0, alpha.sin());
                    let on =
                        |t: f64| centre + (toward * t.cos() + axis.cross(toward) * t.sin()) * rho;
                    let g = half / rho;
                    for foot in [0.0, 0.9 * g] {
                        // The notch from `foot − g` to `foot + g` about the
                        // pole's foot, read from the pole's side.
                        let notch = sphere_loop(vec![arc(
                            centre,
                            axis,
                            on(g - foot),
                            core::f64::consts::TAU - 2.0 * g,
                        )]);
                        let a = &notch.arcs[0];
                        assert_eq!(
                            pole_arc_full(a.extent, a.radius, band),
                            Ok(true),
                            "ε {eps:e}, half-width {half:e}, inset {inset:e}: the arc reads whole"
                        );
                        let against = pole_against_arc(o, 1.0, a, o + z, band);
                        assert!(
                            !matches!(against, Ok(AgainstArc::Clear)),
                            "ε {eps:e}, half-width {half:e}, inset {inset:e}, foot {foot:e}: {against:?}"
                        );
                        let side = pole_side(o, 1.0, unit_sphere_arm(), z, &notch, band);
                        assert!(
                            matches!(side, Ok(None) | Err(PropsError::Escalated { .. })),
                            "ε {eps:e}, half-width {half:e}, inset {inset:e}, foot {foot:e}: {side:?}"
                        );
                    }
                }
            }
        }
    }

    /// **An arc whose circulation is unread sweeps under `4π/3`**
    /// ([`pole_turning`]'s bound, which keeps `2·atan2(cross, lead)` at
    /// least `2π/3` from its cut). Sampled over the arms' whole class: a
    /// small circle of angular radius `r` on the unit sphere, the north
    /// pole at signed distance `d = q·r` from it, the circle notched about
    /// the pole's foot by a gap from `f₁` before it to `f₂` after it, each
    /// end's chord to the foot past `|d|`, many of them driven to that
    /// boundary. The sweep is re-taken apart from the code, as the
    /// turning of a fine polyline on the stereographic image from the
    /// pole, and the code's reading is held to it. The largest sweep is
    /// approached at a small circle's centre (`q → 1`).
    #[test]
    fn an_arc_whose_circulation_is_unread_sweeps_under_four_thirds_of_a_turn() {
        use core::f64::consts::{PI, TAU};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (o, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        // The stereographic image from the north pole, in the plane
        // `z = 0`.
        let image = |p: Point3<f64>| {
            let w = (p - o).normalize();
            let s = (w - z).norm_squared() * 0.5;
            (w.x / s, w.y / s)
        };
        let turn = |a: (f64, f64), b: (f64, f64)| {
            // Oriented by `−pole`, as the code reads it.
            (-(a.0 * b.1 - a.1 * b.0)).atan2(a.0 * b.0 + a.1 * b.1)
        };
        let mut largest = 0.0_f64;
        let mut read = 0_usize;
        for r in [1e-4, 1e-3, 0.01, 0.1, 0.5, 1.0, 1.5] {
            let rho = f64::sin(r);
            for q in [-1.9, -1.0, -0.5, 0.0, 0.5, 0.9, 0.99, 0.999, 0.9999] {
                let d = q * r;
                let alpha = r - d;
                if alpha <= 0.0 || alpha >= PI || d.abs() >= 2.0 * rho {
                    continue;
                }
                let axis = Vec3::new(alpha.sin(), 0.0, alpha.cos());
                let centre = o + axis * r.cos();
                let toward = Vec3::new(-alpha.cos(), 0.0, alpha.sin());
                let on = |t: f64| centre + (toward * t.cos() + axis.cross(toward) * t.sin()) * rho;
                // The least angle from the foot whose chord passes `|d|`.
                let least = 2.0 * (d.abs() / (2.0 * rho)).asin();
                let ends = [least * 1.0001, least + 0.01, least + 0.3, least + 1.0];
                for f1 in ends.into_iter().filter(|f| *f > 0.0) {
                    for f2 in ends.into_iter().filter(|f| *f > 0.0) {
                        let extent = TAU - f1 - f2;
                        if extent <= 0.01 {
                            continue;
                        }
                        let n = 4000_u32;
                        let points: Vec<(f64, f64)> = (0..=n)
                            .map(|i| image(on(f2 + extent * f64::from(i) / f64::from(n))))
                            .collect();
                        let segments: Vec<(f64, f64)> = points
                            .windows(2)
                            .map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1))
                            .collect();
                        let inner: f64 = segments.windows(2).map(|s| turn(s[0], s[1])).sum();
                        // A circle's tangent turns half a segment's angle
                        // past each end chord.
                        let first = turn(segments[0], segments[1]);
                        let last = turn(segments[segments.len() - 2], segments[segments.len() - 1]);
                        let polyline = inner + 0.5 * (first + last);
                        let mut a = arc(centre, axis, on(f2), extent);
                        a.at = on(f2 + extent);
                        a.arrive = axis.cross(a.at - centre).normalize();
                        let code = pole_turning(o, z, &sphere_loop(vec![a]), &[None], band)
                            .unwrap()
                            .unwrap();
                        assert!(
                            (code - polyline).abs() < 1e-4,
                            "r {r}, q {q}, f₁ {f1}, f₂ {f2}: the code reads {code}, the image turns {polyline}"
                        );
                        largest = largest.max(polyline.abs());
                        read += 1;
                    }
                }
            }
        }
        assert!(read > 300, "{read} arcs sampled");
        assert!(
            largest < 4.0 * PI / 3.0,
            "the largest sweep, {}π, is past 4π/3",
            largest / PI
        );
        assert!(
            largest > 1.3 * PI,
            "the sample reaches the bound's corner: {}π",
            largest / PI
        );
    }

    /// **A member arc holding the pole answers past one in band**
    /// ([`sphere_region_material_sign`]'s climb, `Any`). The members'
    /// arcs are [`in_band_then_through_the_pole`]'s, so the north pole is
    /// read, and the boundary is the equator, read forward, which puts
    /// the pole on one definite side: the region's side is encoded. A
    /// first-refusal loop escalated at the arc in band, which reads as
    /// no pole read (`agreed_side`), and the south pole is on no member's
    /// arc, so the side was `Unencoded`.
    #[test]
    fn a_member_arc_holding_the_pole_answers_past_one_in_band() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (o, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let equator = sphere_loop(vec![arc(
            o,
            z,
            Point3::new(1.0, 0.0, 0.0),
            core::f64::consts::TAU,
        )]);
        let region = SeamLoops {
            center: o,
            radius: 1.0,
            arm: unit_sphere_arm(),
            axis: z,
            boundary: vec![equator],
            members: vec![in_band_then_through_the_pole()],
        };
        let got = sphere_region_material_sign(&region, band);
        assert!(matches!(got, Ok(MaterialSign::Encoded(_))), "{got:?}");
    }
}

/// **An edge built on a cylinder's or a sphere's wall at a parameter
/// radius is on it with no sign asked of the radius**: the ruling
/// premise ([`segment_off_cylinder`]) and the iso parse's carrier
/// samples (`IsoChart::distance`).
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod ruling_on_wall_rows {
    use super::*;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget, Tol};

    /// A ruling's ends are both at `r·x` from the axis, `x` a unit
    /// direction (a frame's own, or one at a boxed angle): over a box on
    /// `r` their distance from the cylinder of radius `r` is the zero
    /// form, and from the radius spelled `|r|` too.
    ///
    /// Red with the foot's standing spelled `ρ − r`, not
    /// [`geom_core::radius_gap`] (run by hand): at the radius `r` the premise
    /// reads `|√(r²) − r|`, as wide as the box.
    #[test]
    fn a_ruling_built_on_a_cylinder_is_on_it_over_a_box_on_the_radius() {
        type S = Sym<Interval>;
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let boxed = |name: &str, lo: f64, hi: f64| -> S {
            Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        };
        geom_core::sym::with_session(budget, || {
            let r = boxed("ruling_on_wall_radius", 0.2, 0.4);
            let (s, c) = boxed("ruling_on_wall_angle", 0.3, 0.9).sin_cos();
            let (zero, one) = (S::zero(), S::one());
            let about_z = |p: Vec3<S>, r: S| {
                S::axis_foot([p.x, p.y, p.z], [zero; 3], [zero; 3], [zero, zero, one], r)
            };
            let directions = [
                ("u", Vec3::new(one, zero, zero)),
                ("-v", Vec3::new(zero, zero - one, zero)),
                ("at a boxed angle", Vec3::new(c, s, zero)),
            ];
            for (name, x) in directions {
                for (spelling, radius) in [("r", r), ("|r|", r.abs())] {
                    let q = about_z(x * r, radius);
                    let d = geom_core::k_stats::decide_reported(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(segment_off_cylinder(&q, &q)),
                        band,
                    )
                    .unwrap_or_else(|e| panic!("along {name}, radius {spelling}: {e:?}"));
                    assert_eq!(
                        (d.sign, d.margin.marked_proven()),
                        (Sign::Zero, true),
                        "along {name}, radius {spelling}"
                    );
                }
            }
        });
    }

    /// **A carrier's sample built on a cylinder or a sphere is on it
    /// over a box on the radius** (`IsoChart::distance`, the reading
    /// behind `FaceRead::CarrierOnSurface`): `c + r·x` against the radius
    /// `r`, and against `|r|`.
    ///
    /// Red with `IsoChart::distance`'s `wall` spelled
    /// `(w.norm() − radius).abs()` (run by hand).
    #[test]
    fn a_sample_built_on_an_iso_chart_is_on_it_over_a_box_on_the_radius() {
        type S = Sym<Interval>;
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        geom_core::sym::with_session(budget, || {
            let r = S::param_over(
                ParamSymbol::new(test_utils::symbol_id("iso_chart_radius")),
                Interval::from_bounds(0.2, 0.4),
                0.2,
                0.4,
            );
            let lit = S::from_f64;
            let (zero, one) = (S::zero(), S::one());
            let c = Point3::new(lit(0.5), lit(-0.25), lit(2.0));
            let up = Vec3::new(zero, zero, one);
            let axis = geom_core::UnitVec3::along(up);
            let x = Vec3::new(zero, one, zero);
            for (spelling, radius) in [("r", r), ("|r|", r.abs())] {
                let charts = [
                    (
                        "cylinder",
                        IsoChart::Ruled(RuledChart::Cylinder(CylinderRecord::stored(
                            c, axis, radius,
                        ))),
                        c + x * r + up * lit(0.7),
                    ),
                    (
                        "sphere",
                        IsoChart::Round(RoundChart::Sphere { center: c, radius }),
                        c + x * r,
                    ),
                ];
                for (name, chart, p) in charts {
                    let d = geom_core::k_stats::decide_reported(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(chart.distance(p)),
                        band,
                    )
                    .unwrap_or_else(|e| panic!("{name}, radius {spelling}: {e:?}"));
                    assert_eq!(
                        (d.sign, d.margin.marked_proven()),
                        (Sign::Zero, true),
                        "{name}, radius {spelling}"
                    );
                }
            }
        });
    }

    /// At `f64` an iso chart's distance is the direct `|‖w‖ − R|` to
    /// four ulps of the offset's and the radius's sum, from the axis to
    /// far past the wall.
    ///
    /// Red with `IsoChart::distance`'s `wall` handing the gap the
    /// radius's square for the radius (run by hand).
    #[test]
    fn an_iso_charts_distance_is_the_direct_reading_to_its_rounding() {
        let c = Point3::new(0.4, 0.1, -0.3);
        let up = Vec3::new(0.0, 0.0, 1.0);
        let axis = geom::stated_direction(up);
        let mut read = 0_u32;
        for radius in [0.7, 1.0e-3, 1.0e3] {
            for reach in [
                0.0,
                1.0e-6,
                0.5,
                1.0 - 1.0e-9,
                1.0,
                1.0 + 1.0e-9,
                2.0,
                1.0e6,
            ] {
                for angle in [0.3_f64, 2.2, -1.4] {
                    let x = Vec3::new(angle.cos(), angle.sin(), 0.0);
                    let w = x * (radius * reach);
                    let cases = [
                        (
                            "cylinder",
                            IsoChart::Ruled(RuledChart::Cylinder(CylinderRecord::stored(
                                c, axis, radius,
                            ))),
                            c + w + up * 0.37,
                            w.norm(),
                        ),
                        (
                            "sphere",
                            IsoChart::Round(RoundChart::Sphere { center: c, radius }),
                            c + w,
                            ((c + w) - c).norm(),
                        ),
                    ];
                    for (name, chart, p, norm) in cases {
                        let (got, want) = (chart.distance(p), (norm - radius).abs());
                        let slack = 4.0 * f64::EPSILON * (radius * (1.0 + reach) + 1.0);
                        assert!(
                            (got - want).abs() <= slack,
                            "{name} R = {radius}, reach {reach}, at {angle}: {got} against {want}"
                        );
                        read += 1;
                    }
                }
            }
        }
        assert_eq!(read, 3 * 8 * 3 * 2, "every row of the table read");
    }

    /// At `f64` the reading is the direct spelling's, the ends'
    /// `‖q‖ − R` and the sag between them, to four ulps of the ends'
    /// reach: for a ruling on the wall, a chord between two points of
    /// the wall, a segment off it either side, one through the axis and
    /// one far out.
    ///
    /// Red with `segment_off_cylinder` dropping the sag (run by hand).
    #[test]
    fn a_segments_distance_from_a_cylinder_is_the_direct_reading_to_its_rounding() {
        let direct = |q0: Vec3<f64>, q1: Vec3<f64>, radius: f64| {
            let (f0, f1) = (q0.norm() - radius, q1.norm() - radius);
            f0.abs().max(f1.abs()).max(radial_sag(q0, q1) - f0.min(f1))
        };
        let at = |angle: f64, reach: f64| Vec3::new(angle.cos() * reach, angle.sin() * reach, 0.0);
        let mut read = 0_u32;
        for radius in [0.7, 1.0e-3, 1.0e3] {
            for (a0, a1) in [(0.4, 0.4), (0.4, 0.9), (-1.2, 2.5), (0.0, 3.1)] {
                for (k0, k1) in [
                    (1.0, 1.0),
                    (1.0 + 1.0e-9, 1.0 - 1.0e-9),
                    (0.5, 1.0),
                    (2.0, 1.0),
                    (0.0, 1.0),
                    (1.0e6, 1.0),
                ] {
                    let (q0, q1) = (at(a0, radius * k0), at(a1, radius * k1));
                    let foot = |p: Vec3<f64>| {
                        f64::axis_foot([p.x, p.y, p.z], [0.0; 3], [0.0; 3], [0.0, 0.0, 1.0], radius)
                    };
                    let (got, want) = (
                        segment_off_cylinder(&foot(q0), &foot(q1)),
                        direct(q0, q1, radius),
                    );
                    let slack = 4.0 * f64::EPSILON * (q0.norm() + q1.norm() + radius);
                    assert!(
                        (got - want).abs() <= slack,
                        "R = {radius}, angles ({a0}, {a1}), reaches ({k0}, {k1}): {got} against {want}"
                    );
                    read += 1;
                }
            }
        }
        assert_eq!(read, 3 * 4 * 6, "every row of the table read");
    }
}

/// **A box that reads a pole's side leaves every member's answer and
/// record** ([`pole_side`]): loops about
/// the north pole, their circles moving past it with one parameter.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pole_side_rows {
    use super::*;
    use core::f64::consts::{PI, TAU};
    use geom_core::Interval;
    use geom_core::k_stats::Bracket;

    /// An arc of the circle of angular radius `beta` whose rim passes
    /// `off + slope p` rad from the pole, tipped toward azimuth `about`,
    /// from `from` over `extent` of its turn, whose parameter zero is the
    /// pole's foot.
    #[derive(Clone, Copy, Debug)]
    struct Pose {
        beta: f64,
        off: f64,
        slope: f64,
        about: f64,
        from: f64,
        extent: f64,
    }

    fn arc<T: Decide>(p: T, pose: Pose) -> SphereArc<T> {
        let lit = T::from_f64;
        let o = Point3::new(T::zero(), T::zero(), T::zero());
        let alpha = lit(pose.beta - pose.off) - lit(pose.slope) * p;
        let (sin, cos) = (alpha.sin(), alpha.cos());
        let (ca, sa) = (lit(pose.about.cos()), lit(pose.about.sin()));
        let axis = Vec3::new(sin * ca, sin * sa, cos);
        let toward = Vec3::new(-(cos * ca), -(cos * sa), sin);
        let side = axis.cross(toward);
        let centre = o + axis * lit(pose.beta.cos());
        let rho = lit(pose.beta.sin());
        let spoke = |t: f64| toward * lit(t.cos()) + side * lit(t.sin());
        let tangent = |t: f64| side * lit(t.cos()) - toward * lit(t.sin());
        let (start, end) = (pose.from, pose.from + pose.extent);
        let one = geom_core::test_support::fixture_lever(T::one());
        let circle = geom::Circle::new(
            geom::Frame::new(centre, axis, spoke(start)),
            geom_core::Size::fixture(rho),
        );
        SphereArc {
            centre,
            axis,
            radius: rho,
            arm: one,
            start: centre + spoke(start) * rho,
            extent: Extent::between(T::zero(), lit(pose.extent)),
            forward: true,
            from: centre + spoke(start) * rho,
            depart: tangent(start),
            at: centre + spoke(end) * rho,
            arrive: tangent(end),
            reach_from: one,
            reach_at: one,
            carrier: geom::Curve3::Circle(circle),
            span: (T::zero(), lit(pose.extent)),
            vertices: None,
        }
    }

    fn read<T: Decide>(p: T, poses: &[Pose]) -> Option<Option<Sign>> {
        let arcs: Vec<_> = poses.iter().map(|&pose| arc(p, pose)).collect();
        let zero = Vec3::new(T::zero(), T::zero(), T::zero());
        let lp = SphereLoop {
            anchor: FaceAnchor {
                lever: arcs[0].from,
                offset: zero,
            },
            arcs,
            curvature: T::zero(),
            corners: T::zero(),
            vector_area: zero,
        };
        let o = Point3::new(T::zero(), T::zero(), T::zero());
        let z = Vec3::new(T::zero(), T::zero(), T::one());
        let one = geom_core::test_support::fixture_lever(T::one());
        pole_side(o, T::one(), one, z, &lp, Band::new(1e-9, 1e-8).unwrap()).ok()
    }

    #[test]
    fn pole_side_records_what_every_member_records() {
        let mut state = 0x1050_1005_u64;
        let mut next = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let mut pick = |of: &[f64]| of[usize::try_from(next() % of.len() as u64).unwrap()];
        let offs = [
            0.0, 0.0, 3e-10, -3e-10, 3e-9, -3e-9, 3e-8, -3e-8, 1e-3, -1e-3, 0.2, -0.2,
        ];
        let (mut answered, mut parted, mut wrong) = (0, 0, 0);
        let mut said = std::collections::BTreeMap::new();
        let mut shown = Vec::new();
        for k in 0..6000 {
            let beta = pick(&[0.3, 1.0, 1.4]);
            let pose = |pick: &mut dyn FnMut(&[f64]) -> f64, from: f64, extent: f64| Pose {
                beta,
                off: pick(&offs),
                slope: pick(&[0.0, 1.0, -1.0]),
                about: pick(&[0.0, 1.0, 2.5]),
                from,
                extent,
            };
            let poses: Vec<Pose> = if k % 2 == 0 {
                // One circle in one to four arcs, closed: a true loop.
                let n = pick(&[1.0, 2.0, 3.0, 4.0]);
                let whole = pose(&mut pick, pick_start(k), TAU);
                (0..n as usize)
                    .map(|i| Pose {
                        from: whole.from + TAU / n * i as f64,
                        extent: TAU / n,
                        ..whole
                    })
                    .collect()
            } else {
                // Arcs of circles that pass the pole apart, one of which
                // may hold it.
                (0..2 + k % 3)
                    .map(|_| {
                        let from = pick(&[-1.0, 0.5, -2.0]);
                        pose(&mut pick, from, 2.0)
                    })
                    .collect()
            };
            let half = pick(&[1e-10, 1e-9, 1e-8, 1e-6]);
            let bracket = Bracket::open();
            let got = read(Interval::from_bounds(-half, half), &poses);
            let log = bracket.finish();
            let (Some(got), true) = (got, log.escalations.is_empty()) else {
                continue;
            };
            answered += 1;
            *said.entry(format!("{got:?}")).or_insert(0) += 1;
            let (mut apart, mut other) = (false, false);
            for m in -4..=4 {
                let bracket = Bracket::open();
                let one = read(half * f64::from(m) / 4.0, &poses);
                let own = bracket.finish();
                other |= one != Some(got);
                apart |= own.verdicts != log.verdicts;
                if (other || apart) && shown.len() < 2 {
                    shown.push(format!("{poses:?} ±{half:e} at {m}: {got:?} {one:?}"));
                }
            }
            parted += usize::from(apart);
            wrong += usize::from(other);
        }
        eprintln!("pole_side: answered {answered} {said:?}, parted {parted}, wrong {wrong}");
        assert!(answered > 500, "answered {answered}");
        assert_eq!((wrong, parted), (0, 0), "{shown:?}");
    }

    /// **Which side `SphereFaceRead::PoleSide` records**: a forward circle
    /// whose left cap holds the pole records Negative, and its right one
    /// Positive ([`pole_side`]).
    #[test]
    fn a_pole_left_of_a_loop_records_negative() {
        for (off, want) in [(0.5, Sign::Negative), (-0.5, Sign::Positive)] {
            let pose = Pose {
                beta: 1.0,
                off,
                slope: 0.0,
                about: 0.0,
                from: 0.0,
                extent: TAU,
            };
            let axis = arc(0.0_f64, pose).axis;
            // The cap left of a forward circle is the one its axis points
            // into: the points within `beta` of the axis.
            let left = axis.z.acos() < pose.beta;
            assert_eq!(left, want == Sign::Negative);
            assert_eq!(read(0.0, &[pose]), Some(Some(want)), "left of it: {left}");
        }
    }

    fn pick_start(k: i32) -> f64 {
        [0.0, PI / 4.0, 1.0][usize::try_from(k / 2 % 3).unwrap()]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rim_member_rows {
    use super::{LengthLevel, LinearBoundary, Rim, RimArms, unanimous_rim_side};
    use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
    use geom_core::{Band, Decide, NonzeroSign, Tol};

    /// Two rims at a face's two levels, the upper about the band from the
    /// lower, each run either way.
    fn read<T: Decide>(p: T, ups: [bool; 2], level: Off, near: f64) -> Option<String> {
        let at = off(p, level);
        let edges = [T::zero(), at + T::from_f64(near)];
        let rims = [T::zero(), at]
            .into_iter()
            .zip(ups)
            .map(|(level, up)| Rim {
                d_u_sign: if up {
                    NonzeroSign::Positive
                } else {
                    NonzeroSign::Negative
                },
                dt: super::Extent::between(T::zero(), T::one()),
                level: LengthLevel(level),
            })
            .collect();
        let b = LinearBoundary {
            rims,
            levels: edges.into_iter().chain([at]).map(LengthLevel).collect(),
            arms: RimArms::lengths(T::one()),
            sides: Vec::new(),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let ends = super::RimLevel::extremes(&b.levels).ok()?;
        unanimous_rim_side(&b, ends, band)
            .ok()
            .map(|side| format!("{side:?}"))
    }

    /// **A box whose rims answer holds no member that answers otherwise or
    /// refuses**, as one did while a rim undecided at some members alone was
    /// passed over ([`geom_core::ladder::climb_agreeing`]).
    #[test]
    fn rims_read_over_a_box_are_read_so_at_every_member() {
        let eps = Tol::witness().eps();
        let mut draw = Draw(0x1050_9001);
        let mut tally = Tally::default();
        for _ in 0..20_000 {
            let ups = [(); 2].map(|()| draw.pick(&[true, false]));
            let level = (
                0.0,
                draw.pick(&[0.5, 5.0, 9.0, 9.9, 10.1, 11.0, 30.0]) * eps,
                draw.pick(&[0.0, 1.0]),
            );
            let near = draw.pick(&[0.0, 0.5, 0.9]) * eps;
            let half = draw.pick(&[0.05, 0.3, 1.0, 4.0]) * eps;
            trial(
                &mut tally,
                (half, Tol::witness()),
                |p| read(p, ups, level, near),
                |p| read(p, ups, level, near),
                || format!("{ups:?} {level:?} {near:e} ±{half:e}"),
            );
        }
        eprintln!("unanimous rims: {tally:?}");
        tally.answers_alike("unanimous_rim_side", 1000);
    }
}
