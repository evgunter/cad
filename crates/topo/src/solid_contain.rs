//! Trilean **point-in-solid** containment (F8): the ray design of
//! profile's 2-D machinery and the planar loop walk
//! ([`crate::containment::point_in_loop`]) promoted to 3-D.
//! Its consumers: the boolean's containment fallback for operands
//! whose boundaries do not intersect (the case §15.9 names), the
//! split-join's role resolution for a region its section cannot place
//! (`join.rs`), and the census's material test. Its crossing walk
//! ([`ray_crossings`]) is also the ray the side-at-infinity reader
//! ([`crate::side_reader`]) aims, and through it every reader of a
//! shell's role or a solid's orientation (that module's header names
//! them).
//!
//! # Method: a counted ray with the fixed schedule
//!
//! Cast a ray from `q` along a direction of the fixed schedule — the
//! same 16-member table of dyadic directions as the planar loop walk, and
//! literally the same const (`SCHEDULE`, read from
//! `containment`), used here as space directions
//! **directly**: this module normalizes the raw triple, where
//! the loop walk projects it into the loop's plane and skips the
//! near-parallel members. One table, two different sweeps — the
//! shared const buys the absence of drift between copies, not
//! agreement on a direction, and determinism is per site (a `const`
//! swept in a fixed order every run). The ray is crossed edge by edge
//! (D10, Booleans; [`ray_crossings`]): each line edge between two planar
//! faces whose planes it crosses is decided once, for both faces, and an
//! edge it passes within the band of meets it, half a crossing for each
//! face the edge bounds; a planar face of lines and circle arcs, each
//! decided clear of the ray with the faces it bounds, is crossed where the
//! turn of its loops says, and another
//! tests the hit against its loops on their edges' own carriers
//! (`point_in_loop_projected`); the curved kinds' arms below offer their
//! roots, and a cylinder face of rulings and circles clear of its edges
//! holds a root where the turn of its loops on an image of its wall
//! says. Each crossing counts `+1` leaving material
//! (`d·n > 0`) and `−1` entering it, crossings whose order the surfaces
//! do not show ([`OnSurfaces`]) are
//! summed, and the sign of the first nonzero running count is the side
//! of `q`: rising ⇒ the ray *exits* material first ⇒ `In`; falling ⇒
//! `Out`.
//!
//! **Why a signed count, not bare parity** (a documented deviation from
//! the plan's "ray parity" wording): parity is orientation-blind — on
//! a reverted (complement) operand it reports containment in the
//! *enclosed* region rather than in the body's actual material, and
//! the `A∖B ≡ A∩revert(B)` oracle (Problem 15.9) feeds reverted
//! operands through this very fallback. The signed count
//! answers "is `q` in the material?" uniformly for ordinary bodies,
//! multi-shell solids with voids, and complements; for an ordinary
//! embedded boundary it agrees with parity.
//!
//! **The faces a ray is counted over bound one embedded region.** The
//! count stops at the first boundary the ray leaves or enters, so the
//! faces of two solids that overlap, counted together, answer `Out` from
//! inside one where the ray enters the other first. A body of several
//! solids is asked solid by solid ([`BodyMaterial`]).
//!
//! # Grazing and the retry schedule
//!
//! Ray choices are never allowed to decide borderline geometry. A
//! boundary pre-pass reports `q` ON the solid's boundary as
//! [`SolidContainment::OnBoundary`] before any ray is cast: a face
//! holding `q` answers whatever an earlier face read, and the pass
//! refuses only where a face reads `q` in band and none holds it. Past
//! it, `q` is off every FACE by
//! more than the band's zero — but it may still be in band of a face's
//! CARRIER, where its foot lies outside the face. The schedule is walked
//! by [`crate::ray_walk::walk`], and each ray counts its crossings
//! ([`crate::ray_walk::Crossings::first_count_as`]): a crossing landing ON
//! a curved face's boundary or meeting its face tangentially before
//! the count turns, a tie between two faces that do not meet, a tangent
//! root, or a crossing at `q` grazes the ray; a ray within the band of a
//! vertex, or of a face at two of its edges (a wedge), reads nothing. A
//! ray that meets a cylinder or cone face whose region cannot be read
//! (`FaceGeo::PartialWall`, `FaceGeo::PartialCone`) ahead of `q`, within
//! the ball that holds the face, is blocked. On the plane arm, and at every crossing's advance and order,
//! an in-band margin is about the ray — how it runs against a carrier,
//! where it meets one, a hit near a face's loop however far from `q` —
//! and sets it aside. A ray parallel to a carrier within the band skips
//! that face only where `q` is definitely off the carrier, or (on a
//! plane) the face lies definitely beside the ray; otherwise it is set
//! aside too. When no ray decides, the refusal is the walk's: the first
//! limit that blocked a ray, else the first in-band reading, else
//! [`PointInSolidError::RayExhausted`].
//!
//! # What a query reads
//!
//! A selection of a solid that holds its body's face boxes
//! ([`crate::face_boxes`]) reads its faces near the point and near each
//! ray, and no other ([`QueryFaces`], whose doc says why the answer is the
//! same and which refusals go); every other selection reads all of its
//! faces. The boolean asks its operands so.
//!
//! # Predicates (all K-tagged through the Q1 funnel; meters, but for the
//! volume's sign, which is read against no length)
//!
//! - **`SolidPointRead::OnPlane`**: signed elevation of `q` off a
//!   face's carrier (boundary pre-pass; Zero ⇒ on the carrier ⇒ trim
//!   test). On a plane, an in-band elevation refuses only where `q`'s
//!   foot on the plane is not definitely outside the face: a point in
//!   band of a carrier far from its face is off that face.
//! - **`SolidPointRead::OnSphere`**: the same pre-pass question on a
//!   sphere face, the linearized radial residual `(|q − c|² − r²)/2r`
//!   (metres), and on a spheroid face the distance from above
//!   ([`to_spheroid`]).
//! - **`SolidPointRead::Denom`**: the parallel-ray gate, a length:
//!   `d·n` per planar face, and a wall's `|d⊥|` (the line × quadric
//!   door's `geom_brep::EdgeFacePose::AxisParallel`), each levered by how
//!   far from `q` the selection's ball reaches (`selection_ball`), so the
//!   margin is how far the ray rises off the plane, or drifts off its
//!   distance from the axis, over every length at which it could meet
//!   the face.
//!   Zero ⇒ the ray runs along the carrier: it skips the face where `q`
//!   is definitely off the carrier (`SolidPointRead::Clearance`) or,
//!   on a plane, the face lies definitely beside the ray
//!   (`SolidPointRead::Beside`); otherwise the ray is abandoned. The
//!   wall arm's outward sign at a root is read off the decided
//!   discriminant, never re-decided.
//! - **`SolidPointRead::Clearance`**: `|elev|`, the unsigned
//!   distance of `q` off a carrier a ray runs along within the band (a
//!   plane's elevation, a wall's linearized residual). Positive ⇒ the
//!   ray cannot reach the face; Zero ⇒ graze; in band ⇒ the ray is
//!   abandoned. Unsigned because the side is not the question: which
//!   side `q` is on decides nothing here.
//! - **`SolidPointRead::Beside`**: for a ray running along a planar
//!   face's carrier, the face's clearance off the plane through the ray
//!   normal to that carrier (the larger of its two sides'), over the
//!   hull of its outer loop. Positive ⇒ the ray passes beside the face.
//! - **`SolidPointRead::Advance`**: the crossing's advance `t`
//!   along the ray (Zero ⇒ crossing at `q` — graze, retry).
//! - **`SolidPointRead::ConePartialReach`**: a point's distance from a cone's
//!   apex against the ball an untrimmable cone face lies in (Positive ⇒
//!   that face cannot hold the point; anything else refuses or sets the
//!   ray aside).
//! - The in-face walk's rows are its own module's (`point_in_loop_*`
//!   for a loop of lines, `point_in_arc_loop_*` for a loop with arcs —
//!   [`crate::containment::point_in_loop`] lists them).
//! - **`SolidPointRead::Order`**: which of two crossings the ray makes
//!   first, each one's place read as a distance off the other's carrier
//!   ([`OnSurfaces`]), a one-sided test: not shown, the two are summed. And
//!   the gap of two along the ray, where they are a pair
//!   ([`RayHit::pair_as`]).
//! - **`geom_brep::EdgeFacePose::Disc`**: the ray/sphere discriminant, metered
//!   as a length (`disc / 2r`; `√disc` is the half-chord in metres).
//!   Zero ⇒ a tangent ray — graze, retry; Negative ⇒ definite miss.
//!   The outward sign at each root is read off the SAME decided
//!   discriminant (`d·(p − c)/r = ±√disc/r`), never re-decided.
//! - **`line_quadric_cone_{apex, apex_spread, across, lead, depth}`**:
//!   the line × cone door's rungs (`line_cone_roots`), the one reading
//!   of a line against a cone, read over the run of the ray's line
//!   inside the ball holding the face. A run that goes one way across the
//!   cone has one root there at most, parallel to a generator or not. A ray
//!   along a generator or a tangency grazes, retry; a run at
//!   the apex has one double root there, read as any root is; a definite
//!   miss is a miss.
//! - **`SolidPointRead::RayConeNappe`**: the hit's height over the apex along
//!   the axis, which says the nappe whose outward normal the hit is read
//!   by. Zero ⇒ the hit is at the apex, where the SURFACE (not merely
//!   the chart) is singular and no outward normal exists: the crossing
//!   is offered sideless, and grazes where it counts.
//! - **`RuledRegionRead`'s rows**: whether a cylinder or cone hit lies in
//!   the face, its region read from its edges ([`crate::ruled_region`]).
//! - **`SolidPointRead::RayConeIncidence`**: `d·n̂` at a cone hit, levered by the
//!   local radius — the cone's analogue of the plane arm's `denom`.
//! - **`geom_brep::LineQuadricRead::TorusDisc`**: the ray×torus QUARTIC's discriminant,
//!   metered over `(R + r)¹¹` (a length: for a monic quartic the
//!   discriminant is the squared product of root gaps), read exactly on
//!   the coefficients. Zero ⇒ a repeated root — graze, retry. Its two
//!   companions
//!   **`geom_brep::LineQuadricRead::TorusShape`** and **`geom_brep::LineQuadricRead::TorusDepth`** split the
//!   positive-discriminant case into four real roots and none; a Zero on
//!   either leaves the count uncertain, which this door never answers
//!   on. **`geom_brep::LineQuadricRead::TorusOdd`** selects the biquadratic closed form,
//!   **`geom_brep::LineQuadricRead::TorusSplitLead`** and **`geom_brep::LineQuadricRead::TorusSplit`** are
//!   the factorization's own certifications. A constructed root set
//!   that disagrees with the certified count
//!   ([`Unsettled::CountDisagrees`]) blocks the ray, carrying both
//!   counts ([`PointInSolidError::RootCountDisagrees`]).
//! - **`SolidPointRead::RayTorusTurn`**: the ray's elevation off the tube
//!   (`torus_elevation`, metres) at each place where the quartic turns.
//!   In band ⇒ a touch, graze, retry. The sides there are the count of
//!   crossings read on the surface; one unlike the ladder's blocks the
//!   ray in the same words.
//! - A torus face outside a closed group is read from its boundary
//!   edges by [`crate::torus_region`], under its own rows
//!   (`TorusRegionRead`).
//! - A cylinder or cone face is read from its boundary edges by
//!   [`crate::ruled_region`], under its own rows (`RuledRegionRead`),
//!   except a cylinder face held by the turn of its loops
//!   ([`wall_crosses_by_turn`], under `_winding`).
//!   One whose region cannot be read refuses only within a ball holding
//!   it: **`SolidPointRead::WallOutlineReach`** on a wall, **`SolidPointRead::ConePartialReach`**
//!   on a cone (a distance less a radius, metres).
//! - **`SolidPointRead::Vertex`**: a ray's distance from a vertex of
//!   an edge it is read against (metres); in band ⇒ a corner, Zero ⇒ a
//!   graze. **`SolidPointRead::Edge`**: the gap between the ray and a line
//!   edge's line (`census::line_passes`, `edge_gap::Reach::of_gap`). The ray
//!   meets the edge where **`SolidPointRead::EdgeSpan`**, how far each end of
//!   the edge stands off the ray's line, puts the closest point definitely
//!   inside the edge.
//!   **`SolidPointRead::Winding`**: the turn of a face's loops about
//!   the ray's hit (a planar face's, or a cylinder face's on an image of
//!   its wall), less `π`, levered by the reach; Positive ⇒ the hit is
//!   inside the face. Read through the unlogged door, as it is definite
//!   by construction.
//! - **`SolidPointRead::RootOffFace`**: how far a root of a ruled face's
//!   carrier lies past twice the ball that holds the face (metres). Positive ⇒
//!   the root is not on the face, and its trim is not read there
//!   ([`root_off_the_face`]). Asked of a ray's nearest point to a cone face's
//!   ball too: Positive ⇒ the ray misses the face, and the cone is not read.
//! - **`SideAtInfinityRead::Advance`**, **`_denom`**, **`_clearance`**,
//!   **`_beside`**, **`_order`**, **`_vertex`**, **`_edge`**,
//!   **`_edge_span`** and **`_winding`**: the planar rows above, as a ray aimed
//!   from beyond the selection decides them
//!   ([`crate::side_reader::AIMED_ROWS`]); the curved
//!   arms keep their own names.
//! - **The side at infinity** ([`crate::side_reader`], the one reader of
//!   a shell's role and of a solid's orientation) — consulted here only
//!   when a ray crosses NO boundary at all: `q` then sits on the
//!   at-infinity side, which is `Out` for a positively-oriented body
//!   and `In` for a complement ([`missed_side`]). A ray aimed from beyond
//!   the selection at a face, 10° off its normal, reads it off its count
//!   on the rows above; only where no
//!   face offers an aim that reads,
//!   **`SolidPointRead::AtInfinityEnclosure`**, the sign of the
//!   selection's volume, does.
//! - **`SolidPointRead::PastEveryReach`**: where the ray test has no arm for
//!   a face of the selection, or a spline face's trim does not read in
//!   its chart, how far `q` stands past the hull of every
//!   face's reach along a direction that turns with the body, less the
//!   sweep pad (metres); Positive ⇒ the side at infinity
//!   ([`past_every_reach`]). The same of a selection with a screw's wall,
//!   before any ray, along the way straight out from its axis
//!   ([`past_a_screws_faces`]). **`SolidPointRead::Axis`**: the offset from
//!   the faces' anchor, or from a screw's axis, to `q`, before it is read as
//!   one of those directions.

pub(crate) use crate::rows::RayRows;
use geom_core::SizedPass;
use geom_core::UnitVec3;
use geom_core::k_stats::{Undecided, Wanting, one_sided, undecided_in};
use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Real as _, Sign, Vec3};

use crate::body::Body;
use crate::chart_groups::ChartGroups;
use crate::containment::{
    Escalation, LoopContainment, PointInLoopError, SCHEDULE, point_in_loop_projected,
};
use crate::entity::{FaceKey, SolidKey};
use crate::face_normal::plane_desc_of;
use crate::ray_walk::{self, Crossings, RayFault};
use crate::read_as::AsStored;
use crate::side_reader::{SideUnread, side_at_infinity};
use crate::stands::Strict;
use crate::validate::decide;
pub(crate) use along::OnSurfaces;
use along::{Crossing, Run, Stretch};
use geom::cover::to_spheroid;
use geom_brep::PlaneDesc;
use geom_brep::curve_face::line_quadric::{
    ConeRoots, ConeWay, WallRoots, line_cone_roots, line_elliptic_roots, line_sphere_roots,
    line_spheroid_roots, line_wall_roots,
};
use geom_brep::roots::{RootRefusal, Unsettled};

use crate::chain_parity::{ChainSideUnread, Side};
use crate::pcurves::PIECE_VISITS;
use crate::region::RegionRefusal;
use crate::ruled_region::{RuledFaceRegion, ruled_face_region};
use crate::sphere_region::{SphereFaceRegion, sphere_face_region};
use crate::spheroid_region::{SpheroidFaceRegion, spheroid_face_region_as};
use crate::spline_region::none_within;
use crate::spline_trim::{ChartCells, Rect, Trim};
use crate::surface_group::surface_group;
use crate::torus_region::{TorusFaceRegion, torus_face_region};
use geom::Surface;
use geom_core::Tol;

geom_core::decisions! {
    /// Where a point lies against a solid.
    pub enum SolidPointRead {
        /// The question the scheduled rays read in turn
        /// ([`ray_walk::walk`]): which side of the selection's material a
        /// point off its boundary lies.
        Read,
        /// The point stands past every face.
        PastEveryReach,
        /// The point stands off the faces' anchor.
        Axis,
        /// Which side of a planar face's plane the point is on.
        OnPlane,
        /// The point is on a sphere face's carrier.
        OnSphere,
        /// The point is within a wall's outline.
        WallOutlineReach,
        /// A ray's meeting with a wall is a crossing.
        WallTurnTrue,
        /// The point is within a partial cone's reach.
        ConePartialReach,
        /// A ray's root on a face's carrier stands far off the face.
        RootOffFace,
        /// A ray's root is on the face's nappe.
        RayConeNappe,
        /// Which way a ray crosses a cone.
        RayConeIncidence,
        /// Which side of a torus a ray is on where its distance off the
        /// tube turns.
        RayTorusTurn,
        /// A crossing is ahead along the ray.
        Advance,
        /// The ray crosses a face's plane.
        Denom,
        /// The ray stands clear of a face's boundary.
        Clearance,
        /// A face lies to one side of the ray.
        Beside,
        /// Which of two crossings comes first.
        Order,
        /// The ray meets a vertex.
        Vertex,
        /// The ray meets an edge.
        Edge,
        /// The ray meets an edge within its span.
        EdgeSpan,
        /// Which way the boundary winds about the ray.
        Winding,
        /// An edge the ray meets stands for the crossing.
        MetEdgeRepresents,
        /// An edge the ray meets is within reach.
        MetEdgeReaches,
        /// Which side of the boundary infinity is on.
        AtInfinityEnclosure,
    }
}

/// The trilean answer: is `q` in the solid's **material**?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolidContainment {
    /// Strictly inside the material.
    In,
    /// Strictly outside.
    Out,
    /// On the boundary (within the band).
    OnBoundary,
}

impl SolidContainment {
    /// The answer as the sign the record holds it under
    /// (`SolidPointRead::Read`): a side's as a ray records it
    /// ([`Strict::sign`]), and zero on the boundary.
    const fn sign(self) -> Sign {
        match self {
            Self::In => Strict::In.sign(),
            Self::Out => Strict::Out.sign(),
            Self::OnBoundary => Sign::Zero,
        }
    }
}

/// The note a refusal ends on where the kernel's own arithmetic, not
/// the geometry, came apart ([`PointInSolidError::RootCountDisagrees`]):
/// every door that renders it ends on this.
pub(crate) const KERNEL_BUG_NOTE: &str = "this may indicate a kernel bug worth reporting";

/// Typed failure of [`point_in_solid`].
#[derive(Clone, Debug, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(PointInSolidErrorKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum PointInSolidError {
    /// A predicate escalated (in-band margin).
    Escalated {
        /// The face being tested.
        face: FaceKey,
        /// The escalation diagnostics (named predicate inside).
        diag: Indeterminate,
    },
    /// No schedule ray settled — each grazed or gave nothing to read —
    /// for a point the boundary pre-pass placed off every face
    /// ([`crate::ray_walk::NoRaySettled`]).
    RayExhausted,
    /// The at-infinity orientation probe found a zero signed volume,
    /// its certified enclosure zero at both ends — the body bounds no
    /// material to be inside of.
    ZeroVolumeBody,
    /// A body read as given ([`SolidFaces::read_as_given`]) holds the side at
    /// infinity in its material: a ray that met none of its boundary
    /// left the point in it. A body a caller hands in bounds its
    /// material from outside, so it is inside-out. A complement the
    /// kernel builds for itself is not read as given, and answers `In`
    /// there.
    InsideOut,
    /// A curved face's region reading ([`crate::region`]) left the point
    /// unplaced: no path of its walk settled against the face's whole
    /// boundary ([`crate::ray_walk::NoRaySettled`]), or an ellipse arc's
    /// own reading did not place it (`region::circle_edge_hit`).
    RegionRayExhausted {
        /// The face whose region was walked.
        face: FaceKey,
    },
    /// An in-plane loop test failed (nested typed error).
    Loop(PointInLoopError),
    /// A face is not walkable, or an entity it names is lost — an
    /// arena claim about a body that is BROKEN.
    ///
    /// A healthy face whose surface KIND this door has no arm for is
    /// [`Self::KindUnsupported`], never this: the two answers are
    /// about different things, and reporting a cone as corruption
    /// sends a reader to look for damage that is not there.
    CorruptFace {
        /// The face.
        face: FaceKey,
    },
    /// A healthy face whose surface KIND has no arm in the
    /// CONTAINMENT door.
    ///
    /// `point_in_solid` is ray-parity against each face of the body
    /// being classified against, so it needs a ray×surface crossing
    /// count per kind: `Plane` (its in-face walk), `Cylinder` and `Cone`
    /// (a face's region, [`crate::ruled_region`]), `Sphere` (a closed
    /// group, or a trimmed face whose every edge is a certified circle
    /// or spline arc, [`crate::sphere_region`]), `Spheroid` (as a sphere,
    /// its edges conics, [`crate::spheroid_region`]) and `Torus` (a closed group, or a
    /// face's region, [`crate::torus_region`]) have one; `Nurbs` and
    /// `Approx` do not.
    ///
    /// **Why the kind still matters here.** The operand gate is
    /// pair-scoped — a face whose box clears the other operand cannot
    /// enter a crossing, so it does not gate the operation — but
    /// containment asks a different question: a ray from the query
    /// point crosses the WHOLE boundary, and a face out of reach of the
    /// cut is not out of reach of the ray. The one box this door reads
    /// is the hull of every face's reach: a point definitely past it
    /// takes the side at infinity without crossing a face. Any other
    /// point meets this refusal, so an operation the gate admits can
    /// still meet it downstream, and that boundary is the honest one
    /// until the kind has a containment arm. Issue 1011 has landed
    /// whole — the ray×cone quadratic and the ray×torus quartic with
    /// its certified root count, each root read against the face's
    /// region — and what this variant now carries is the spline kinds.
    KindUnsupported {
        /// The face.
        face: FaceKey,
        /// Its kind — the row the arm is missing for.
        kind: geom::SurfaceKind,
    },
    /// A face has no surface yet ([`crate::SurfaceMiss::Pending`]): the
    /// body is mid-construction, and a ray has nothing to cross there.
    PendingFace {
        /// The face.
        face: FaceKey,
    },
    /// The at-infinity side is read at a dual's base on the body copied
    /// out, and the base refused the copy
    /// ([`crate::props::MassPropsError::BaseUncopied`]): at a dual no copy
    /// is no side.
    BaseUncopied {
        /// The selection's first face.
        face: FaceKey,
        /// Why the base refused the copy.
        source: Box<crate::copy_out::CopyOutError>,
    },
    /// The at-infinity side could be read neither off the sign of the
    /// body's signed volume, which the props lane did not certify, nor
    /// off a ray aimed at one of its planar faces.
    ///
    /// Consulted only when a schedule ray crosses NO boundary at all —
    /// `q` then sits on the at-infinity side, and which side that IS
    /// depends on the body's orientation. A body whose volume's sign the
    /// props lane cannot certify (a face outside the closed-form inventory
    /// at a scalar with no quadrature lane, or a quadrature whose bracket
    /// still straddles zero at the last round its budget runs), and none of
    /// whose aimed rays decides without reading in band, leaves that
    /// question unanswerable along that ray; where no ray of the schedule
    /// decides, this says so rather than reporting a HEALTHY body as
    /// broken. A body with no planar face offers no ray to aim.
    VolumeUncertified,
    /// A `Sphere` or `Spheroid` face that is not closed on its own surface
    /// and has a boundary edge the region reading cannot read: on a sphere,
    /// one that is neither a circle nor a spline arc; on a spheroid, one
    /// that is no conic.
    ///
    /// A trimmed sphere face is read from its boundary arcs
    /// ([`crate::sphere_region`]), a circle's or a spline's, the curves a
    /// sphere carries. An edge on a line, an ellipse or a spiric lies on
    /// no sphere, and an edge with no certified carrier that is no
    /// placeholder ([`crate::null::is_placeholder`]) is a gap in the
    /// boundary: neither has a crossing to read.
    PartialSphereFace {
        /// The sphere or spheroid face whose outline the region reading
        /// cannot cross.
        face: FaceKey,
    },
    /// A `Cone` face whose region cannot be read
    /// ([`crate::ruled_region::ruled_face_region`]'s `None`): a boundary
    /// edge that is not a line, a circle, an ellipse or a spline (the
    /// parabola or hyperbola a plane parallel to a generator leaves is
    /// carried on one), or one with no certified carrier between two
    /// points.
    ///
    /// The point-in-solid door refuses it only where such a face could
    /// decide the answer: the point on that cone within reach of the
    /// face, or a ray of the schedule meeting the cone definitely ahead
    /// of the point and within reach of the face, where no other ray
    /// settled.
    PartialConeFace {
        /// The cone face neither class expresses.
        face: FaceKey,
    },
    /// A `Torus` face outside a closed group with a boundary edge that
    /// lies in no plane — a spline — or with no certified carrier between
    /// two points.
    ///
    /// A torus face is read from its boundary edges
    /// ([`crate::torus_region`]): every edge a torus carries at rest (a
    /// parallel, a meridian, a Villarceau circle, a spiric oval's arc)
    /// lies in a plane, and every crossing of a path with it is the root
    /// of a first harmonic. An edge in no plane has no such crossing here.
    PartialTorusFace {
        /// The torus face whose boundary the region cannot read.
        face: FaceKey,
    },
    /// A spline face whose trim in its chart cannot be read
    /// ([`crate::spline_trim::Trim::of`]'s `None`): a loop whose chain is
    /// not read past its placeholders, a chart closed in a channel with no
    /// period read, a ring with no place in its outer loop's cover, or a
    /// chart that does not cut to Bézier cells.
    PartialSplineFace {
        /// The spline face whose trim the ray test cannot read.
        face: FaceKey,
    },
    /// A ray's hit on a `Plane` face could land inside it, and the face
    /// is bounded by a spiric (a plane's section of a torus) or spline
    /// edge the in-face walk could not read at the hit.
    ///
    /// The walk crosses every boundary edge on its own carrier: a line
    /// where its end vertices straddle the ray, a circle or an ellipse
    /// at the roots of its quadratic inside the arc's window, a spiric or
    /// a spline piece by piece. This is where a spiric's or spline's
    /// pieces ran out of depth or budget before placing the hit.
    ///
    /// Its own arm rather than [`Self::Loop`], because this door names
    /// the FACE a probe met, as its curved-face siblings do, and the
    /// census and the shell witness read it with them as a face kind
    /// the door does not serve rather than as a point too close to call.
    EdgeCarrierUnsupported {
        /// The face whose outline the walk cannot read: a planar face's
        /// loop walk, or a torus face's boundary reading of an oval arc.
        face: FaceKey,
        /// The loop, and the edge whose reading ran out.
        cause: crate::Uncrossable,
    },
    /// Every test ray that could settle met a curved face where it
    /// crosses a spline edge of the face's boundary at a crossing the
    /// kernel could not place along the edge for every point it could
    /// stand at ([`geom_brep::roots::Unsettled::Reach`]: no reach bounded,
    /// or one that held the span's end, a crease or another root): which
    /// side of the edge the ray passes there is not decided. Unsettled,
    /// as `Unsettled::Reach` is: no margin, and the band may move it.
    SplineCrossingUnread {
        /// The curved face whose boundary the ray crossed.
        face: FaceKey,
        /// The edge's loop.
        r#loop: crate::entity::LoopKey,
        /// The spline edge.
        edge: crate::entity::EdgeKey,
    },
    /// A ray's hit on a `Cylinder` wall face could land inside it, and
    /// the face's region cannot be read
    /// ([`crate::ruled_region::ruled_face_region`]'s `None`): a boundary
    /// edge that is not a line, a circle, an ellipse or a spline, or one
    /// with no certified carrier between two points.
    ///
    /// Confined the way [`Self::PartialConeFace`] is: a hit definitely
    /// outside a ball holding the face is a miss ([`FaceGeo::PartialWall`]),
    /// and only a hit the face could actually contain refuses.
    WallOutlineUnsupported {
        /// The cylinder wall face whose outline the walk cannot read.
        face: FaceKey,
    },
    /// A test ray met a `Torus` face where the crossings built from its
    /// quartic disagree in number with the count the quartic's signs
    /// certify ([`Unsettled::CountDisagrees`]). The certified count is
    /// the quartic's own (its signs are read exactly where its
    /// coefficients' digits allow, and escalate where they do not), so
    /// a disagreement is the factorization's own rounding building the
    /// wrong number of roots: a kernel defect. Another ray's quartic is
    /// another computation, so it blocks this ray only.
    RootCountDisagrees {
        /// The torus face.
        face: FaceKey,
        /// The count the sign ladder certified.
        certified: usize,
        /// The count the factorization built, or the surface's own at the
        /// quartic's turns.
        constructed: usize,
    },
    /// [`point_in_solid_of`] was asked about a solid the body does not
    /// hold — an arena claim, like [`Self::CorruptFace`].
    NoSuchSolid {
        /// The key that did not resolve.
        solid: SolidKey,
    },
}

/// [`PointInSolidError::INSIDE_OUT_RECOURSE`], as a literal so a refusal
/// spelled as one `&'static str` can end in it.
macro_rules! inside_out_recourse {
    () => {
        "build it with its faces pointing outward, or revert it"
    };
}
pub(crate) use inside_out_recourse;

impl ray_walk::AttemptRefusal for PointInSolidError {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        ray_walk::ending_of(self.refusal())
    }
}

impl PointInSolidError {
    /// **What a solid read inside-out is owed**, whichever reader found
    /// its material holding the side at infinity: this door
    /// ([`Self::InsideOut`]), the Boolean's per-solid read of an operand
    /// ([`crate::ValidationError::SliverInsideOut`]), or the finish's
    /// check 7 and check 10 ([`crate::ValidationError::NegativeVolume`]). The
    /// lever is the solid's orientation, so every such refusal ends in it.
    pub const INSIDE_OUT_RECOURSE: &'static str = inside_out_recourse!();

    /// Is this refusal **inconclusive about the one point asked**, so
    /// that another point can still decide: a reading about where the
    /// point stands ([`Self::in_band`]), a limit the door met near it
    /// ([`Self::confined`]), or a side that neither the volume nor an
    /// aimed ray could read for the point's rays that met nothing
    /// ([`Self::sideless`]) — another point's rays may meet the boundary.
    /// Every other refusal is about a body — a face kind with no arm, a
    /// corrupt face — and answers the same at any point.
    pub(crate) fn inconclusive(&self) -> bool {
        self.in_band() || self.confined() || self.sideless()
    }

    /// What this refusal is to a ladder over several points
    /// ([`geom_core::ladder::Refusal`]), derived from the partition above,
    /// the type's one classification: a reading in band is ranked by its
    /// margin where it carries one; a spline crossing the kernel could
    /// not place is unsettled, as `geom_brep::roots::Unsettled::Reach`
    /// stands; a limit the door met near the point, or a side no ray could
    /// read, is a limit; and every refusal that is
    /// not [`Self::inconclusive`] answers the same at any point (a face
    /// kind with no arm, a corrupt or inside-out body, a solid that is
    /// not there), so a ladder over points reading it again gains
    /// nothing: it aborts ([`geom_core::ladder::Aborts`]). A refused copy
    /// at a dual ([`Self::BaseUncopied`]) stands as the copy's own refusal
    /// stands, read by the validator's one reading of it
    /// (`validate::classify_mass_props`).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`], for a refusal of the whole query.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        if let Self::BaseUncopied { source, .. } = self {
            return crate::validate::classify_mass_props(
                &crate::props::MassPropsError::BaseUncopied {
                    source: source.clone(),
                },
                // reads-at: at_rest — the validator's reading of a refused copy is at rest
                geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::AtRest),
            )
            .standing;
        }
        if matches!(self, Self::SplineCrossingUnread { .. }) {
            // As `geom_brep::roots::Unsettled::Reach` stands.
            return Ok(Refusal::Unsettled);
        }
        if self.in_band() {
            match self {
                Self::Escalated { diag, .. } => Ok(Refusal::Margin(*diag)),
                Self::Loop(e) => e.refusal(),
                _ => Ok(Refusal::InBand),
            }
        } else if self.confined() || self.sideless() {
            Ok(Refusal::Limit)
        } else {
            Err(Aborts)
        }
    }

    /// A ray of the point's that met nothing, whose side neither the
    /// solid's volume nor a ray aimed at its boundary could read
    /// (`VolumeUncertified`, `ZeroVolumeBody`).
    /// The walk reaches it only through such a ray, and refuses on it
    /// only where no ray settled; an empty selection's `ZeroVolumeBody`
    /// answers the same at every point, which a ladder trying the next
    /// witness only reads again. A refused copy at a dual
    /// ([`Self::BaseUncopied`]) is not sideless: it is about the whole
    /// body, the same at every point and every ray, so a ray walk takes it
    /// as fatal ([`as_ray_fault`]).
    pub(crate) fn sideless(&self) -> bool {
        matches!(self, Self::VolumeUncertified | Self::ZeroVolumeBody)
    }

    /// An in-band reading (`Escalated`, `Loop(Escalated)`), or a
    /// schedule no ray or path of which settled (`RayExhausted`,
    /// `RegionRayExhausted`, `Loop(RayExhausted)`).
    pub(crate) fn in_band(&self) -> bool {
        matches!(
            self,
            Self::Escalated { .. }
                | Self::RayExhausted
                | Self::RegionRayExhausted { .. }
                | Self::Loop(
                    PointInLoopError::Escalated { .. } | PointInLoopError::RayExhausted { .. }
                )
        )
    }

    /// Whether this is a face the ray test cannot cross: its kind has no
    /// arm, or its spline's trim does not read. Of such a face only a
    /// point past the whole selection's reach is placed ([`past_reach`]).
    fn is_uncrossed_face(&self) -> bool {
        matches!(
            self,
            Self::KindUnsupported { .. } | Self::PartialSplineFace { .. }
        )
    }

    /// A face or edge the door cannot read, refused only where it could
    /// decide the answer: the point on or near it, or a test ray that
    /// definitely met it where no ray settled; or a ray whose quartic
    /// against a torus face the kernel read wrong.
    pub(crate) fn confined(&self) -> bool {
        matches!(
            self,
            Self::PartialConeFace { .. }
                | Self::EdgeCarrierUnsupported { .. }
                | Self::SplineCrossingUnread { .. }
                | Self::WallOutlineUnsupported { .. }
                | Self::RootCountDisagrees { .. }
        )
    }

    /// The refusal in one clause — the short form of the sentence
    /// `Display` renders with its recourse, and the one vocabulary a
    /// consumer that carries a `&'static str` reads (the census's
    /// containment arm names the witness it could not decide with it).
    pub fn summary(&self) -> &'static str {
        match self {
            Self::Escalated { .. } => {
                "the material witness escalated in band at the instance's boundary — \
                 undecided at this ε"
            }
            Self::RayExhausted => {
                "no schedule ray from the material witness settled its side of the \
                 instance's boundary: each grazed it or could not be read — undecided"
            }
            Self::ZeroVolumeBody => {
                "the instance's signed volume is (near-)zero — no material side at \
                 infinity to classify against"
            }
            Self::InsideOut => {
                "the instance is inside-out: its material holds the side at infinity"
            }
            Self::RegionRayExhausted { .. } => {
                "no path of a curved face's region walk at the instance's boundary \
                 settled: each grazed it or could not be read — undecided"
            }
            Self::Loop(_) => "the in-plane region walk at the instance's boundary refused",
            Self::CorruptFace { .. } => {
                "a face of the instance is not walkable, or an entity it names is lost"
            }
            Self::KindUnsupported { .. } => {
                "the instance carries a face kind the point-in-solid door does not serve \
                 yet, so its material cannot be probed"
            }
            Self::PendingFace { .. } => {
                "a face of the instance has no surface yet, so its material cannot be probed"
            }
            Self::BaseUncopied { .. } => {
                "the instance's at-infinity side is read at its base scalar on its copy, \
                 which the base refused"
            }
            Self::VolumeUncertified => {
                "the instance's at-infinity side could not be read — the sign of its \
                 signed volume is uncertified, and no ray aimed at a flat face of it \
                 decided"
            }
            Self::PartialSphereFace { .. }
            | Self::PartialConeFace { .. }
            | Self::PartialTorusFace { .. }
            | Self::PartialSplineFace { .. } => {
                "the instance carries a curved face outside the point-in-solid door's \
                 chart classes, so its material cannot be probed"
            }
            Self::EdgeCarrierUnsupported { .. } => {
                "a probe ray from the material witness met a flat face bounded by a \
                 spline or torus-section edge, whose outline cannot be crossed exactly"
            }
            Self::SplineCrossingUnread { .. } => {
                "a probe ray from the material witness crossed a spline edge of a curved \
                 face where the kernel could not place the crossing along the edge"
            }
            Self::WallOutlineUnsupported { .. } => {
                "a probe ray from the material witness met a cylinder wall edged by a \
                 curve the test cannot read, so the hit cannot be placed on it exactly"
            }
            Self::RootCountDisagrees { .. } => {
                "a probe ray from the material witness met a torus face where the kernel's \
                 count of its crossings came apart"
            }
            Self::NoSuchSolid { .. } => "the instance's solid key does not resolve",
        }
    }
}

impl From<PointInLoopError> for PointInSolidError {
    fn from(e: PointInLoopError) -> Self {
        Self::Loop(e)
    }
}

impl PointInSolidError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            // The escalation names no decision, so it ends as the
            // containment door ends the same escalation
            // (`ContainError::Escalated` with no decision).
            Self::Escalated { diag, .. } => write!(
                f,
                "cannot tell what is inside the solid: {}",
                geom_brep::recourse::undecided_at(
                    diag,
                    crate::contain::placement_subject(None),
                    at.map(|at| crate::contain::placement_ending(
                        None,
                        Escalation::Margin,
                        diag,
                        at
                    )),
                )
            ),
            Self::RayExhausted => write!(
                f,
                "cannot tell what is inside the solid: {}",
                ray_walk::NoRaySettled
            ),
            Self::RegionRayExhausted { .. } => write!(
                f,
                concat!(
                    "cannot tell what is inside the solid: ",
                    geom_core::undecided!(
                        "whether the point lies in one of its curved faces",
                        payload
                    )
                ),
                ray_walk::NoRaySettled
            ),
            // This sentence reaches a user verbatim (`BooleanError::Containment`),
            // so the walk's refusal is read in words, not by its loop's key.
            Self::Loop(e) => {
                write!(f, "cannot tell what is inside the solid: ")?;
                e.write_unnamed(f, at, "one of its faces")
            }
            Self::ZeroVolumeBody => write!(
                f,
                "cannot tell what is inside the solid: it encloses no measurable volume"
            ),
            Self::InsideOut => write!(
                f,
                "the solid is inside-out: a test ray from the point met none of its \
                 boundary and left the point in its material, so its faces point into \
                 it. Recourse: {}",
                Self::INSIDE_OUT_RECOURSE
            ),
            Self::CorruptFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its faces is broken (it \
                 cannot be walked, or names something that is gone)"
            ),
            Self::KindUnsupported { kind, .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its faces is a {} \
                 surface, which the inside/outside test has no way yet to cross. The \
                 solid itself is fine. Recourse: build the solid so no {} face bounds it",
                kind.word(),
                kind.word()
            ),
            Self::PendingFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its faces has no surface \
                 yet. Recourse: describe every face's surface first"
            ),
            Self::BaseUncopied { source, .. } => write!(
                f,
                "cannot tell what is inside the solid: {}",
                geom_brep::recourse::read_at(
                    &crate::props::MassPropsError::BaseUncopied {
                        source: source.clone()
                    },
                    at
                )
            ),
            Self::VolumeUncertified => write!(
                f,
                "cannot tell what is inside the solid: a test ray from the point met \
                 none of its boundary, and neither its volume, whose sign could not be \
                 certified, nor a ray aimed at a flat face said which side that leaves; no \
                 other ray settled it. The solid itself is fine. Recourse: test a point \
                 whose rays meet the boundary"
            ),
            Self::PartialSphereFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its sphere or spheroid \
                 faces has an outline the inside/outside test cannot read. The solid itself \
                 is fine. Recourse: bound the face only with edges that lie on its surface \
                 — the circles and curves other solids cut it in; a derivative (sensitivity) \
                 read takes its circle edges alone"
            ),
            Self::PartialConeFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its cone faces has an \
                 outline the inside/outside test cannot read. The solid itself is fine. \
                 Recourse: bound the cone face with straight lines through its apex, \
                 circles about its axis, or curves where another surface cuts it"
            ),
            Self::PartialTorusFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its torus faces has an \
                 outline the inside/outside test cannot read. The solid itself is fine. \
                 Recourse: bound the torus face with plane sections of the tube \
                 (circles, or the ovals a plane parallel to its axis cuts) rather than \
                 a spline, or let its faces together cover the whole torus"
            ),
            Self::PartialSplineFace { .. } => write!(
                f,
                "cannot tell what is inside the solid: one of its spline faces has a \
                 trim the inside/outside test cannot read in the face's chart. The solid \
                 itself is fine. Recourse: bound the spline face with edges whose images \
                 in its chart close up, or split a face that wraps its chart into faces \
                 that do not"
            ),
            Self::EdgeCarrierUnsupported { cause, .. } => write!(
                f,
                "cannot tell what is inside the solid: the point, or where a test ray \
                 from it met the boundary, lies on a flat face bounded by a {} edge, \
                 within reach of that edge, which cannot be crossed exactly. The solid \
                 itself is fine. Recourse: test a point farther from that face",
                cause.carrier.word()
            ),
            Self::SplineCrossingUnread { .. } => write!(
                f,
                "cannot tell what is inside the solid: every test ray that could settle \
                 crossed a spline edge of a curved face where the kernel could not place \
                 the crossing along the edge, so which side of the edge the ray passes is \
                 not decided. The solid itself is fine. Recourse: test a \
                 point farther from that edge"
            ),
            Self::WallOutlineUnsupported { .. } => write!(
                f,
                "cannot tell what is inside the solid: the point, or where a test ray \
                 from it met the boundary, lies where a cylinder wall with an edge the \
                 test cannot read could hold it. The solid itself is fine. Recourse: \
                 test a point farther from that wall"
            ),
            Self::RootCountDisagrees {
                certified,
                constructed,
                ..
            } => write!(
                f,
                "cannot tell what is inside the solid: a test ray met one of its torus faces \
                 where the crossings built from the ray's equation ({constructed}) disagree \
                 with the count its signs certify ({certified}), and no other ray settled. \
                 The solid itself is fine. Recourse: test a point farther from that face; \
                 {KERNEL_BUG_NOTE}"
            ),
            Self::NoSuchSolid { .. } => write!(
                f,
                "cannot tell what is inside the solid: the body holds no such solid"
            ),
        }
    }
}

geom_brep::ended_by_write!(PointInSolidError);

impl std::error::Error for PointInSolidError {}

/// A face's resolved query geometry: the planar datum, or a curved
/// face's carrier with what reads a point on it — a closed group's
/// representative, or the face's own region read from its boundary.
///
/// **Orientation (S10)**: every arm's outward direction is the chart's
/// with the face's sense folded in. The plane arm carries it in the
/// normal itself (there is a vector to fold it into); the curved arms have
/// no stored normal, so their outward sign is taken at each ray hit, and
/// the sense folded in there ([`root_outward`]). Only the material-side
/// signs need it:
/// the boundary pre-pass compares residuals against Zero, orientation-free,
/// and a region reads the sense itself.
pub(crate) enum FaceGeo<T: geom_core::Real> {
    /// A planar face: a point on it and its OUTWARD normal.
    Plane(PlaneDesc<T>),
    /// A cylinder wall face: the ray/wall quadratic's roots, each tested
    /// against the face's own region, read from its boundary edges
    /// ([`crate::ruled_region`]). Per face, like [`FaceGeo::SpherePatch`].
    Cylinder {
        /// The wall's axis line.
        axis: geom::Line<T>,
        radius: T,
        /// The face's region on the wall.
        region: RuledFaceRegion<T>,
        /// A ball holding the face ([`ruled_ball`]).
        ball: geom_brep::ExtentBall<T>,
    },
    /// An elliptic cylinder's face: the ray against the wall's own
    /// quadratic, each root tested against the face's region, read on the
    /// wall's round image ([`crate::ruled_region`]).
    EllipticCylinder {
        /// The wall's frame.
        frame: geom::Frame<T>,
        /// Its section's semi-axes.
        section: geom::SectionAxes<T>,
        /// The face's region on the wall.
        region: RuledFaceRegion<T>,
        /// A ball holding the face ([`ruled_ball`]).
        ball: geom_brep::ExtentBall<T>,
    },
    /// A CLOSED sphere wall (M5 PR 9c): the faces sharing this sphere
    /// surface together cover the whole chart, so there is no chart
    /// trim to carry — membership on the surface IS membership in the
    /// face group. Closure is decided structurally at resolution time
    /// ([`closed_sphere_group`]), and every arm acts only for the
    /// group's REPRESENTATIVE face so one sphere contributes exactly
    /// one crossing pair per ray (a per-face arm would fold the same
    /// root twice and tie itself into a permanent graze). The group bounds
    /// one material region, so its members share a sense, a tier-3
    /// obligation that is not re-checked here (at a dual,
    /// [`crate::OverBase`]'s "A tier-3 premise at a dual").
    Sphere {
        /// The surface.
        globe: Globe<T>,
        /// The group's representative — the first face of the
        /// selection, in the selection's order, carrying this surface.
        /// Arms no-op on every other member.
        representative: FaceKey,
    },
    /// A cone face: the ray/double-cone quadratic's roots, each tested
    /// against the face's own region, read from its boundary edges
    /// ([`crate::ruled_region`]), which places a root on the mirror nappe
    /// outside it. Per face, like [`FaceGeo::SpherePatch`].
    Cone {
        /// The axis line from the apex, where the surface has no tangent
        /// plane; the opening nappe opens along its unit direction.
        axis: geom::Line<T>,
        /// The slope of the generators off the axis.
        slope: geom::ConeSlope<T>,
        /// The face's region on the cone.
        region: RuledFaceRegion<T>,
        /// A ball holding the face ([`ruled_ball`]).
        ball: geom_brep::ExtentBall<T>,
        /// The face's orientation sense (S10), applied to the sign
        /// derived from the chart normal.
        sense: geom_brep::FaceSense,
    },
    /// A TRIMMED sphere or spheroid face: the same quadratic as
    /// [`FaceGeo::Sphere`], with each root tested against the face's own
    /// region, read from its boundary arcs
    /// ([`crate::sphere_region`], [`crate::spheroid_region`]). Unlike the closed group this arm IS
    /// per face: a trimmed face carries its own region, so two faces of
    /// one sphere surface contribute different crossings and no
    /// representative stands in for the rest.
    SpherePatch {
        /// The surface.
        globe: Globe<T>,
        /// The face's region on it.
        region: GlobeRegion<T>,
    },
    /// A CLOSED torus group: the faces sharing this torus surface
    /// together cover the whole torus, as [`FaceGeo::Sphere`]'s do the
    /// sphere, and the arms act for the representative alone so one torus
    /// contributes one crossing per root ([`torus_closed_group`]).
    Torus {
        /// The axis of revolution through the torus centre, in the tube's
        /// midplane; its direction unit.
        axis: geom::Line<T>,
        /// The major radius `R` (centre to tube centre).
        major_radius: T,
        /// The minor radius `r` (the tube), `R > r` by the ring-torus
        /// convention tier-3 check 1 enforces at rest (at a dual, [`crate::OverBase`]'s "A tier-3
        /// premise at a dual").
        minor_radius: T,
        /// The group's first face in the selection's order. Arms no-op
        /// on every other member.
        representative: FaceKey,
    },
    /// A torus face outside a closed group: the same ray/torus quartic as
    /// [`FaceGeo::Torus`], with each root tested against the face's own
    /// region, read from its boundary edges ([`crate::torus_region`]).
    /// Like [`FaceGeo::SpherePatch`] this arm is per face.
    TorusPatch {
        /// The axis of revolution through the torus centre, its direction
        /// unit.
        axis: geom::Line<T>,
        /// The major radius.
        major_radius: T,
        /// The minor radius.
        minor_radius: T,
        /// The face's region on the torus.
        region: TorusFaceRegion<T>,
    },
    /// A spline face, its chart a NURBS surface's or an approximating
    /// surface's fit (the chart every spline door reads it on): the line
    /// × spline patch arm's crossings
    /// ([`geom_brep::curve_face::line_patch`], through
    /// [`geom_brep::curve_face::cross()`]), each cell's rectangle placed
    /// against the face's trim in its chart ([`Trim::place`]). Per face,
    /// like [`FaceGeo::SpherePatch`].
    Spline {
        /// The face's surface, which the crossing reading reads.
        surface: Surface<T>,
        /// The chart's Bézier cells on its value channel, which meter the
        /// trim's reading.
        cells: ChartCells<T::Value>,
        /// The face's trim in its chart.
        trim: Trim<T::Value>,
        /// The face's orientation sense (S10), applied to the crossing's
        /// incidence on the chart's `S_u × S_v`.
        sense: geom_brep::FaceSense,
    },
    /// A cone face whose region this door cannot read
    /// ([`crate::ruled_region::ruled_face_region`]'s `None`: an edge that
    /// is not a line, a circle, an ellipse or a spline). A query refuses
    /// only where that region could matter: `q` on the double cone within the
    /// face's apex ball, or a ray that may meet the cone ahead within it
    /// — the sweep then tries the next ray, and the query refuses
    /// `PartialConeFace` only when every ray does ([`partial_ball`]).
    PartialCone {
        /// The axis line from the apex, its direction unit.
        axis: geom::Line<T>,
        /// The slope.
        slope: geom::ConeSlope<T>,
        /// A ball about the apex the face lies within, whose run of the
        /// ray's line the cone door reads ([`cone_door`]).
        ball: geom_brep::ExtentBall<T>,
    },
    /// A cylinder wall face whose region this door cannot read, as
    /// [`FaceGeo::PartialCone`] is on a cone: a query refuses
    /// `WallOutlineUnsupported` only where a point on the wall within the
    /// ball holding the face could decide it.
    PartialWall {
        /// The wall's axis line.
        axis: geom::Line<T>,
        radius: T,
        /// A ball holding the face, about a point of its boundary
        /// ([`partial_ball`]).
        ball: geom_brep::ExtentBall<T>,
    },
}

/// **A sphere, or the stretch of one that a spheroid is**: convex and closed,
/// so a line crosses it twice, in and then out, or not at all.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Globe<T: geom_core::Real> {
    /// A sphere.
    Sphere {
        /// Its centre.
        center: Point3<T>,
        /// Its radius: the sphere's witness's ([`geom::Radius`]), decided
        /// positive where the surface was minted.
        radius: T,
    },
    /// A spheroid.
    Spheroid {
        /// Its frame, about the axis.
        frame: geom::Frame<T>,
        /// Its two radii.
        radii: geom::SpheroidRadii<T>,
    },
}

impl<T: geom_brep::ScalarLanes> Globe<T> {
    /// Where `line` crosses it, in the line's parameter, the crossing in
    /// first.
    ///
    /// # Errors
    ///
    /// The line's depth in band.
    fn roots(self, line: geom::Line<T>, band: Band) -> Result<WallRoots<T>, Indeterminate> {
        match self {
            Self::Sphere { center, radius } => line_sphere_roots(line, center, radius, band),
            Self::Spheroid { frame, radii } => line_spheroid_roots(line, (frame, radii), band),
        }
    }

    /// How far `q` is off it, in metres, zero on it: a sphere's linearized
    /// radial residual, and a spheroid's distance from above
    /// ([`to_spheroid`]).
    fn elevation(self, q: Point3<T>) -> T {
        match self {
            Self::Sphere { center, radius } => {
                ((q - center).norm_squared() - radius.powi(2)) / (T::from_f64(2.0) * radius)
            }
            Self::Spheroid { frame, radii } => to_spheroid(frame, radii, q),
        }
    }
}

/// A trimmed [`Globe`] face's region.
#[derive(Clone, Debug)]
pub(crate) enum GlobeRegion<T: geom_core::Real> {
    /// On a sphere.
    Sphere(SphereFaceRegion<T>),
    /// On a spheroid.
    Spheroid(SpheroidFaceRegion<T>),
}

impl<T: geom_brep::ScalarLanes> GlobeRegion<T> {
    /// Is `p`, a point on the surface, in the face, `None` on its boundary.
    ///
    /// # Errors
    ///
    /// As [`SphereFaceRegion::contains`].
    pub(crate) fn contains(&self, p: Point3<T>, band: Band) -> Result<Option<bool>, RegionRefusal> {
        match self {
            Self::Sphere(region) => region.contains(p, band),
            Self::Spheroid(region) => region.contains(p, band),
        }
    }

    /// A point to aim a ray at ([`SphereFaceRegion::aim`]).
    pub(crate) fn aim(&self) -> Option<Point3<T>> {
        match self {
            Self::Sphere(region) => region.aim(),
            Self::Spheroid(region) => region.aim(),
        }
    }
}

/// `face`'s region on its own sphere or spheroid.
///
/// # Errors
///
/// As [`sphere_face_region`]'s and [`spheroid_face_region_as`]'s.
pub(crate) fn globe_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<GlobeRegion<T>>, PointInSolidError> {
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| PointInSolidError::PendingFace { face })?;
    Ok(match surface {
        geom::Surface::Spheroid { .. } => {
            spheroid_face_region_as::<AsStored, T>(body, face)?.map(GlobeRegion::Spheroid)
        }
        _ => sphere_face_region(body, face)?.map(GlobeRegion::Sphere),
    })
}

/// The representative of `face`'s sphere-surface face group when that
/// group is CLOSED — every edge on its boundary is shared by two faces
/// of the SAME sphere surface, so the group's union has no boundary
/// against any other surface and therefore covers the whole sphere.
///
/// A sphere covered by several faces on ONE sphere key is the shape a
/// ball cut into lunes arrives in: two half-sphere bands joined along
/// two meridians, not one full-chart
/// face (a full revolve's ball is the one face, its meridian a wrap
/// edge). Asking the question of the GROUP rather than the face is what
/// lets that whole-sphere class through without inventing a per-face
/// chart trim.
///
/// The scan is [`crate::surface_group`]'s, with nothing exempt: it reads
/// arena keys and mate adjacency only, never a margin, so it has no
/// in-band twin and does not move with ε. Rings on a sphere face make
/// the answer `None` (a ringed sphere face is a trimmed one), and so
/// does a body this walk cannot complete — a sphere face whose arena is
/// broken is not a CLOSED sphere face, and the trimmed class it falls
/// through to raises the corruption itself.
pub(super) fn closed_sphere_group<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
) -> Option<FaceKey> {
    surface_group(body, face, charts).ok().flatten()
}

/// Resolves [`FaceGeo`]; a spindle sheet's face refuses as
/// [`PointInSolidError::KindUnsupported`] (per-arm, C12.1: it has no
/// ray-crossing arm), a TRIMMED sphere face with a boundary edge that is
/// neither a circle arc nor a spline arc, and a trimmed spheroid's with
/// one that is no conic, as
/// [`PointInSolidError::PartialSphereFace`], and a spline face whose trim
/// is not read as [`PointInSolidError::PartialSplineFace`]. A face of the
/// selection that
/// does not resolve panics.
pub(crate) fn face_geo<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
    band: Band,
) -> Result<FaceGeo<T>, PointInSolidError> {
    // The kinds this dispatch has an arm for are [`ray_crosses`]'s, and
    // it refuses the others through it, as the reader's pre-filter does
    // ([`crate::side_reader::side_at_infinity`]): one predicate, which
    // `face_geo_arms_are_the_kinds_rays_cross` holds to the arms.
    if let Some(e) = uncrossable(body, face) {
        return Err(e);
    }
    face_geo_arms(body, face, charts, band)
}

/// [`face_geo_arms`]' face on `globe`: the whole of it, or a patch by its
/// region.
fn globe_geo<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
    globe: Globe<T>,
) -> Result<FaceGeo<T>, PointInSolidError> {
    if let Some(representative) = closed_sphere_group(body, face, charts) {
        return Ok(FaceGeo::Sphere {
            globe,
            representative,
        });
    }
    match globe_region(body, face)? {
        Some(region) => Ok(FaceGeo::SpherePatch { globe, region }),
        None => Err(PointInSolidError::PartialSphereFace { face }),
    }
}

/// [`face_geo`]'s dispatch, past the predicate: an arm for each kind
/// [`ray_crosses`] lists, and [`PointInSolidError::KindUnsupported`] for
/// each it does not, named variant by variant.
fn face_geo_arms<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
    band: Band,
) -> Result<FaceGeo<T>, PointInSolidError> {
    let f = body.proven_face(face);
    let Ok(surface) = f.surface() else {
        return Err(PointInSolidError::PendingFace { face });
    };
    match surface {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            Ok(FaceGeo::Plane(plane_desc_of(f.record(), origin, normal)))
        }
        &Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            match ruled_face_region(body, face, band)? {
                Some(region) => Ok(FaceGeo::Cylinder {
                    axis: geom::Line { origin, dir: axis },
                    radius: radius.get(),
                    region,
                    ball: ruled_ball(body, face, band),
                }),
                None => partial_wall(
                    body,
                    face,
                    (geom::Line { origin, dir: axis }, radius.get()),
                    band,
                ),
            }
        }
        &Surface::EllipticCylinder { frame, section } => {
            // A face with an edge the reader has no image of holds no ball
            // to skip rays by: it blocks the query.
            let region = ruled_face_region(body, face, band)?
                .ok_or(PointInSolidError::WallOutlineUnsupported { face })?;
            Ok(FaceGeo::EllipticCylinder {
                frame,
                section,
                region,
                ball: ruled_ball(body, face, band),
            })
        }
        &Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            match ruled_face_region(body, face, band)? {
                Some(region) => Ok(FaceGeo::Cone {
                    axis: geom::Line {
                        origin: apex,
                        dir: axis,
                    },
                    slope,
                    region,
                    ball: ruled_ball(body, face, band),
                    sense: f.sense(),
                }),
                None => partial_cone(
                    body,
                    face,
                    (
                        geom::Line {
                            origin: apex,
                            dir: axis,
                        },
                        slope,
                    ),
                    band,
                ),
            }
        }
        &Surface::Sphere { frame, radius } => {
            let globe = Globe::Sphere {
                center: frame.origin(),
                radius: radius.get(),
            };
            globe_geo(body, face, charts, globe)
        }
        &Surface::Spheroid { frame, radii } => {
            globe_geo(body, face, charts, Globe::Spheroid { frame, radii })
        }
        &Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis_unit());
            if let Some(representative) = torus_closed_group(body, face, charts)? {
                return Ok(FaceGeo::Torus {
                    axis: geom::Line {
                        origin: center,
                        dir: axis,
                    },
                    major_radius,
                    minor_radius,
                    representative,
                });
            }
            match torus_face_region(body, face)? {
                Some(region) => Ok(FaceGeo::TorusPatch {
                    axis: geom::Line {
                        origin: center,
                        dir: axis,
                    },
                    major_radius,
                    minor_radius,
                    region,
                }),
                None => Err(PointInSolidError::PartialTorusFace { face }),
            }
        }
        s @ (Surface::Nurbs(_) | Surface::Approx(_)) => {
            geom::surfaces::screw::screw_took_general_route(s, "a point against a solid");
            let Some(chart) = s.spline_chart() else {
                unreachable!("a spline surface has a spline chart")
            };
            let trim = ChartCells::of(s, chart).and_then(|cells| {
                Trim::of(body, face, chart, cells.for_trim(), PIECE_VISITS, band)
                    .map(|t| (cells, t))
            });
            match trim {
                Some((cells, trim)) => Ok(FaceGeo::Spline {
                    surface: s.clone(),
                    cells,
                    trim,
                    sense: f.sense(),
                }),
                None => Err(PointInSolidError::PartialSplineFace { face }),
            }
        }
        // Refused in `face_geo` through `uncrossable`: only this
        // dispatch read alone reaches here, and it refuses the same way.
        s @ Surface::Spindle { .. } => Err(PointInSolidError::KindUnsupported {
            face,
            kind: s.kind(),
        }),
    }
}

/// **The hull of a selection's face reaches** (`census::face_reach_in`,
/// the box rules' one map), read along directions that turn with the
/// body: each planar face's outward normal, and the axis from the
/// faces' anchor to the point asked ([`crate::separating`]'s
/// candidates, each read both ways). World axes are not read: a
/// turned body's world hull widens with the turn, so a verdict read on
/// them would be the pose's. The hull is padded by the sweep pad, as
/// [`crate::separating`] pads each item it reads; a point asked is
/// exact and takes none.
///
/// The planar faces' supports are read once, so a reader asking after
/// many points pays for them once.
pub(crate) struct FaceReach<'b, T: geom_brep::ScalarLanes> {
    body: &'b Body<T>,
    faces: &'b [FaceKey],
    /// Each planar face's direction along which every face has a claim
    /// to make, with the selection's span along it from `about`.
    fixed: Vec<(UnitVec3<T>, (T, T))>,
    anchor: Option<Point3<T>>,
    /// The point `fixed` is read from: the anchor, where there is one.
    about: Point3<T>,
    band: Band,
}

impl<'b, T: geom_brep::ScalarLanes> FaceReach<'b, T> {
    /// The reach of `faces` of `body`.
    pub(crate) fn of(body: &'b Body<T>, faces: &'b [FaceKey], band: Band) -> Self {
        use crate::separating::{self, Item};
        let items = || faces.iter().map(|&f| Item::Face(f));
        let anchor = separating::mean(items().filter_map(|i| separating::anchor(body, i)));
        let about = anchor.unwrap_or_else(Point3::origin);
        let span = |dir| separating::support_along(body, items(), about, dir, band);
        let fixed = separating::face_axes(faces.iter().map(|&f| (body, f)), band)
            .into_iter()
            .filter_map(|dir| Some((dir, span(dir)?)))
            .collect();
        Self {
            body,
            faces,
            fixed,
            anchor,
            about,
            band,
        }
    }

    /// Whether `q`, in the body's own coordinates, lies definitely
    /// outside the hull. A direction along which a face has no claim to
    /// make answers nothing.
    pub(crate) fn past(&self, q: Point3<T>) -> bool {
        use crate::separating::{self, Item};
        let band = self.band;
        // `at` is `q`'s own height along the direction, from the point the
        // span is read from.
        let past_along =
            |at: T, (lo, hi): (T, T)| stands_past(at - hi, band) || stands_past(lo - at, band);
        if self
            .fixed
            .iter()
            .any(|&(dir, span)| past_along((q - self.about).dot(dir.get()), span))
        {
            return true;
        }
        let Some(dir) = self.anchor.and_then(|a| way_from(q - a, band)) else {
            return false;
        };
        let items = self.faces.iter().map(|&f| Item::Face(f));
        separating::support_along(self.body, items, q, dir, band)
            .is_some_and(|span| past_along(T::zero(), span))
    }
}

/// Whether a point `by` past the farthest reach along a direction is
/// definitely past it, by more than the sweep pad.
fn stands_past<T: Decide>(by: T, band: Band) -> bool {
    let pad = crate::boxes::sweep_pad_width(band).at::<T>();
    let floor = geom_core::DistanceFloor::of(by).less(pad);
    crate::validate::shown_apart(SolidPointRead::PastEveryReach, floor, band)
}

/// The direction of `off`, an offset to a point asked; `None` where its
/// length is not decided past the band.
fn way_from<T: Decide>(off: Vec3<T>, band: Band) -> Option<UnitVec3<T>> {
    UnitVec3::new(off, SolidPointRead::Axis, band).ok()
}

/// Whether `q` lies definitely outside the hull of every face's
/// certified reach ([`FaceReach`]). A face with no claim to make answers
/// `false`.
fn past_every_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &[FaceKey],
    q: Point3<T>,
    band: Band,
) -> bool {
    FaceReach::of(body, faces, band).past(q)
}

/// **Whether `q` lies straight out from a screw's axis past every face**:
/// for one of the screws that the faces' walls are swept by, farther along
/// the direction from its axis to `q` than any face reaches. The way on from
/// `q` along it then meets no face. A wall reaches the farthest that its
/// section does from the axis ([`geom_brep::screw_stand::screw_reach`]), at
/// any number of turns, and any other face its own reach.
///
/// `false` where no wall is a screw's, and where a reading is in band.
fn past_a_screws_faces<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &[FaceKey],
    q: Point3<T>,
    band: Band,
) -> bool {
    let wall = |f: FaceKey| {
        let surface = body.proven_face(f).surface().ok()?;
        Some((
            surface.screw()?,
            geom_brep::screw_stand::screw_reach(surface)?,
        ))
    };
    let same = |a: T, b: T| a.point_value().is_some_and(|a| b.point_value() == Some(a));
    let mut asked: Vec<&geom::SweptByScrew<T>> = Vec::new();
    for &face in faces {
        let Some((screw, _)) = wall(face) else {
            continue;
        };
        if asked.iter().any(|s| s.same_motion(screw, same)) {
            continue;
        }
        asked.push(screw);
        let (from, axis) = (screw.screw.frame.origin(), screw.screw.frame.axis());
        let off = q - from;
        let across = off - axis * off.dot(axis);
        let Some(dir) = way_from(across, band) else {
            continue;
        };
        let out = dir.get();
        let reach = |f: FaceKey| match wall(f) {
            Some((own, far)) if own.same_motion(screw, same) => Some(far),
            _ => {
                // cover-reader: refuses — a face's reach straight out from a screw's axis: looser reaches past the point, refusing the grant
                let cover = crate::cover::face_cover(body, f, band).ok();
                cover.map(|cover| {
                    // cover-reader: refuses — a face's reach straight out from a screw's axis: looser reaches past the point, refusing the grant
                    let reach = crate::cover::face_reach_along(body, f, &cover, out, band);
                    reach - (from - Point3::origin()).dot(out)
                })
            }
        };
        let Some(far) = (faces.iter().map(|&f| reach(f)))
            .try_fold(None, |most: Option<T>, r| {
                r.map(|r| Some(most.map_or(r, |m| m.max(r))))
            })
            .flatten()
        else {
            continue;
        };
        if stands_past(off.dot(out) - far, band) {
            return true;
        }
    }
    false
}

/// **Whether the ray test has an arm for a surface kind** — the one
/// list of them: [`face_geo`] refuses every other kind through
/// [`uncrossable`] before its dispatch. The side-at-infinity reader casts
/// no ray at a selection holding one, unless the selection reads what is
/// near, where a ray that does not reach the face can answer.
/// Wildcard-free, so a new kind is decided here.
pub(crate) const fn ray_crosses(kind: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind;
    match kind {
        SurfaceKind::Plane
        | SurfaceKind::Cylinder
        | SurfaceKind::EllipticCylinder
        | SurfaceKind::Cone
        | SurfaceKind::Sphere
        | SurfaceKind::Spheroid
        | SurfaceKind::Torus
        | SurfaceKind::Nurbs
        | SurfaceKind::Approx => true,
        SurfaceKind::Spindle => false,
    }
}

/// `face`'s refusal where the ray test has no arm for its surface
/// ([`ray_crosses`]): [`face_geo`] raises it before any geometry, on every
/// ray that reads the face, so it is a property of the face and not of a
/// ray.
///
/// # Panics
///
/// Where `face`, a face of the selection, does not resolve.
pub(crate) fn uncrossable<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<PointInSolidError> {
    let Ok(surface) = body.proven_face(face).surface() else {
        return Some(PointInSolidError::PendingFace { face });
    };
    let kind = surface.kind();
    (!ray_crosses(kind)).then_some(PointInSolidError::KindUnsupported { face, kind })
}

/// **A wall face whose region the ruled reader cannot read**, on the
/// wall `(axis, radius)`: held as the ball about a point of its boundary
/// that holds it ([`FaceGeo::PartialWall`]).
///
/// # Errors
///
/// As [`boundary_point`] and [`partial_ball`].
fn partial_wall<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    (axis, radius): (geom::Line<T>, T),
    band: Band,
) -> Result<FaceGeo<T>, PointInSolidError> {
    let anchor = boundary_point(body, face)?;
    Ok(FaceGeo::PartialWall {
        axis,
        radius,
        ball: partial_ball(body, face, anchor, band)?,
    })
}

/// **A cone face whose region the ruled reader cannot read**, on the
/// cone `(axis, slope)` (the axis's origin its apex): held as the
/// ball about the apex that holds it ([`FaceGeo::PartialCone`]).
///
/// # Errors
///
/// As [`partial_ball`].
fn partial_cone<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    (axis, slope): (geom::Line<T>, geom::ConeSlope<T>),
    band: Band,
) -> Result<FaceGeo<T>, PointInSolidError> {
    Ok(FaceGeo::PartialCone {
        axis,
        slope,
        ball: partial_ball(body, face, axis.origin, band)?,
    })
}

/// **A ball about `anchor` that a cylinder or cone face lies within**
/// — the ball [`FaceGeo::PartialWall`] and [`FaceGeo::PartialCone`]
/// refuse inside, about a point of the wall face's boundary or the
/// cone's apex: out to the face's cover's far distance from it
/// ([`crate::cover::face_ball_about`]).
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a face with no cover.
///
/// # Panics
///
/// Where `face`, a face of the selection, does not resolve.
fn partial_ball<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    anchor: Point3<T>,
    band: Band,
) -> Result<geom_brep::ExtentBall<T>, PointInSolidError> {
    // cover-reader: refuses — a face's ball about the ray anchor is the region the skip question refuses inside: a bigger cover widens it and refuses more
    crate::cover::face_ball_about(body, face, anchor, band)
        .map_err(|_| PointInSolidError::CorruptFace { face })
}

/// The point of `face`'s outer loop's first vertex.
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a face whose loops do not
/// resolve or walk; a face with no outline as [`no_outline`] reads it.
fn boundary_point<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Point3<T>, PointInSolidError> {
    let corrupt = PointInSolidError::CorruptFace { face };
    let area = body
        .face(face)
        .ok_or(corrupt.clone())?
        .area_loops_unchecked()
        .map_err(|miss| match miss {
            crate::live::AreaMiss::NoOutline(no) => no_outline(no),
            crate::live::AreaMiss::Torn(_) => corrupt,
        })?;
    let Some(first) = area.outer().cycle_loop().edges().first().map(|m| m.point) else {
        unreachable!("a cycle loop has a member")
    };
    Ok(first)
}

/// **A torus face's closed group**: its representative when every edge
/// of the group's boundary is shared by two faces of the same torus
/// surface ([`crate::surface_group`] with nothing exempt), so the union
/// has no boundary against the rest of the body and covers the whole
/// (compact, connected) torus. Such a group has no boundary to read a
/// region from, and its members must not each fold the same root: the
/// arms act for the representative alone. This is the shape a full
/// revolve of a closed profile mints. `None` for every other face, whose
/// region its own boundary states ([`crate::torus_region`]).
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a body the scan cannot walk.
fn torus_closed_group<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
) -> Result<Option<FaceKey>, PointInSolidError> {
    surface_group(body, face, charts).map_err(|face| PointInSolidError::CorruptFace { face })
}

/// A point's linearized residual off a cylinder wall,
/// `(ρ² − r²)/2r` in metres: the form the certification layer
/// classifies.
fn wall_elevation<T: Decide>(axis: geom::Line<T>, radius: T, q: Point3<T>) -> T {
    let geom::Line { origin, dir: axis } = axis;
    let radial = geom::Line { origin, dir: axis }.offset(q);
    (radial.norm_squared() - radius.powi(2)) / (T::from_f64(2.0) * radius)
}

/// **A point's elevation off an elliptic cylinder's wall**: the wall's
/// implicit residual, its distance to first order beside the wall, positive
/// outside. Read against `Zero` and for its sign.
pub(super) fn elliptic_elevation<T: Decide>(
    frame: &geom::Frame<T>,
    section: geom::SectionAxes<T>,
    q: Point3<T>,
) -> T {
    geom_brep::implicit_residual(
        &Surface::EllipticCylinder {
            frame: *frame,
            section,
        },
        q,
    )
}

/// **A point's elevation off a ring torus's tube**: `√((ρ − R)² + h²) − r`,
/// the exact signed distance to the surface (negative inside the tube).
/// Every door that asks "is this point ON the torus" reads this one
/// expression, so the solid door, the face door and their rows cannot
/// disagree about which points lie on the tube.
pub(super) fn torus_elevation<T: Decide>(
    axis: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    p: Point3<T>,
) -> T {
    let geom::Line {
        origin: center,
        dir: axis,
    } = axis;
    let (h, rho) = geom::Line {
        origin: center,
        dir: axis,
    }
    .height_and_distance(p);
    ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius
}

/// Is `p` (already in the face's plane) within the face's region —
/// inside the outer loop and outside every ring? `OnBoundary` from any
/// loop is reported as `None` (graze). Each loop is read on its edges'
/// own carriers ([`point_in_loop_projected`]); a loop the walk can only
/// answer outside its reach is [`PointInSolidError::EdgeCarrierUnsupported`]
/// where `p` could land in it.
///
/// **Not the census's read, on purpose.** A vertex-on-face record and a
/// boolean's carry place a point through [`crate::contain::face_placement`],
/// which decides the point on the plane first and walks the face's
/// boundary before its interior, escalating a point in the band of a
/// vertex. This test is the ray walk's: `p` is a ray's hit on the face's
/// own plane, read against the loops' projection (an admitted operand's
/// face may hold a vertex off that plane by more than a tightened band),
/// and any boundary is `None`, a graze the walk retries on another ray.
/// Both walk each loop on the one core
/// (`containment::carrier_walk`); they differ around it, on
/// whether the point is decided on the plane and on how a boundary is
/// read.
///
/// # Panics
///
/// Where a loop `face` lists does not resolve (D2 row 4): a torn outer
/// loop is not an empty one. The links hold at rest and, on the
/// reduction's working copies, by [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn point_in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Option<bool>, PointInSolidError> {
    point_in_face_near(body, face, normal, p, None, band)
}

/// [`point_in_face`], which walks only the rings near `p` where `near`
/// holds the body's boxes: a ring whose box does not hold `p` has it
/// outside.
fn point_in_face_near<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    near: Option<&crate::face_boxes::Near<T>>,
    band: Band,
) -> Result<Option<bool>, PointInSolidError> {
    let f = body
        .face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?;
    let area = f.area_loops().map_err(no_outline)?;
    // A point ring bounds no area and is a point of the boundary: a hit
    // on it, or in its band, is a graze.
    for ring in area.point_rings() {
        if !matches!(
            crate::contain::one_vertex_at(crate::contain::ContainRead::Vertex, p, ring.point, band,),
            Ok(None)
        ) {
            return Ok(None);
        }
    }
    let rings = near.and_then(|near| near.rings_at(body, face, p));
    for (lp, role) in area.cycles() {
        if let (crate::entity::LoopRole::Ring(i), Some(rings)) = (role, &rings)
            && !rings.contains(&i)
        {
            continue;
        }
        #[cfg(any(test, feature = "test-support"))]
        if near.is_some() {
            PointReads::note(|read| read.loops += 1);
        }
        let read = point_in_loop_projected(lp, normal, p, band).map_err(|e| match e {
            PointInLoopError::Uncrossable(cause) => {
                PointInSolidError::EdgeCarrierUnsupported { face, cause }
            }
            e => PointInSolidError::Loop(e),
        })?;
        match (read, role.is_outer()) {
            (LoopContainment::OnBoundary, _) => return Ok(None),
            (LoopContainment::Out, true) | (LoopContainment::In, false) => {
                return Ok(Some(false));
            }
            (LoopContainment::In, true) | (LoopContainment::Out, false) => {}
        }
    }
    Ok(Some(true))
}

/// **A face with no outline, refused** ([`crate::NoOutline`]): the loop
/// that leaves it none has no extent, which the loop walk refuses as
/// [`PointInLoopError::LoneLoop`], the crate's one lone-loop standing.
pub(crate) fn no_outline(no: crate::NoOutline) -> PointInSolidError {
    PointInSolidError::Loop(PointInLoopError::LoneLoop { r#loop: no.r#loop })
}

/// Trilean containment of `q` in `body`'s material (module docs).
/// The body's material is its solids' materials together
/// ([`BodyMaterial`]): each solid is asked by itself, over all of its
/// shells, so solids that touch, nest or overlap are read rightly, and a
/// complement answers by the signed count.
///
/// A caller probing one body at many points holds the [`BodyMaterial`],
/// so each solid's side at infinity is read once.
///
/// **`band` is the one the body was built at**, `Band::linear(tol)`, or a
/// wider one, here and at the other two entries: an edge may stand off its
/// face by that much. At a finer one an edge that bounds a curved face can be
/// passed over, and the side answered is wrong
/// (`region::past_twice_the_band`).
///
/// # Errors
///
/// [`PointInSolidError`] — escalation, ray exhaustion, or a
/// non-planar/corrupt face.
pub fn point_in_solid<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    q: Point3<T>,
    band: Band,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    BodyMaterial::of(body)?.place(q, band, tol)
}

/// **The material of a whole body**: the union of its solids' materials,
/// each solid's faces selected by themselves.
///
/// The ray door reads a side off the first boundary a ray leaves, which is
/// the side of `q` only where the faces it is handed bound one embedded
/// region. The solids of a body need not bound one together: the pieces
/// of a `⊔` may overlap (`docs/DESIGN.md`, `[topology.tiers]`), and a ray
/// from inside one piece alone may enter another before it leaves the
/// first. So no selection holds the faces of two solids of a body.
#[derive(Clone, Debug)]
pub struct BodyMaterial<'b, T: geom_core::Real> {
    solids: Vec<(SolidKey, SolidFaces<'b, T>)>,
    /// The body's face boxes, where its queries read what is near and every
    /// solid is known to leave infinity outside ([`BodyMaterial::near`]).
    reached: Option<crate::face_boxes::Near<T>>,
}

impl<'b, T: Decide> BodyMaterial<'b, T> {
    /// Each solid of `body`, in the body's order.
    ///
    /// # Errors
    ///
    /// [`PointInSolidError::CorruptFace`] for a face whose chart does not
    /// group.
    pub fn of(body: &'b Body<T>) -> Result<Self, PointInSolidError> {
        Ok(Self {
            solids: body
                .solids()
                .map(|(solid, _)| Ok::<_, PointInSolidError>((solid, SolidFaces::of(body, solid)?)))
                .collect::<Result<_, _>>()?,
            reached: None,
        })
    }

    /// The material of a body a caller handed in: a query of a solid
    /// whose side at infinity reads `In` refuses
    /// [`PointInSolidError::InsideOut`] ([`SolidFaces::read_as_given`]).
    ///
    /// # Errors
    ///
    /// As [`Self::of`].
    pub(crate) fn as_given(body: &'b Body<T>) -> Result<Self, PointInSolidError> {
        Ok(Self::of(body)?.each(SolidFaces::read_as_given))
    }

    fn each(self, with: impl Fn(SolidFaces<'b, T>) -> SolidFaces<'b, T>) -> Self {
        Self {
            solids: self
                .solids
                .into_iter()
                .map(|(solid, faces)| (solid, with(faces)))
                .collect(),
            ..self
        }
    }

    /// **This material, whose queries read what is near**
    /// ([`SolidFaces::near`]): `near` holds the boxes of the body's every
    /// face, and `role` is every solid's side at infinity where a finish
    /// has shown it.
    pub(crate) fn near(
        self,
        near: crate::face_boxes::Near<T>,
        role: Option<crate::props::ShellRole>,
    ) -> Self {
        let reached = (role == Some(crate::props::ShellRole::Outer)).then(|| near.clone());
        let material = self.each(|faces| {
            let faces = faces.near(near.clone());
            match role {
                Some(role) => faces.with_role(role),
                None => faces,
            }
        });
        Self {
            reached,
            ..material
        }
    }

    /// The solids, each with its faces selected.
    pub(crate) fn solids(&self) -> impl Iterator<Item = (SolidKey, &SolidFaces<'b, T>)> {
        self.solids.iter().map(|(solid, faces)| (*solid, faces))
    }
}

impl<'b, T: Decide + crate::props::AtRestPolicy> BodyMaterial<'b, T> {
    /// Trilean containment of `q`: `In` where any solid holds it, else
    /// `OnBoundary` where it is on any solid's boundary, else `Out`.
    ///
    /// A solid that refuses `q` is passed over where another holds it, and
    /// there alone. Beside a solid whose boundary holds `q` it still may hold
    /// `q` itself, however wide `q` is, so nothing is answered.
    ///
    /// # Errors
    ///
    /// [`point_in_solid_faces`]'s, and [`PointInSolidError::ZeroVolumeBody`]
    /// for a body with no solid.
    pub fn place(
        &self,
        q: Point3<T>,
        band: Band,
        tol: Tol,
    ) -> Result<SolidContainment, PointInSolidError> {
        match (&self.solids[..], &self.reached) {
            ([], _) => Err(PointInSolidError::ZeroVolumeBody),
            ([(_, one)], _) => point_in_solid_faces(one, q, band, tol),
            (_, None) => {
                let faces = || self.solids().map(|(_, faces)| faces);
                match held_by(faces(), |one| point_in_solid_faces(one, q, band, tol)) {
                    Err(e) if e.is_uncrossed_face() => self.past_reach(q, e, band, tol),
                    side => side,
                }
            }
            (_, Some(near)) => {
                self.place_reached(near, q, |one| point_in_solid_faces(one, q, band, tol))
            }
        }
    }

    /// [`past_reach`] of all the solids together, where one refused for a
    /// face no ray crosses (`refusal`): `q` can stand past the hull of them
    /// all and not be shown past one of them, since the hull is read along
    /// an axis that the faces read choose.
    ///
    /// # Errors
    ///
    /// [`past_reach`]'s.
    fn past_reach(
        &self,
        q: Point3<T>,
        refusal: PointInSolidError,
        band: Band,
        tol: Tol,
    ) -> Result<SolidContainment, PointInSolidError> {
        let mut faces = Vec::new();
        for (_, solid) in self.solids() {
            faces.extend_from_slice(solid.faces());
        }
        if !past_every_reach(self.solids[0].1.body(), &faces, q, band) {
            return Err(refusal);
        }
        for (_, solid) in self.solids() {
            // question-mark: not-a-search — `Out` needs every solid's side at infinity
            let side = side_past_reach(solid, refusal.clone(), band, tol)?;
            if side != SolidContainment::Out {
                return Ok(side);
            }
        }
        Ok(SolidContainment::Out)
    }

    /// [`Self::place`] of `q`, each solid read by `read`, asking only the
    /// solids a ray from `q` can reach:
    /// each solid is bounded, so one that holds `q`, or holds it on its
    /// boundary, has a face on every ray from `q`, and one ray's faces
    /// name every solid that can answer.
    ///
    /// Which solids the ray's boxes name turns on how wide `q` is, as the
    /// faces a query reads do, so what each solid says is off the record
    /// and the answer is recorded under the question's name (ledger row
    /// F101). What the solids the answer rests on left undecided stands
    /// after it, as after one solid's ([`QueryFaces::stand`]).
    ///
    /// # Errors
    ///
    /// [`Self::place`]'s.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F101): which solids are asked turns on the point's width, so their verdicts would part the lanes' vectors; where none answers past a refusal its escalations are the node's cue, and where one answers the answer is recorded and what it rests on undecided stands after it"
    )]
    fn place_reached(
        &self,
        near: &crate::face_boxes::Near<T>,
        q: Point3<T>,
        mut read: impl FnMut(&SolidFaces<'b, T>) -> Result<SolidContainment, PointInSolidError>,
    ) -> Result<SolidContainment, PointInSolidError> {
        let mut left: Vec<Undecided> = Vec::new();
        let ask = || {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table
            //   held as f64): a fixed ray direction of the schedule
            let ray = geom::Ray::new(q, UnitVec3::along(SCHEDULE[0].map(T::from_f64)));
            let reached: std::collections::BTreeSet<SolidKey> = near
                .along(&ray)
                .into_iter()
                .filter_map(|face| self.solids[0].1.body().solid_of_face(face))
                .collect();
            let asked = self.solids().filter(|(solid, _)| reached.contains(solid));
            held_by(asked.map(|(_, faces)| faces), |one| {
                let (side, undecided) = undecided_in(|| read(one));
                // A solid that holds the point answers by itself.
                if side == Ok(SolidContainment::In) {
                    left.clear();
                }
                if side.is_ok() {
                    left.extend(undecided);
                }
                side
            })
        };
        let side = geom_core::k_stats::unlogged_but_escalations("F101", ask, Result::is_err)?;
        for undecided in &left {
            undecided.stand();
        }
        geom_core::k_stats::answered(SolidPointRead::Read, side.sign());
        Ok(side)
    }
}

/// [`BodyMaterial::place`] over `solids`, each read by `read`, `Out` where
/// there are none.
///
/// # Errors
///
/// `read`'s.
fn held_by<'s, 'b: 's, T: Decide + crate::props::AtRestPolicy>(
    solids: impl Iterator<Item = &'s SolidFaces<'b, T>>,
    mut read: impl FnMut(&SolidFaces<'b, T>) -> Result<SolidContainment, PointInSolidError>,
) -> Result<SolidContainment, PointInSolidError> {
    let (mut on, mut undecided) = (false, false);
    // The rung after the solids says `OnBoundary` where one of them did and
    // each of the others was read.
    let rungs = solids.map(Some).chain([None]);
    // any-climb: pin — a_solid_that_holds_the_point_answers_past_one_that_refuses_it
    let climbed = climb(Answering::Any, rungs, |solid| {
        let Some(solid) = solid else {
            return if on && !undecided {
                Rung::Answers(Ok(SolidContainment::OnBoundary))
            } else {
                Rung::Passes
            };
        };
        match read(solid) {
            Ok(SolidContainment::In) => Rung::Answers(Ok(SolidContainment::In)),
            Ok(SolidContainment::OnBoundary) => {
                on = true;
                Rung::Passes
            }
            Ok(SolidContainment::Out) => Rung::Passes,
            Err(e) => {
                undecided = true;
                Rung::refused(e, PointInSolidError::refusal, Err)
            }
        }
    });
    match climbed {
        Climb::Answered { answer, .. } => answer,
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(SolidContainment::Out),
    }
}

/// Trilean containment of `q` in the material of ONE solid of a
/// multi-solid body: the faces of `solid`'s shells, in face-arena
/// order, through the same counting core as [`point_in_solid`] —
/// the census's instance-containment arm asks this of a container
/// while the other instances of the arena are not part of the
/// question. The at-infinity side is read off the sign of THIS solid's
/// signed volume (the selection's faces), not the body's.
///
/// `band` is as [`point_in_solid`]'s.
///
/// # Errors
///
/// [`PointInSolidError`] — the core's, plus
/// [`PointInSolidError::NoSuchSolid`] for a key the body does not hold
/// and [`PointInSolidError::ZeroVolumeBody`] for a solid with no faces.
pub fn point_in_solid_of<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    solid: SolidKey,
    q: Point3<T>,
    band: Band,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    let sel = SolidFaces::of(body, solid)?;
    point_in_solid_faces(&sel, q, band, tol)
}

/// One solid's faces, selected once and probed many times — what the
/// census's containment arm holds per ordering, so the selection and
/// its chart grouping are paid once per pair rather than once per
/// vertex. [`point_in_solid_of`] is this selection followed by one
/// [`point_in_solid_faces`].
///
/// **The selection is the probe's scope.** The arms that read a surface
/// GROUP — the cone, the closed sphere, the torus — group the
/// SELECTION's faces by key and act for a representative among them: a
/// chart is body-wide, and a wearer outside the selection bounds
/// material the query is not about.
///
/// **The selection holds the body it was made from**, so a query of it
/// is a query of that body, and no edit of the body happens while it
/// stands: what it reads of its faces once is a fact of them for as long
/// as it lives.
#[derive(Clone, Debug)]
pub struct SolidFaces<'b, T: geom_core::Real> {
    body: &'b Body<T>,
    faces: Vec<FaceKey>,
    pub(crate) charts: ChartGroups,
    /// The side a ray that crosses nothing reads, when the selection's
    /// role is already decided ([`SolidFaces::with_role`]); `None`
    /// reads it ([`SolidFaces::infinity`]).
    decided: Option<Strict>,
    /// Whether the selection is read as given ([`SolidFaces::read_as_given`]):
    /// its side at infinity reading `In` refuses.
    as_given: bool,
    /// The selection's reading of its side at infinity.
    infinity: SelectionInfinity,
    /// The body's face boxes, where its queries have them.
    boxes: SelectionBoxes<'b, T>,
}

/// **What a selection's queries have of its body's face boxes.**
#[derive(Clone, Debug)]
enum SelectionBoxes<'b, T: geom_core::Real> {
    /// None: every face is read, its cover too.
    None,
    /// The boxes its queries start at ([`SolidFaces::near`]).
    Near(crate::face_boxes::Near<T>),
    /// Every face is read, its cover off the boxes a finish makes
    /// ([`SolidFaces::finishing`]).
    Finishing(&'b crate::face_boxes::Finishing<'b, T>),
}

impl<'b, T: Decide> SolidFaces<'b, T> {
    /// One solid's faces in face-arena order — selected by the faces'
    /// own back-pointers through [`Body::faces_of_solid`], not by a walk
    /// of [`crate::Solid::shells`] (that door's doc carries why the two
    /// orders differ).
    ///
    /// # Errors
    ///
    /// [`PointInSolidError::NoSuchSolid`] for a key the body does not
    /// hold. An empty selection is not refused here: the probe answers
    /// [`PointInSolidError::ZeroVolumeBody`] for it.
    pub fn of(body: &'b Body<T>, solid: SolidKey) -> Result<Self, PointInSolidError> {
        let faces = body
            .faces_of_solid(solid)
            .ok_or(PointInSolidError::NoSuchSolid { solid })?;
        Self::select(body, faces)
    }

    /// The one solid of `body`: a row's fixture.
    #[cfg(test)]
    pub(crate) fn of_body(body: &'b Body<T>) -> Result<Self, PointInSolidError> {
        let mut solids = body.solids();
        match (solids.next(), solids.next()) {
            (Some((solid, _)), None) => Self::of(body, solid),
            _ => unreachable!("the fixture holds one solid"),
        }
    }

    /// One SHELL's faces in face-arena order — selected by the faces' own `shell`
    /// back-pointers, so the probe reads the material that shell ALONE
    /// bounds: for a cavity wall, whose faces point into the cavity,
    /// that is everything outside the cavity (the complement, read
    /// through the probe's at-infinity side exactly as a reverted
    /// operand is).
    ///
    /// A key the body does not hold selects no face, which the probe
    /// answers [`PointInSolidError::ZeroVolumeBody`].
    pub(crate) fn of_shell(body: &'b Body<T>, shell: crate::entity::ShellKey) -> Self {
        let live: Vec<_> = body.faces().filter(|(_, d)| d.shell == shell).collect();
        Self {
            body,
            faces: live.iter().map(|&(k, _)| k).collect(),
            charts: ChartGroups::of_live(live),
            decided: None,
            as_given: false,
            infinity: SelectionInfinity::default(),
            boxes: SelectionBoxes::None,
        }
    }

    /// `faces` as a selection, grouped by chart within itself.
    pub(crate) fn select(
        body: &'b Body<T>,
        faces: Vec<FaceKey>,
    ) -> Result<Self, PointInSolidError> {
        let charts = ChartGroups::within(body, faces.iter().copied())
            .map_err(|face| PointInSolidError::CorruptFace { face })?;
        Ok(Self {
            body,
            faces,
            charts,
            decided: None,
            as_given: false,
            infinity: SelectionInfinity::default(),
            boxes: SelectionBoxes::None,
        })
    }

    /// This selection with its role already decided — an `Outer`
    /// boundary leaves infinity outside its material, a `Void` inside —
    /// so a ray that crosses nothing reads that side instead of reading
    /// it again ([`crate::side_reader::side_at_infinity`]). The role is the same fact
    /// either way; the reader that decided it (`crate::stands::ShellRead`)
    /// hands it over.
    pub(crate) fn with_role(self, role: crate::props::ShellRole) -> Self {
        Self {
            decided: Some(role.into()),
            ..self
        }
    }

    /// This selection **read as given**: the material of a body a caller
    /// handed in, which a closed outward boundary bounds from outside, so
    /// the side at infinity is outside it. A ray that crosses nothing
    /// reading `In` then refuses [`PointInSolidError::InsideOut`] rather
    /// than answering for the complement. A complement the kernel builds
    /// for itself (∖'s transient `revert(B)`) is not read as given.
    pub(crate) fn read_as_given(self) -> Self {
        Self {
            as_given: true,
            ..self
        }
    }

    /// **This selection of a body's solid, whose queries read what is near**:
    /// `near` holds the boxes of the same body's every face, so a query
    /// asks a tree for the faces its point and its rays can reach and
    /// reads no other ([`QueryFaces`]).
    pub(crate) fn near(self, near: crate::face_boxes::Near<T>) -> Self {
        debug_assert!(
            self.faces
                .iter()
                .all(|f| near.boxes().faces().faces().contains(f)),
            "a selection's face is not among its face boxes"
        );
        Self {
            boxes: SelectionBoxes::Near(near),
            ..self
        }
    }

    /// **This selection of a body being finished**, whose queries read
    /// every selected face as any do, its cover off the boxes the finish
    /// makes.
    pub(crate) fn finishing(self, boxes: &'b crate::face_boxes::Finishing<'b, T>) -> Self {
        debug_assert!(
            core::ptr::eq(boxes.body(), self.body),
            "a selection's finish is not its body's"
        );
        Self {
            boxes: SelectionBoxes::Finishing(boxes),
            ..self
        }
    }

    /// The faces of `near`'s answer that are the selection's: its boxes are
    /// the whole body's, and another solid's face bounds material the query
    /// is not about.
    fn own(&self, mut faces: Vec<FaceKey>) -> Vec<FaceKey> {
        let solid = |f| self.body.solid_of_face(f);
        let own = self.faces.first().and_then(|&f| solid(f));
        faces.retain(|&f| solid(f) == own);
        faces
    }

    /// The body the selection is of.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// Whether its queries read only what is near ([`SolidFaces::near`]).
    pub(crate) fn reads_near(&self) -> bool {
        self.near_boxes().is_some()
    }

    /// The boxes its queries start at, where they read only what is near.
    fn near_boxes(&self) -> Option<&crate::face_boxes::Near<T>> {
        match &self.boxes {
            SelectionBoxes::Near(near) => Some(near),
            SelectionBoxes::None | SelectionBoxes::Finishing(_) => None,
        }
    }

    /// The selected faces, in face-arena order.
    pub fn faces(&self) -> &[FaceKey] {
        &self.faces
    }
}

/// **What the queries that read what is near have read**, on one thread.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointReads {
    /// Faces resolved, each once a query.
    pub faces: usize,
    /// Loops of planar faces walked for a point.
    pub loops: usize,
}

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static READ: core::cell::Cell<PointReads> = const { core::cell::Cell::new(PointReads { faces: 0, loops: 0 }) };
}

#[cfg(any(test, feature = "test-support"))]
impl PointReads {
    /// Counts what `one` adds.
    fn note(one: impl FnOnce(&mut Self)) {
        let mut read = READ.get();
        one(&mut read);
        READ.set(read);
    }

    /// What was read while `work` ran on this thread, and its value.
    pub(crate) fn during<R>(work: impl FnOnce() -> R) -> (Self, R) {
        let before = READ.get();
        let out = work();
        let after = READ.get();
        let read = Self {
            faces: after.faces - before.faces,
            loops: after.loops - before.loops,
        };
        (read, out)
    }
}

/// **The faces one query reads**, each with its geometry, resolved when
/// the query first reaches the face and once, so a face's region is read
/// off its boundary once rather than at every ray.
///
/// A selection with no face boxes reads every face, for its point and for
/// each ray. One with them ([`SolidFaces::near`]) reads the faces whose
/// box holds the point, and for each ray those whose box the ray meets.
/// A face left out stands more than the boxes' pad from every member of
/// the point's or the ray's brackets
/// ([`crate::face_boxes::FaceBoxes::holding`],
/// [`crate::face_boxes::FaceBoxes::along`]), and the pad is past the
/// band's escalate threshold. So it does not hold the point, and the ray
/// crosses it nowhere, meets no edge of it and passes no vertex of it in
/// band ([`RayFaces::left_out`]).
///
/// **A decided side is the one that reading every face decides.** What a
/// near query does not meet is a far face's refusal:
///
/// - a ray that runs along a far face's carrier, or grazes it;
/// - a far face the ray test cannot read;
/// - a point past the pad of a face that the face's readings would still
///   call in band, since they band its elevation and its place in the
///   plane apart, and each can be in band where the distance is not.
///
/// A face with no cover has a poison box, which every query meets, and
/// [`Self::ball`] refuses on it.
pub(crate) struct QueryFaces<'s, 'b, T: geom_core::Real> {
    sel: &'s SolidFaces<'b, T>,
    band: Band,
    geos: std::collections::BTreeMap<FaceKey, Resolved<T>>,
}

/// A face's geometry as a query holds it, for every reading of the face.
struct Resolved<T: geom_core::Real> {
    geo: FaceGeo<T>,
    /// What building it left undecided, where the query's own record does
    /// not hold it yet ([`QueryFaces::stand`]): an in-band closure of a
    /// spline face's chart, which the geometry takes as open.
    undecided: Option<Undecided>,
}

impl<'s, 'b, T: geom_brep::ScalarLanes> QueryFaces<'s, 'b, T> {
    /// A query of `sel`, no face read yet.
    pub(crate) fn of(sel: &'s SolidFaces<'b, T>, band: Band) -> Self {
        Self {
            sel,
            band,
            geos: std::collections::BTreeMap::new(),
        }
    }

    /// The faces that can hold `q`.
    fn holding(&self, q: Point3<T>) -> std::borrow::Cow<'s, [FaceKey]> {
        match self.sel.near_boxes() {
            Some(near) => self.sel.own(near.holding(q)).into(),
            None => self.sel.faces().into(),
        }
    }

    /// `face`'s geometry.
    ///
    /// **What building it left undecided is on the record of every reading
    /// of it**, and not of the first alone: a ray that builds a face and is
    /// set aside leaves nothing, and the ray that answers may read the face
    /// again. So it stands wherever the answer rests on the face, and a
    /// reading set aside takes it with it.
    ///
    /// # Errors
    ///
    /// As [`face_geo`].
    pub(crate) fn geo(&mut self, face: FaceKey) -> Result<&FaceGeo<T>, PointInSolidError> {
        use std::collections::btree_map::Entry;
        Ok(match self.geos.entry(face) {
            Entry::Occupied(held) => {
                let held = held.into_mut();
                if let Some(undecided) = &held.undecided {
                    undecided.stand();
                }
                &held.geo
            }
            Entry::Vacant(open) => {
                #[cfg(any(test, feature = "test-support"))]
                if self.sel.reads_near() {
                    PointReads::note(|read| read.faces += 1);
                }
                let (geo, undecided) =
                    undecided_in(|| face_geo(self.sel.body, face, &self.sel.charts, self.band));
                &open
                    .insert(Resolved {
                        geo: geo?,
                        undecided,
                    })
                    .geo
            }
        })
    }

    /// **What building the faces read so far left undecided, on the
    /// caller's own record**, once: the answer the query goes on to rests on
    /// them, whichever of its readings built them.
    fn stand(&mut self) {
        for held in self.geos.values_mut() {
            if let Some(undecided) = held.undecided.take() {
                undecided.stand();
            }
        }
    }

    /// **The face that is asked whether it holds a point of `face`**, with
    /// its geometry: `face`, or in a near query the representative of its
    /// closed group, which holds the point for all of it and need not be
    /// among the faces near it.
    ///
    /// # Errors
    ///
    /// As [`face_geo`].
    fn acting(&mut self, face: FaceKey) -> Result<(FaceKey, &FaceGeo<T>), PointInSolidError> {
        let near = self.sel.reads_near();
        let acting = match *self.geo(face)? {
            FaceGeo::Sphere { representative, .. } | FaceGeo::Torus { representative, .. }
                if near =>
            {
                representative
            }
            _ => face,
        };
        Ok((acting, self.geo(acting)?))
    }

    /// **The selection's region about `q`** ([`SelectionBall`]): of the
    /// box holding every face where the selection has face boxes, which
    /// reads no face, and folded over the faces' own otherwise.
    ///
    /// # Errors
    ///
    /// As [`selection_ball`].
    pub(crate) fn ball(&self, q: Point3<T>) -> Result<SelectionBall<T>, PointInSolidError> {
        let sel = self.sel;
        match &sel.boxes {
            SelectionBoxes::Near(near) => {
                let reach = near
                    .boxes()
                    .reach()
                    .map_err(|face| PointInSolidError::CorruptFace { face })?;
                // The window and the lever may be longer than the faces' own,
                // as `selection_ball`'s covers may.
                let ball = geom_brep::ExtentBall::of_cover_from(Some(reach), q);
                Ok(SelectionBall {
                    center: q,
                    radius: ball.radius(),
                    lever: ball.lever(),
                })
            }
            SelectionBoxes::Finishing(finishing) => {
                let boxes = finishing.boxes(self.band);
                // `selection_ball`'s covers, read once with the finish's boxes.
                ball_over(sel.faces(), q, |face| {
                    let cover = boxes.of_face(face).0.as_ref().map_err(Clone::clone)?;
                    Ok(geom_brep::ExtentBall::of_cover_from(Some(cover), q))
                })
            }
            SelectionBoxes::None => selection_ball(sel.body, sel.faces(), q, self.band),
        }
    }

    /// **The faces `ray` reads**, each resolved. The representative of a
    /// closed group acts for every face of it, so it is read where any of
    /// them is.
    ///
    /// # Errors
    ///
    /// A face the ray can reach whose geometry does not resolve: about
    /// this ray where another may miss the face, and the query's where
    /// the body is broken.
    pub(crate) fn along(
        &mut self,
        ray: &geom::Ray<T>,
    ) -> Result<RayFaces<'_, T>, RayFault<PointInSolidError>> {
        let Some(near) = self.sel.near_boxes() else {
            for &face in self.sel.faces() {
                self.geo(face).map_err(RayFault::Fatal)?;
            }
            return Ok(RayFaces {
                read: self
                    .geos
                    .iter()
                    .map(|(&face, held)| (face, &held.geo))
                    .collect(),
                near: None,
            });
        };
        let mut read: std::collections::BTreeSet<FaceKey> =
            self.sel.own(near.along(ray)).into_iter().collect();
        for face in read.clone() {
            let geo = self.geo(face).map_err(|e| match e {
                PointInSolidError::CorruptFace { .. } => RayFault::Fatal(e),
                e if e.in_band() => RayFault::InBand(e),
                e => RayFault::Blocked(e),
            })?;
            if let FaceGeo::Sphere { representative, .. } | FaceGeo::Torus { representative, .. } =
                *geo
            {
                self.geo(representative).map_err(RayFault::Fatal)?;
                read.insert(representative);
            }
        }
        Ok(RayFaces {
            read: self
                .geos
                .iter()
                .filter(|(face, _)| read.contains(face))
                .map(|(&face, held)| (face, &held.geo))
                .collect(),
            near: Some(near),
        })
    }
}

/// **The faces a ray's crossings are read on** ([`QueryFaces::along`]),
/// each with its geometry, in the faces' key order, which is the body's.
pub(crate) struct RayFaces<'g, T: geom_core::Real> {
    read: std::collections::BTreeMap<FaceKey, &'g FaceGeo<T>>,
    /// The boxes the faces were asked of: a face of the body that is not
    /// here is then one the ray cannot reach.
    near: Option<&'g crate::face_boxes::Near<T>>,
}

impl<'g, T: geom_core::Real> RayFaces<'g, T> {
    /// Every face of `geos`, no face left out.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn every(geos: &'g [(FaceKey, FaceGeo<T>)]) -> Self {
        Self {
            read: geos.iter().map(|(face, geo)| (*face, geo)).collect(),
            near: None,
        }
    }

    /// The faces read, each with its geometry.
    fn iter(&self) -> impl Iterator<Item = (FaceKey, &'g FaceGeo<T>)> + '_ {
        self.read.iter().map(|(&face, &geo)| (face, geo))
    }

    /// `face`'s geometry, where it is read.
    fn geo_of(&self, face: FaceKey) -> Option<&'g FaceGeo<T>> {
        self.read.get(&face).copied()
    }

    /// Whether `face`, of the same body, was left out as one the ray
    /// cannot reach.
    fn left_out(&self, face: FaceKey) -> bool {
        self.near.is_some() && self.geo_of(face).is_none()
    }
}

/// Trilean containment of `q` in the material the selection's faces
/// bound — [`point_in_solid_of`] with the selection made once, and the
/// one counting core behind every entry: the boundary pre-pass and the
/// schedule sweep over exactly those faces (module docs). The faces bound
/// one embedded region; a body of several solids is [`BodyMaterial`]'s.
/// An empty selection answers [`PointInSolidError::ZeroVolumeBody`]
/// before any predicate runs, and it is the same state that variant
/// names: no face means no enclosure, and the at-infinity fold would
/// read the volume of nothing as exactly zero — there is no material
/// side to classify against.
///
/// `band` is as [`point_in_solid`]'s.
///
/// # Errors
///
/// [`point_in_solid`]'s, plus [`PointInSolidError::ZeroVolumeBody`] for
/// an empty selection.
pub fn point_in_solid_faces<T: Decide + crate::props::AtRestPolicy>(
    sel: &SolidFaces<'_, T>,
    q: Point3<T>,
    band: Band,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    if sel.faces().is_empty() {
        return Err(PointInSolidError::ZeroVolumeBody);
    }
    let mut query = QueryFaces::of(sel, band);
    if let Some(side) = before_rays(&mut query, q, tol)? {
        return Ok(side);
    }
    side_off_rays(&mut query, q, tol).or_else(|refusal| {
        // A face no ray crosses is met by the boundary pass where the
        // selection reads every face, and on a ray, where it stands far
        // from the point, where it reads what is near.
        if sel.reads_near() && refusal.is_uncrossed_face() {
            past_reach(sel, q, refusal, band, tol)
        } else {
            Err(refusal)
        }
    })
}

/// **Where `q` stands to `query`'s selection before any ray**: the
/// boundary pass's answer ([`holds_on_boundary`]), or `None` where every
/// face it read is off the point.
///
/// Which faces the pass reads is the route to that and not the answer: it
/// stops at the first face that holds `q`, and a selection's face boxes
/// hand it more faces the wider `q` is. So it keeps its readings off the
/// record and the answer is recorded under the question's name, as a ray's
/// side is (ledger row F78). What building a face decided, whether a spline
/// face's chart closes, goes with them: decided over a box it is decided so
/// at every member, whichever of them builds the face, and nothing reads it
/// but the readings that answer here. A pass that passed decided every face
/// it read off the point, so it leaves nothing but what building those
/// faces left undecided ([`QueryFaces::stand`]).
///
/// # Errors
///
/// [`point_in_solid_faces`]'s.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F78): which faces the boundary pass reads turns on the point's width, so its verdicts and marks would part the lanes' vectors; where it refuses its escalations are the node's cue, where it answers the answer is recorded, and where it passes every face it read was decided off; what building a face left undecided stands after either"
)]
pub(crate) fn before_rays<T: Decide + crate::props::AtRestPolicy>(
    query: &mut QueryFaces<'_, '_, T>,
    q: Point3<T>,
    tol: Tol,
) -> Result<Option<SolidContainment>, PointInSolidError> {
    let pass = || match holds_on_boundary(query, q, tol) {
        Climb::Answered { answer, .. } => answer.map(Some),
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(None),
    };
    let side = geom_core::k_stats::unlogged_but_escalations("F78", pass, Result::is_err)?;
    query.stand();
    if let Some(side) = side {
        geom_core::k_stats::answered(SolidPointRead::Read, side.sign());
    }
    Ok(side)
}

/// **The boundary pre-pass**: whether a face of `query` holds `q`, which
/// is then `OnBoundary`. A ladder over the faces ([`climb`],
/// [`Answering::Any`]: every face holding `q` says the same
/// `OnBoundary`), so a face read in band refuses only where no later face
/// holds `q`, each refusal kept by its standing
/// ([`PointInSolidError::refusal`]). Each face's geometry is built as the
/// pass reaches it, so a point on an earlier face answers before a later
/// face is resolved.
fn holds_on_boundary<T: Decide + crate::props::AtRestPolicy>(
    query: &mut QueryFaces<'_, '_, T>,
    q: Point3<T>,
    tol: Tol,
) -> Climb<Result<SolidContainment, PointInSolidError>, PointInSolidError> {
    let (sel, band) = (query.sel, query.band);
    // any-climb: pin — a_face_holding_the_point_answers_past_a_face_in_band
    climb(Answering::Any, query.holding(q).iter(), |&face| {
        let (face, geo) = match query.acting(face) {
            Ok(acting) => acting,
            // This face decides the whole query, whatever a later one says.
            Err(refusal) if refusal.is_uncrossed_face() => {
                return Rung::Aborts(past_reach(sel, q, refusal, band, tol));
            }
            Err(other) => return Rung::refused(other, PointInSolidError::refusal, Err),
        };
        Rung::holds(
            face_holds(sel.body, face, geo, q, sel.near_boxes(), band),
            SolidContainment::OnBoundary,
            PointInSolidError::refusal,
        )
    })
}

/// **The side of a point past the whole selection's reach**, read only
/// where the ray test cannot cross a face of it
/// ([`PointInSolidError::is_uncrossed_face`], here `refusal`): definitely
/// outside the hull of every face's certified reach, it leaves along a
/// straight path that meets no face, and takes the side at infinity.
/// Outside each face's own reach is not enough: the centre of a box solid
/// lies outside every face's slab and inside the solid.
///
/// # Errors
///
/// `refusal` where `q` is not past the reach or no ray reads the side at
/// infinity; the reading of that side's own otherwise.
fn past_reach<T: Decide + crate::props::AtRestPolicy>(
    sel: &SolidFaces<'_, T>,
    q: Point3<T>,
    refusal: PointInSolidError,
    band: Band,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    if !past_every_reach(sel.body, sel.faces(), q, band) {
        return Err(refusal);
    }
    side_past_reach(sel, refusal, band, tol)
}

/// The side of a point past the reach of every face of `sel`: the side at
/// infinity.
///
/// # Errors
///
/// `refusal` where no ray reads it; its reading's own otherwise.
fn side_past_reach<T: Decide + crate::props::AtRestPolicy>(
    sel: &SolidFaces<'_, T>,
    refusal: PointInSolidError,
    band: Band,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    match missed_side(sel, band, tol, &QueryInfinity::new()) {
        Ok(side) => Ok(side.into()),
        Err(RayFault::InBand(e) | RayFault::Blocked(e) | RayFault::Fatal(e)) => Err(e),
        Err(RayFault::Graze | RayFault::Unread | RayFault::Unsettled) => Err(refusal),
    }
}

/// **The closest-hit ray sweep over the fixed schedule**, for a `q` no
/// face holds.
///
/// # Errors
///
/// [`point_in_solid_faces`]'s.
fn side_off_rays<T: Decide + crate::props::AtRestPolicy>(
    query: &mut QueryFaces<'_, '_, T>,
    q: Point3<T>,
    tol: Tol,
) -> Result<SolidContainment, PointInSolidError> {
    let (sel, band) = (query.sel, query.band);
    // Past a screw's faces the way out is known to cross nothing, so no ray
    // is read against the turns unless the side at infinity does not read.
    let clear = past_a_screws_faces(sel.body, sel.faces(), q, band);
    let ball = query.ball(q)?;
    // A ray that crosses nothing reads the at-infinity side
    // (`missed_side`), which says how the ray's reading ranks.
    let read = QueryInfinity::new();

    // ---- Closest-hit ray sweep over the fixed schedule. ----
    ray_walk::walk(
        SolidPointRead::Read,
        &SCHEDULE,
        |r| {
            if clear && let Ok(side) = missed_side(sel, band, tol, &read) {
                return Ok(side);
            }
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table
            //   held as f64): a fixed ray direction of the schedule
            let d = UnitVec3::along(r.map(T::from_f64));
            let faces = query.along(&geom::Ray::new(q, d))?;
            match cast_ray(sel.body, &faces, ball, d, band)? {
                Some(side) => Ok(side),
                None => missed_side(sel, band, tol, &read),
            }
        },
        || PointInSolidError::RayExhausted,
    )
    .map(Into::into)
}

/// **Whether `face` holds `q` on the boundary**, read off its query
/// geometry `geo`: one rung of [`point_in_solid_faces`]'s boundary pass. `true`
/// where `q` is on the face's carrier and in its region (or on its
/// region's boundary), `false` where it is off.
///
/// # Errors
///
/// A reading the face could not decide: in band, or at a limit of what
/// the door reads (a partial cone or wall face at `q`).
fn face_holds<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    geo: &FaceGeo<T>,
    q: Point3<T>,
    near: Option<&crate::face_boxes::Near<T>>,
    band: Band,
) -> Result<bool, PointInSolidError> {
    let escalate = |diag| PointInSolidError::Escalated { face, diag };
    match *geo {
        FaceGeo::Plane(PlaneDesc { origin, normal }) => {
            // Orientation-free: a residual compared against Zero
            // answers the same whichever way the normal points,
            // and `point_in_face` below is ray parity (ditto).
            let elev = geom::plane_offset(origin, normal, q);
            match decide(SolidPointRead::OnPlane, Margin::of(elev), band) {
                // In-plane: ON the boundary iff within the face
                // region (a loop-boundary graze is also ON).
                Ok(Sign::Zero) => match point_in_face_near(body, face, normal, q, near, band)? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                },
                Ok(_) => {}
                // In band of the carrier, which is a question about
                // this face only where q's foot on the plane is in
                // the face or on its boundary. A foot definitely
                // outside the face puts q off it whatever its
                // elevation; otherwise the elevation is the answer.
                Err(diag) => {
                    match point_in_face_near(body, face, normal, q - normal * elev, near, band) {
                        Ok(Some(false)) => {}
                        Ok(Some(true) | None) => return Err(escalate(diag.erased())),
                        Err(e) if e.in_band() => return Err(escalate(diag.erased())),
                        Err(e) => return Err(e),
                    }
                }
            }
        }
        // The wall arms: the linearized residual (metres) — the same
        // form the certification layer classifies — then, on the
        // carrier, the face's own region says whether `q` is on THIS
        // face, as on the trimmed sphere.
        FaceGeo::Cylinder {
            axis: wall,
            radius,
            ref region,
            ..
        } => {
            if decide(
                SolidPointRead::OnPlane,
                Margin::of(wall_elevation(wall, radius, q)),
                band,
            )
            .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                match region.contains(q, band).map_err(|e| e.of_face(face))? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                }
            }
        }
        FaceGeo::EllipticCylinder {
            frame,
            section,
            ref region,
            ..
        } => {
            if decide(
                SolidPointRead::OnPlane,
                Margin::of(elliptic_elevation(&frame, section, q)),
                band,
            )
            .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                match region.contains(q, band).map_err(|e| e.of_face(face))? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                }
            }
        }
        // The cone arm: the residual is the point's EXACT distance to
        // the double cone ([`geom_brep::cone_elevation`]), a signed
        // length outright that needs no linearization, unlike the
        // cylinder and sphere residuals. A point on the mirror nappe
        // is on the carrier, and the region puts it off the face.
        FaceGeo::Cone {
            axis: cone,
            slope,
            ref region,
            ..
        } => {
            let elev = geom_brep::implicit::elevation_from_apex(cone, slope, None, q);
            if decide(SolidPointRead::OnPlane, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                match region.contains(q, band).map_err(|e| e.of_face(face))? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                }
            }
        }
        // The spline arm of the curved door's placement: a foot within
        // the band in the trim holds `q`, every foot near it outside the
        // trim, or none, does not.
        FaceGeo::Spline { ref surface, .. } => {
            let Some(chart) = surface.spline_chart() else {
                unreachable!("a spline face has a spline chart")
            };
            match crate::spline_region::read(body, face, chart, q.map(value), band) {
                crate::spline_region::Reading::In(_) => return Ok(true),
                crate::spline_region::Reading::Out | crate::spline_region::Reading::OffCarrier => {}
                // Where `q` lies against the carrier may be unread far past
                // the trim: a face with no point near `q` does not hold it.
                crate::spline_region::Reading::Unsettled(_)
                    if ball_holds_none(geo, (q.map(value), Value::<T>::zero()), band) => {}
                crate::spline_region::Reading::Unsettled(Some(diag)) => return Err(escalate(diag)),
                crate::spline_region::Reading::Unsettled(None) => {
                    return Err(PointInSolidError::RegionRayExhausted { face });
                }
            }
        }
        // On the carrier, `q` may be on the face or off it, and which
        // is the region this face has none of.
        FaceGeo::PartialCone {
            axis: cone,
            slope,
            ball,
        } => {
            let elev = geom_brep::implicit::elevation_from_apex(cone, slope, None, q);
            if decide(SolidPointRead::OnPlane, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
                && decide(
                    SolidPointRead::ConePartialReach,
                    Margin::of(ball.stand_off(q)),
                    band,
                )
                .map_err(|e| escalate(e.erased()))?
                    != Sign::Positive
            {
                return Err(PointInSolidError::PartialConeFace { face });
            }
        }
        FaceGeo::PartialWall {
            axis: wall,
            radius,
            ball,
        } => {
            if decide(
                SolidPointRead::OnPlane,
                Margin::of(wall_elevation(wall, radius, q)),
                band,
            )
            .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
                && decide(
                    SolidPointRead::WallOutlineReach,
                    Margin::of(ball.stand_off(q)),
                    band,
                )
                .map_err(|e| escalate(e.erased()))?
                    != Sign::Positive
            {
                return Err(PointInSolidError::WallOutlineUnsupported { face });
            }
        }
        // The full-sphere arm (M5 PR 9c): the linearized radial
        // residual, the same metre-valued form the cylinder arm
        // and the certification layer classify. A full chart
        // carries no trim, so a Zero residual IS boundary — there
        // is no second containment question to ask.
        FaceGeo::Sphere {
            globe,
            representative,
        } => {
            if face != representative {
                return Ok(false);
            }
            let elev = globe.elevation(q);
            if decide(SolidPointRead::OnSphere, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                return Ok(true);
            }
        }
        // The TRIMMED sphere arm: a Zero radial residual puts `q`
        // on the CARRIER, and the face's own region then says
        // whether it is on THIS face (a point on the region's
        // boundary counts as ON, as it does for the cylinder wall).
        FaceGeo::SpherePatch { globe, ref region } => {
            let elev = globe.elevation(q);
            if decide(SolidPointRead::OnSphere, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                match region.contains(q, band).map_err(|e| e.of_face(face))? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                }
            }
        }
        // The torus wall arms: the residual is the point's EXACT
        // signed distance to the tube. A ring torus is the set of
        // points whose meridian-plane offset `(ρ − R, h)` has norm
        // `r`, and that offset is the point's own displacement from
        // the spine circle, so `|(ρ − R, h)| − r` is a signed length
        // outright — like the cone's residual and unlike the
        // cylinder's and sphere's, which are `/2r` linearizations.
        // A closed group carries no region, so a Zero residual IS
        // boundary, as on the full sphere.
        FaceGeo::Torus {
            axis: torus,
            major_radius,
            minor_radius,
            representative,
            ..
        } => {
            if face != representative {
                return Ok(false);
            }
            let elev = torus_elevation(torus, major_radius, minor_radius, q);
            if decide(SolidPointRead::OnPlane, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                return Ok(true);
            }
        }
        // The face's own region then says whether a point on the
        // carrier is on THIS face, as on the trimmed sphere.
        FaceGeo::TorusPatch {
            axis: torus,
            major_radius,
            minor_radius,
            ref region,
            ..
        } => {
            let elev = torus_elevation(torus, major_radius, minor_radius, q);
            if decide(SolidPointRead::OnPlane, Margin::of(elev), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                match region.contains(q, band).map_err(|e| e.of_face(face))? {
                    Some(true) | None => return Ok(true),
                    Some(false) => {}
                }
            }
        }
    }
    Ok(false)
}

/// A ray's hit as a face's region reads it: `Some` its side, `None` on
/// the face's boundary or where the region's paths could not place it,
/// so the fold grazes on it only where it is closest.
///
/// # Errors
///
/// An in-band reading sets the ray aside; an edge whose reading ran out,
/// or a crossing of it left unread over its candidates,
/// at this hit blocks it (another ray may miss it); an arc wound past a
/// turn refuses the query.
fn region_hit(
    face: FaceKey,
    reading: Result<Option<bool>, RegionRefusal>,
) -> Result<Option<bool>, RayFault<PointInSolidError>> {
    match reading {
        Ok(side) => Ok(side),
        Err(RegionRefusal::RayExhausted) => Ok(None),
        Err(e @ RegionRefusal::Escalated(_)) => Err(RayFault::InBand(e.of_face(face))),
        Err(e @ RegionRefusal::WoundPastPeriod) => Err(RayFault::Fatal(e.of_face(face))),
        Err(e @ (RegionRefusal::Unreadable(_) | RegionRefusal::CrossingUnread { .. })) => {
            Err(RayFault::Blocked(e.of_face(face)))
        }
    }
}

/// A refusal from a trim test at a ray's hit point, as a reading of
/// that ray: in band of the face's boundary there, or a walk there that
/// no ray of its own settled, is about where this ray lands; a face or
/// edge the test cannot read there blocks this ray, and another may
/// miss it. A face or carrier the door has no arm for is about the
/// body.
///
/// A confined refusal reaches here only on definite decisions: each
/// test raises it where the hit is definitely within reach of what it
/// cannot read, and places a hit that only the band puts there on the
/// face's boundary (a `Zero`, which the count grazes on where it
/// reaches it) — so a block is one no tolerance moves
/// ([`RayFault::Blocked`]). [`PointInSolidError::RootCountDisagrees`],
/// the other confined refusal, is a reading of the ray itself and blocks
/// it where it is raised ([`torus_crossings`]), never here.
fn at_hit(e: PointInSolidError) -> RayFault<PointInSolidError> {
    if e.in_band() {
        RayFault::InBand(e)
    } else if e.confined() {
        RayFault::Blocked(e)
    } else {
        RayFault::Fatal(e)
    }
}

/// **The selection as its region about a point**: the ball about `q`
/// holding every face of a selection ([`selection_ball`]), each face's
/// ball about `q` ([`crate::cover::face_ball_about`]) folded about that
/// one centre, its radius and its lever each the largest of the faces'.
/// A ray's line runs through the centre ([`ray_crossings`]), so the
/// ball reads the same both ways along it: the run of the line that can
/// reach a face is the radius either side of the centre, and the arm
/// the ray's margins are metered over is the ball's lever about its own
/// centre. Nothing is read about any other point, so no pivot's offset
/// enters either.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SelectionBall<T: geom_core::Real> {
    center: Point3<T>,
    radius: T,
    lever: Lever<T>,
}

impl<T: geom_core::Real> SelectionBall<T> {
    /// The point the ball is read about, the origin of every ray's line.
    pub(crate) fn center(self) -> Point3<T> {
        self.center
    }

    /// How far from the centre a face of the selection can stand.
    pub(crate) fn radius(self) -> T {
        self.radius
    }
}

/// **The selection as its region about `q`** ([`SelectionBall`]). A ray
/// reads two things off it. Its window, the radius either side of `q`
/// along its unit direction and a little more ([`ray_crossings`]): a
/// crossing past the window's end would be missed, so the window must
/// reach at least that far, and a cover's superset only lengthens it. And
/// its lever, the arm the plane arm's
/// `d·n̂` is metered over: a ray that drifts off a face's plane by no
/// more than the band's zero over that arm meets no point of the face
/// when `q` starts definitely further off the carrier than that
/// ([`clear_of_carrier`]), so skipping it there is sound. The wall arm's
/// axis-parallel rung is metered over the window itself
/// ([`line_wall_roots`]'s `span`). The side-at-infinity reader starts an
/// aimed ray a radius before the ball's near end, beyond every face.
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a face with no cover (a
/// poisoned net, data that is not a finite number), which no ball
/// holds.
///
/// # Panics
///
/// For an empty selection: every caller asks it of one holding a face.
pub(crate) fn selection_ball<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &[FaceKey],
    q: Point3<T>,
    band: Band,
) -> Result<SelectionBall<T>, PointInSolidError> {
    ball_over(faces, q, |face| {
        // cover-reader: two-sided — each face's ball about the query point is the ray's window and levers the parallel-ray gate: a smaller cover ends the window short of a crossing or skips a ray that crosses; a bigger one only lengthens the window, but reads a crossing for a ray the true reach holds along the carrier
        crate::cover::face_ball_about(body, face, q, band)
    })
}

/// [`selection_ball`], each face's ball about `q` read by `about`.
fn ball_over<T: geom_core::Real>(
    faces: &[FaceKey],
    q: Point3<T>,
    about: impl Fn(FaceKey) -> Result<geom_brep::ExtentBall<T>, crate::cover::FaceUncovered>,
) -> Result<SelectionBall<T>, PointInSolidError> {
    let mut ball: Option<(T, Lever<T>)> = None;
    for &face in faces {
        let b = about(face).map_err(|_| PointInSolidError::CorruptFace { face })?;
        let (r, l) = (b.radius(), b.lever());
        ball = Some(ball.map_or((r, l), |(r0, l0)| (r0.max(r), l0.max(l))));
    }
    let (radius, lever) = ball.unwrap_or_else(|| {
        unreachable!(
            "a selection's ball is asked only of one holding a face: the probe refuses an empty \
             selection first, and an aimed ray is aimed at one of its faces"
        )
    });
    Ok(SelectionBall {
        center: q,
        radius,
        lever,
    })
}

/// The crossing sign implied by a CHART-outward direction on a face
/// whose orientation sense may reverse it (S10): `d·n̂_outward` has the
/// opposite sign to `d·n̂_chart` exactly when the face's `sense` is
/// `false`. Used by the curved doors, which take their outward sign at
/// each hit and so have no stored normal to fold it into (the plane door gets it from [`face_geo`]).
///
/// Exact structure, not a numeric decision: a `bool` selects between
/// two enum values — no comparison, no tolerance, nothing for the
/// k-lint. `Zero` is fixed: a grazing incidence grazes from either
/// side, so the retry it triggers is sense-independent.
const fn oriented(sign: Sign, sense: geom_brep::FaceSense) -> Sign {
    if sense.same_sense() {
        sign
    } else {
        match sign {
            Sign::Positive => Sign::Negative,
            Sign::Negative => Sign::Positive,
            Sign::Zero => Sign::Zero,
        }
    }
}

/// **A ray's crossings of torus `face`**, as its walk reads them
/// ([`TorusRay::crossings`]); none is a definite miss. A touch grazes, and
/// so does a finder's fault
/// (`work/splitdoor/ray-lanes-graze-on-a-root-finders-fault.md`). Two
/// counts of the crossings that disagree block this ray
/// ([`PointInSolidError::RootCountDisagrees`]): another ray's is another
/// computation.
///
/// # Errors
///
/// [`RayFault::Graze`] and [`RayFault::Blocked`], as above, and
/// [`RayFault::InBand`] for a decision in band.
fn torus_crossings<T: Decide>(
    face: FaceKey,
    read: Result<Vec<Crossing<T>>, RootRefusal>,
) -> Result<Vec<Crossing<T>>, RayFault<PointInSolidError>> {
    read.map_err(|why| match why {
        RootRefusal::Unsettled(Unsettled::CountDisagrees {
            certified,
            constructed,
        }) => RayFault::Blocked(PointInSolidError::RootCountDisagrees {
            face,
            certified,
            constructed,
        }),
        RootRefusal::Escalated(diag) => {
            // reader_door: door — a ray, an attempt of the point's reader, ends on a turn in band
            RayFault::InBand(PointInSolidError::Escalated { face, diag })
        }
        RootRefusal::Unsettled(_) | RootRefusal::Touch(_) | RootRefusal::Fault(_) => {
            RayFault::Graze
        }
    })
}

/// Is `q`, at elevation `elev` off `face`'s carrier, definitely further
/// from it than the band — so a ray running along the carrier within the
/// band's zero cannot reach it? `false` where the elevation is in the
/// zero band; an in-band elevation abandons the ray. An interval
/// enclosure that straddles a band edge decides nothing, and abandons it
/// too.
fn clear_of_carrier<N: geom_core::decision::Names, T: Decide>(
    elev: T,
    face: FaceKey,
    band: Band,
    rows: RayRows<N>,
) -> Result<bool, RayFault<PointInSolidError>> {
    match decide(rows.clearance(), Margin::of(elev.abs()), band) {
        Ok(Sign::Zero) => Ok(false),
        Ok(_) => Ok(true),
        Err(diag) => Err(RayFault::InBand(PointInSolidError::Escalated {
            face,
            diag: N::erase(diag),
        })),
    }
}

/// Does the ray from `q` along `d`, which runs along planar `face`'s
/// carrier (normal `normal`) within the band, pass definitely beside the
/// face? The ray lies in the plane through `q` spanned by `d` and
/// `normal`, whose normal is `m = normal × d`; the face lies in the hull
/// of its outer loop's vertices and its edges' covers
/// ([`loop_hull`](crate::containment::loop_hull)), so when
/// every one of them is definitely on one side of that plane, no point
/// of the face is on the ray. `SolidPointRead::Beside` decides the
/// larger of the two sides' clearances; anything but Positive abandons
/// the ray, and a loop that does not read is the body's refusal.
fn ray_passes_beside<N: geom_core::decision::Names, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    ray: &geom::Ray<T>,
    normal: Vec3<T>,
    band: Band,
    rows: RayRows<N>,
) -> Result<bool, RayFault<PointInSolidError>> {
    let geom::Line { origin: q, dir: d } = ray.line();
    let area = body
        .face(face)
        .ok_or(RayFault::Fatal(PointInSolidError::CorruptFace { face }))?
        .area_loops()
        .map_err(|no| RayFault::Fatal(no_outline(no)))?;
    let (verts, covers) = crate::containment::loop_hull(area.outer())
        .map_err(|e| RayFault::Fatal(PointInSolidError::Loop(e)))?;
    let m = normal.cross(d.get());
    let m = m.normalize();
    let (mut above, mut below) = (None::<T>, None::<T>);
    // Each part's least height above the plane, and least depth below it:
    // a vertex's own, an edge's cover's support either way.
    let vertex = |v: Point3<T>| {
        let h = (v - q).dot(m);
        (h, T::zero() - h)
    };
    let edge = |c: &geom::cover::Cover<T>| {
        let (lo, hi) = c.range_along(q, m);
        (lo, T::zero() - hi)
    };
    for (a, b) in verts.into_iter().map(vertex).chain(covers.iter().map(edge)) {
        above = Some(above.map_or(a, |x| x.min(a)));
        below = Some(below.map_or(b, |x| x.min(b)));
    }
    let (Some(above), Some(below)) = (above, below) else {
        unreachable!("a cycle loop has a vertex")
    };
    Ok(
        decide(rows.beside(), Margin::of(above.max(below)), band).map_err(|diag| {
            RayFault::InBand(PointInSolidError::Escalated {
                face,
                diag: N::erase(diag),
            })
        })? == Sign::Positive,
    )
}

/// A schedule ray's rows (module docs).
const SCHEDULE_ROWS: RayRows<SolidPointRead> = crate::rows::SCHEDULE_RAY;

/// One ray of the sweep: the side its running count reads
/// ([`Crossings::first_count_as`]), or `None` where it crosses nothing
/// that counts.
fn cast_ray<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &RayFaces<'_, T>,
    ball: SelectionBall<T>,
    d: UnitVec3<T>,
    band: Band,
) -> Result<Option<Strict>, RayFault<PointInSolidError>> {
    let line = geom::Line {
        origin: ball.center(),
        dir: d,
    };
    let along = OnSurfaces::new(body, line);
    let side = ray_crossings(body, faces, (ball, d, T::zero()), band, SCHEDULE_ROWS)?
        .first_count_as(
            (SCHEDULE_ROWS.order(), &along),
            band,
            RayHit::count,
            |at, place| place.read(at, SCHEDULE_ROWS, band),
            |a, b| {
                a.pair_as(body, b, SCHEDULE_ROWS.order(), band)
                    .map_err(|f| {
                        f.map(|(face, diag, _)| PointInSolidError::Escalated { face, diag })
                    })
            },
            |hits| {
                RayHit::unread(hits, |_, faces, diag| PointInSolidError::Escalated {
                    face: faces[1],
                    diag,
                })
            },
        )?;
    Ok(side.map(side_before))
}

/// The side of a ray's start read off the sign of its first nonzero
/// running count: a count that rises leaves material (`d·n > 0`), so
/// the start is `In`.
pub(crate) const fn side_before(outward: Sign) -> Strict {
    match outward {
        Sign::Positive => Strict::In,
        _ => Strict::Out,
    }
}

/// **One crossing of a ray**: a face it crosses, or an edge it meets,
/// half a crossing for each face the edge bounds (D10, Booleans).
#[derive(Clone, Debug)]
pub(crate) struct RayHit<T> {
    /// `+1` leaving material, `−1` entering it, `0` an edge whose two
    /// faces the ray crosses opposite ways (a fold it passes by or
    /// through, either way crossing nothing net).
    pub(crate) count: i32,
    /// The face crossed, or the edge's first face.
    pub(crate) face: FaceKey,
    /// The edge's other face, for an edge met.
    pub(crate) other: Option<FaceKey>,
    /// Its advance along the ray, where it lies on its faces: a face's
    /// crossing, or where the ray passes an edge, within the band of
    /// both its faces.
    pub(crate) at: T,
    /// What a pair's gap is read less ([`RayHit::pair_as`]): half the
    /// bracket of a spline's root. Zero for every other crossing, for an
    /// edge's passage, which its span holds, and for a mark.
    pub(crate) slack: T,
    /// The stretch of the ray about its crossing of each of its faces'
    /// carriers, which its order against another is read by
    /// ([`OnSurfaces`]), an edge met standing for both of its faces'
    /// crossings. None where its place stands for no crossing (a vertex, an
    /// edge's passage by itself), on a carrier with no residual (a spline's),
    /// or where the way the ray crosses is not read.
    pub(crate) runs: [Option<Run<T>>; 2],
    /// What the ray reads nothing at here ([`edge_meets`]), if anything:
    /// a mark counts nothing and is sideless, so it matters only where
    /// the count reaches it.
    pub(crate) mark: Option<Mark>,
}

/// What a ray meets that it reads nothing at ([`RayHit::mark`]).
#[derive(Clone, Debug)]
pub(crate) enum Mark {
    /// A mark in band of the ray, of its kind, `gap` its margin
    /// ([`crate::side_reader::MarkKind`]): a vertex within the band of the
    /// ray, its distance; or a face met at an edge whose two crossings the
    /// passage could not order, the reading ([`curved_edges`]'s nearest
    /// crossing).
    SetAside(crate::side_reader::MarkKind, Indeterminate),
    /// A wedge: a face the ray passes within the band of at two of its
    /// edges, narrower than the band there, and the open sign of one edge's
    /// distance, which the ray rests on only where its count reaches the
    /// mark ([`RayHit::unread`]).
    Wedge(geom_core::k_stats::InBandSign),
    /// A vertex on the ray, a wedge whose edges it passes through, or a
    /// crossing no reading here places.
    Graze,
    /// A crossing of a carrier whose place against a face of it stopped on
    /// no margin, which a narrower box may settle ([`RayFault::Unsettled`]).
    Unplaced,
}

impl<T: Copy> RayHit<T> {
    /// The hit's count.
    pub(crate) const fn count(&self) -> i32 {
        self.count
    }

    /// A face's crossing at `at`, within `slack` of it, counting `count`.
    const fn crossing(face: FaceKey, at: T, slack: T, count: i32) -> Self {
        Self {
            count,
            face,
            other: None,
            at,
            slack,
            runs: [None; 2],
            mark: None,
        }
    }

    /// The hit, on `runs`.
    const fn on(mut self, runs: [Option<Run<T>>; 2]) -> Self {
        self.runs = runs;
        self
    }

    /// A mark at `at` ([`Mark`]) against `faces`.
    fn marked(faces: [FaceKey; 2], at: T, mark: Mark) -> Self
    where
        T: geom_core::Real,
    {
        Self {
            count: 0,
            face: faces[0],
            other: Some(faces[1]),
            at,
            slack: T::zero(),
            runs: [None; 2],
            mark: Some(mark),
        }
    }

    /// The faces it lies on.
    fn faces(&self) -> impl Iterator<Item = FaceKey> {
        core::iter::once(self.face).chain(self.other)
    }

    /// **Whether two hits of one cluster are a pair** (D10: the ray
    /// refuses only on a pair). A hit that counts nothing (a mark, or an
    /// edge the ray passes by or through without crossing) is no party.
    /// Two parties lie on their faces where the ray meets them (`at`: a
    /// face's crossing, or where it passes an edge, in band of both its
    /// faces), so two faces of theirs `t` apart are met about `t` apart
    /// along the ray, less what the band lets an edge's passage slide
    /// along it. Not so where the ray crosses their carriers: on a ray
    /// shallow to a face, its carrier crossing lands far off the face,
    /// beside another face (PR 5422's review R2). Two
    /// parties whose gap along the ray, less both their slacks, is not
    /// definitely positive (decided on `order`, signed: within each
    /// other's rounding it is negative) are a pair, or a tie that grazes,
    /// on any two of their faces that do not meet
    /// ([`crate::side_reader::meet`]).
    ///
    /// The gap is handed back as read, undecided: whether it lies in
    /// the band is the caller's reading
    /// ([`crate::validate::in_band`]). Point containment refuses on it
    /// with its margin either way (`cast_ray`); the side reader takes
    /// a pair only on a gap in band and sets the ray aside on one that
    /// reaches past it (`side_reader::aimed_ray`).
    ///
    /// # Errors
    ///
    /// [`RayFault::InBand`] with the pair's first face, its gap and the
    /// other face; [`RayFault::Graze`] at a tie.
    pub(crate) fn pair_as<N: geom_core::decision::Names, U: Decide>(
        &self,
        body: &Body<U>,
        other: &Self,
        order: N,
        band: Band,
    ) -> Result<(), RayFault<(FaceKey, Indeterminate, FaceKey)>>
    where
        T: Decide,
    {
        if self.count == 0 || other.count == 0 {
            return Ok(());
        }
        // Signed: the gap less both slacks is negative where the two lie
        // within each other's, which is no gap at all. The gap is as
        // near as two roots are placed along the ray, and no order rests on
        // it: the two are in one cluster, summed.
        let along = decide(
            order,
            Margin::of((self.at - other.at).abs() - self.slack - other.slack),
            band,
        );
        if along.is_ok_and(|s| s == Sign::Positive) {
            return Ok(());
        }
        for a in self.faces() {
            for b in other.faces() {
                if crate::side_reader::meet(body, a, b) {
                    continue;
                }
                return Err(match along {
                    Err(diag) => RayFault::InBand((a, N::erase(diag), b)),
                    Ok(_) => RayFault::Graze,
                });
            }
        }
        Ok(())
    }

    /// The fault a sideless hit the count reached reads, `unread` a
    /// corner's, a wedge's or an unordered crossing's
    /// ([`crate::side_reader::MarkKind`]): a
    /// mark in band of the ray, else a crossing not placed, else a graze.
    pub(crate) fn unread<E>(
        hits: &[&Self],
        unread: impl FnOnce(crate::side_reader::MarkKind, [FaceKey; 2], Indeterminate) -> E,
    ) -> RayFault<E> {
        match hits.iter().find_map(|h| {
            let faces = [h.face, h.other.unwrap_or(h.face)];
            match h.mark {
                Some(Mark::SetAside(kind, gap)) => Some((kind, faces, gap)),
                Some(Mark::Wedge(ref sign)) => sign
                    .clone()
                    .escalate()
                    .map(|gap| (crate::side_reader::MarkKind::Wedge, faces, gap)),
                Some(Mark::Graze | Mark::Unplaced) | None => None,
            }
        }) {
            Some((kind, faces, gap)) => RayFault::InBand(unread(kind, faces, gap)),
            None if hits.iter().any(|h| matches!(h.mark, Some(Mark::Unplaced))) => {
                RayFault::Unsettled
            }
            None => RayFault::Graze,
        }
    }
}

/// A ray's crossings, each a [`RayHit`], placed along the ray on the
/// value channel ([`geom_core::Real::Value`]): every reading the walk takes of
/// them is a selection (an order, a pair, a count), and a spline face's
/// crossing is a proposal, whose place has no `T` (DUAL-DESIGN DL5.3).
pub(crate) type RayCrossings<T> = Crossings<Value<T>, RayHit<Value<T>>, Waiting<Value<T>>>;

/// **A place where the ray may meet what it reads nothing at**, on the
/// value channel, read only where the count reaches it
/// ([`Crossings::first_count_as`]). Nothing else of the ray rests on it:
/// one that the count turns before is never asked, so an undecided
/// reading of it is on no record.
///
/// **At an edge's end it waits where the two lines come closest**, a place
/// good to a rounding over their sine, and that is enough. Only a line edge
/// between two planar faces waits so ([`edge_meets`]). Both hold its line, and
/// the ray makes no wider an angle with either than with the line, so across
/// each of them the place is good to a distance's rounding:
/// - **a crossing of one of the two** is ordered by how far the place stands off
///   that face ([`OnSurfaces`]), so one shown before the end is before it. Where
///   the end is a mark the ray is in band of the line there, and so of the face.
///   So none is shown, but by what the line may stand off its face, within the
///   band's zero, and a count that holds one comes to the end with it;
/// - **a third face's** may be shown before the end where it comes after, since
///   the place may be far off across it. It is still ordered against the edge's
///   two faces as they are crossed. So where one of them is crossed first, the
///   count comes to the end as above; and where neither is, the third is the
///   first thing that the ray crosses.
///
/// **A member may be shown inside the end where its box is not**, and then
/// it meets the edge. A met edge stands for its two faces' crossings, wherever
/// along the ray they lie; a count that comes to one of these comes to all that
/// lies in band of it, a corner among it. So where a member may be inside, the
/// place waits at the near bound of these and the passage, and not of the
/// passage alone ([`ray_crossings`]). An edge met beside it, which the two mark
/// as a wedge, needs no bound of its own: it shares a face, so it stands for
/// that face's crossing too, where the place already waits, and no cluster that
/// holds it is shown before the place. One member can still refuse beside a box
/// that answers: an edge met by a gap nothing placed sets the ray aside
/// wherever along it it lies
/// (`work/attempts/a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside.md`).
#[derive(Debug)]
pub(crate) struct Waiting<T> {
    /// The faces of the edge it belongs to.
    faces: [FaceKey; 2],
    /// How far it lies past the ray's start, not shown behind it
    /// ([`edge_gap::behind`]).
    start: geom_core::k_stats::OneSided,
    /// Its faces' crossings, where a member may meet the edge and stand for
    /// them: what is shown before the place at the box is then shown before
    /// the edge at the member, by the same reading ([`OnSurfaces`]).
    runs: [Option<Run<T>>; 2],
    what: Place<T>,
}

/// What a [`Waiting`] place is.
#[derive(Debug)]
enum Place<T> {
    /// A vertex, `distance` from the ray.
    Vertex { distance: T },
    /// Where a line edge's line comes closest to the ray, not shown inside
    /// one of its ends nor past it.
    End {
        /// The readings that do not show it inside that end, nor past it
        /// ([`edge_meets`]).
        short: Box<[geom_core::k_stats::OneSided; 2]>,
        /// The two lines' distance ([`Reach::of_gap`]).
        gap: T,
    },
}

impl<T: Decide> Waiting<T> {
    /// **The mark the ray meets here**, at advance `at`, `None` where it is
    /// clear of it.
    /// - A vertex within the band of the ray is a corner, and one on it a
    ///   graze. Its distance, a short chain on in-box coordinates, is
    ///   decided as read: its rounding is the run's
    ///   (`geom_core::tolerance::admissible`), not charged here.
    /// - At an edge's end the ray is clear of the edge where it is
    ///   definitely past the band of its line. Else the place is in band of
    ///   the end, a graze, and the ray ends on the readings that left it
    ///   there.
    ///
    /// # Errors
    ///
    /// The fault of a mark in band of the ray's start ([`ray_walk::crossing_side`]).
    pub(crate) fn read<N: geom_core::decision::Names>(
        self,
        at: T,
        rows: RayRows<N>,
        band: Band,
    ) -> Result<Option<RayHit<T>>, RayFault<PointInSolidError>> {
        use geom_core::k_stats::{Magnitude, decide_magnitude};
        let mark = match self.what {
            Place::Vertex { distance } => {
                match decide_magnitude(rows.vertex(), Margin::of(distance), band) {
                    Ok(Magnitude::Positive) => return Ok(None),
                    Ok(Magnitude::Zero) => Mark::Graze,
                    Err(gap) => Mark::SetAside(crate::side_reader::MarkKind::Corner, N::erase(gap)),
                }
            }
            Place::End { short, gap } => {
                if matches!(Reach::of_gap(gap, rows, band), Reach::Past) {
                    return Ok(None);
                }
                let mut wanting = Wanting::default();
                for reading in short.iter() {
                    wanting.note(reading);
                }
                let _ = wanting.rests();
                Mark::Graze
            }
        };
        ray_walk::crossing_side(self.start.rests().map(|decided| decided.sign)).map_err(
            |fault| {
                fault.map(|diag| PointInSolidError::Escalated {
                    face: self.faces[0],
                    diag,
                })
            },
        )?;
        Ok(Some(RayHit::marked(self.faces, at, mark)))
    }
}

/// A scalar's value channel ([`geom_core::Real::Value`]).
type Value<T> = <T as geom_core::Real>::Value;

/// `x` on its value channel.
fn value<T: geom_core::Real>(x: T) -> Value<T> {
    x.without_tangent()
}

/// A spline face's crossing on the ray ([`spline_crossings`]): its
/// advance and its charge, on the value channel, and its side.
type SplineRoot<T> = ((Value<T>, Value<T>), RootSide);

/// **Whether advance `at`, on the value channel, lies ahead of `ray`'s
/// start**: [`geom::Ray::ahead`] read on the value channel.
fn ahead_of<N: geom_core::decision::Names, T: Decide>(
    ray: &geom::Ray<T>,
    at: Value<T>,
    site: N,
    band: Band,
) -> Result<Sign, N::Escalation> {
    let past = if geom_core::is_exact_zero(ray.start()) {
        at
    } else {
        at - ray.start().without_tangent()
    };
    decide(site, Margin::of(past), band)
}

/// A planar face's plane as one ray crosses it: the advance, the
/// crossing point and the face's outward sign there.
struct PlaneCross<T: geom_core::Real> {
    face: FaceKey,
    normal: Vec3<T>,
    t: T,
    p: Point3<T>,
    outward: Sign,
}

/// **The edges a ray meets**, each decided once, for both faces it
/// bounds: a line edge between two crossed planes by the census's closest
/// read of two lines ([`edge_meets`]), any other by where the ray passes
/// it ([`curved_edges`]). `met` holds each edge it passes within the band
/// of; `whole` and `read` the edges decided, met or not; `clear` those a
/// face's crossing may be read past by the turn of its loops; `marks`
/// where along the ray it meets what it reads nothing at
/// ([`RayHit::mark`]), and `waiting` where it may ([`Waiting`]). A seam
/// inside a face bounds nothing and is none of these.
struct EdgeMeets<T: geom_core::Real> {
    met: Vec<Met<T>>,
    /// The edges decided along the whole ray, met or not: each line edge
    /// between two crossed planes, and each edge to a face the ray does
    /// not reach ([`EdgeMeets::pass_left_out`]). The rest are decided at
    /// their faces' crossings alone.
    whole: std::collections::BTreeSet<crate::entity::EdgeKey>,
    /// Every edge decided, met or not: `whole` and the curved reading's
    /// ([`curved_edges`]).
    read: std::collections::BTreeSet<crate::entity::EdgeKey>,
    /// The edges a face's turn may be read past: every line edge between
    /// two crossed planes, met or not, as [`edge_meets`] inserts each pass
    /// before deciding its gap, and each curved edge read clear from every
    /// crossing of its faces, or whose face's carrier the ray definitely
    /// misses ([`curved_edges`]). A curved edge read past its span's end
    /// from one is not in it, and neither is a curved edge met. A met line
    /// here is harmless: the turn is read only for a face no edge is met
    /// at, so a face with a met line never takes it.
    clear: std::collections::BTreeSet<crate::entity::EdgeKey>,
    marks: Vec<RayHit<Value<T>>>,
    /// The places the count reads where it reaches them.
    waiting: Vec<(Value<T>, Waiting<Value<T>>)>,
    /// The vertices waiting so far, each once.
    vertices: Vec<crate::entity::VertexKey>,
}

/// **An edge the ray meets**, half a crossing for each of its faces: the
/// edge, its faces, the advance where the ray passes it, the span its
/// passage lies in along the ray, which carrier crossing of each face it
/// stands for, and how far the ray passes it.
#[derive(Clone)]
struct Met<T> {
    edge: crate::entity::EdgeKey,
    faces: [FaceKey; 2],
    at: T,
    span: (T, T),
    cross: [Cross; 2],
    gap: Gap,
}

/// Which carrier crossing of a face a met edge stands for: a planar
/// face's one plane crossing, or one root of a curved face's carrier
/// (an index into the ray's [`RootCross`]es).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cross {
    Plane,
    Root(usize),
}

/// **A root of a curved face's carrier** on the ray: the face, its
/// advance on the value channel, and how its outward sign is read there
/// ([`RootSide`]).
#[derive(Clone, Copy)]
struct RootCross<T: geom_core::Real> {
    face: FaceKey,
    t: Value<T>,
    /// Its charge ([`RayHit::slack`]).
    slack: Value<T>,
    /// The stretch of the ray that holds this root of its carrier alone.
    stretch: Stretch<Value<T>>,
    /// An analytic carrier's root as it was solved, and its point: its
    /// face's region and incidence are read there. `None` for a spline
    /// face's crossing, which is a proposal and holds no `T`; its region
    /// is read by its chart rectangle ([`RootSide::Spline`]).
    solved: Option<(T, Point3<T>)>,
    side: RootSide,
    which: Which,
}

/// **Which of its carrier's crossings a root is**, told alike by every face on
/// the carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    /// Its place among the roots. Each face on the carrier reads them all, in one
    /// order.
    Listed(usize),
    /// A cone's, by the way the ray makes it: a face may read one root where
    /// another reads both.
    Cone(ConeWay),
    /// A cone's apex, where the ray makes both ways at once.
    Apex,
}

impl<T: Decide> RootCross<T> {
    /// The root of `face`'s carrier that `line` crosses at `c`.
    fn through(face: FaceKey, line: geom::Line<T>, c: Crossing<T>, which: Which) -> Self {
        Self {
            face,
            t: value(c.t),
            slack: Value::<T>::zero(),
            stretch: c.stretch.map(value),
            solved: Some((c.t, line.at(c.t))),
            side: RootSide::Climbs(c.climbs),
            which,
        }
    }
}

/// How a root's outward sign is read.
#[derive(Clone, Copy)]
enum RootSide {
    /// The way its carrier's residual climbs along the ray there, which its
    /// door says ([`Crossing`]), folded with the face's sense.
    Climbs(Sign),
    /// At the root, where it counts: a cone's nappe and incidence.
    Cone,
    /// A spline face's crossing: its incidence on the chart's
    /// `S_u × S_v`, and the chart rectangle that holds it and no other
    /// crossing, which the trim places.
    Spline { incidence: Sign, rect: [f64; 4] },
}

/// **Every edge of `body` with a face of `faces` on both its sides**, a
/// seam inside one of them included, read off those faces' own loops. In
/// key order, which is the arena's, whichever face an edge was found on:
/// what a ray decides is recorded in the order it asks.
fn edges_between<T: geom_core::Real>(
    body: &Body<T>,
    faces: &std::collections::BTreeSet<FaceKey>,
) -> std::collections::BTreeSet<crate::EdgeKey> {
    faces
        .iter()
        .flat_map(|&face| body.proven_face(face).edges())
        .filter(|edge| faces.contains(&edge.across))
        .map(|edge| edge.edge)
        .collect()
}

/// The edges and vertices the ray `q + s·d` passes ([`EdgeMeets`]).
///
/// - **A vertex** of a decided edge waits where the ray comes closest to
///   it ([`Waiting`]), and is read where the count reaches it.
/// - **An edge** passed behind the ray's start, or past one of its ends,
///   where its vertex is nearer, reads nothing, and is not asked its gap.
///   Both are read as distances from the lines, and not along them
///   ([`crate::census::RayPass`]).
///   One whose lines' gap is within the band ([`edge_gap`]) and
///   whose closest point lies definitely inside it is met; one whose
///   gap nothing read sets the ray aside there. One whose
///   closest point is shown neither inside an end nor past it is not met,
///   and waits there: the ray grazes, which no reading here places.
/// - **A wedge** is a face two met edges bound: it is narrower than the
///   band where the ray passes it, and both marks stand. The half rule
///   would count that face once at each edge, half a crossing each,
///   where the ray crosses it once or not at all, and read `In` outside
///   a turned needle (`r1s_witnesses_outside_a_turned_needle_read_outside`).
///   Two met edges at one vertex of different faces are no wedge: no
///   face is met twice.
///
/// A mark matters only where the count reaches it
/// ([`Crossings::first_count_as`]).
#[allow(clippy::too_many_arguments)] // the ray, the planes and the rows, no less
fn edge_meets<N: geom_core::decision::Names, T: Decide>(
    body: &Body<T>,
    planes: &[PlaneCross<T>],
    ray: &geom::Ray<T>,
    reach: T,
    band: Band,
    rows: RayRows<N>,
) -> Result<EdgeMeets<T>, RayFault<PointInSolidError>> {
    let top = reach * T::from_f64(2.0);
    let crossed: std::collections::BTreeSet<FaceKey> = planes.iter().map(|c| c.face).collect();
    // The face walk answers a loop that does not close, or a record that
    // does not resolve, with a panic. No such body gets here: tier 1 is
    // swept at every public door, and each of these faces' loops was
    // walked by its own boundary reading before the ray was cast.
    let edges = edges_between(body, &crossed);
    let passes = crate::census::line_passes(body, (ray, top), edges);
    let mut meets = EdgeMeets {
        met: Vec::new(),
        whole: std::collections::BTreeSet::new(),
        read: std::collections::BTreeSet::new(),
        clear: std::collections::BTreeSet::new(),
        marks: Vec::new(),
        waiting: Vec::new(),
        vertices: Vec::new(),
    };
    for pass in &passes {
        for v in pass.ends {
            meets.vertex(
                body,
                v,
                [pass.faces.0, pass.faces.1],
                (ray, top),
                band,
                rows,
            )?;
        }
    }
    for pass in passes {
        meets.whole.insert(pass.edge);
        meets.read.insert(pass.edge);
        meets.clear.insert(pass.edge);
        let faces = [pass.faces.0, pass.faces.1];
        let crate::census::RayPass {
            gap,
            ahead,
            inside,
            along,
            ..
        } = pass.read;
        let start = edge_gap::off_start(ahead, rows, band);
        if start.prunes(SizedPass::Negative).is_some() {
            continue;
        }
        // Where the lines come closest, against each end of the edge: past
        // one it is no place of the edge's, and the edge is met only where
        // it is inside both.
        let short = inside.into_iter().find_map(|m| {
            let read = |why| one_sided(rows.edge_span(), Margin::of(m), band, why);
            let waits = "not shown, the edge waits, and refuses or lies past the count's turn; what \
                         a member meets is argued at `Waiting`, and drawn in `waiting_rows`";
            let inside = read(waits);
            if inside.prunes(SizedPass::Positive).is_some() {
                return None;
            }
            let vertex = "a proof: past an end the ray is nearer the end's vertex, which is read, \
                          and an edge not shown so waits there";
            Some([inside, read(vertex)])
        });
        if let Some(short) = short {
            if short[1].prunes(SizedPass::Negative).is_none() {
                let what = Place::End {
                    short: Box::new(short),
                    gap: value(gap),
                };
                meets.wait((faces, along), start, what);
            }
            continue;
        }
        let gap = match Reach::of_gap(gap, rows, band) {
            Reach::Past => continue,
            Reach::Within(gap) => gap,
            Reach::Unplaced(diag) => return Err(edge_gap::set_aside(pass.faces.0, diag)),
        };
        meets.meet(Met {
            edge: pass.edge,
            faces,
            at: along,
            span: (along, along),
            cross: [Cross::Plane; 2],
            gap,
        });
    }
    Ok(meets)
}

impl<T: Decide> EdgeMeets<T> {
    /// **Decides each edge between a face read and one left out**: the
    /// edge lies in the box of the second, which the ray does not reach,
    /// so the ray passes it past the band, everywhere along it, and past
    /// both its vertices ([`RayFaces::left_out`]).
    ///
    /// It is not entered as one a face's turn may be read past. The ray
    /// is as clear of it as of any, but over a box of points the turn can
    /// refuse a face that the in-face walk places, and reading every face
    /// takes the walk there.
    fn pass_left_out(&mut self, body: &Body<T>, faces: &RayFaces<'_, T>) {
        for (face, _) in faces.iter() {
            for e in body.proven_face(face).edges() {
                if e.across != face && faces.left_out(e.across) {
                    self.whole.insert(e.edge);
                    self.read.insert(e.edge);
                }
            }
        }
    }

    /// **Marks the ray at advance `at`** against `faces` ([`Mark`]), on
    /// the value channel with the walk's other hits.
    fn mark(&mut self, faces: [FaceKey; 2], at: T, mark: Mark) {
        self.marks
            .push(RayHit::marked(faces, at.without_tangent(), mark));
    }

    /// **`what` waits at advance `at`** ([`Waiting`]), `start` what the
    /// ray's start is against it.
    fn wait(
        &mut self,
        (faces, at): ([FaceKey; 2], T),
        start: geom_core::k_stats::OneSided,
        what: Place<Value<T>>,
    ) {
        let place = Waiting {
            faces,
            start,
            runs: [None; 2],
            what,
        };
        self.waiting.push((at.without_tangent(), place));
    }

    /// **Vertex `v`** of an edge between `faces` waits where `ray` comes
    /// closest to it, once per vertex, by its distance from the ray
    /// between its start and advance `top`; behind the start it is no place
    /// of the ray's.
    fn vertex<N: geom_core::decision::Names>(
        &mut self,
        body: &Body<T>,
        v: crate::entity::VertexKey,
        faces: [FaceKey; 2],
        (ray, top): (&geom::Ray<T>, T),
        band: Band,
        rows: RayRows<N>,
    ) -> Result<(), RayFault<PointInSolidError>> {
        if self.vertices.contains(&v) {
            return Ok(());
        }
        self.vertices.push(v);
        let at = body
            .get_vertex(v)
            .and_then(|vx| body.get_point(vx.point))
            .copied()
            .ok_or(RayFault::Fatal(PointInSolidError::CorruptFace {
                face: faces[0],
            }))?;
        let along = ray.line().param(at);
        let start = edge_gap::behind(ray, along, rows, band);
        // Not shown behind it, the vertex waits, and rests on this reading.
        if start.prunes(SizedPass::Negative).is_some() {
            return Ok(());
        }
        let distance = ray
            .line()
            .distance_within(at, (ray.start(), top))
            .max(T::zero())
            .without_tangent();
        self.wait((faces, along), start, Place::Vertex { distance });
        Ok(())
    }

    /// **Records `met`**. A face it shares with an edge already met is a
    /// wedge: both are marked ([`Gap::mark`]).
    fn meet(&mut self, met: Met<T>) {
        if let Some(other) = self
            .met
            .iter()
            .find(|w| w.faces.iter().any(|f| met.faces.contains(f)))
            .cloned()
        {
            let mark = met.gap.mark(&other.gap);
            self.mark(met.faces, met.at, mark.clone());
            self.mark(other.faces, other.at, mark);
        }
        self.met.push(met);
    }
}

/// What a turn of a face's loops is read under: the band and the ray's
/// rows.
#[derive(Clone, Copy)]
struct TurnRay<N> {
    band: Band,
    rows: RayRows<N>,
}

/// **Whether a ray crosses planar `face` at `p`**, off the turn of its
/// loops about `p` ([`loop_turn`]); `None` where an edge of it is neither
/// a line nor a circle arc. The caller reads it only where every edge
/// bounding `face` is one the ray was decided clear of
/// ([`EdgeMeets::clear`]), so `p`, a point of the ray, lies off every one,
/// and a seam inside the face, which bounds nothing and was read nowhere,
/// is left out of the turn ([`loop_turn`]). The turn is `±2π` inside the
/// face and `0` outside it, to rounding: `|turn| − π` is `±π`, definite
/// by construction ([`turned_inside`]). No auxiliary direction is cast,
/// so no tie the face's geometry does not hold is ever decided.
fn crosses_by_turn<N: geom_core::Names, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (normal, p): (Vec3<T>, Point3<T>),
    arm: Lever<T>,
    ray: TurnRay<N>,
) -> Result<Option<bool>, RayFault<PointInSolidError>> {
    match loop_turn(body, face, normal, p, |x| x)? {
        Some(turn) => turned_inside(face, turn, arm, ray).map(Some),
        None => Ok(None),
    }
}

/// **Whether a root `p` of a cylinder face's wall lies in the face**, off
/// the turn of its loops about `p` on an image of the wall in a plane
/// ([`loop_turn`]); `None` where an edge of it is neither a ruling nor a
/// circle (an oblique section). The wall `(origin, axis, radius)` minus
/// nothing is an annulus: a point at height `h` along the axis and
/// radial direction `s` goes to `ρ(h − h_p)·s`, `s` read in the frame of
/// `p`'s own radial and `ρ(Δ) = 1 + Δ/(|Δ| + radius)`, which rises from
/// `0` to `2` and is `1` at `p`. It is one to one and continuous, carries
/// every ruling to a segment of a ray from the origin and every circle on
/// the wall (a parallel) to a circle about it, so the face's image is a
/// region of the plane bounded by its loops' images, and `p`'s image lies
/// in it exactly when `p` lies in the face; the face's own seam, a ruling
/// its image walks out and back, is left out of the turn. The caller reads
/// it only where the face is met at no edge and every edge bounding it is
/// one the ray was decided clear of ([`EdgeMeets::clear`]), so `p` lies
/// off every one; `None` too where `p` lies nearer an edge than twice how
/// far the edge is off its ruling or parallel (`SolidPointRead::WallTurnTrue`,
/// below). The turn is read as a planar face's is ([`turned_inside`]): no
/// path is walked.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn wall_crosses_by_turn<N: geom_core::Names, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (origin, axis, radius): (Point3<T>, UnitVec3<T>, T),
    (p, arm): (Point3<T>, Lever<T>),
    ray: TurnRay<N>,
) -> Result<Option<bool>, RayFault<PointInSolidError>> {
    let band = ray.band;
    let radius = radius.abs();
    let split = |x: Point3<T>| {
        let (h, radial) = geom::Line { origin, dir: axis }.param_and_offset(x);
        (h, radial.normalize())
    };
    let (h_p, e1) = split(p);
    let e2 = axis.get().cross(e1);
    let image = |x: Point3<T>| {
        let (h, s) = split(x);
        let dh = h - h_p;
        let rho = T::one() + dh / (dh.abs() + radius);
        Point3::new(s.dot(e1) * rho, s.dot(e2) * rho, T::zero())
    };
    // The image carries a ruling to a segment, and a circle to a circle,
    // exactly where the ruling lies along the axis and the circle is a
    // parallel. Tier 3 admits an edge off that by its band's zero
    // (`geom_brep::CylinderFaceRead::CircleTilt`, `geom_brep::MeridianRead::Axial`), so off it by
    // up to `√(2εr)` along the axis: where `p` lies nearer the edge than
    // twice how far the edge is off, the image may misplace it, and the
    // face is not read so here. For an edge on its line or parallel the
    // margin is `p`'s clearance of it, which every crossing read definite.
    //
    // The factor 2 is argued, not demonstrated: no fixture reads wrong
    // under factor 1, and none is pinned. Off-line numerics (not kept)
    // put the image's misplacement zone, as a share of `off`, below 1
    // for a ruling drifting linearly round the wall (about 0.25 at a
    // length of twice the radius, approaching 1 only as length over
    // radius grows without bound), and at about `off/(2r)` for a tilted
    // circle, whose image the two three-point arcs carry to first order;
    // a circle's centre off the axis moves no image at all. So factor 1
    // can be made red by no pose, and factor 0 only by a ruling drifting
    // by far more than the band, which a valid body bounds by a plane
    // through that ruling: not built.
    for e in body.proven_face(face).edges() {
        if e.across == face {
            continue;
        }
        let Some(curve) = body
            .linked_edge(e.edge, crate::entity::EntityId::HalfEdge(e.half), "edge")
            .certified()
        else {
            return Ok(None);
        };
        let off = match *curve.carrier() {
            geom::Curve3::Line(geom::Line { origin: o, dir }) => {
                let (t0, t1) = curve.params();
                let start = geom::Line {
                    origin: o + dir.get() * t0,
                    dir,
                };
                geom_brep::ruling_miss(
                    &start,
                    (T::zero(), t1 - t0),
                    geom_brep::Ruling::Axis(axis.get()),
                )
                .value()
            }
            geom::Curve3::Circle(circle) => {
                let (center, normal) = (circle.frame().origin(), circle.axis());
                let r = circle.radius();
                r.abs() * normal.normalize().cross(axis.get()).norm()
                    + geom::Line { origin, dir: axis }.distance(center)
            }
            _ => return Ok(None),
        };
        let Some(clear) = edge_clearance(body, &e, p, None) else {
            return Ok(None);
        };
        if decide(
            SolidPointRead::WallTurnTrue,
            Margin::of(clear - off * T::from_f64(2.0)),
            band,
        ) != Ok(Sign::Positive)
        {
            return Ok(None);
        }
    }
    let up = Vec3::new(T::zero(), T::zero(), T::one());
    match loop_turn(body, face, up, image(p), image)? {
        Some(turn) => turned_inside(face, turn, arm, ray).map(Some),
        None => Ok(None),
    }
}

/// Whether a loop turn `turn` about a point says it lies inside: the
/// turn is `±2π` inside and `0` outside, to rounding, so `|turn| − π` is
/// `±π`, definite by construction, and is read under `winding` through
/// the unlogged door (`k_stats::check_unlogged`, ledger row F23 of
/// `docs/predicate-dimension-audit.md`), so no verdict log, flip lane or
/// tie census counts it as a margin.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F23): the winding's undecided outcome ends the ray, an attempt of the side reader's door or the ray walk's, whose frame holds it"
)]
fn turned_inside<N: geom_core::Names, T: Decide>(
    face: FaceKey,
    turn: T,
    arm: Lever<T>,
    ray: TurnRay<N>,
) -> Result<bool, RayFault<PointInSolidError>> {
    Ok(geom_core::k_stats::check_unlogged(
        ray.rows.winding(),
        (turn.abs() - T::pi()) * arm.length(),
        ray.band,
        "F23",
    )
    .map_err(|diag| {
        RayFault::InBand(PointInSolidError::Escalated {
            face,
            diag: N::erase(diag),
        })
    })? == Sign::Positive)
}

/// **`n̂·(u × w)` and `u·w` of two vectors across the unit `normal`**,
/// the dot read as `(n̂ × u)·(n̂ × w)`: equal to `u·w` where neither has
/// a part along `n̂`, and it multiplies nothing along `n̂`. At `f64` it
/// is `u·w` to rounding; at `Interval` and `Sym` a part along the
/// normal that two points' enclosures share is never squared into the
/// dot. It chooses no frame ([`Vec3::orthonormal_basis`] selects one).
///
/// Kept for a value the read door does not narrow
/// ([`geom_core::Real::meet_readings`] says which): on a boxed body whose
/// margins hold an opaque value, `u·w` sums the squared width of the
/// height its points share, and no ray reads the body's side.
fn planar_cross_dot<T: Decide>(normal: Vec3<T>, u: Vec3<T>, w: Vec3<T>) -> (T, T) {
    (normal.dot(u.cross(w)), normal.cross(u).dot(normal.cross(w)))
}

/// **The turn of `face`'s loops about `p`**, about `normal`, every point
/// of them first carried by `map` (the identity for a planar face, which
/// `p` lies in; an image of a curved face in the plane `p`'s image lies
/// in): a line edge, carried to a segment, turns by the angle its ends
/// make at `p`, and a circle arc, carried to a circle arc, by [`arc_turn`]
/// over its two halves, each read across the normal ([`planar_cross_dot`]). `None`
/// where an edge is neither.
fn loop_turn<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    map: impl Fn(Point3<T>) -> Point3<T>,
) -> Result<Option<T>, RayFault<PointInSolidError>> {
    let corrupt = || RayFault::Fatal(PointInSolidError::CorruptFace { face });
    let at = |v| {
        body.get_vertex(v)
            .and_then(|vx| body.get_point(vx.point))
            .map(|&x| map(x))
            .ok_or_else(corrupt)
    };
    let angle = |a: Point3<T>, b: Point3<T>| {
        let (cross, dot) = planar_cross_dot(normal, a - p, b - p);
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        cross.atan2(dot)
    };
    let mut turn = T::zero();
    for e in body.proven_face(face).edges() {
        // A seam inside the face is walked once each way, and its two
        // turns cancel: it is left out, not summed, since in floats two
        // passes whose products vanish both read `atan2(+0, x < 0) = π`.
        if e.across == face {
            continue;
        }
        let (a, b) = (at(e.ends[0])?, at(e.ends[1])?);
        let curve = body
            .edge(e.edge)
            .and_then(crate::live::EdgeView::certified)
            .ok_or_else(corrupt)?;
        match *curve.carrier() {
            geom::Curve3::Line(_) => turn = turn + angle(a, b),
            geom::Curve3::Circle(..) => {
                let on = |f: f64| {
                    along_half(body, e.half, f)
                        .map(|(x, _)| map(x))
                        .ok_or_else(corrupt)
                };
                let m = on(0.5)?;
                turn = turn
                    + arc_turn(normal, p, (a, on(0.25)?, m))
                    + arc_turn(normal, p, (m, on(0.75)?, b));
            }
            _ => return Ok(None),
        }
    }
    Ok(Some(turn))
}

/// [`loop_turn`] of planar `face` about `p`, for the rows that hold its
/// enclosure over a box.
#[cfg(test)]
pub(crate) fn planar_turn<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
) -> Option<T> {
    loop_turn(body, face, normal, p, |x| x).ok().flatten()
}

/// **The turn about `p` of a circle arc** from `a` through `m` to `b`,
/// at most half a turn, about `normal`, in the plane of `p`: the change
/// in the direction from `p` to the arc's point as it runs from `a` to
/// `b`. As complex numbers in that plane, `M(x) = (x − a)/(x − b)` carries
/// the arc's circle to a line through the origin and the arc to the
/// half of it `M(m)` lies on, so the turn is
/// `Arg(−conj M(m)) − Arg(−M(p) conj M(m))`, whose one cut is the arc
/// itself: it asks no question, as a chord's turn and a test of which
/// side of the chord `p` lies would, and `p` lies clear of the arc. Each
/// `M` is read by its numerator `(x − a)·conj(x − b)`, the positive
/// scale `|x − b|²` turning no argument.
fn arc_turn<T: Decide>(
    normal: Vec3<T>,
    p: Point3<T>,
    (a, m, b): (Point3<T>, Point3<T>, Point3<T>),
) -> T {
    let numerator = |x: Point3<T>| {
        let (cross, dot) = planar_cross_dot(normal, x - b, x - a);
        (dot, cross)
    };
    let ((pr, pi), (mr, mi)) = (numerator(p), numerator(m));
    let zero = T::zero();
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    mi.atan2(zero - mr) - (zero - (pi * mr - pr * mi)).atan2(zero - (pr * mr + pi * mi))
}

/// **The point of half-edge `half`'s curve at fraction `f` of its span,
/// as the half walks it**, and the curve's derivative there in that
/// direction: the one reading of a half-edge's walk along its carrier.
/// `None` where the half does not resolve, its edge does not claim it,
/// or its edge is null scaffolding; the edge and its curve are links,
/// whose miss panics.
pub(crate) fn along_half<T: Decide>(
    body: &Body<T>,
    half: crate::entity::HalfEdgeKey,
    f: f64,
) -> Option<(Point3<T>, Vec3<T>)> {
    let edge = body.get_half_edge(half)?.edge;
    let view = body.linked_edge(edge, crate::entity::EntityId::HalfEdge(half), "edge");
    let plus = view.record().claim(half)?.plus;
    let curve = view.certified()?;
    let (t0, t1) = curve.params();
    // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a caller's
    //   fraction held as f64): a fixed fraction of a circle arc's span, as the half-edge walks it:
    //   a sample point of the arc whose turn is read
    let t = t0 + (t1 - t0) * T::from_f64(if plus { f } else { 1.0 - f });
    let d = curve.carrier().deriv(t);
    Some((curve.carrier().eval(t), if plus { d } else { -d }))
}

/// **A lower bound on the distance from `m` to the edge of `e`**, a line
/// or a circle arc: its carrier's closed-form distance from the edge's
/// span ([`geom::Curve3::distance_within`]), the segment between its
/// vertices for a line. `None` for another edge.
///
/// With `across` a planar face's unit normal, a line edge is read
/// across it: the distance from `n̂ × (m − a)` to the segment along
/// `n̂ × (b − a)`. `n̂ ×` drops a vector's part along the normal and
/// turns the rest a quarter turn, so this is never more than the
/// distance, and is the distance where `m` and the edge lie in one
/// plane across `n̂`. At `f64` the two readings agree to rounding
/// there; at `Interval` and `Sym` a part along the normal that the
/// points' enclosures share is not summed, which is what it is kept for,
/// at a value the read door does not narrow
/// ([`geom_core::Real::meet_readings`] says which).
pub(crate) fn edge_clearance<T: Decide>(
    body: &Body<T>,
    e: &crate::live::FaceEdge,
    m: Point3<T>,
    across: Option<Vec3<T>>,
) -> Option<T> {
    let at = |v| Some(*body.get_point(body.get_vertex(v)?.point)?);
    let curve = body
        .edge(e.edge)
        .and_then(crate::live::EdgeView::certified)?;
    match *curve.carrier() {
        geom::Curve3::Line(_) => {
            let (a, b) = (at(e.ends[0])?, at(e.ends[1])?);
            // The chord and the point, each turned across the normal
            // where one is given.
            let o = Point3::new(T::zero(), T::zero(), T::zero());
            let (from, to, at) = match across {
                Some(n) => (o, o + n.cross(b - a), o + n.cross(m - a)),
                None => (a, b, m),
            };
            let (line, length) = geom::Line::chord(from, to);
            geom::Curve3::Line(line).distance_within(at, (T::zero(), length))
        }
        geom::Curve3::Circle(_) => curve.carrier().distance_within(m, curve.params()),
        _ => None,
    }
}

/// Whether every edge bounding `face` is one of `read`: a seam inside it
/// (an edge both of whose sides are the face) bounds nothing, owes no
/// reading, and is never one of `read`.
///
/// # Panics
///
/// Where `face`, a face the ray read, or its boundary walk does not
/// resolve ([`crate::live::FaceView::edges`]).
fn every_bound_read<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceKey,
    read: &std::collections::BTreeSet<crate::entity::EdgeKey>,
) -> bool {
    body.proven_face(face)
        .edges()
        .iter()
        .all(|e| e.across == face || read.contains(&e.edge))
}

/// Whether every edge of `face`, a seam inside it included, is one of
/// `read`.
///
/// # Panics
///
/// As [`every_bound_read`].
fn every_edge_read<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceKey,
    read: &std::collections::BTreeSet<crate::entity::EdgeKey>,
) -> bool {
    body.proven_face(face)
        .edges()
        .iter()
        .all(|e| read.contains(&e.edge))
}

/// The roots of a ray's trimmed curved carriers, and the faces whose
/// carriers it definitely misses, or whose ball, on a cone
/// ([`cone_door`]), both off it by more than the band ([`carrier_roots`]).
type CarrierRoots<T> = (Vec<RootCross<T>>, Vec<FaceKey>);

/// The higher-ranked of a kept fault and `fault`, raised at `face`
/// ([`RayFault::rank`]); of two of one rank, the lesser face's, so the
/// ray's fault does not turn on the order its faces are read in.
fn worse<E>(
    kept: Option<(FaceKey, RayFault<E>)>,
    face: FaceKey,
    fault: RayFault<E>,
) -> Option<(FaceKey, RayFault<E>)> {
    match kept {
        Some((at, k))
            if (k.rank(), core::cmp::Reverse(at)) >= (fault.rank(), core::cmp::Reverse(face)) =>
        {
            Some((at, k))
        }
        _ => Some((face, fault)),
    }
}

/// **What the unread faces of one carrier crossing leave of it**, `open`
/// each face's root and the fault it read, `None` on its boundary: the
/// mark the crossing takes, a reading that stopped on no margin ahead of a
/// boundary, or `None` where no face is unread.
///
/// # Errors
///
/// The worst fault that sets the whole ray aside ([`worse`]), which claims
/// no more than the unsettled readings beside it do
/// ([`RayFault::beside_unsettled`]).
fn unread_crossing<R>(
    open: Vec<(R, Option<RayFault<PointInSolidError>>)>,
    face: impl Fn(&R) -> FaceKey,
) -> Result<Option<(R, Mark)>, RayFault<PointInSolidError>> {
    let (mut fault, mut unplaced, mut boundary) = (None, None, None);
    for (r, why) in open {
        match why {
            None => boundary = boundary.or(Some((r, Mark::Graze))),
            Some(RayFault::Unsettled) => unplaced = unplaced.or(Some((r, Mark::Unplaced))),
            Some(f) => fault = worse(fault, face(&r), f),
        }
    }
    match fault {
        Some((_, fault)) if unplaced.is_some() => Err(fault.beside_unsettled()),
        Some((_, fault)) => Err(fault),
        None => Ok(unplaced.or(boundary)),
    }
}

impl RayFault<PointInSolidError> {
    /// **The fault of a reading that ended on it beside one that did not
    /// settle**: a sliver no box moves is not the end of the question then,
    /// since a narrower box may settle the other, so it is terminal no
    /// more. A refusal whose sliver this cannot say it of keeps no margin.
    /// A graze beside one says no more than that the ray did not settle.
    /// A limit stays one
    /// (`work/leafrecord/a-limit-beside-an-unsettled-ray-still-reads-nothing-at-every-member.md`).
    fn beside_unsettled(self) -> Self {
        use geom_core::k_stats::AttemptEnd;
        use ray_walk::AttemptRefusal;
        match self {
            Self::InBand(PointInSolidError::Escalated { face, diag }) => {
                Self::InBand(PointInSolidError::Escalated {
                    face,
                    diag: diag.beside_unsettled(),
                })
            }
            Self::InBand(e) if matches!(e.ending(), AttemptEnd::Undecided(diag) if diag.encloses_in_band()) => {
                Self::Unsettled
            }
            Self::Graze | Self::Unread => Self::Unsettled,
            fault => fault,
        }
    }
}

/// The window of `line`'s parameter that can reach `ball`, which holds a cone
/// face: no point of the line off it is on the face.
fn cone_run<T: Decide>(line: geom::Line<T>, ball: geom_brep::ExtentBall<T>) -> (T, T) {
    ball.range_along(line.origin, line.dir.get())
}

/// **A ray against a cone face's carrier**: the line × cone door
/// ([`line_cone_roots`]) read over the window of the ray's line that
/// can reach the face ([`cone_run`]).
/// Its two roots, or the one that can be on the run, a definite miss, or the
/// apex's double root, where the cone has no tangent plane.
///
/// A ray whose line passes far off the ball ([`root_off_the_face`]) misses the
/// face, and the cone is not read: its carrier runs on without end, and the
/// window can stand farther from the apex than the door reads.
///
/// # Errors
///
/// A graze: a ray needs an outward side at each crossing, so what the
/// door leaves undecided (a tangency, a line along a generator, an apex
/// past the rounding reach of the run) grazes. A rung in band, escalated at
/// `face`.
fn cone_door<T: geom_brep::ScalarLanes>(
    ray: &geom::Ray<T>,
    (cone, face): ((geom::Line<T>, geom::ConeSlope<T>), FaceKey),
    ball: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<ConeRoots<T>, RayFault<PointInSolidError>> {
    let line = ray.line();
    let along = line.dir.get();
    let nearest = line.at((ball.center() - line.origin).dot(along));
    if root_off_the_face(ball, nearest) {
        return Ok(ConeRoots::Miss);
    }
    line_cone_roots(line, cone, cone_run(line, ball), band)
        .map_err(|diag| RayFault::InBand(PointInSolidError::Escalated { face, diag }))?
        .map_err(|_| RayFault::Graze)
}

/// **The roots of each trimmed curved face's carrier** on the ray `q +
/// s·d` (a wall's, a cone's, a sphere patch's, a torus patch's), before
/// any region reads them, and the faces whose carriers the ray
/// definitely misses. The edge reading ([`curved_edges`]) stands an edge
/// for one root of each curved face it bounds; [`ray_crossings`] tests
/// the rest against their faces' regions.
///
/// The wall arm (M5 PR 9): the ray meets the infinite wall at the roots
/// of a quadratic in metres; a tangent ray (discriminant in the zero
/// band) grazes, and an axis-parallel one misses only where `q`'s
/// residual is definitely past the escalate threshold. The near root
/// enters the wall's chart and the far one leaves it, read off the
/// decided discriminant (`d·rad = ∓√disc` at the roots).
///
/// The cone arm: the line × cone door's roots on the double cone over
/// the run inside the ball holding the face ([`cone_door`]); a ray
/// parallel to a generator crosses once
/// (`bool2_r1_probes::probe_generator_parallel_schedule_rays_are_answered`),
/// and one along a generator or tangent grazes. A ray through the apex has one double
/// root there, a root as any other: no crossing where the face's region
/// puts it outside, as at a frustum's missing apex, and sideless where the
/// face holds it ([`root_outward`]). Both roots lie within two of the
/// band's zeros of the apex, so a region that places it past the
/// escalation places both.
///
/// The sphere patch: [`line_sphere_roots`], the near root entering the
/// ball and the far one leaving it. The torus patch: its crossings, counted
/// on the surface ([`TorusRay::crossings`]).
///
/// # Errors
///
/// A graze, or a decision in band.
fn carrier_roots<N: geom_core::decision::Names, T: geom_brep::ScalarLanes>(
    faces: &RayFaces<'_, T>,
    ray: &geom::Ray<T>,
    reach: T,
    band: Band,
    rows: RayRows<N>,
) -> Result<CarrierRoots<T>, RayFault<PointInSolidError>> {
    let q = ray.line().origin;
    let (mut roots, mut missed) = (Vec::new(), Vec::new());
    // Each face's fault, the highest kept: the ray's, whatever order its
    // faces are read in.
    let mut worst: Option<(FaceKey, RayFault<PointInSolidError>)> = None;
    let mut unsettled = false;
    for (face, geo) in faces.iter() {
        let read = (|| {
            let escalate = |diag| RayFault::InBand(PointInSolidError::Escalated { face, diag });
            let first = roots.len();
            let line = ray.line();
            // A cone's are offered by the way the ray makes them, and a spline's
            // with a slack, each by its own arm.
            let through: Vec<Crossing<T>> = match *geo {
                FaceGeo::Cylinder {
                    axis: wall, radius, ..
                } => match line_wall_roots(ray.line(), wall, radius, reach, band)
                    .map_err(|fault| escalate(fault.diag))?
                {
                    WallRoots::Miss => {
                        missed.push(face);
                        Vec::new()
                    }
                    WallRoots::AxisParallel => {
                        if !clear_of_carrier(wall_elevation(wall, radius, q), face, band, rows)? {
                            return Err(RayFault::Graze);
                        }
                        Vec::new()
                    }
                    WallRoots::Tangent => return Err(RayFault::Graze),
                    WallRoots::Two(ts) => Crossing::pair(ts).to_vec(),
                },
                FaceGeo::EllipticCylinder { frame, section, .. } => {
                    match line_elliptic_roots(ray.line(), (&frame, section), reach, band)
                        .map_err(|fault| escalate(fault.diag))?
                    {
                        WallRoots::Miss => {
                            missed.push(face);
                            Vec::new()
                        }
                        WallRoots::AxisParallel => {
                            let elevation = elliptic_elevation(&frame, section, q);
                            if !clear_of_carrier(elevation, face, band, rows)? {
                                return Err(RayFault::Graze);
                            }
                            Vec::new()
                        }
                        WallRoots::Tangent => return Err(RayFault::Graze),
                        WallRoots::Two(ts) => Crossing::pair(ts).to_vec(),
                    }
                }
                FaceGeo::Cone {
                    axis: cone,
                    slope,
                    ref region,
                    ..
                } => {
                    let Some(ball) = region.apex_ball() else {
                        unreachable!("a cone face's region holds its ball about the apex")
                    };
                    let mut push = |t: T, stretch: Stretch<T>, which| {
                        roots.push(RootCross {
                            face,
                            t: value(t),
                            slack: Value::<T>::zero(),
                            stretch: stretch.map(value),
                            solved: Some((t, line.at(t))),
                            side: RootSide::Cone,
                            which,
                        });
                    };
                    match cone_door(ray, ((cone, slope), face), ball, band)? {
                        // The way in and the way out, either of them first
                        // along the ray.
                        ConeRoots::Two(ts) => {
                            let [into, out] = Stretch::halves(ts);
                            push(ts[0], into, Which::Cone(ConeWay::In));
                            push(ts[1], out, Which::Cone(ConeWay::Out));
                        }
                        // Nothing says where off the run the other is, and a
                        // longer face of the cone may read both.
                        ConeRoots::One(t, way) => {
                            push(t, Stretch::over(cone_run(line, ball)), Which::Cone(way));
                        }
                        ConeRoots::Miss => missed.push(face),
                        ConeRoots::Apex(t) => push(t, Stretch::whole(), Which::Apex),
                    }
                    return Ok(());
                }
                FaceGeo::SpherePatch { globe, .. } => {
                    match globe.roots(ray.line(), band).map_err(escalate)? {
                        WallRoots::Two(ts) => Crossing::pair(ts).to_vec(),
                        WallRoots::Tangent => return Err(RayFault::Graze),
                        WallRoots::Miss | WallRoots::AxisParallel => {
                            missed.push(face);
                            Vec::new()
                        }
                    }
                }
                FaceGeo::TorusPatch {
                    axis: torus,
                    major_radius,
                    minor_radius,
                    ..
                } => {
                    let ray = TorusRay {
                        line,
                        torus,
                        major_radius,
                        minor_radius,
                    };
                    let found = torus_crossings(face, ray.crossings(band))?;
                    if found.is_empty() {
                        missed.push(face);
                    }
                    found
                }
                FaceGeo::Spline { ref surface, .. } => {
                    let clear = |(lo, hi): (Value<T>, Value<T>)| {
                        let (q, d) = (line.origin.map(value), line.dir.get().map(value));
                        let r = (hi - lo).abs() / Value::<T>::from_f64(2.0);
                        let c = q + d * geom::mid_param(lo, hi);
                        ball_holds_none(geo, (c, r), band)
                    };
                    for ((t, slack), side) in
                        spline_crossings(ray, surface, reach, band, face, clear)?
                    {
                        roots.push(RootCross {
                            face,
                            t,
                            slack,
                            stretch: Stretch::whole(),
                            solved: None,
                            side,
                            which: Which::Listed(roots.len() - first),
                        });
                    }
                    return Ok(());
                }
                FaceGeo::Plane(..)
                | FaceGeo::Sphere { .. }
                | FaceGeo::Torus { .. }
                | FaceGeo::PartialCone { .. }
                | FaceGeo::PartialWall { .. } => Vec::new(),
            };
            for c in through {
                let which = Which::Listed(roots.len() - first);
                roots.push(RootCross::through(face, line, c, which));
            }
            Ok(())
        })();
        if let Err(fault) = read {
            unsettled |= matches!(fault, RayFault::Unsettled);
            worst = worse(worst, face, fault);
        }
    }
    if let Some((_, fault)) = worst {
        return Err(if unsettled {
            fault.beside_unsettled()
        } else {
            fault
        });
    }
    Ok((roots, missed))
}

/// [`none_within`] of the spline face `geo`, by the cells of its chart about
/// the ball; `false`, no proof, on any other face and where the cells do not
/// cut.
fn ball_holds_none<T: Decide>(
    geo: &FaceGeo<T>,
    ball: (Point3<Value<T>>, Value<T>),
    band: Band,
) -> bool {
    let FaceGeo::Spline {
        surface,
        cells,
        trim,
        ..
    } = geo
    else {
        return false;
    };
    (cells.about(surface, ball, band)).is_some_and(|cells| none_within(&cells, trim, ball, band))
}

/// **A ray's crossings of a spline face's carrier** over the run from
/// its start to `reach` past its line's origin, which holds every face
/// of the selection: the curve × face table's spline face door
/// ([`geom_brep::curve_face::cross()`], its line arm), each crossing at
/// its proposal's candidate, charged half its bracket, with its incidence
/// and its cell's chart rectangle. A proposal holds no `T`: the walk
/// orders and counts it on the value channel, and stores nothing.
///
/// The door drops what it could not read where that begins within the
/// band's zero of the run's end. The run ends clear past every face
/// ([`ray_crossings`]), so nothing dropped there is a crossing of one.
///
/// **A stretch near no point of the face says nothing about the face.**
/// The door reads the carrier, which runs on past the face's trim: a ray
/// that starts on the carrier off the face, or grazes it there, has a
/// stretch the door cannot read. Such a stretch is dropped where `clear`
/// proves that the ball about it holds no point of the face
/// ([`none_within`]): a crossing of the face in the stretch would be such
/// a point. The ball is widened by the band, so an edge of the face the
/// ray passes within the band of, beside the stretch, keeps it.
///
/// # Errors
///
/// A stretch the door did not read and `clear` did not drop: escalated
/// where a decision fell in the band's gap; unsettled where the door's
/// search stopped short on no margin (its budget, its floor, a crossing
/// whose place its bracket does not settle), since a narrower box may read
/// it; and a graze otherwise, so the walk casts its next ray. A graze is one at every member, or left on
/// the record what it lacked:
/// - a touch (`Unsettled::Tangency`): two crossings the band reads as one,
///   or a stretch the patch walk refused as within the band
///   (`geom_brep::curve_face::line_patch`, which leaves what sent it there
///   where a narrower box may decide it);
/// - a crossing within the band of the ray's start, or of its reach's end;
/// - a chart the patch walk does not read: one that does not cut to Bézier
///   cells, or a cell whose weights are not shown positive. *Not told
///   apart:* weights over a box that a narrower one shows positive, a test
///   that leaves no reading.
fn spline_crossings<T: geom_brep::ScalarLanes>(
    ray: &geom::Ray<T>,
    surface: &Surface<T>,
    reach: T,
    band: Band,
    face: FaceKey,
    clear: impl Fn((Value<T>, Value<T>)) -> bool,
) -> Result<Vec<SplineRoot<T>>, RayFault<PointInSolidError>> {
    use geom_brep::curve_face::{CrossWhy, OnSpan, Place, cross};
    use geom_brep::curve_pair::{MeetFault, Span};
    use geom_brep::roots::Unsettled;
    let carrier = geom::Curve3::Line(ray.line());
    let span = Span::new(&carrier, (ray.start(), reach));
    let meetings = match cross(&span, surface, band) {
        Ok(crossings) => crossings.meetings,
        Err(refusal) => {
            let kept: Vec<_> = refusal
                .windows
                .iter()
                .filter(|w| !clear((value(w.window.0), value(w.window.1))))
                .collect();
            if !kept.is_empty() || refusal.windows.is_empty() {
                let escalated = kept.iter().find_map(|w| match w.why {
                    CrossWhy::Method {
                        fault: MeetFault::Escalated(diag),
                        ..
                    }
                    | CrossWhy::End { diag, .. } => Some(diag),
                    _ => None,
                });
                if let Some(diag) = escalated {
                    return Err(RayFault::InBand(PointInSolidError::Escalated {
                        face,
                        diag,
                    }));
                }
                let unsettled = kept.iter().any(|w| {
                    matches!(
                        w.why,
                        CrossWhy::Method {
                            fault: MeetFault::Unsettled(why),
                            ..
                        } if why != Unsettled::Tangency
                    )
                });
                return Err(if unsettled {
                    RayFault::Unsettled
                } else {
                    RayFault::Graze
                });
            }
            refusal.found
        }
    };
    let mut roots = Vec::with_capacity(meetings.len());
    for m in meetings {
        match (m.on_span, m.place, m.chart) {
            (OnSpan::Inside, Place::Proposed(found), Some(on)) if on.incidence != Sign::Zero => {
                // The line's crossing of the chart: the candidate with
                // half its bracket for its width. The bracket holds every
                // parameter the crossing could be stored at, so the root
                // is read for all of them.
                let (lo, hi) = found.bracket();
                roots.push((
                    (found.candidate(), (hi - lo) / Value::<T>::from_f64(2.0)),
                    RootSide::Spline {
                        incidence: on.incidence,
                        rect: on.rect,
                    },
                ));
            }
            // A crossing within the band of the ray's start or of its
            // reach's end, which reads no side.
            (OnSpan::End(_) | OnSpan::Joined { .. }, _, _) => return Err(RayFault::Graze),
            _ => return Err(RayFault::Fatal(PointInSolidError::CorruptFace { face })),
        }
    }
    Ok(roots)
}

/// **The outward sign of curved `face` at `root`**: the way its door says
/// the carrier climbs there, or, on a cone, the nappe the root lies on and
/// the ray's incidence against the chart normal there; the face's sense
/// folded in (S10). `Zero` where no side is read: at a cone's apex, or at an
/// incidence in band.
///
/// On a cone, the chart normal is `r̂·cos α − σ·axis·sin α`, `σ` the
/// nappe's sign (`S` places the `v < 0` nappe at azimuth `u + π`, so its
/// chart radial is the physical one negated; what carries the nappe is
/// the axial term alone), a unit vector, so the dot is a cosine levered
/// by the local radius (D4's θ·r), which the nappe has put definitely
/// clear of the apex. An exactly tangent ray never reaches the
/// incidence: it is a double root, which the discriminant grazed on; an
/// in-band incidence with a definite discriminant is a fixture tuned to
/// one ε row, and reads no side.
///
/// # Errors
///
/// A decision in band.
fn root_outward<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    geo: &FaceGeo<T>,
    root: RootCross<T>,
    ray: &geom::Ray<T>,
    band: Band,
) -> Result<Sign, RayFault<PointInSolidError>> {
    let d = ray.line().dir;
    let escalate = |diag| RayFault::InBand(PointInSolidError::Escalated { face, diag });
    // A cone's root is solved: its point is read there.
    let solved = || {
        root.solved
            .map(|(_, p)| p)
            .ok_or(RayFault::Fatal(PointInSolidError::CorruptFace { face }))
    };
    match (root.side, geo) {
        (RootSide::Climbs(sign), _) => Ok(oriented(sign, body.proven_face(face).sense())),
        (
            RootSide::Cone,
            &FaceGeo::Cone {
                axis:
                    geom::Line {
                        origin: apex,
                        dir: axis,
                    },
                sense,
                ..
            },
        ) => {
            let p = solved()?;
            let wp = p - apex;
            let hp = wp.dot(axis.get());
            if decide(SolidPointRead::RayConeNappe, Margin::of(hp), band)
                .map_err(|e| escalate(e.erased()))?
                == Sign::Zero
            {
                return Ok(Sign::Zero);
            }
            Ok(oriented(
                decide(
                    SolidPointRead::RayConeIncidence,
                    Margin::levered(
                        d.get().dot(chart_normal(body, face, p)?),
                        geom_brep::curvature_lever_arm(
                            body.proven_face(face).expect_described(),
                            p,
                        ),
                    ),
                    band,
                )
                .map_err(|e| escalate(e.erased()))?,
                sense,
            ))
        }
        (RootSide::Spline { incidence, .. }, &FaceGeo::Spline { sense, .. }) => {
            Ok(oriented(incidence, sense))
        }
        // A root is made only by its face's own arm.
        _ => Err(RayFault::Fatal(PointInSolidError::CorruptFace { face })),
    }
}

/// **The chart normal of `face`'s carrier at `p`**, from its one home
/// ([`geom_brep::implicit_gradient`]): unit on the carrier, and poison
/// where the carrier is singular (a cone's apex or axis, a torus's
/// axis). Every incidence the ray reads against a curved face is read
/// against it.
fn chart_normal<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
) -> Result<Vec3<T>, RayFault<PointInSolidError>> {
    Ok(geom_brep::implicit_gradient(
        body.proven_face(face).expect_described(),
        p,
    ))
}

/// **The margin by which the ray, from where it passes the met edge
/// `m`, overshoots reaching a root of `face`'s carrier at advance `root`
/// in band of the carrier** ([`reaches_root_in_band`]): the climb off the
/// carrier from the root to the met span, less the passage's clearance
/// ([`ReachReading`]). It is poison where the carrier is singular at the
/// root (a cone's apex, a torus's axis).
///
/// # Errors
///
/// A face with no carrier.
fn reach_margin<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    ray: &geom::Ray<T>,
    m: &Met<T>,
    root: T,
) -> Result<T, RayFault<PointInSolidError>> {
    let geom::Line { origin: q, dir: d } = ray.line();
    let surface = body.proven_face(face).expect_described();
    let reach = reach_reading(surface, (q, d.get()), (root, m.at, m.span));
    Ok(reach.climb - reach.clearance)
}

/// **What [`reach_margin`] reads off the ray and the carrier**, two
/// lengths.
pub(crate) struct ReachReading<T> {
    /// How far the ray climbs off the carrier between the root and the end
    /// of the met span nearest it, at the slope it crosses the carrier
    /// with (`|∇f·d| · off` at the root, `f` the carrier's residual).
    pub(crate) climb: T,
    /// How far the passage stands off the carrier.
    pub(crate) clearance: T,
}

/// [`ReachReading`] of the ray `q + t·d` against `surface`, for a root at
/// advance `root` past a met edge read at advance `at` over `span`.
///
/// **The climb is the near end's residual less the carrier's bend on the
/// way to it** ([`geom_brep::implicit_bend`]), the root's own residual
/// being zero. The slope is not read: at the root's rounded point it
/// would be out by the point's error over the carrier's radius, times the
/// whole way.
///
/// **A root may stand hundreds of a small carrier's radii from the
/// passage.** The passage of a met edge is on the carrier too, within the
/// band, so the way between them is a chord of it: no longer than the
/// carrier, or along a ruling, where nothing bends.
pub(crate) fn reach_reading<T: Decide>(
    surface: &geom::Surface<T>,
    (q, d): (Point3<T>, geom_core::Vec3<T>),
    (root, at, span): (T, T, (T, T)),
) -> ReachReading<T> {
    let point = |t: T| q + d * t;
    let near = point(root.max(span.0).min(span.1));
    let bend = geom_brep::implicit_bend(surface, point(root), near);
    ReachReading {
        climb: (geom_brep::implicit_residual(surface, near) - bend).abs(),
        clearance: geom_brep::implicit_residual(surface, point(at)).abs(),
    }
}

/// **Whether the crossing at `at` is one that `edge` stands for**: not past the
/// band from the edge's carrier. A face cannot say whether it holds a
/// crossing there, so the edge, met, speaks for it, however far along a ray
/// shallow to the edge the two lie apart.
///
/// Giving an edge too many of its faces' crossings turns no count by itself:
/// near the edge the two faces are a wedge, and the mean of the ray's two
/// signs is its net count, whichever side of the edge it passes. What keeps
/// the count right is that no crossing stands for two edges, and that each
/// face's is the one nearest the passage. The distance is asked once, on the
/// carrier's lower bound, or for a spline on its walk and the gap at the foot.
/// Undecided, the crossing is taken for the edge's, and over a box that may
/// part its members the reading is on the record.
fn near_edge<N: geom_core::decision::Names, T: geom::StoresFoot>(
    body: &Body<T>,
    edge: crate::entity::EdgeKey,
    at: Point3<T>,
    band: Band,
    rows: RayRows<N>,
) -> bool {
    crate::census::edge_span(body, edge, band)
        .is_some_and(|span| !curved_edges::is_past(&span, at, rows.represents(), band))
}

/// **Whether a crossing lies near the passage of a met edge**, `off` along
/// the ray from it: within the band. One that no reading places is not
/// near: the crossing then stands only where the face holds it, the
/// reading that asks more.
fn near_passage<N: geom_core::decision::Names, T: Decide>(
    off: T,
    band: Band,
    rows: RayRows<N>,
) -> bool {
    let read = geom_core::k_stats::decide_past(rows.represents(), Margin::of(off), band);
    Reach::of(read.map_err(N::erase)).within()
}

/// **Whether the ray reaches a root of `face`'s carrier at advance
/// `root` from where it passes the met edge `m`, in band of the
/// carrier**: whether [`reach_margin`] decides Negative or Zero.
///
/// A ray's distance from a curved carrier need not be monotone along
/// it. A root far from the passage can be the ray's crossing of the face
/// elsewhere, past a graze at the edge that crosses the carrier nowhere
/// (a ray grazing a partial torus's rim, crossing the tube across the
/// axis). Where the distance `f` is convex (a cylinder, a cone's nappe,
/// a sphere) and the ray reaches the root from outside,
/// `|f'| · off ≤ f(passage)` at the root: at its incidence there, the
/// ray rises off the carrier over `off` by no more than it stands off it
/// at the passage. A margin decided Positive is a root the ray does not
/// reach so. A margin in band, of either sign, decides nothing, and its
/// root is set aside, even below zero where the argument would let it
/// stand: at ε 1e-6, 204 roots of the curved-edge corpus's rays have a
/// margin in band below zero, 192 of them reached from inside a convex
/// carrier (short inside chords, which can rise up to twice the chord's
/// depth) and 12 from outside. On a torus the bound is necessary and not
/// shown sufficient.
///
/// # Errors
///
/// A comparison that no subdivision of a box can leave in band (an
/// enclosure straddling it), or one a poisoned normal makes invalid (a
/// root at a singular point of the carrier); a face with no carrier.
fn reaches_root_in_band<N: geom_core::decision::Names, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    ray: &geom::Ray<T>,
    m: &Met<T>,
    root: T,
    band: Band,
    rows: RayRows<N>,
) -> Result<bool, RayFault<PointInSolidError>> {
    let margin = reach_margin(body, face, ray, m, root)?;
    edge_gap::shown(decide(rows.reaches(), Margin::of(margin), band).map_err(N::erase))
        .map_err(|diag| edge_gap::set_aside(face, diag))
}

/// **Whether spline `face` holds the crossing its chart rectangle `rect`
/// holds**: the rectangle placed against the face's trim
/// ([`Trim::place`]), so every point of it, the crossing's chart point
/// among them, reads alike.
///
/// # Errors
///
/// The trim's in-band decision; [`RayFault::Unsettled`] where it stopped
/// on none, since no cause of a stop ([`ChainSideStop`](crate::chain_parity::ChainSideStop))
/// is shown to hold at every member of a box: the trim reaches the
/// rectangle, or its box does; a work bound; no window; no bracket. A face
/// that is not a spline face's is a corrupt one.
fn spline_root_held<T: Decide>(
    face: FaceKey,
    geo: &FaceGeo<T>,
    [u0, u1, v0, v1]: [f64; 4],
    band: Band,
) -> Result<bool, RayFault<PointInSolidError>> {
    let FaceGeo::Spline { cells, trim, .. } = geo else {
        return Err(RayFault::Fatal(PointInSolidError::CorruptFace { face }));
    };
    match trim.place(
        cells.for_trim(),
        Rect {
            u: (u0, u1),
            v: (v0, v1),
        },
        band,
    ) {
        Side::In => Ok(true),
        Side::Out => Ok(false),
        Side::Near(ChainSideUnread::Stopped(_)) => Err(RayFault::Unsettled),
        Side::Near(ChainSideUnread::InBand(diag)) => {
            Err(RayFault::InBand(PointInSolidError::Escalated {
                face,
                diag,
            }))
        }
    }
}

/// **A ball that holds a cylinder or a cone face**, by its cover
/// ([`crate::cover::face_cover`]): what [`root_off_the_face`] reads. The poison
/// ball where the face has no cover, off which no root is shown.
fn ruled_ball<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> geom_brep::ExtentBall<T> {
    // cover-reader: skips — a root past twice this ball is not on the face, so its trim is not asked: a bigger cover asks more trims, a smaller one than the face would drop its crossings
    let cover = crate::cover::face_cover(body, face, band).ok();
    geom_brep::ExtentBall::of_covered(cover.as_ref())
}

/// **Whether `p` is shown far off a ruled face**: past twice the radius of
/// `ball`, which holds the face, from its centre. It is asked of two points:
///
/// - **A root of the face's carrier**: the face's trim is not asked there.
/// - **A ray's nearest point to the centre of a cone face's ball**
///   ([`cone_door`]): past it there, the whole ray is, and its cone is not read.
///
/// The trim reads a point by paths from it to the face, and at `f64` a path is as
/// good as its length is short: over a million metres its rounding is many times
/// the least ε, and it misses an edge that it crosses and reads the point
/// inside. A ray meets a wall or a cone that far off where it is all but along a
/// ruling, and a cone wherever the ray starts that far off itself.
///
/// **Twice the radius, and no more than the radius is asked for.** A root on
/// the face can stand at the ball's own edge, where the rounding of a ray from far
/// off would settle whether it is past. At twice the radius it is the whole size of the
/// face from being on it, and the trim's paths from anywhere nearer are no longer
/// than a few of that size.
///
/// The arms with no trim ask whether a root stands off the ball itself
/// (`SolidPointRead::ConePartialReach`): there one that does not blocks the ray.
fn root_off_the_face<T: Decide>(ball: geom_brep::ExtentBall<T>, p: Point3<T>) -> bool {
    geom_core::k_stats::prove_one_sided(
        SolidPointRead::RootOffFace,
        Margin::of(ball.stand_off(p) - ball.radius()),
        "a proof: a point off the face's ball is not on the face, and one not shown so is read \
         further, a root by the face's trim and a ray by its cone, whose answer over a box is \
         every member's",
    )
    .prunes(SizedPass::Positive)
    .is_some()
}

/// **Whether trimmed curved `face` holds `root`**, read off its own
/// region at the root's solved point: `None` on its boundary, or where
/// its region cannot place the point (a walk no ray of its own settled),
/// which reads no side; a face the region cannot read there blocks the
/// ray. A spline face's crossing is placed by its chart rectangle
/// ([`spline_root_held`]).
///
/// # Errors
///
/// A decision in band, a reading that stopped on no margin, a limit of the
/// region's reader, or a broken face.
fn root_held<T: geom_brep::ScalarLanes>(
    face: FaceKey,
    geo: &FaceGeo<T>,
    root: &RootCross<T>,
    band: Band,
) -> Result<Option<bool>, RayFault<PointInSolidError>> {
    let corrupt = RayFault::Fatal(PointInSolidError::CorruptFace { face });
    let p = match (geo, root.side, root.solved) {
        // A spline face's crossing is placed by its rectangle: it is a
        // proposal, with no point at `T`.
        (FaceGeo::Spline { .. }, RootSide::Spline { rect, .. }, None) => {
            return spline_root_held(face, geo, rect, band).map(Some);
        }
        (FaceGeo::Spline { .. }, ..) | (_, _, None) => return Err(corrupt),
        (_, _, Some((_, p))) => p,
    };
    let reading = match geo {
        FaceGeo::Cylinder { region, .. }
        | FaceGeo::EllipticCylinder { region, .. }
        | FaceGeo::Cone { region, .. } => {
            return region_hit(face, region.contains(p, band));
        }
        FaceGeo::SpherePatch { region, .. } => region.contains(p, band),
        FaceGeo::TorusPatch { region, .. } => region.contains(p, band),
        _ => return Err(corrupt),
    };
    match reading {
        Ok(side) => Ok(side),
        Err(RegionRefusal::RayExhausted) => Ok(None),
        Err(e @ RegionRefusal::Escalated(_)) => Err(RayFault::InBand(e.of_face(face))),
        Err(e @ RegionRefusal::WoundPastPeriod) => Err(RayFault::Fatal(e.of_face(face))),
        // An edge whose reading ran out at this hit, or a crossing of it
        // left unread over its candidates: a limit of the
        // reader this ray met, which another ray may miss.
        Err(e @ (RegionRefusal::Unreadable(_) | RegionRefusal::CrossingUnread { .. })) => {
            Err(RayFault::Blocked(e.of_face(face)))
        }
    }
}

/// Every crossing of `ray` ahead of its start with `faces` (a
/// selection's, or those of it the ray can reach). `q` and `d`
/// below are the ray's line's origin and direction: every advance is
/// read from `q`, which is where the ray starts only for a ray built
/// from its start (point containment's); an aimed ray's `q` is its aim
/// and it starts behind it ([`geom::Ray::start`]). Each crossing is
/// offered as a [`RayHit`] at its advance, and as on an edge where it
/// lands on a curved face's boundary or meets it tangentially.
///
/// **The crossings of the ray along the unit `d` from advance `start`
/// on the line through `ball`'s centre**, read within the ball
/// ([`SelectionBall`]).
///
/// **Every edge is decided once, for both faces it bounds** (D10,
/// Booleans): a line edge between two planar faces whose planes the ray
/// crosses through the lines' closest point ([`edge_meets`]), and every
/// other edge between two faces that read their own carrier crossings
/// (a crossed plane, a trimmed curved face's roots, [`carrier_roots`])
/// through where the ray passes it, read on its span
/// ([`curved_edges`]). An edge the ray passes within the band of meets
/// it, half a crossing for each face it bounds, at the carrier crossing
/// of each face it stands for; a planar face with such an edge offers no
/// crossing of its own, and a curved face none at that root.
///
/// A met edge stands for a crossing only where the edge represents it,
/// and reads nothing there otherwise. It represents a crossing that:
/// - no other met edge stands for;
/// - belongs to a face whose every edge is decided;
/// - on a face not every edge of which is decided along the whole ray
///   ([`EdgeMeets::whole`]), lies near the passage, or is definitely held by the face and reached
///   from the passage in band of its carrier.
///
/// A planar face whose edges are all lines and circle arcs, each clear of
/// the ray ([`EdgeMeets::clear`]), is crossed where the turn of its loops says
/// ([`crosses_by_turn`]); another takes its in-face walk. Each root of a
/// curved face no edge stands for is tested against its face's trim,
/// except a cylinder face's whose edges are all rulings and circles, each
/// clear of the ray so, which is held where the turn of its loops on
/// an image of its wall says ([`wall_crosses_by_turn`]). A ray within the band of a vertex,
/// or a wedge, is marked there and reads nothing where its count reaches
/// the mark ([`RayHit::mark`]).
pub(crate) fn ray_crossings<N: geom_core::decision::Names, T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &RayFaces<'_, T>,
    (ball, d, start): (SelectionBall<T>, UnitVec3<T>, T),
    band: Band,
    rows: RayRows<N>,
) -> Result<RayCrossings<T>, RayFault<PointInSolidError>> {
    // The ray's line runs through the ball's centre, so every crossing
    // stands within the radius of it, and the margins are metered over the
    // ball's lever ([`SelectionBall`]).
    //
    // **A ray runs past the farthest point of its selection by more than
    // the band**: its reach is the radius and twice the escalation. The
    // radius can be the very advance of a crossing, and a window that
    // begins within the band's zero of a span's end is off the span
    // (`geom_brep::curve_face`'s `on_span`), so a ray that ended at the
    // radius could lose its last crossing unread. The end has only to stand
    // definitely past the farthest point, by more than one escalation, and
    // twice it is such a point.
    let q = ball.center();
    let ray = &geom::Ray::starting(q, d, start);
    let past = band.escalate_width().times(geom_core::lit!(2.0)).at::<T>();
    let (reach, arm) = (ball.radius + past, ball.lever);
    let mut crossings = Crossings::new();
    let turn_ray = TurnRay { band, rows };
    // A crossing at advance `t`, somewhere in `span`; behind the ray's
    // start it is none.
    let mut offer = |hit: RayHit<Value<T>>, span: (Value<T>, Value<T>), sideless: bool| {
        let escalate = |diag| PointInSolidError::Escalated {
            face: hit.face,
            diag,
        };
        let ahead =
            ray_walk::crossing_side(ahead_of(ray, hit.at, rows.advance(), band).map_err(N::erase))
                .map_err(|f| f.map(escalate))?;
        if ahead == Sign::Positive {
            crossings.push_span(hit.at, span, hit, sideless);
        }
        Ok::<(), RayFault<PointInSolidError>>(())
    };
    // A crossing's sign as its count.
    let count = |outward: Sign| match outward {
        Sign::Positive => 1,
        Sign::Negative => -1,
        Sign::Zero => 0,
    };
    // The stretch about a crossing of `face`'s carrier with outward sign
    // `outward` ([`Run`]).
    let run = |face: FaceKey, outward: Sign, stretch: Stretch<Value<T>>| {
        let sense = body.proven_face(face).sense();
        Run::about(face, oriented(outward, sense), stretch)
    };
    // ---- Each planar face's plane, crossed once. ----
    let mut planes: Vec<PlaneCross<T>> = Vec::new();
    for (face, geo) in faces.iter() {
        let FaceGeo::Plane(PlaneDesc { origin, normal }) = *geo else {
            continue;
        };
        let escalate = |diag| RayFault::InBand(PointInSolidError::Escalated { face, diag });
        // `normal` is the face's OUTWARD normal (S10, folded in by
        // `face_geo`), so this sign IS the material-side verdict the
        // count consumes; the advance `t` below is a ratio of two such
        // dots and cannot see the orientation at all.
        let denom = d.get().dot(normal);
        // The cosine levered by the selection's ball: how far the ray
        // rises off the plane over every length at which it could meet
        // the face ([`selection_ball`]).
        // question-mark: not-a-search — ray_crossings' denominator: a crossing count needs every
        // face (point_in_faces' on-face reads climb).
        let outward = decide(rows.denom(), Margin::levered(denom, arm), band)
            .map_err(|e| escalate(N::erase(e)))?;
        if outward == Sign::Zero {
            // A ray parallel to the plane within the band rises off it
            // by at most the band's zero over the reach, so it stands as
            // far off the plane everywhere as its line's origin `q` does.
            // That `q` may lie in band of the carrier: point containment's
            // pre-pass passes a query there wherever its foot is outside
            // the face, and an aimed ray's `q` is its aim, on another
            // face. So a miss is asked, not assumed: `q` definitely off
            // the plane, or the face definitely to one side of the ray.
            let clear = clear_of_carrier(geom::plane_offset(origin, normal, q), face, band, rows);
            if matches!(clear, Ok(true)) || ray_passes_beside(body, face, ray, normal, band, rows)?
            {
                continue;
            }
            return Err(match clear {
                Err(in_band) => in_band,
                Ok(_) => RayFault::Graze,
            });
        }
        // The ray's start's offset from the plane, read well conditioned
        // whatever the plane's stored origin, over the rate decided
        // definite above.
        let t = (T::zero() - geom::plane_offset(origin, normal, q)) / denom;
        planes.push(PlaneCross {
            face,
            normal,
            t,
            p: q + d.get() * t,
            outward,
        });
    }
    let (roots, missed) = carrier_roots(faces, ray, reach, band, rows)?;
    let mut meets = edge_meets(body, &planes, ray, reach, band, rows)?;
    meets.pass_left_out(body, faces);
    curved_edges::read(
        body,
        faces,
        &planes,
        &roots,
        &missed,
        (ray, reach),
        band,
        rows,
        &mut meets,
    )?;
    let geo_of = |f: FaceKey| faces.geo_of(f);
    // A carrier crossing as one point of its carrier: faces on one carrier
    // (a seam split) cross it at the same crossings, so the crossing is the
    // carrier and which of its crossings it is ([`Which`]). A plane has one.
    let surface = |f: FaceKey| body.get_face(f).map(|fc| fc.surface);
    let key = |f: FaceKey, c: Cross| {
        (
            surface(f),
            match c {
                Cross::Plane => None,
                Cross::Root(k) => Some(roots[k].which),
            },
        )
    };
    // Each carrier crossing, with every met edge that stands for it: one
    // standing for both its faces' one crossing (a seam met) stands once.
    let mut claims = Vec::new();
    for m in &meets.met {
        for (&f, &c) in m.faces.iter().zip(&m.cross) {
            let claim = (key(f, c), m.edge);
            if !claims.contains(&claim) {
                claims.push(claim);
            }
        }
    }
    // ---- Each met edge, half a crossing for each face at the crossing it
    // stands for, or nothing. ----
    let lower = |x: T| x.without_tangent();
    for m in &meets.met {
        let [a, b] = m.faces;
        let (at, span) = (lower(m.at), (lower(m.span.0), lower(m.span.1)));
        let zero = Value::<T>::zero();
        let mut ends = [(at, 0, zero); 2];
        let mut runs = [None; 2];
        let mut stands = true;
        for ((end, on), (&f, &c)) in ends
            .iter_mut()
            .zip(&mut runs)
            .zip(m.faces.iter().zip(&m.cross))
        {
            let plane = planes.iter().find(|p| p.face == f);
            let (t, side, slack) = match c {
                Cross::Plane => {
                    plane.map_or((at, Sign::Zero, zero), |p| (lower(p.t), p.outward, zero))
                }
                Cross::Root(k) => (
                    roots[k].t,
                    root_outward(
                        body,
                        f,
                        geo_of(f)
                            .ok_or(RayFault::Fatal(PointInSolidError::CorruptFace { face: f }))?,
                        roots[k],
                        ray,
                        band,
                    )?,
                    roots[k].slack,
                ),
            };
            *end = (t, count(side), slack);
            let about = match c {
                Cross::Plane => Stretch::whole(),
                Cross::Root(k) => roots[k].stretch,
            };
            *on = run(f, side, about);
            // A crossing two met edges stand for would be counted at each.
            let k = key(f, c);
            if claims.iter().filter(|(claimed, _)| *claimed == k).count() > 1 {
                stands = false;
            }
            // An edge of the face no reading here decides could lie in band
            // of the ray too.
            if !every_bound_read(body, f, &meets.read) {
                stands = false;
            }
            // A face whose edges are all read exactly is met at each edge
            // the ray passes in band of, so its crossing lies between them.
            // Another's crossing stands for the edge only where it lies in
            // band of the edge ([`near_edge`]) or near the passage, or where
            // the face definitely holds it and the ray reaches it from the
            // passage in band of the carrier (a plane's crossing always is;
            // a curved face's root is where [`reaches_root_in_band`] says):
            // a ray shallow to the face can pass an edge of it read clear at
            // the crossings, and cross its carrier past that edge, outside
            // the face. Both are asked, since a crossing within the band of
            // the passage can stand up to twice that far from the edge.
            if stands && !every_edge_read(body, f, &meets.whole) {
                let off = (span.0 - t).max(t - span.1).max(zero);
                let crossing = match (c, plane) {
                    (Cross::Plane, Some(p)) => Some(p.p),
                    (Cross::Root(k), _) => roots[k].solved.map(|(t, _)| q + d.get() * t),
                    (Cross::Plane, None) => None,
                };
                let near = crossing.is_some_and(|at| near_edge(body, m.edge, at, band, rows))
                    || near_passage(off, band, rows);
                let held = match (c, plane) {
                    _ if near => Ok(Some(true)),
                    (Cross::Plane, Some(p)) => {
                        point_in_face_near(body, f, p.normal, p.p, faces.near, band).map_err(at_hit)
                    }
                    // A root an edge stands for is an analytic carrier's,
                    // solved ([`curved_edges`]).
                    (Cross::Root(k), _) => {
                        let corrupt =
                            || RayFault::Fatal(PointInSolidError::CorruptFace { face: f });
                        let geo = geo_of(f).ok_or_else(corrupt)?;
                        let (root, _) = roots[k].solved.ok_or_else(corrupt)?;
                        if reaches_root_in_band(body, f, ray, m, root, band, rows)? {
                            root_held(f, geo, &roots[k], band)
                        } else {
                            Ok(None)
                        }
                    }
                    _ => Ok(None),
                };
                stands = match held {
                    Ok(held) => held == Some(true),
                    Err(fault @ RayFault::Fatal(_)) => return Err(fault),
                    Err(_) => false,
                };
            }
        }
        let [(ta, sa, ea), (tb, sb, eb)] = ends;
        // An edge's half crossings are its faces' crossings of their
        // carriers, which the ray makes through the edge only where both
        // lie ahead of its start: from a start in band of a face's
        // carrier, the ray can pass the face's edge ahead and its carrier
        // behind.
        let ahead = [ta, tb]
            .iter()
            .all(|&t| ahead_of(ray, t, rows.advance(), band).is_ok_and(|s| s == Sign::Positive));
        if !stands || !ahead || sa == 0 || sb == 0 {
            for (at, on) in [(at, None), (ta, runs[0]), (tb, runs[1])] {
                let mark = RayHit::marked([a, b], at, Mark::Graze).on([on, None]);
                offer(mark, (at, at), true)?;
            }
            continue;
        }
        // The ray crosses the edge's faces somewhere between where it
        // passes the edge and where it crosses their carriers, which on a
        // face it meets obliquely lie bands apart: the crossing spans them.
        offer(
            RayHit {
                count: (sa + sb) / 2,
                face: a,
                other: Some(b),
                at,
                slack: zero,
                runs,
                mark: None,
            },
            (
                span.0.min(ta - ea).min(tb - eb),
                span.1.max(ta + ea).max(tb + eb),
            ),
            false,
        )?;
    }
    // ---- Each planar face no edge is met at, crossed where it lies. ----
    for c in &planes {
        let face = c.face;
        if meets.met.iter().any(|m| m.faces.contains(&face)) {
            continue;
        }
        // In-face test FIRST: a plane hit outside the face region is no
        // crossing at all — in particular a `t = 0` hit on a face plane
        // through `q` (a corner-aligned query) must be skipped, not
        // grazed, when the face itself is elsewhere.
        let turned = match every_bound_read(body, face, &meets.clear) {
            true => crosses_by_turn(body, face, (c.normal, c.p), arm, turn_ray)?,
            false => None,
        };
        let inside = match turned {
            Some(inside) => Some(inside),
            None => {
                point_in_face_near(body, face, c.normal, c.p, faces.near, band).map_err(at_hit)?
            }
        };
        let t = lower(c.t);
        let counts = match inside {
            Some(false) => continue,
            Some(true) => count(c.outward),
            None => 0,
        };
        let hit = RayHit::crossing(face, t, Value::<T>::zero(), counts);
        let on = [run(face, c.outward, Stretch::whole()), None];
        offer(hit.on(on), (t, t), inside.is_none())?;
    }
    for m in meets.marks {
        let at = m.at;
        offer(m, (at, at), true)?;
    }
    // An edge's end that a member may be shown inside waits as near as its
    // faces' crossings ([`Waiting`]). Where every member's place is an end too,
    // as at a point, it waits where the ray passes the edge.
    let mut waiting = meets.waiting;
    for (at, place) in &mut waiting {
        if let Place::End { short, .. } = &place.what {
            let mut open = Wanting::default();
            for reading in short.iter() {
                open.note(reading);
            }
            if !open.may_settle() {
                continue;
            }
            for (face, on) in place.faces.iter().zip(&mut place.runs) {
                if let Some(c) = planes.iter().find(|c| c.face == *face) {
                    *at = at.min(lower(c.t));
                    *on = run(c.face, c.outward, Stretch::whole());
                }
            }
        }
    }
    // A curved face's crossing at `t`, `outward` its sign there, or what
    // the ray reads nothing at there.
    // It stands at `t` where its carrier says how far off it another place
    // is, and within its charge where nothing does.
    let mut offer_root = |r: &RootCross<T>, outward: Sign, mark: Option<Mark>| {
        let sideless = mark.is_some() || outward == Sign::Zero;
        let on = match r.side {
            RootSide::Climbs(sign) => Run::about(r.face, sign, r.stretch),
            RootSide::Cone => run(r.face, outward, r.stretch),
            RootSide::Spline { .. } => None,
        };
        let slack = if on.is_some() {
            Value::<T>::zero()
        } else {
            r.slack
        };
        let mut hit = RayHit::crossing(r.face, r.t, r.slack, count(outward)).on([on, None]);
        hit.mark = mark;
        offer(hit, (r.t - slack, r.t + slack), sideless)
    };
    // ---- Each root of a trimmed curved face no edge stands for, tested
    // against the face's own region: a root outside it is no crossing of
    // this face, and one on its boundary, or one the region cannot place,
    // reads no side. Faces on one carrier share its roots, and each face
    // that definitely holds one crosses there, none assumed to hold it
    // alone: faces of one sense tile their carrier (a seam split), so one
    // holds it; a sheet's two faces, opposite senses over one trim, both
    // hold it and cancel; two of one sense that overlap turn the count by
    // two, which reads nothing ([`Crossings::first_count_as`]). So where a
    // face holds it, an unread face of its sense is passed over, in band,
    // faulted or not: it cannot hold it too. One of the other sense may,
    // and would cancel it, so its reading stands, and the crossing with it
    // is unread. ----
    let mut read = vec![false; roots.len()];
    for k in 0..roots.len() {
        if read[k] {
            continue;
        }
        let root_key = key(roots[k].face, Cross::Root(k));
        let shared: Vec<usize> = (k..roots.len())
            .filter(|&j| key(roots[j].face, Cross::Root(j)) == root_key)
            .collect();
        for &j in &shared {
            read[j] = true;
        }
        if claims.iter().any(|(claimed, _)| *claimed == root_key) {
            continue;
        }
        let (mut held, mut open) = (Vec::new(), Vec::new());
        for &j in &shared {
            let r = roots[j];
            let Some(geo) = geo_of(r.face) else {
                continue;
            };
            // Asked of each face by its own ball: faces of one carrier share
            // its roots, and one can be near this one and far off another.
            if let (
                FaceGeo::Cylinder { ball, .. }
                | FaceGeo::EllipticCylinder { ball, .. }
                | FaceGeo::Cone { ball, .. },
                Some((_, p)),
            ) = (geo, r.solved)
                && root_off_the_face(*ball, p)
            {
                continue;
            }
            // A wall face met at no edge, every edge of which the ray was
            // decided clear of, is held where the turn of its loops says.
            let turned = match (geo, r.solved) {
                (
                    &FaceGeo::Cylinder {
                        axis: geom::Line { origin, dir: axis },
                        radius,
                        ..
                    },
                    Some((_, p)),
                ) if !meets.met.iter().any(|m| m.faces.contains(&r.face))
                    && every_bound_read(body, r.face, &meets.clear) =>
                {
                    wall_crosses_by_turn(body, r.face, (origin, axis, radius), (p, arm), turn_ray)
                }
                _ => Ok(None),
            };
            let reading = match turned {
                Ok(Some(inside)) => Ok(Some(inside)),
                Ok(None) => root_held(r.face, geo, &r, band),
                Err(fault) => Err(fault),
            };
            match reading {
                Ok(Some(true)) => held.push((r, geo)),
                Ok(Some(false)) => {}
                Ok(None) => open.push((r, None)),
                Err(f) => open.push((r, Some(f))),
            }
        }
        let sense = |face: FaceKey| body.proven_face(face).sense();
        open.retain(|(r, why)| {
            // A broken face is the query's refusal, whatever another holds.
            matches!(why, Some(RayFault::Fatal(_)))
                || !held.iter().any(|(h, _)| sense(h.face) == sense(r.face))
        });
        if let Some((r, mark)) = unread_crossing(open, |r| r.face)? {
            offer_root(&r, Sign::Zero, Some(mark))?;
        } else {
            for (r, geo) in held {
                let outward = root_outward(body, r.face, geo, r, ray, band)?;
                offer_root(&r, outward, None)?;
            }
        }
    }
    // A crossing of a whole closed carrier, which no region reads.
    let mut offer_whole = |face: FaceKey, c: Crossing<T>| {
        let outward = oriented(c.climbs, body.proven_face(face).sense());
        offer_root(
            &RootCross::through(face, ray.line(), c, Which::Listed(0)),
            outward,
            None,
        )
    };
    for (face, geo) in faces.iter() {
        let escalate = |diag| RayFault::InBand(PointInSolidError::Escalated { face, diag });
        match *geo {
            FaceGeo::Plane(..)
            | FaceGeo::Cylinder { .. }
            | FaceGeo::EllipticCylinder { .. }
            | FaceGeo::Cone { .. }
            | FaceGeo::SpherePatch { .. }
            | FaceGeo::TorusPatch { .. }
            | FaceGeo::Spline { .. } => {}
            // A ray that may meet the untrimmable face ahead cannot be
            // answered; one that definitely misses the double cone, or
            // meets it only behind its start, takes no crossing from it. The
            // quadratic and its margins are the cone arm's above.
            FaceGeo::PartialCone {
                axis: cone,
                slope,
                ball,
            } => {
                // Only a root definitely ahead and definitely within the
                // ball holding the face blocks the ray; an answer the door
                // leaves undecided, or a `Zero` on a row below, grazes, as
                // on the trimmable arm, since a tighter tolerance could
                // decide it either way.
                let ts = match cone_door(ray, ((cone, slope), face), ball, band)? {
                    ConeRoots::Two(ts) => ts.to_vec(),
                    ConeRoots::One(t, _) => vec![t],
                    ConeRoots::Miss => continue,
                    // No region says whether the face holds the apex.
                    ConeRoots::Apex(_) => return Err(RayFault::Graze),
                };
                for t in ts {
                    let ahead = ray_walk::crossing_side(
                        ray.ahead(t, rows.advance(), band).map_err(N::erase),
                    )
                    .map_err(|f| f.map(|diag| PointInSolidError::Escalated { face, diag }))?;
                    if ahead == Sign::Negative {
                        continue;
                    }
                    let p = q + d.get() * t;
                    match decide(
                        SolidPointRead::ConePartialReach,
                        Margin::of(ball.stand_off(p)),
                        band,
                    )
                    .map_err(|e| escalate(e.erased()))?
                    {
                        Sign::Positive => {}
                        Sign::Zero => return Err(RayFault::Graze),
                        Sign::Negative => {
                            return Err(RayFault::Blocked(PointInSolidError::PartialConeFace {
                                face,
                            }));
                        }
                    }
                }
            }
            // The cylinder's own: a root definitely ahead and definitely
            // within the ball holding the face blocks the ray.
            FaceGeo::PartialWall {
                axis: wall,
                radius,
                ball,
            } => {
                let ts = match line_wall_roots(ray.line(), wall, radius, reach, band)
                    .map_err(|fault| escalate(fault.diag))?
                {
                    WallRoots::Miss => continue,
                    WallRoots::AxisParallel => {
                        if clear_of_carrier(wall_elevation(wall, radius, q), face, band, rows)? {
                            continue;
                        }
                        return Err(RayFault::Graze);
                    }
                    WallRoots::Tangent => return Err(RayFault::Graze),
                    WallRoots::Two(ts) => ts,
                };
                for t in ts {
                    let ahead = ray_walk::crossing_side(
                        ray.ahead(t, rows.advance(), band).map_err(N::erase),
                    )
                    .map_err(|f| f.map(|diag| PointInSolidError::Escalated { face, diag }))?;
                    if ahead == Sign::Negative {
                        continue;
                    }
                    match decide(
                        SolidPointRead::WallOutlineReach,
                        Margin::of(ball.stand_off(q + d.get() * t)),
                        band,
                    )
                    .map_err(|e| escalate(e.erased()))?
                    {
                        Sign::Positive => {}
                        Sign::Zero => return Err(RayFault::Graze),
                        Sign::Negative => {
                            return Err(RayFault::Blocked(
                                PointInSolidError::WallOutlineUnsupported { face },
                            ));
                        }
                    }
                }
            }
            // The full-sphere pierce arm: the quadratic of
            // [`line_sphere_roots`], whose metering that function states.
            //
            // Zero ⇒ the ray is tangent: a graze, retried on
            // the next schedule member, never a parity guess.
            //
            // The outward sign at a root needs NO second predicate:
            // `d·(p − c)/r = (w·d + t)/r = ±√disc/r`, so the near root
            // enters material and the far root exits — read off the
            // discriminant that was already decided definite. A
            // grazing-incidence hit is exactly the Zero-discriminant
            // case, already handled above.
            FaceGeo::Sphere {
                globe,
                representative,
                ..
            } => {
                if face != representative {
                    continue;
                }
                let ts = match globe.roots(ray.line(), band).map_err(escalate)? {
                    WallRoots::Two(ts) => ts,
                    WallRoots::Tangent => return Err(RayFault::Graze),
                    WallRoots::Miss | WallRoots::AxisParallel => continue, // definite miss
                };
                // The near root enters the ball and the far one leaves it,
                // read off the geometry (`d·(p − c)/r = ±√disc/r`): a
                // CHART statement. Whether entering the ball means entering
                // material is the face's sense (S10), a reversed sphere
                // face bounding the material OUTSIDE it.
                for c in Crossing::pair(ts) {
                    offer_whole(face, c)?;
                }
            }
            // The closed torus group: every crossing of the tube, for its
            // representative ([`carrier_roots`] reads a trimmed
            // torus face's).
            FaceGeo::Torus {
                axis: torus,
                major_radius,
                minor_radius,
                representative,
                ..
            } => {
                if face != representative {
                    continue;
                }
                let through = TorusRay {
                    line: ray.line(),
                    torus,
                    major_radius,
                    minor_radius,
                };
                for c in torus_crossings(face, through.crossings(band))? {
                    offer_whole(face, c)?;
                }
            }
        }
    }
    for (at, place) in waiting {
        crossings.push_waiting(at, place);
    }
    Ok(crossings)
}

/// What the one reader of a selection's side at infinity said
/// ([`crate::side_reader::side_at_infinity`]).
type InfinityReading = Result<Result<Strict, SideUnread<PointInSolidError>>, PointInSolidError>;

/// **A query's own hold on its selection's side at infinity**, taken from
/// the selection ([`SelectionInfinity`]) once, whichever of the query's
/// rays first crosses nothing ([`missed_side`]), so the query records it
/// once.
///
/// **Why the walk may keep it between its rays** ([`ray_walk::walk`]
/// asks that a ray hand out nothing but its reading): only the walk's own
/// rays read it. A side it holds is the answer of the ray that read it,
/// which ended the walk or refused the query on it; a refusal it holds
/// only ends a later ray as it ended the first.
type QueryInfinity = core::cell::OnceCell<InfinityReading>;

/// How the selection's signed volume is measured for its side at
/// infinity ([`at_infinity_side`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Measure {
    /// Closed forms only: a face with none refuses `VolumeUncertified`.
    ClosedForm,
    /// Through the scalar's quadrature lane, refined only until the sign
    /// decides.
    Quadrature,
}

/// **The selection's own hold on its side at infinity**: a fact of the
/// selection's faces that names no query point, so one reading of it
/// serves its queries. On an invalid selection whose aimed rays disagree
/// it is the first ray's side, as a query reading it afresh would take.
///
/// A query that is handed the reading leaves in its decision frame what
/// reading it afresh would, and one that a replay cannot stand for reads
/// it afresh ([`geom_core::k_stats::replay_or_derive`]): how many queries
/// a selection serves, and in what order, shows in no frame.
///
/// It holds the first reading taken, at that one's band and in that one's
/// scope. A query at another band, or that it cannot replay for, reads
/// afresh each time and keeps nothing: where the first was taken outside
/// an attempt of the reader door (the boundary pre-pass's), every later
/// one inside an attempt (a ray's) pays for its own, and the reverse. The
/// key has no tolerance, since [`Tol`] has one value; were there two, it
/// would need it.
#[derive(Clone, Debug, Default)]
struct SelectionInfinity(
    std::sync::OnceLock<(Band, InfinityReading, geom_core::k_stats::Replayable)>,
);

impl SelectionInfinity {
    /// The reading at `band`, taken through `read` where the
    /// selection holds none that serves here.
    fn get(&self, band: Band, read: impl Fn() -> InfinityReading) -> InfinityReading {
        let held = self
            .0
            .get()
            .filter(|(at, ..)| *at == band)
            .map(|(_, reading, record)| (reading.clone(), record));
        match geom_core::k_stats::replay_or_derive(held, read) {
            geom_core::k_stats::Got::Held(reading) => reading,
            geom_core::k_stats::Got::Derived(reading, record) => {
                // The reading runs outside the cell, since it can hand work
                // to a pool whose worker asks this selection. Whichever
                // reading is set first stays: each is the same.
                let _ = self.0.set((band, reading.clone(), record));
                reading
            }
        }
    }
}

/// How a refusal about the body ranks as one ray's reading: in band is
/// the ray's to set aside, a side no reading could give blocks it, and
/// the rest refuses the query.
fn as_ray_fault(e: PointInSolidError) -> RayFault<PointInSolidError> {
    if e.in_band() {
        RayFault::InBand(e)
    } else if e.sideless() {
        RayFault::Blocked(e)
    } else {
        RayFault::Fatal(e)
    }
}

/// **The side of `q` that a ray crossing no face leaves to read**: the
/// at-infinity side, since that ray, `q + s·d` for `s ≥ 0`, joins `q`
/// to infinity without crossing the boundary (module docs).
///
/// A selection whose role is already decided reads it
/// ([`SolidFaces::with_role`]). Otherwise the selection's side at
/// infinity is read by the one reader of it ([`crate::side_reader::side_at_infinity`]), with
/// the sign of the selection's signed volume ([`at_infinity_side`]) as
/// its fallback: in closed form, and, where the closed form had no value
/// for a face, measured through the scalar's quadrature lane, refined
/// only until it decides; the quadrature's refusal supersedes the closed
/// form's. The reading is the selection's, held for its queries
/// ([`SelectionInfinity`]). An aimed reading in band refuses as the far face's
/// escalation. Where neither the rays nor the volume read, the refusal
/// is ranked as a walk ranks ([`geom_core::ladder::Evidence`]): the first limit
/// an aimed ray met, or the volume's own refusal.
///
/// A selection read as given ([`SolidFaces::read_as_given`]) whose side at
/// infinity reads `In` refuses the query as
/// [`PointInSolidError::InsideOut`].
fn missed_side<T: Decide + crate::props::AtRestPolicy>(
    sel: &SolidFaces<'_, T>,
    band: Band,
    tol: Tol,
    read: &QueryInfinity,
) -> Result<Strict, RayFault<PointInSolidError>> {
    if let Some(side) = sel.decided {
        return Ok(side);
    }
    let read = read.get_or_init(|| {
        sel.infinity.get(band, || {
            side_at_infinity(sel, band, || {
                let volume = |measure| at_infinity_side(sel.body, sel.faces(), band, tol, measure);
                match volume(Measure::ClosedForm) {
                    Err(PointInSolidError::VolumeUncertified) if T::quad_lane().is_some() => {
                        volume(Measure::Quadrature)
                    }
                    closed => closed,
                }
            })
        })
    });
    let side = match read {
        Err(fatal) => return Err(RayFault::Fatal(fatal.clone())),
        Ok(Ok(side)) => *side,
        Ok(Err(SideUnread::InBand(pair))) => {
            return Err(RayFault::InBand(PointInSolidError::Escalated {
                face: pair.far,
                diag: pair.gap,
            }));
        }
        // reader_door: refusal — the side reader read nothing: the ranked fault is the point's refusal
        Ok(Err(
            unread @ SideUnread::Fallback {
                volume, set_aside, ..
            },
        )) => {
            let mut kept = geom_core::ladder::Evidence::default();
            match as_ray_fault(volume.clone()) {
                RayFault::Fatal(e) => return Err(RayFault::Fatal(e)),
                // reader_door: refusal — the volume's in-band refusal is ranked into the fault returned
                RayFault::InBand(e) => kept.in_band(e),
                RayFault::Blocked(e) => kept.blocked(e),
                RayFault::Graze | RayFault::Unread | RayFault::Unsettled => {}
            }
            if let Some(e) = unread.limit() {
                kept.blocked(e.clone());
            }
            // A ray that did not settle claims nothing of every member.
            let open = set_aside
                .iter()
                .any(|s| s.why.ending() == geom_core::k_stats::AttemptEnd::Unsettled);
            // A ray set aside at a corner, a wedge or an unordered crossing
            // read in band there: it is this point's evidence, not a pair.
            for s in set_aside {
                if let Some((_, faces, gap)) = s.why.mark() {
                    kept.in_band(PointInSolidError::Escalated {
                        face: faces[1],
                        diag: gap,
                    });
                }
            }
            let fault = match kept.ranked() {
                // A fault has no kind for a reached cap, and `Blocked` is
                // the one that keeps it ahead of a reading in band.
                geom_core::ladder::Ranked::Capped(e) | geom_core::ladder::Ranked::Blocked(e) => {
                    RayFault::Blocked(e)
                }
                geom_core::ladder::Ranked::InBand(e) | geom_core::ladder::Ranked::Unsettled(e) => {
                    // reader_door: refusal — the ranked fault is returned
                    RayFault::InBand(e)
                }
                geom_core::ladder::Ranked::Neither if open => RayFault::Unsettled,
                geom_core::ladder::Ranked::Neither => RayFault::Unread,
            };
            return Err(if open {
                fault.beside_unsettled()
            } else {
                fault
            });
        }
    };
    refuse_inside_out(sel.as_given, side)
}

/// `side` as a selection's side at infinity: one read as given whose
/// material holds infinity is inside-out.
fn refuse_inside_out(as_given: bool, side: Strict) -> Result<Strict, RayFault<PointInSolidError>> {
    if as_given && side == Strict::In {
        return Err(RayFault::Fatal(PointInSolidError::InsideOut));
    }
    Ok(side)
}

/// The at-infinity material side, from the sign of the signed volume
/// the entry's own `faces` enclose: the role walk
/// ([`crate::props::role_walk`]) measured by `measure` and certified
/// through the scalar's lane ([`crate::props::AtRestPolicy::quad_lane`]),
/// so a volume below its own rounding reads no side rather than a wrong
/// one. The sign is read off the volume's certified enclosure alone, at
/// no tolerance ([`crate::props::read_sign`]).
///
/// The volume is the SELECTION's, not the body's: a no-hit ray's side is
/// the queried solid's orientation — the body's total would read the
/// other instances' volumes into this solid's side, and would refuse this
/// solid for a neighbour's uncertifiable face.
fn at_infinity_side<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
    measure: Measure,
) -> Result<Strict, PointInSolidError> {
    let lane = match measure {
        Measure::ClosedForm => None,
        Measure::Quadrature => T::quad_lane(),
    };
    let degenerate = |face| {
        matches!(
            crate::props::mass_properties_closed_form_of(body, &[face], band, tol),
            Err(crate::props::MassPropsError::Face {
                source: geom_brep::props::PropsError::DegenerateFace,
                ..
            })
        )
    };
    let refused = |e| match e {
        crate::props::MassPropsError::BaseUncopied { source } => {
            uncopied_refusal(body, faces[0], source)
        }
        e => volume_refusal(e, faces[0], measure, degenerate),
    };
    let role = match crate::props::role_at_base(body, faces, band, tol, AT_INFINITY) {
        Some(role) => role,
        None => {
            crate::props::role_walk(body, faces, band, tol, lane, AT_INFINITY)
                .map_err(refused)?
                .0
        }
    };
    let role = role.map_err(|refusal| match refusal {
        crate::props::RoleWalkRefusal::Refused(source) => refused(source),
        // A sign left open by a limit of the measurement is the capability
        // gap `VolumeUncertified` names, never the body's.
        crate::props::RoleWalkRefusal::Unread { limit: Some(_), .. } => {
            PointInSolidError::VolumeUncertified
        }
        crate::props::RoleWalkRefusal::Poisoned(last)
        | crate::props::RoleWalkRefusal::Unread { last, .. } => unread_refusal(&last, faces[0]),
    });
    role.map(Strict::from)
}

/// **A refused copy at a dual, as the probe's refusal**, `first` the
/// selection's first face. Where the copy stopped on a state a walk of
/// the body stops on too ([`crate::copy_out::CopyOutError::stopped_on`]),
/// the refusal is that state's, naming the face it is on: a face pending
/// its surface is `PendingFace`, a row whose edge has no carrier is
/// `CorruptFace` on the row's face, as `MassPropsError::NullScaffoldEdge`
/// reads. Otherwise it is the copy's refusal itself. The copy is of the
/// whole body, so a dual refuses a solid for a face of any solid of its
/// body, where `f64`'s walk refuses only for a face of the selection.
fn uncopied_refusal<T: Decide>(
    body: &Body<T>,
    first: FaceKey,
    source: Box<crate::copy_out::CopyOutError>,
) -> PointInSolidError {
    use crate::copy_out::CopyStop;
    match source.stopped_on() {
        CopyStop::PendingFace(Ok(face)) => PointInSolidError::PendingFace { face },
        CopyStop::PendingFace(Err(surface)) => PointInSolidError::PendingFace {
            face: body
                .faces()
                .find(|(_, f)| f.surface == surface)
                .map_or(first, |(k, _)| k),
        },
        CopyStop::NoCarrier(half_edge) => PointInSolidError::CorruptFace {
            face: body.face_of_half_edge(half_edge).unwrap_or(first),
        },
        CopyStop::Other => PointInSolidError::BaseUncopied {
            face: first,
            source,
        },
    }
}

/// **A props refusal of the selection's volume, as the probe's**, `first`
/// the selection's first face. It is read, not flattened:
/// `VolumeUncertified`'s own message says the solid is fine and only its
/// volume could not be measured, and two kinds of refusal make that
/// false. An escalation is an ill-conditioned operand at this ε (with a
/// predicate name and a band the caller can act on). The corruption arms
/// are arena claims about a BROKEN body: a key the walk could not
/// resolve, null scaffolding at rest, or a face whose exact area will
/// not certify a positive extent. Read through the quadrature, a face
/// refused as degenerate is corrupt only where its closed form says so
/// too (`degenerate_in_closed_form`); otherwise it is a limit of the
/// quadrature's enclosure of a face the closed form had no value for,
/// so it refuses this reading and the walk goes on. The rest is the
/// capability gap the variant describes.
fn volume_refusal(
    e: crate::props::MassPropsError,
    first: FaceKey,
    measure: Measure,
    degenerate_in_closed_form: impl Fn(FaceKey) -> bool,
) -> PointInSolidError {
    use crate::props::MassPropsError as M;
    use geom_brep::props::PropsError as P;
    match e {
        M::Face {
            face,
            source: P::Escalated { cause, .. },
        } => PointInSolidError::Escalated { face, diag: cause },
        M::Face {
            face,
            source: P::DegenerateFace,
        } if measure == Measure::ClosedForm || degenerate_in_closed_form(face) => {
            PointInSolidError::CorruptFace { face }
        }
        M::Corrupt { .. } | M::NoCarrierEdge { .. } => {
            PointInSolidError::CorruptFace { face: first }
        }
        M::BaseUncopied { source } => PointInSolidError::BaseUncopied {
            face: first,
            source,
        },
        M::PendingFace { face } => PointInSolidError::PendingFace { face },
        M::Face {
            face,
            source: P::KindUnbuilt { kind },
        } => PointInSolidError::KindUnsupported { face, kind },
        M::NoOutline(no) => no_outline(no),
        M::Band { .. }
        | M::RingOnCurvedFace { .. }
        | M::Face { .. }
        | M::ResolutionFinerThanEps { .. }
        | M::Budget { .. }
        | M::EmptyContains
        | M::NegativeTolerance { .. }
        | M::Undetermined { .. }
        | M::Poisoned { .. }
        | M::Undecided { .. } => PointInSolidError::VolumeUncertified,
    }
}

/// **A role read that decided no role, as the probe's refusal**, `first`
/// the selection's first face: its escalation, or a zero volume
/// ([`crate::props::RoleUnread::reads_zero`]).
fn unread_refusal(unread: &crate::props::RoleUnread, first: FaceKey) -> PointInSolidError {
    match unread.escalation() {
        Some(diag) => PointInSolidError::Escalated { face: first, diag },
        None => PointInSolidError::ZeroVolumeBody,
    }
}

/// The side-at-infinity decision's name, which its escalation carries;
/// the side reader's door keeps its attempts, this one among them, off
/// the record.
const AT_INFINITY: geom_core::Predicate = SolidPointRead::AtInfinityEnclosure.erased();

/// **A face holding the point answers past a face read in band**
/// ([`point_in_solid_faces`]'s pre-pass climbs its faces): `OnBoundary` is the
/// one answer of every face holding the point, so an earlier face's
/// escalation does not refuse it. The fixture is a unit brick whose
/// bottom sits a mid-band width below `z = 1`, read at points of the
/// plane `z = 1` through [`point_in_solid`]. The bottom face is read
/// before the side faces and escalates there. At a vertical edge a side
/// face holds the point, and the pre-pass answers. Main's first-refusal
/// loop refused the point at the bottom's escalation.
#[cfg(test)]
mod spheroid_elevation_rows {
    use geom_core::{Point3, Tol, Vec3};

    /// **How far a point is off a spheroid is no less than its distance**, on
    /// a flat one a hundred to one, to half its least radius of curvature
    /// either way: so no point is read on it from farther than the band.
    ///
    /// Mutant: the distance from below, which at a coarse ε reads a point
    /// twenty bands off as on it.
    #[test]
    fn a_spheroids_elevation_is_no_less_than_the_distance() {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let radii = geom::SpheroidRadii::fixture(1.0, 0.01, Tol::witness());
        let (flat, surface) = (
            super::Globe::Spheroid { frame, radii },
            geom::Surface::Spheroid { frame, radii },
        );
        for v in [-1.5, -0.7, 0.0, 0.4, 1.2] {
            let (p, n) = (surface.eval(2.0, v), surface.normal(2.0, v));
            for off in [1e-5, 2e-5, 5e-5] {
                for side in [1.0, -1.0] {
                    let read = flat.elevation(p + n * (side * off));
                    assert!(read >= off * (1.0 - 1e-6), "{v}, {off}, {side}: {read}");
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod boundary_pre_pass_climbs {
    use geom_core::ladder::{Answering, Climb, Rung, climb};
    use geom_core::{Band, Indeterminate, MarginDiag, Point3, Tol};

    use super::{PointInSolidError, SolidContainment, point_in_solid};
    use crate::entity::FaceKey;

    #[test]
    fn a_face_holding_the_point_answers_past_a_face_in_band() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("a valid band");
        let d = 0.5 * (1.0 + tol.k()) * tol.eps();
        let brick = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (1.0 - d, 2.0 - d),
            tol,
        );
        let read = |x, y| point_in_solid(&brick, Point3::new(x, y, 1.0), band, tol);
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
            assert!(
                matches!(read(x, y), Ok(SolidContainment::OnBoundary)),
                "({x}, {y}, 1) is on a vertical edge, which a side face holds, \
                 past the bottom read in band: {:?}",
                read(x, y)
            );
        }
        assert!(
            matches!(read(0.5, 0.0), Err(PointInSolidError::Escalated { .. })),
            "where no face holds the point, the bottom's escalation refuses: {:?}",
            read(0.5, 0.0)
        );
    }

    fn escalated() -> PointInSolidError {
        PointInSolidError::Escalated {
            face: FaceKey::default(),
            diag: Indeterminate {
                margin: MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).expect("a valid band"),
                predicate: crate::solid_contain::SolidPointRead::OnPlane.erased(),
                terminal_sliver: false,
            },
        }
    }

    /// The standing the pre-pass keeps each face's refusal by
    /// ([`PointInSolidError::refusal`]): a limit outranks an in-band
    /// refusal read before it.
    #[test]
    fn a_limit_outranks_an_in_band_refusal_read_before_it() {
        let climbed = climb(
            Answering::Any,
            [Err(escalated()), Err(PointInSolidError::ZeroVolumeBody)],
            |r| Rung::holds(r, SolidContainment::OnBoundary, PointInSolidError::refusal),
        );
        assert!(
            matches!(climbed, Climb::Undecided(PointInSolidError::ZeroVolumeBody)),
            "a limit outranks an in-band refusal read before it: {climbed:?}"
        );
    }
}

/// **The census's material probe ranks this door's refusals by their
/// standing** ([`PointInSolidError::refusal`], read through
/// [`crate::census::probe_vertices`], which states each refusal with the
/// census's own reason): a refusal of the whole query stops the probe
/// ahead of a later vertex inside; a limit outranks an in-band refusal
/// read before it; a vertex inside still answers past an in-band one;
/// and a vertex the census answered in band
/// ([`crate::census::answered_in_band`]) is passed, its refusal unread.
/// Fed the readings directly, since no body a constructor builds refuses
/// two ways in one probe.
#[cfg(test)]
mod census_probe_ranking {
    use super::{PointInSolidError, SolidContainment};
    use crate::census::{Probe, Undecided, answered_in_band, probe_vertices};
    use crate::entity::{EntityId, SolidKey, VertexKey};
    use crate::validate::Undecidable;

    fn keys() -> (VertexKey, VertexKey) {
        let mut keys = slotmap::SlotMap::<VertexKey, ()>::with_key();
        (keys.insert(()), keys.insert(()))
    }

    /// The probe over `readings`, one vertex each, the first two `keys`,
    /// with the census's exemption over `answered`.
    fn probe(
        readings: Vec<Result<SolidContainment, PointInSolidError>>,
        answered: &[((EntityId, EntityId), Undecidable)],
    ) -> Probe {
        let (a, b) = keys();
        let vertices: Vec<_> = [a, b].into_iter().zip(0..readings.len()).collect();
        let solid_of = |id| match id {
            EntityId::Solid(s) => Some(s),
            _ => None,
        };
        probe_vertices(
            &vertices,
            |i| readings[i].clone(),
            |v| answered_in_band(answered, solid_of, SolidKey::default(), v),
        )
    }

    #[test]
    fn an_abort_stops_the_probe_and_a_limit_outranks_in_band() {
        let gone = || PointInSolidError::NoSuchSolid {
            solid: SolidKey::default(),
        };
        assert_eq!(
            probe(vec![Err(gone()), Ok(SolidContainment::In)], &[]),
            Probe::Refused(Undecided::of_point_in_solid(&gone())),
            "a solid that is not there refuses the whole query: no later vertex is read"
        );
        assert_eq!(
            probe(
                vec![
                    Err(PointInSolidError::RayExhausted),
                    Err(PointInSolidError::ZeroVolumeBody)
                ],
                &[]
            ),
            Probe::Refused(Undecided::of_point_in_solid(
                &PointInSolidError::ZeroVolumeBody
            )),
            "a limit outranks an in-band refusal read before it"
        );
        let (first, _) = keys();
        assert_eq!(
            probe(
                vec![
                    Err(PointInSolidError::RayExhausted),
                    Ok(SolidContainment::In)
                ],
                &[]
            ),
            Probe::In(keys().1),
            "a vertex inside answers past an in-band refusal"
        );
        assert_eq!(
            probe(
                vec![
                    Err(PointInSolidError::RayExhausted),
                    Ok(SolidContainment::Out)
                ],
                &[]
            ),
            Probe::Refused(Undecided::of_point_in_solid(
                &PointInSolidError::RayExhausted
            )),
            "with no vertex inside, the kept refusal refuses"
        );
        let answered = [(
            (
                EntityId::Vertex(first),
                EntityId::Solid(SolidKey::default()),
            ),
            Undecidable::ThinInBand,
        )];
        assert_eq!(
            probe(vec![Err(gone()), Ok(SolidContainment::Out)], &answered),
            Probe::NoneIn,
            "a vertex answered in band is passed, even where its refusal would abort"
        );
    }

    /// **Only a list of vertices that are all outside is all out**: not an
    /// empty one, nor one with a vertex on the boundary, or passed because the
    /// census answered it in band. Red where the probe's clear says it.
    #[test]
    fn a_probe_is_all_out_only_where_every_vertex_is_read_outside() {
        let (on, out) = (Ok(SolidContainment::OnBoundary), Ok(SolidContainment::Out));
        assert_eq!(probe(vec![out.clone(), out.clone()], &[]), Probe::AllOut);
        assert_eq!(probe(vec![], &[]), Probe::NoVertex);
        assert_eq!(probe(vec![on.clone(), out], &[]), Probe::NoneIn);
        assert_eq!(probe(vec![on.clone(), on], &[]), Probe::AllOn);
    }
}

#[cfg(test)]
mod infinity_name_rows {
    #![allow(clippy::unwrap_used)]
    //! The name the side at infinity's volume is decided under.

    use super::*;

    /// **Point containment's volume read is decided under its own name**
    /// at a scalar that rounds, at an enclosure and at a dual, never under
    /// check 7's. Read here outside the side reader's door, which keeps
    /// its attempts off the record. Red with [`at_infinity_side`] handing the role walk
    /// `PLUS_V_SIGN`.
    #[test]
    fn the_side_at_infinitys_volume_is_decided_under_its_own_name() {
        fn names<T: Decide + crate::props::AtRestPolicy>() -> Vec<geom_core::Predicate> {
            let tol = Tol::witness();
            let band = Band::linear(tol).unwrap();
            let body =
                crate::test_support_fixtures::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let faces = crate::query::all_faces(&body);
            let bracket = geom_core::k_stats::Bracket::open();
            at_infinity_side(&body, &faces, band, tol, Measure::ClosedForm).unwrap();
            let recorded = bracket.finish().verdicts;
            recorded
                .iter()
                .map(|v| v.predicate)
                .filter(|p| [AT_INFINITY, crate::validate::PLUS_V_SIGN].contains(p))
                .collect()
        }
        assert_eq!(names::<f64>(), [AT_INFINITY], "f64");
        assert_eq!(names::<geom_core::Interval>(), [AT_INFINITY], "Interval");
        assert_eq!(names::<geom_core::Dual64>(), [AT_INFINITY], "Dual64");
    }
}

#[cfg(test)]
mod volume_refusal_rows {
    //! How the probe types the volume's refusals: a read that decided no
    //! role ([`unread_refusal`]) and a props refusal ([`volume_refusal`]).

    use super::*;
    use crate::props::MassPropsError;
    use crate::props::role_unread_rows::{Read, rows, unread};
    use geom_brep::props::PropsError;

    #[test]
    fn an_undecided_read_is_a_zero_volume_only_where_its_reading_says_zero() {
        let first = FaceKey::default();
        for (what, off, read) in rows() {
            let got = unread_refusal(&unread(off), first);
            match read {
                Read::Zero => assert_eq!(got, PointInSolidError::ZeroVolumeBody, "{what}"),
                Read::HoldsZero => assert!(
                    matches!(got, PointInSolidError::Escalated { face, .. } if face == first),
                    "{what}: {got:?}"
                ),
            }
        }
    }

    #[test]
    fn a_degenerate_face_is_corrupt_by_its_closed_form_and_else_a_limit_of_the_quadrature() {
        let face = FaceKey::default();
        let degenerate = || MassPropsError::Face {
            face,
            source: PropsError::DegenerateFace,
        };
        assert_eq!(
            volume_refusal(degenerate(), face, Measure::ClosedForm, |_| false),
            PointInSolidError::CorruptFace { face },
            "in closed form"
        );
        assert_eq!(
            volume_refusal(degenerate(), face, Measure::Quadrature, |_| true),
            PointInSolidError::CorruptFace { face },
            "through the quadrature, on a face whose closed form is degenerate too"
        );
        let measured = volume_refusal(degenerate(), face, Measure::Quadrature, |_| false);
        assert_eq!(
            measured,
            PointInSolidError::VolumeUncertified,
            "through the quadrature"
        );
        assert!(
            matches!(as_ray_fault(measured), RayFault::Blocked(_)),
            "the quadrature's refusal blocks the ray and the walk goes on"
        );
    }
}

#[cfg(test)]
mod infinity_rows {
    //! What a selection's hold on its side at infinity
    //! ([`SelectionInfinity`]) serves, and what each query it serves leaves
    //! in its decision frame.
    //!
    //! In a test build the door derives a held reading again and panics
    //! where the two differ, so a row shows that a reading was served by
    //! holding one that no derivation gives ([`refused_by_the_check`]).

    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use geom_core::k_stats::{Bracket, Ended, Recorded, checking, read_in_turn};

    type Sel<'b, T> = SolidFaces<'b, T>;

    fn keys() -> (Band, Tol) {
        let tol = Tol::witness();
        (Band::linear(tol).unwrap(), tol)
    }

    fn recorded<R>(work: impl FnOnce() -> R) -> (R, Recorded) {
        let bracket = Bracket::open();
        let out = work();
        (out, bracket.finish())
    }

    geom_core::decisions! {
        /// What these rows' readings decide.
        enum RowRead {
            /// A margin the row names.
            Side,
            /// The question an attempt answers.
            Asked,
        }
    }

    /// A reading that decides `margin` and answers `side`.
    fn deciding<T: Decide>(margin: T, band: Band, side: Strict) -> InfinityReading {
        let _ = decide(RowRead::Side, Margin::of(margin), band);
        Ok(Ok(side))
    }

    /// `work` inside an attempt of the reader door, as a ray of a query's
    /// walk runs.
    fn in_attempt<R>(work: impl FnOnce() -> R) -> R {
        let (mut work, mut out) = (Some(work), None);
        let _ = read_in_turn(RowRead::Asked, [()], |()| {
            out = work.take().map(|work| work());
            Ok::<_, ()>(Ok::<_, Ended<()>>(Sign::Positive))
        });
        out.unwrap()
    }

    /// `work` under a symbolic session, as a box leaf runs.
    fn in_session<R>(work: impl FnOnce() -> R) -> R {
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        geom_core::sym::with_session(budget, work).0
    }

    std::thread_local! {
        /// What this thread's last panic said, kept by [`listening`]'s hook.
        static SAID: core::cell::RefCell<Option<String>> = const { core::cell::RefCell::new(None) };
    }

    /// Installs, once, a panic hook that keeps what a panic said and then
    /// runs the hook that was there.
    fn listening() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let before = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                SAID.set(info.payload_as_str().map(str::to_owned));
                before(info);
            }));
        });
    }

    /// Whether `ask` was served a held reading that deriving again does
    /// not give: the door's check panics on it, and any other panic goes
    /// on.
    fn refused_by_the_check<R>(ask: impl FnOnce() -> R) -> bool {
        listening();
        SAID.set(None);
        let Err(panic) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(ask)) else {
            return false;
        };
        let refusals = ["a held value's record is not", "a held value differs"];
        let said = SAID.take();
        if !said.is_some_and(|said| refusals.iter().any(|r| said.starts_with(r))) {
            std::panic::resume_unwind(panic);
        }
        true
    }

    /// The row's own reading of a panic that is not the check's.
    #[test]
    #[should_panic(expected = "another panic")]
    fn another_panic_is_not_taken_for_the_checks() {
        refused_by_the_check(|| panic!("another panic"));
    }

    fn brick<T: Decide + crate::props::AtRestPolicy>() -> Body<T> {
        crate::test_support_fixtures::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), keys().1)
    }

    /// Points outside the brick whose schedule rays miss it.
    const OUTSIDE: [(f64, f64, f64); 3] = [(2.0, 0.5, 0.5), (0.5, 0.5, 9.0), (-3.0, 2.0, 5.0)];

    fn ask<T: Decide + crate::props::AtRestPolicy>(
        sel: &Sel<'_, T>,
        q: (f64, f64, f64),
    ) -> Result<SolidContainment, PointInSolidError> {
        let (band, tol) = keys();
        let f = T::from_f64;
        point_in_solid_faces(sel, Point3::new(f(q.0), f(q.1), f(q.2)), band, tol)
    }

    /// **A point whose distance from the hull lies in the band is not past
    /// it**, and keeps the refusal it came with. Over the brick's top, at the
    /// pad and a rest: between ε and Kε it is refused, with no escalation
    /// left, and past the band it is out. Red where a rest in the band puts
    /// the point past the hull.
    #[test]
    fn a_point_short_of_past_the_hull_keeps_its_refusal() {
        let (band, tol) = keys();
        let (eps, far) = (band.zero(), band.escalate());
        let body = brick::<f64>();
        let sel = Sel::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
        let refusal = PointInSolidError::VolumeUncertified;
        for (rest, past) in [((eps * far).sqrt(), false), (4.0 * far, true)] {
            let q = Point3::new(0.5, 0.5, 1.0 + crate::boxes::sweep_pad(band) + rest);
            let (got, left) = recorded(|| past_reach(&sel, q, refusal.clone(), band, tol));
            if past {
                assert_eq!(got, Ok(SolidContainment::Out), "a rest of {rest:e}");
            } else {
                assert_eq!(got, Err(refusal.clone()), "a rest of {rest:e}");
                assert!(left.escalations.is_empty(), "{:?}", left.escalations);
            }
        }
    }

    /// **A second band is read afresh**, and the first's reading stays.
    #[test]
    fn a_second_band_is_read_afresh() {
        let band = keys().0;
        let r = SelectionInfinity::default();
        let _ = r.get(band, || Ok(Ok(Strict::Out)));
        let wide = Band::new(1e-8, 1e-5).unwrap();
        for _ in 0..2 {
            assert!(
                matches!(r.get(wide, || Ok(Ok(Strict::In))), Ok(Ok(Strict::In))),
                "another band was served the first one's reading"
            );
        }
        assert!(refused_by_the_check(|| r.get(band, || Ok(Ok(Strict::In)))));
    }

    /// **A refusal is held as a side is.** Red where one is read again.
    #[test]
    fn a_refusal_is_held() {
        let r = SelectionInfinity::default();
        let _ = r.get(keys().0, || Err(PointInSolidError::ZeroVolumeBody));
        assert!(refused_by_the_check(
            || r.get(keys().0, || Ok(Ok(Strict::Out)))
        ));
    }

    /// **A reading may ask its own selection**, as a worker that steals a
    /// query of it from inside the reading would. Red, by a hang or a
    /// panic, where the reading runs inside the cell.
    #[test]
    fn a_reading_that_asks_its_own_selection_answers() {
        let r = SelectionInfinity::default();
        let out = || Ok(Ok(Strict::Out));
        let read = r.get(keys().0, || {
            let _ = r.get(keys().0, out);
            out()
        });
        assert!(matches!(read, Ok(Ok(Strict::Out))));
    }

    /// **The second reader records what the first did**, a verdict and an
    /// undecided entry alike, in each lane. Red where the held reading is
    /// handed out without its record, which would leave a later query's
    /// refusal with no escalation to say so.
    #[test]
    fn a_held_reading_is_recorded_by_every_reader() {
        fn row<T: Decide>() {
            let band = Band::new(1e-9, 1e-6).unwrap();
            for (margin, undecided) in [(1.0, 0), (1e-7, 1)] {
                let r = SelectionInfinity::default();
                let get =
                    |side| recorded(|| r.get(band, || deciding(T::from_f64(margin), band, side))).1;
                let (first, second) = (get(Strict::Out), get(Strict::Out));
                assert_eq!(first.verdicts.len(), 1 - undecided, "margin {margin}");
                assert_eq!(first.escalations.len(), undecided, "margin {margin}");
                assert_eq!(first, second, "margin {margin}");
                assert!(refused_by_the_check(|| get(Strict::In)), "the premise");
            }
        }
        row::<f64>();
        row::<geom_core::Interval>();
        in_session(row::<geom_core::Sym<geom_core::Interval>>);
    }

    /// **A reading taken as a check is read again for a choice**, and
    /// recorded as one. Red where the role is not asked.
    #[test]
    fn a_reading_taken_in_a_check_scope_is_read_again_for_a_choice() {
        let band = keys().0;
        let r = SelectionInfinity::default();
        let get = |side| r.get(band, || deciding(1.0, band, side));
        let _ = checking(|| get(Strict::Out));
        let (side, record) = recorded(|| get(Strict::In));
        assert!(matches!(side, Ok(Ok(Strict::In))));
        let roles: Vec<_> = record.verdicts.iter().map(|v| v.role).collect();
        assert_eq!(roles, [geom_core::k_stats::Role::Choice]);
    }

    /// **A reading taken outside an attempt is read again inside one**:
    /// an unlogged check's escalation reaches the frame only inside one.
    #[test]
    fn a_reading_taken_outside_an_attempt_is_read_again_inside_one() {
        let band = Band::new(1e-9, 1e-6).unwrap();
        let read = || {
            // The winding's own check, as `turned_inside` takes it.
            let winding = SolidPointRead::Winding;
            let _ = geom_core::k_stats::check_unlogged(winding, 1e-7, band, "F23");
            Ok(Ok(Strict::Out))
        };
        let inside = |r: &SelectionInfinity| recorded(|| in_attempt(|| r.get(band, read))).1;
        let kept = SelectionInfinity::default();
        let (_, outside) = recorded(|| kept.get(band, read));
        assert!(outside.escalations.is_empty(), "the premise");
        let afresh = inside(&SelectionInfinity::default());
        assert_eq!(afresh.escalations.len(), 1, "the premise");
        assert_eq!(inside(&kept), afresh);
    }

    /// **Every query whose rays miss takes its side from the selection's
    /// reading**: a brick's selection holding the wrong side is asked at
    /// each point outside it. Red where a query casts the aimed rays again.
    #[test]
    fn every_missed_query_takes_the_selections_reading() {
        let body = brick::<f64>();
        for q in OUTSIDE {
            let sel = Sel::of_body(&body).unwrap();
            let _ = in_attempt(|| sel.infinity.get(keys().0, || Ok(Ok(Strict::In))));
            assert!(refused_by_the_check(|| ask(&sel, q)), "{q:?}");
        }
    }

    /// The same of a point the boundary pre-pass answers, past every reach
    /// of a selection holding a face the ray test has no trim for.
    #[test]
    fn a_query_past_every_reach_takes_the_selections_reading() {
        let mut body = brick::<f64>();
        let (_, face) = body.faces().last().unwrap();
        let key = face.surface;
        *body.surfaces.get_mut(key).unwrap() =
            crate::SurfaceSlot::plain(geom::test_support::unit_patch()).unwrap();
        let sel = Sel::of_body(&body).unwrap();
        let _ = sel.infinity.get(keys().0, || Ok(Ok(Strict::In)));
        assert!(refused_by_the_check(|| ask(&sel, (9.0, 9.0, 9.0))));
    }

    /// Every point of [`OUTSIDE`] asked of one selection, or each of one of
    /// its own; both are made either way, so the two runs differ in the
    /// selection asked alone.
    fn each_outside<T: Decide + crate::props::AtRestPolicy>(share: bool) -> Vec<String> {
        let body = brick::<T>();
        let shared = Sel::of_body(&body).unwrap();
        OUTSIDE
            .iter()
            .map(|&q| {
                let fresh = Sel::of_body(&body).unwrap();
                let answer = ask(if share { &shared } else { &fresh }, q);
                let asked = if share { &shared } else { &fresh };
                assert!(asked.infinity.0.get().is_some(), "the premise: {q:?}");
                format!("{answer:?}")
            })
            .collect()
    }

    /// **Many queries of one selection answer and record as each would of
    /// a selection of its own** ([`each_outside`]).
    #[test]
    fn a_shared_selection_records_as_a_fresh_one() {
        fn row<T: Decide + crate::props::AtRestPolicy>() {
            assert_eq!(
                recorded(|| each_outside::<T>(true)),
                recorded(|| each_outside::<T>(false))
            );
        }
        row::<f64>();
        row::<geom_core::Interval>();
    }

    /// The same in a box leaf's lane, and in the list of every decision
    /// the lane takes (`sym::revalue::record`).
    #[test]
    fn a_shared_selection_records_as_a_fresh_one_over_a_box() {
        type Box3 = geom_core::Sym<geom_core::Interval>;
        let run = |share| in_session(|| recorded(|| each_outside::<Box3>(share)));
        assert_eq!(run(true), run(false));
        let listed = |share| {
            in_session(|| {
                geom_core::sym::revalue::record(|| each_outside::<Box3>(share))
                    .1
                    .len()
            })
        };
        assert_eq!(listed(true), listed(false));
    }

    /// The same of the K samples: a reading that sampled is read again.
    #[cfg(feature = "probe")]
    #[test]
    fn a_shared_selection_samples_as_a_fresh_one() {
        let run = |share| {
            geom_core::k_stats::start_recording();
            let _ = each_outside::<geom_core::Probe>(share);
            geom_core::k_stats::take_samples()
        };
        assert_eq!(run(true), run(false));
    }

    /// **A selection's reading is its own**: one holding the wrong side
    /// tells no other selection of the body.
    #[test]
    fn a_reading_serves_the_selection_that_holds_it_alone() {
        let mut body = brick::<f64>();
        let far = crate::test_support_fixtures::brick::<f64>(
            (3.0, 4.0),
            (0.0, 1.0),
            (0.0, 1.0),
            keys().1,
        );
        crate::graft_disjoint_all_keyed(&mut body, &far).unwrap();
        let of = || -> Vec<Sel<'_, f64>> {
            body.solids()
                .map(|(s, _)| Sel::of(&body, s).unwrap())
                .collect()
        };
        let q = (2.0, 0.5, 5.0);
        let wrong = of().remove(0);
        let _ = in_attempt(|| wrong.infinity.get(keys().0, || Ok(Ok(Strict::In))));
        assert!(refused_by_the_check(|| ask(&wrong, q)));
        for other in of() {
            assert_eq!(ask(&other, q), Ok(SolidContainment::Out));
        }
    }

    /// **Two threads that ask one selection at once, at one band or at
    /// two, each answer and record as of a selection of its own.**
    #[test]
    fn two_threads_asking_one_selection_at_once_record_as_of_one_each() {
        let body = brick::<f64>();
        let (band, tol) = keys();
        let q = Point3::new(2.0, 0.5, 0.5);
        let ask = |sel: &Sel<'_, f64>, band| recorded(|| point_in_solid_faces(sel, q, band, tol));
        for bands in [[band, band], [band, Band::new(1e-8, 1e-5).unwrap()]] {
            for _ in 0..50 {
                let shared = Sel::of_body(&body).unwrap();
                let gate = std::sync::Barrier::new(2);
                let (shared, gate, ask) = (&shared, &gate, &ask);
                let got = std::thread::scope(|s| {
                    let asked = bands.map(|band| {
                        s.spawn(move || {
                            gate.wait();
                            ask(shared, band)
                        })
                    });
                    asked.map(|t| t.join().unwrap())
                });
                let fresh = bands.map(|band| ask(&Sel::of_body(&body).unwrap(), band));
                assert_eq!(got, fresh);
            }
        }
    }

    /// **A clone, a role and a reading as given, taken after the reading,
    /// answer and record as ones taken before it**: the brick reverted
    /// holds infinity in its material, so read as given it refuses.
    #[test]
    fn a_selection_changed_after_its_reading_answers_as_one_changed_before() {
        use crate::props::ShellRole;
        let body = brick::<f64>().reverted();
        let q = OUTSIDE[0];
        let of = || Sel::of_body(&body).unwrap();
        let read = of();
        assert_eq!(ask(&read, q), Ok(SolidContainment::In));
        assert!(read.infinity.0.get().is_some(), "the premise");
        let changes: [fn(Sel<'_, f64>) -> Sel<'_, f64>; 4] = [
            |s| s,
            |s| s.read_as_given(),
            |s| s.with_role(ShellRole::Outer),
            |s| s.with_role(ShellRole::Void),
        ];
        for change in changes {
            let after = recorded(|| ask(&change(read.clone()), q));
            assert_eq!(after, recorded(|| ask(&change(of()), q)));
        }
        assert_eq!(
            ask(&read.read_as_given(), q),
            Err(PointInSolidError::InsideOut)
        );
    }
}

/// **A body's solids answer together** ([`BodyMaterial::place`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod body_material_rows {
    use super::{BodyMaterial, PointInSolidError, SolidContainment};
    use crate::body::Body;
    use geom_core::{Band, Point3, Tol};

    /// Unit-high bricks over the `x` spans, y and z in [0, 1], each a
    /// solid, and what `BodyMaterial` reads at (x, 0.5, 0.5).
    fn reads(spans: &[(f64, f64)], x: f64) -> Result<SolidContainment, PointInSolidError> {
        let tol = Tol::witness();
        let unit = (0.0, 1.0);
        let brick = |x| crate::test_support_fixtures::brick::<f64>(x, unit, unit, tol);
        let mut body: Body<f64> = brick(spans[0]);
        for &span in &spans[1..] {
            crate::graft_disjoint_all_keyed(&mut body, &brick(span)).unwrap();
        }
        let q = Point3::new(x, 0.5, 0.5);
        BodyMaterial::of(&body)
            .unwrap()
            .place(q, Band::linear(tol).unwrap(), tol)
    }

    /// A point in one of two overlapping solids alone is in the body, on
    /// either side and in either order; one past both is out.
    #[test]
    fn a_point_in_one_of_two_overlapping_solids_is_in() {
        for spans in [[(0.0, 2.0), (1.0, 3.0)], [(1.0, 3.0), (0.0, 2.0)]] {
            for (x, want) in [
                (0.5, SolidContainment::In),
                (1.5, SolidContainment::In),
                (2.5, SolidContainment::In),
                (1.0, SolidContainment::In),
                (3.0, SolidContainment::OnBoundary),
                (3.5, SolidContainment::Out),
            ] {
                assert_eq!(reads(&spans, x), Ok(want), "{spans:?} at {x}");
            }
        }
    }

    /// A solid that holds the point answers past one ahead of it that
    /// reads the point in band. A boundary that holds it does not, nor does
    /// one clear of it: the reading in band refuses.
    #[test]
    fn a_solid_that_holds_the_point_answers_past_one_that_refuses_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let near = 1.0 + 0.5 * (band.zero() + band.escalate());
        let first = (0.0, 1.0);
        assert_eq!(
            reads(&[first, (0.5, 3.0)], near),
            Ok(SolidContainment::In),
            "inside the second"
        );
        for (what, second) in [("on the second", (near, 3.0)), ("clear of it", (2.0, 3.0))] {
            for spans in [[first, second], [second, first]] {
                assert!(
                    matches!(
                        reads(&spans, near),
                        Err(PointInSolidError::Escalated { .. })
                    ),
                    "{what}: {spans:?}"
                );
            }
        }
    }

    /// **A box of points on one solid's boundary and across another's wall is
    /// undecided**: its members are inside the second on one side of the wall
    /// and on the first's top on the other. Red where the boundary answers
    /// past the wall's refusal.
    #[test]
    fn a_box_on_one_solids_boundary_across_anothers_wall_is_undecided() {
        use geom_core::Interval;
        let tol = Tol::witness();
        let brick = crate::test_support_fixtures::brick::<Interval>;
        let mut body = brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let other = brick((0.5, 2.0), (-1.0, 2.0), (-1.0, 2.0), tol);
        crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
        let at = |x: Interval| {
            Point3::new(
                x,
                <Interval as geom_core::Real>::from_f64(0.5),
                <Interval as geom_core::Real>::from_f64(1.0),
            )
        };
        let read = |x| {
            let band = Band::linear(tol).unwrap();
            BodyMaterial::of(&body).unwrap().place(at(x), band, tol)
        };
        let wide = read(Interval::from_bounds(0.3, 0.7));
        assert!(matches!(wide, Err(ref e) if e.in_band()), "{wide:?}");
        assert_eq!(
            read(<Interval as geom_core::Real>::from_f64(0.3)),
            Ok(SolidContainment::OnBoundary)
        );
        assert_eq!(
            read(<Interval as geom_core::Real>::from_f64(0.7)),
            Ok(SolidContainment::In)
        );
    }
}

#[cfg(test)]
#[path = "r1_probes.rs"]
mod r1_probes;

mod along;
mod curved_edges;
mod edge_gap;
mod torus_ray;
use edge_gap::{Gap, Reach};
use torus_ray::TorusRay;

#[cfg(test)]
mod r1_generic_poses;

#[cfg(test)]
#[path = "torus_predicate_rows.rs"]
mod torus_predicate_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "solid_contain/waiting_rows.rs"]
mod waiting_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod near_rows;

#[cfg(test)]
pub(crate) mod near_parallel_rows;

#[cfg(test)]
mod review_rows;

#[cfg(test)]
mod partial_rows;
#[cfg(test)]
mod review_10879_rows;

#[cfg(test)]
mod edges_between_rows {
    #![allow(clippy::unwrap_used)]
    use std::collections::BTreeSet;

    use geom_core::Tol;

    use super::*;
    use crate::EdgeKey;
    use crate::test_support_fixtures::{brick, holed_block, seamed_drum};

    /// **The edges read off the faces are the arena's own pass, in its
    /// order**: over a brick, a block whose top and bottom hold two rings
    /// each, a drum whose wall has a seam, and a brick with an edge killed
    /// and another minted in its slot; at every face alone, every face but
    /// one, and all of them. Red for a seam left out, a ring's edges left
    /// out, an edge with one side elsewhere let in, and an order that is
    /// the faces'.
    #[test]
    fn the_faces_edges_are_the_arenas_pass_in_its_order() {
        let tol = Tol::witness();
        let unit = (0.0, 1.0);
        let mut reused = brick::<f64>(unit, unit, unit, tol);
        let edges: Vec<EdgeKey> = reused.edges().map(|(e, _)| e).collect();
        let cut = |body: &mut Body<f64>, e: EdgeKey| {
            let curve = body.get_edge(e).unwrap().curve;
            let span = body.get_curve_geom(curve).unwrap().certified().unwrap();
            let (t0, t1) = span.params();
            body.split_edge(e, 0.5 * (t0 + t1), tol).unwrap();
        };
        cut(&mut reused, edges[0]);
        reused.join_edges(Band::linear(tol).unwrap(), tol).unwrap();
        cut(&mut reused, edges[5]);
        let first_life = reused
            .edges()
            .map(|(e, _)| slotmap::Key::data(&e).as_ffi() >> 32);
        assert!(first_life.max() > Some(1), "a slot is used again");
        let drum = seamed_drum::<f64>(1.0, 2.0, tol);
        let seams = drum.edges().filter(|&(e, _)| {
            let sides = crate::readback::edge_sides(&drum, e).unwrap().faces();
            sides.0 == sides.1
        });
        assert_eq!(seams.count(), 1, "the drum has a seam");
        let bodies = [
            ("brick", brick::<f64>(unit, unit, unit, tol)),
            ("holed", holed_block::<f64>(6.0, &[1.5, 4.5], tol)),
            ("drum", drum),
            ("reused", reused),
        ];
        for (name, body) in bodies {
            let all: BTreeSet<FaceKey> = body.faces().map(|(f, _)| f).collect();
            let alone = all.iter().map(|&f| BTreeSet::from([f]));
            let but_one = all.iter().map(|&f| {
                let mut rest = all.clone();
                rest.remove(&f);
                rest
            });
            for faces in alone.chain(but_one).chain([all.clone()]) {
                let pass: Vec<EdgeKey> = body
                    .edges()
                    .map(|(e, _)| e)
                    .filter(|&e| {
                        let (a, b) = crate::readback::edge_sides(&body, e).unwrap().faces();
                        faces.contains(&a) && faces.contains(&b)
                    })
                    .collect();
                let read: Vec<EdgeKey> = edges_between(&body, &faces).into_iter().collect();
                assert_eq!(read, pass, "{name}: {faces:?}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod passes_beside_rows {
    use super::*;
    use crate::FinishedBody as _;

    /// **A ray in a disc's plane passes beside it only off the disc**,
    /// wherever the disc stands: a drum's top cap, a unit disc about
    /// `(-4, 0, 1)` whose rim's one vertex is `(-5, 0, 1)`, and rays along
    /// `y` in its plane. At `x = -3.5` the ray crosses the disc past its
    /// vertex, so the rim's arc alone says so; at `-2.5` and `-5.5` it
    /// passes beside.
    ///
    /// Red where the rim's range is read from the world's origin and not
    /// from the ray: the arc then stands to one side of every ray, and the
    /// one across the disc is told it passes.
    #[test]
    fn a_ray_across_a_disc_past_its_vertex_does_not_pass_beside_it() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let drum: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 1.0, tol);
        let drum = crate::test_support::finished("the drum", drum, tol);
        let across = crate::Reflection::across(Point3::new(-2.0, 0.0, 0.0), Vec3::unit_x(), tol)
            .expect("a mirror");
        let body = drum.mirrored(&across, tol).expect("the drum mirrored");
        let cap = crate::test_support_fixtures::face_facing(&body, 1.0);
        let along = geom_core::UnitVec3::exact_y();
        for (x, beside) in [(-3.5, false), (-2.5, true), (-5.5, true)] {
            let ray = geom::Ray::starting(Point3::new(x, -5.0, 1.0), along, 0.0);
            let read = ray_passes_beside(&body, cap, &ray, Vec3::unit_z(), band, SCHEDULE_ROWS);
            assert!(
                matches!(read, Ok(read) if read == beside),
                "the ray at x = {x} passes beside the disc: {:?}, not {beside}",
                read.ok()
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod per_solid_entry_tests {
    //! The per-solid entry against its whole-body twin, and a key
    //! shared across the selection boundary written by an in-crate hand.

    use super::*;
    use crate::test_support_fixtures::quad_prism;

    fn two_cubes() -> Body<f64> {
        let tol = Tol::witness();
        let mut body = quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
        let other = quad_prism(&[(3.0, 0.0), (4.0, 0.0), (4.0, 1.0), (3.0, 1.0)], 1.0, tol);
        crate::instance::graft_disjoint(&mut body, &other).unwrap();
        body
    }

    /// **A ray reads its count where it first turns, and a hit on an
    /// edge past it does not matter** (the far-edge rule). From inside the
    /// first cube the ray leaves through its face `x = 1`, then meets the
    /// second cube exactly on its top edge (`x = 3, z = 1`). From between
    /// the two cubes that edge is the first thing the ray meets, and the
    /// ray grazes there.
    /// **Two edges of faces the census reads definite apart are no
    /// pair** (PR 5422's review R2). Two unit cubes `g` apart, `g` 12ε to
    /// 19ε, their facing faces definite at `Kε`; a ray crosses the gap's
    /// mouth into the second cube near the first's top edge. The ray can
    /// pass the two cubes' edges in band of each other along it, while
    /// their faces' planes it crosses at least `g` apart: it reads, or is
    /// set aside, and never refuses on a pair (`SolidPointRead::Order`
    /// in band).
    #[test]
    fn two_edges_of_faces_definite_apart_are_no_pair() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for m in [12.0, 15.0, 19.0] {
            let g = m * tol.eps();
            let mut body = quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
            let other = quad_prism(
                &[
                    (1.0 + g, 0.0),
                    (2.0 + g, 0.0),
                    (2.0 + g, 1.0),
                    (1.0 + g, 1.0),
                ],
                1.0,
                tol,
            );
            crate::instance::graft_disjoint(&mut body, &other).unwrap();
            let sel = SolidFaces::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
            let geos: Vec<_> = sel
                .faces()
                .iter()
                .map(|&face| (face, face_geo(&body, face, &sel.charts, band).unwrap()))
                .collect();
            let d = Vec3::new(0.5, 0.3, -1.0).normalize();
            let q = Point3::new(1.0 + 0.5 * g, 0.5, 1.0) - d * 2.0;
            let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
            let got = cast_ray(
                &body,
                &RayFaces::every(&geos),
                ball,
                geom::stated_direction(d),
                band,
            );
            assert!(
                !matches!(
                    &got,
                    Err(RayFault::InBand(PointInSolidError::Escalated { diag, .. }))
                        if diag.predicate == SCHEDULE_ROWS.order().erased()
                ),
                "cubes {m}ε apart: the ray refuses on a pair, {got:?}"
            );
        }
    }

    /// **A ray's window reaches the far side of the selection's ball**:
    /// the unit cube with its top face carried on a bilinear patch of its
    /// own square, and the ray from a point 3 below the cube's centre, so
    /// the bottom plane is crossed near advance 2.5 and the top patch near
    /// 3.5. A spline face is searched only within the window, the ball's
    /// radius about the ray's origin (about 3.9): a window read about the
    /// cube's centre instead (about 0.87), or short of the ball's far side
    /// by a tenth, ends before the patch, and the ray reads the bottom
    /// plane alone, an odd count from outside.
    #[test]
    fn a_rays_window_reaches_the_far_side_of_the_ball() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                let f = body.proven_face(k);
                matches!(f.surface(), Ok(Surface::Plane { frame, .. }) if frame.origin().z > 0.5)
            })
            .expect("the cube has a top face");
        let kv = || {
            geom_core::spline::Knots::from(
                geom_core::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            )
        };
        let mut control = Vec::new();
        for y in [0.0, 1.0] {
            for x in [0.0, 1.0] {
                control.push(Point3::new(x, y, 1.0));
            }
        }
        let patch = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap(),
        ));
        let key = body.get_face(top).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(patch).unwrap();
        crate::mint_pcurves_of(&mut body, &[top], tol).unwrap();
        let sel = SolidFaces::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
        let geos: Vec<_> = sel
            .faces()
            .iter()
            .map(|&face| (face, face_geo(&body, face, &sel.charts, band).unwrap()))
            .collect();
        assert!(
            geos.iter()
                .any(|(f, g)| *f == top && !matches!(g, FaceGeo::Plane(_))),
            "the top face is read as a spline face"
        );
        let d = Vec3::new(0.1, 0.05, 1.0).normalize();
        let q = Point3::new(0.5, 0.5, 0.5) - d * 3.0;
        let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
        assert!(
            ball.radius() * 0.9 < 3.4,
            "a tenth short of the ball's radius is short of the patch's crossing: {}",
            ball.radius()
        );
        let d = geom::stated_direction(d);
        let crossings = ray_crossings(
            &body,
            &RayFaces::every(&geos),
            (ball, d, 0.0),
            band,
            SCHEDULE_ROWS,
        )
        .unwrap();
        let at: Vec<f64> = crossings.all().iter().map(|&((t, _), _, _)| t).collect();
        assert_eq!(at.len(), 2, "the ray enters and leaves the cube: {at:?}");
        assert!(
            at.iter().any(|t| (3.0..4.0).contains(t)),
            "the patch is crossed past the ball's radius from the origin: {at:?}"
        );
    }

    /// **A ray whose last crossing is the farthest point of its selection
    /// reads it.** A tall square bar whose top is a spline face in four
    /// flat cells, raised a little at their common corner: from a point far
    /// down the bar's middle the peak is the farthest point of every face,
    /// so the ball's radius is the ray's advance to its one crossing. A line
    /// through a corner of the cells leaves a stretch unread there
    /// (`geom_brep::curve_face::line_patch`), and one that begins at the
    /// ray's end is off the ray. The peak is on or a little off the ray, and
    /// the top faces either way: the ray reads the side it leaves, or
    /// refuses, and never crosses nothing.
    #[test]
    fn a_ray_reads_a_crossing_at_the_farthest_point_of_its_selection() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (-40.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                let f = body.proven_face(k);
                matches!(f.surface(), Ok(Surface::Plane { frame, .. }) if frame.origin().z > 0.5)
            })
            .expect("the bar has a top face");
        let kv = || {
            geom_core::spline::Knots::from(
                geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            )
        };
        let peak = 1.01;
        let mut control = Vec::new();
        for x in [0.0, 0.5, 1.0] {
            for y in [0.0, 0.5, 1.0] {
                let z = if x == 0.5 && y == 0.5 { peak } else { 1.0 };
                control.push(Point3::new(x, y, z));
            }
        }
        let patch = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap(),
        ));
        let key = body.get_face(top).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(patch).unwrap();
        crate::mint_pcurves_of(&mut body, &[top], tol).unwrap();
        let sel = SolidFaces::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
        let up = geom::stated_direction(Vec3::new(0.0, 0.0, 1.0));
        for turned in [false, true] {
            let geos: Vec<_> = sel
                .faces()
                .iter()
                .map(|&face| {
                    let mut geo = face_geo(&body, face, &sel.charts, band).unwrap();
                    if let FaceGeo::Spline { sense, .. } = &mut geo
                        && turned
                    {
                        *sense = sense.reversed();
                    }
                    (face, geo)
                })
                .collect();
            let leaves = if turned { Strict::Out } else { Strict::In };
            for off in [0.0, 0.3, 1.0, 3.0, 30.0] {
                let q = Point3::new(0.5 + off * tol.eps(), 0.5, -29.0);
                let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
                assert!(
                    (ball.radius() - (peak + 29.0)).abs() < 1e-9,
                    "{}",
                    ball.radius()
                );
                let got = cast_ray(&body, &RayFaces::every(&geos), ball, up, band);
                assert!(
                    got.is_err() || matches!(&got, Ok(Some(side)) if *side == leaves),
                    "turned {turned}, {off} ε off the peak: {got:?}"
                );
            }
        }
    }

    /// **A carrier crossing beside another face is no pair** (PR 5422's
    /// review R2, re-check of `2be7c1ad14`). A wall `1.5` tall, a gap of
    /// 3Kε to 8Kε, then a unit box. A shallow ray leaves the wall near
    /// `z = 1` and passes the box's top edge in band; the top's carrier it
    /// crosses a few ε from the wall's, far off the top face itself. The
    /// census reads the wall and the top definite apart, so the ray reads
    /// `In` or is set aside, and never refuses on them.
    #[test]
    fn an_oblique_carrier_crossing_beside_another_face_is_no_pair() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for m in [3.0, 5.0, 8.0] {
            for slope in [0.05, 0.1, 0.15] {
                let l = m * tol.k() * tol.eps();
                let mut body =
                    quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.5, tol);
                let other = quad_prism(
                    &[
                        (1.0 + l, 0.0),
                        (2.0 + l, 0.0),
                        (2.0 + l, 1.0),
                        (1.0 + l, 1.0),
                    ],
                    1.0,
                    tol,
                );
                crate::instance::graft_disjoint(&mut body, &other).unwrap();
                let sel =
                    SolidFaces::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
                let geos: Vec<_> = sel
                    .faces()
                    .iter()
                    .map(|&face| (face, face_geo(&body, face, &sel.charts, band).unwrap()))
                    .collect();
                let d = Vec3::new(1.0, 0.05, -slope).normalize();
                let q = Point3::new(1.0, 0.5, 1.0 + 3.0 * tol.eps() * slope) - d * 0.3;
                let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
                let got = cast_ray(
                    &body,
                    &RayFaces::every(&geos),
                    ball,
                    geom::stated_direction(d),
                    band,
                );
                let pair = matches!(
                    &got,
                    Err(RayFault::InBand(PointInSolidError::Escalated { diag, .. }))
                        if diag.predicate == SCHEDULE_ROWS.order().erased()
                );
                assert!(
                    !pair && !matches!(got, Ok(Some(Strict::Out))),
                    "a gap of {m}Kε, slope {slope}: {got:?}"
                );
            }
        }
    }

    #[test]
    fn an_edge_hit_past_the_closest_crossing_is_passed_over() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = two_cubes();
        let sel = SolidFaces::select(&body, body.faces().map(|(k, _)| k).collect()).unwrap();
        let geos: Vec<_> = sel
            .faces()
            .iter()
            .map(|&face| (face, face_geo(&body, face, &sel.charts, band).unwrap()))
            .collect();
        let cast = |q: Point3<f64>, d: Vec3<f64>| {
            let ball = selection_ball(&body, sel.faces(), q, band).unwrap();
            cast_ray(
                &body,
                &RayFaces::every(&geos),
                ball,
                geom_core::UnitVec3::along(d),
                band,
            )
        };
        let inside = Point3::new(0.5, 0.5, 0.5);
        assert!(matches!(
            cast(inside, Vec3::new(2.5, 0.0, 0.5)),
            Ok(Some(Strict::In))
        ));
        let between = Point3::new(2.5, 0.5, 0.5);
        assert!(matches!(
            cast(between, Vec3::new(0.5, 0.0, 0.5)),
            Err(RayFault::Graze)
        ));
    }

    fn solids(body: &Body<f64>) -> (SolidKey, SolidKey) {
        let v: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
        (v[0], v[1])
    }

    /// A key shared across the selection boundary is served: the query
    /// decides on the selection's own faces.
    #[test]
    fn a_shared_plane_key_is_served() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = two_cubes();
        let (a, b) = solids(&body);
        let fa = body.faces_of_solid(a).unwrap()[0];
        let fb = body.faces_of_solid(b).unwrap()[0];
        let key = body.get_face(fa).unwrap().surface;
        // Re-point a face of `b` at `a`'s plane key: `b` is no longer a
        // sound body, but `a`'s query never reads `b`'s faces.
        body.faces[fb].surface = key;
        assert_eq!(
            point_in_solid_of(&body, a, Point3::new(0.5, 0.5, 0.5), band, tol).unwrap(),
            SolidContainment::In
        );
    }

    /// The entries agree with each other where the body IS one solid,
    /// and the per-solid entry answers for one solid where it is two.
    #[test]
    fn the_two_entries_agree_on_a_single_solid_and_split_a_pair() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = two_cubes();
        let (a, b) = solids(&body);
        for (q, in_a, in_b) in [
            (
                Point3::new(0.5, 0.5, 0.5),
                SolidContainment::In,
                SolidContainment::Out,
            ),
            (
                Point3::new(3.5, 0.5, 0.5),
                SolidContainment::Out,
                SolidContainment::In,
            ),
            (
                Point3::new(2.0, 0.5, 0.5),
                SolidContainment::Out,
                SolidContainment::Out,
            ),
            (
                Point3::new(1.0, 0.5, 0.5),
                SolidContainment::OnBoundary,
                SolidContainment::Out,
            ),
        ] {
            assert_eq!(
                point_in_solid_of(&body, a, q, band, tol).unwrap(),
                in_a,
                "{q:?}"
            );
            assert_eq!(
                point_in_solid_of(&body, b, q, band, tol).unwrap(),
                in_b,
                "{q:?}"
            );
            // The whole-body door sees both.
            let whole = point_in_solid(&body, q, band, tol).unwrap();
            let expected = match (in_a, in_b) {
                (SolidContainment::In, _) | (_, SolidContainment::In) => SolidContainment::In,
                (SolidContainment::OnBoundary, _) | (_, SolidContainment::OnBoundary) => {
                    SolidContainment::OnBoundary
                }
                _ => SolidContainment::Out,
            };
            assert_eq!(whole, expected, "{q:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::unwrap_used)]
mod pair_margin_rows {
    //! [`RayHit::pair`]'s margin is a gap less two slacks, so it is
    //! signed: two crossings closer than their rounding put it below
    //! zero.

    use super::*;
    use crate::test_support_fixtures::quad_prism;
    use geom_core::Tol;

    /// **Two crossings within each other's slack are no gap**: `1e-8`
    /// apart with `1e-7` of slack each, at ε `1e-9`, the margin is
    /// `−1.9e-7`, definitely negative. On two faces that do not meet
    /// they tie and the ray grazes; on one face they are summed. A
    /// magnitude door panicked here.
    #[test]
    fn crossings_within_each_others_slack_tie() {
        let tol = Tol::witness();
        let band = Band::linear_at(tol, 1e-9).unwrap();
        let mut body = quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
        let other = quad_prism(&[(3.0, 0.0), (4.0, 0.0), (4.0, 1.0), (3.0, 1.0)], 1.0, tol);
        crate::instance::graft_disjoint(&mut body, &other).unwrap();
        let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let (a, b) = (faces[0], faces[faces.len() - 1]);
        assert!(
            !crate::side_reader::meet(&body, a, b),
            "faces of two cubes do not meet"
        );
        let near = RayHit::crossing(a, 5.0, 1e-7, 1);
        let far = RayHit::crossing(b, 5.0 + 1e-8, 1e-7, -1);
        assert!(
            matches!(
                near.pair_as(&body, &far, SolidPointRead::Order, band),
                Err(RayFault::Graze)
            ),
            "two faces that do not meet, within each other's slack, tie"
        );
        let same = RayHit::crossing(a, 5.0 + 1e-8, 1e-7, -1);
        assert!(
            near.pair_as(&body, &same, SolidPointRead::Order, band)
                .is_ok(),
            "one face's two crossings within each other's slack are summed"
        );
    }
}

/// **The boundary walks panic on a torn boundary curve**, where a region
/// would step over it as null scaffolding.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use super::*;
    use crate::entity::GeomRef;
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    /// Drops the curve of the first edge of `face`'s outer walk.
    fn drop_first_curve(body: &mut Body<f64>, face: FaceKey) -> String {
        let outer = body.get_face(face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the fixture's loop is a cycle");
        };
        let edge = body.get_half_edge(first).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        format!(
            "{}'s curve names {}",
            crate::EntityId::Edge(edge),
            GeomRef::Curve(curve)
        )
    }

    #[test]
    fn the_torus_region_panics_on_a_torn_curve() {
        let (mut body, face) = crate::boxes::tests::torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            2.0,
            0.5,
            (0.3, 1.9),
            (-0.7, 0.8),
        );
        assert!(
            torus_face_region(&body, face).unwrap().is_some(),
            "the sound wall's region"
        );
        let named = drop_first_curve(&mut body, face);
        assert_torn_op_panics(
            "torus_face_region",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| torus_face_region(b, face).map(|r| r.is_some()),
        );
    }

    #[test]
    fn the_ruled_region_panics_on_a_torn_curve() {
        let tol = geom_core::Tol::witness();
        let mut body = Body::<f64>::new();
        let face = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        assert!(
            ruled_face_region(&body, face, Band::linear(tol).unwrap())
                .unwrap()
                .is_some(),
            "the sound wall's region"
        );
        let named = drop_first_curve(&mut body, face);
        assert_torn_op_panics(
            "ruled_face_region",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| ruled_face_region(b, face, Band::linear(tol).unwrap()).map(|r| r.is_some()),
        );
    }
}

/// **An arc edge's room is read from its own ends** ([`edge_clearance`]):
/// a millimetre's arc, and a box a hundredth of a zero wide about a point
/// of its circle thirty zeros of arc to either side of its start. Zero
/// inside and the chord to the start past it, to a tenth of a zero. Red
/// where the box straddles whether its foot is in the arc.
#[cfg(test)]
#[test]
#[allow(clippy::unwrap_used, reason = "a row over its own fixture")]
fn a_short_arc_edges_room_is_its_distance() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let tol = Tol::witness();
    let zero = tol.eps();
    let of = |x: f64| Interval::from_bounds(x, x);
    let long = (1e-3_f64).max(1e4 * zero);
    let circle: geom::Curve3<Interval> = geom::Curve3::circle(
        Point3::new(of(0.0), of(0.0), of(0.0)),
        Vec3::new(of(0.0), of(0.0), of(1.0)),
        geom_core::Size::fixture(of(1.0)),
        Vec3::new(of(1.0), of(0.0), of(0.0)),
    );
    let (body, cap) = crate::test_support_fixtures::arc_cap(
        circle.clone(),
        (of(0.0), of(long)),
        Vec3::zero(),
        tol,
    );
    let edges = body
        .linked_face(cap, crate::entity::EntityId::Face(cap), "face")
        .edges();
    let arc = edges
        .iter()
        .find(|e| {
            let curve = body.edge(e.edge).and_then(crate::live::EdgeView::certified);
            matches!(curve.unwrap().carrier(), geom::Curve3::Circle(_))
        })
        .unwrap();
    for (along, want) in [(30.0, 0.0), (-30.0, 30.0)] {
        let t: f64 = along * zero;
        let about = |x: f64| Interval::from_bounds(x - 0.01 * zero, x + 0.01 * zero);
        let m = Point3::new(about(t.cos()), about(t.sin()), of(0.0));
        let got = edge_clearance(&body, arc, m, None).unwrap();
        assert!(
            got.lo() > (want - 0.1) * zero && got.hi() < (want + 0.1) * zero,
            "{along} zeros along: {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod escalated_ending_rows {
    use crate::ruled_region::RuledRegionRead;
    use geom_core::{MarginDiag, UNREADABLE_MARGIN_NOTE};

    use super::*;
    use crate::contain::ContainError;

    /// **A solid door's escalation ends as the unnamed placement does**
    /// (D4 ¶1 (i): one recourse per decision): the containment door
    /// carries the same escalation — the sphere region's, on the same face
    /// — as `ContainError::Escalated` naming no decision, and both end in
    /// the placement's own lever. A point has no coincidence to declare,
    /// and a poisoned margin keeps the lever with the build's
    /// unreadable-margin note: another point is a way through, as
    /// `PointInSolidError::in_band` says.
    #[test]
    fn a_solid_escalation_ends_as_the_unnamed_placement_does() {
        let face = FaceKey::default();
        for margin in [MarginDiag::INVALID, MarginDiag::value(5e-9)] {
            let diag = Indeterminate {
                margin,
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: RuledRegionRead::Cross.erased(),
                terminal_sliver: false,
            };
            let contfp = ContainError::Escalated {
                decision: None,
                escalation: Escalation::Margin,
                diag,
            }
            .render(geom_brep::recourse::Reading::Build);
            let placement = contfp.strip_prefix("contfp: ").unwrap();
            for (label, e) in [
                ("solid door", PointInSolidError::Escalated { face, diag }),
                (
                    "sphere region",
                    RegionRefusal::Escalated(diag).of_face(face),
                ),
            ] {
                let text = e.render(geom_brep::recourse::Reading::Build);
                assert_eq!(
                    text.strip_prefix("cannot tell what is inside the solid: "),
                    Some(placement),
                    "{label} on {margin}"
                );
                assert!(!text.contains("declare"), "{label}: {text}");
                assert_eq!(
                    text.ends_with(UNREADABLE_MARGIN_NOTE),
                    margin.is_invalid(),
                    "{label}: {text}"
                );
            }
        }
    }
}

/// **A torus wall whose carrier is stated whole periods off reads as its
/// twin.** The bottom parallel's carrier parameter runs 5 and 10 periods
/// below the azimuth it covers; the region reads each root against the
/// span it was stated in, so every point of a lattice over the wall's
/// chart and past it reads as the principal wall does: in the patch. The
/// same loop under the chart's own normal runs clockwise, and its face
/// is the patch's complement.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod stated_periods_rows {
    use super::*;

    #[test]
    fn a_torus_wall_stated_periods_off_reads_as_its_twin() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (us, vs) = ((0.3, 1.9), (-0.7, 0.8));
        let on = |u: f64, v: f64| {
            Point3::new(
                (2.0 + 0.5 * v.cos()) * u.cos(),
                (2.0 + 0.5 * v.cos()) * u.sin(),
                0.5 * v.sin(),
            )
        };
        for periods in [0.0, 5.0, 10.0] {
            let (body, face) = crate::boxes::tests::torus_wall_below(
                periods,
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                2.0,
                0.5,
                us,
                vs,
            );
            let region = torus_face_region(&body, face).unwrap().unwrap();
            for i in 0..9 {
                for j in 0..9 {
                    let (u, v) = (-0.4 + 0.33 * f64::from(i), -1.3 + 0.31 * f64::from(j));
                    let inside = us.0 < u && u < us.1 && vs.0 < v && v < vs.1;
                    assert_eq!(
                        region.contains(on(u, v), band),
                        Ok(Some(inside)),
                        "{periods} periods: (u, v) = ({u}, {v})"
                    );
                }
            }
        }
        let (body, face) = crate::boxes::tests::torus_wall_clockwise(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            2.0,
            0.5,
            us,
            vs,
        );
        let region = torus_face_region(&body, face).unwrap().unwrap();
        for (u, v) in [(1.1, 0.05), (-0.2, 0.05), (1.1, 1.5), (2.5, -1.0)] {
            let inside = us.0 < u && u < us.1 && vs.0 < v && v < vs.1;
            assert_eq!(
                region.contains(on(u, v), band),
                Ok(Some(!inside)),
                "clockwise: (u, v) = ({u}, {v})"
            );
        }
    }

    /// **A wall and its clockwise twin read complementary sides at random
    /// points** (a counterexample search: the seed varies and is logged,
    /// the count rides `CAD_FUZZ_EFFORT`). Every point of the torus a
    /// micron clear of the patch's boundary reads `In` on the wall exactly
    /// where it is in the patch, and on the clockwise twin exactly where it
    /// is not.
    #[test]
    fn a_wall_and_its_clockwise_twin_read_complementary_sides() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (us, vs) = ((0.3, 1.9), (-0.7, 0.8));
        let frame = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), 2.0, 0.5);
        let (wall, wf) =
            crate::boxes::tests::torus_wall(frame.0, frame.1, frame.2, frame.3, frame.4, us, vs);
        let (twin, tf) = crate::boxes::tests::torus_wall_clockwise(
            frame.0, frame.1, frame.2, frame.3, frame.4, us, vs,
        );
        let (wall, twin) = (
            torus_face_region(&wall, wf).unwrap().unwrap(),
            torus_face_region(&twin, tf).unwrap().unwrap(),
        );
        let mut rng = test_utils::fuzz::start("torus_wall_clockwise_twin");
        let tau = core::f64::consts::TAU;
        let mut read = 0;
        for _ in 0..test_utils::fuzz::scaled(200) {
            let (u, v) = (
                rng.range(0.0, tau),
                rng.range(-core::f64::consts::PI, core::f64::consts::PI),
            );
            let clear = |x: f64, (a, b): (f64, f64)| (x - a).abs().min((x - b).abs()) > 1e-6;
            if !clear(u, us) || !clear(v, vs) {
                continue;
            }
            let inside = us.0 < u && u < us.1 && vs.0 < v && v < vs.1;
            let p = Point3::new(
                (2.0 + 0.5 * v.cos()) * u.cos(),
                (2.0 + 0.5 * v.cos()) * u.sin(),
                0.5 * v.sin(),
            );
            let replay = test_utils::fuzz::replay();
            assert_eq!(
                wall.contains(p, band),
                Ok(Some(inside)),
                "({u}, {v}), {replay}"
            );
            assert_eq!(
                twin.contains(p, band),
                Ok(Some(!inside)),
                "({u}, {v}), {replay}"
            );
            read += 1;
        }
        assert!(read > 0, "no point clear of the boundary");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod kind_arm_tests {
    //! [`ray_crosses`] is [`face_geo`]'s arms, kind by kind.

    use super::*;

    /// **The predicate is the dispatch's arms**: a brick's face given a
    /// surface of each kind, read by the dispatch alone (past
    /// [`uncrossable`]), refuses as `KindUnsupported` exactly where
    /// [`ray_crosses`] says no ray crosses it. An arm added for a kind the
    /// predicate refuses would be unreachable, and a kind the predicate
    /// admits with no arm would fault every ray; either turns this red.
    #[test]
    fn face_geo_arms_are_the_kinds_rays_cross() {
        use geom::SurfaceKind;
        let tol = Tol::witness();
        let (o, z, x) = (
            Point3::new(0.5, 0.5, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        for kind in SurfaceKind::ALL {
            // Every kind, named: a new one is a compile error here.
            let surface: Surface<f64> =
                match kind {
                    SurfaceKind::Plane => Surface::Plane {
                        frame: geom::Frame::new(o, z, x),
                    },
                    SurfaceKind::Cylinder => Surface::Cylinder {
                        frame: geom::Frame::new(o, z, x),
                        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
                    },
                    SurfaceKind::Cone => Surface::Cone(geom::Cone::at_apex(
                        geom::Frame::new(o, z, x),
                        geom::ConeSlope::fixture_half_angle(0.5),
                    )),
                    SurfaceKind::Sphere => Surface::Sphere {
                        frame: geom::Frame::new(o, z, x),
                        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
                    },
                    SurfaceKind::EllipticCylinder => Surface::EllipticCylinder {
                        frame: geom::Frame::new(o, z, x),
                        section: geom::SectionAxes::fixture(0.5, 0.3, geom_core::Tol::witness()),
                    },
                    SurfaceKind::Spheroid => Surface::Spheroid {
                        frame: geom::Frame::new(o, z, x),
                        radii: geom::SpheroidRadii::fixture(0.5, 0.3, geom_core::Tol::witness()),
                    },
                    SurfaceKind::Torus => Surface::Torus {
                        frame: geom::Frame::new(o, z, x),
                        ring: geom::RingTorus::fixture(0.4, 0.1, geom_core::Tol::witness()),
                    },
                    SurfaceKind::Spindle => Surface::Spindle {
                        frame: geom::Frame::new(o, z, x),
                        sheet: geom::SpindleSheet::fixture(-0.3, 0.5, geom_core::Tol::witness()),
                    },
                    SurfaceKind::Nurbs => geom::test_support::unit_patch(),
                    SurfaceKind::Approx => Surface::Approx(std::sync::Arc::new(
                        crate::fixtures::bowed_offset_approx::<f64>(),
                    )),
                };
            let mut body =
                crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
            let face = faces[0];
            let key = body.get_face(face).unwrap().surface;
            // An approximating face goes on with the certificate its fit derived.
            *body.surfaces.get_mut(key).unwrap() = match surface {
                Surface::Approx(_) => crate::test_support::stale_approx_slot::<f64>(
                    &crate::fixtures::bowed_offset_fitted(),
                    geom_core::Tol::witness(),
                ),
                plain => crate::SurfaceSlot::plain(plain).unwrap(),
            };
            let sel = SolidFaces::select(&body, faces).unwrap();
            let read = face_geo_arms(&body, face, &sel.charts, Band::linear(tol).unwrap());
            let refused = matches!(read, Err(PointInSolidError::KindUnsupported { .. }));
            assert_eq!(
                refused,
                !ray_crosses(kind),
                "{kind:?}: the dispatch has an arm iff rays cross it"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod arc_turn_rows {
    //! [`arc_turn`] against the turn a fine polyline along the arc makes,
    //! and, nearer the arc than a polyline's chords lie, against the turn's
    //! closed form.

    use super::*;

    /// **Near the arc, and at the spans the turn is fed at its ends**: arcs
    /// of exactly half a turn either way (the halves of a closed circle),
    /// of a millionth of a radian, and between, about points `10⁻⁹` and
    /// `10⁻¹²` inside and outside the circle at the arc's middle and its
    /// quarter, against the closed form: the angle from `a − p` to
    /// `b − p`, taken the arc's way round past the cut where `p` lies
    /// inside the circle. A point that near reads on the right side of the
    /// arc's one cut, or the turn is `2π` off.
    #[test]
    fn an_arcs_turn_is_its_closed_form_within_rounding_of_it() {
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let on = |r: f64, t: f64| Point3::new(r * t.cos(), r * t.sin(), 0.0);
        let pi = core::f64::consts::PI;
        for span in [pi, -pi, 1e-6, -1e-6, 0.5, -2.5] {
            for t0 in [0.0, 1.0, -2.5] {
                let t1 = t0 + span;
                let (a, m, b) = (on(1.0, t0), on(1.0, t0 + span / 2.0), on(1.0, t1));
                for at in [t0 + span / 2.0, t0 + span / 4.0] {
                    for (r, inside) in [
                        (1.0 - 1e-9, true),
                        (1.0 + 1e-9, false),
                        (1.0 - 1e-12, true),
                        (1.0 + 1e-12, false),
                    ] {
                        let p = on(r, at);
                        let (u, w) = (a - p, b - p);
                        let principal = normal.dot(u.cross(w)).atan2(u.dot(w));
                        let want = match (inside, span > 0.0) {
                            (true, true) if principal <= 0.0 => principal + 2.0 * pi,
                            (true, false) if principal >= 0.0 => principal - 2.0 * pi,
                            _ => principal,
                        };
                        let got = arc_turn(normal, p, (a, m, b));
                        assert!(
                            (got - want).abs() < 1e-6,
                            "span {span}, t0 {t0}, r {r} at {at}: {got} against {want}"
                        );
                    }
                }
            }
        }
    }

    /// **An arc's turn about a point is its polyline's**, for arcs of a
    /// tenth to nine tenths of a half turn either way round, about points
    /// inside and outside the circle, on the chord and on its line past
    /// the arc, on the circle past the arc and on the axis through the
    /// arc's middle (the poses where
    /// a chord's turn, or a test of which side of the chord the point
    /// lies, ties): a cut anywhere but on the arc reads `2π` off.
    #[test]
    fn an_arcs_turn_is_its_polylines_wherever_the_point_is_off_it() {
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let on = |r: f64, t: f64| Point3::new(r * t.cos(), r * t.sin(), 0.0);
        let polyline = |p: Point3<f64>, t0: f64, t1: f64| {
            let n = 4096;
            (0..n)
                .map(|k| {
                    let (a, b) = (
                        on(1.0, t0 + (t1 - t0) * f64::from(k) / f64::from(n)),
                        on(1.0, t0 + (t1 - t0) * f64::from(k + 1) / f64::from(n)),
                    );
                    let (u, w) = (a - p, b - p);
                    normal.dot(u.cross(w)).atan2(u.dot(w))
                })
                .sum::<f64>()
        };
        for span in [0.1, 0.5, 0.9, -0.1, -0.5, -0.9].map(|f| f * core::f64::consts::PI) {
            for t0 in [0.0, 1.0, -2.5] {
                let t1 = t0 + span;
                let mid = t0 + span / 2.0;
                let (a, m, b) = (on(1.0, t0), on(1.0, mid), on(1.0, t1));
                let chord = Point3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, 0.0);
                let points = [
                    Point3::new(0.0, 0.0, 0.0),
                    on(0.5, mid),
                    on(0.97, mid),
                    on(1.03, mid),
                    on(3.0, mid),
                    on(0.5, mid + core::f64::consts::PI),
                    on(1.0, mid + core::f64::consts::PI),
                    on(1.0, t1 + span.signum() * 0.3),
                    chord,
                    Point3::new(b.x * 2.0 - a.x, b.y * 2.0 - a.y, 0.0),
                ];
                for p in points {
                    let (got, want) = (arc_turn(normal, p, (a, m, b)), polyline(p, t0, t1));
                    assert!(
                        (got - want).abs() < 1e-6,
                        "span {span}, t0 {t0}, p {p:?}: {got} against {want}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod reach_tests {
    //! [`reaches_root_in_band`]'s fold: a margin in band sets its root
    //! aside, whatever its sign.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    /// **A root whose reach margin lies in band is set aside**, where a
    /// fold of the band toward standing would let it stand. A brick's
    /// face is restated as a unit cylinder about `z`. A ray in the plane
    /// `z = 0.5`, along `y = 0.6`, enters the cylinder at `x = −0.8`.
    /// From a passage `off` before that root, outside, the margin is
    /// about `−f''·off²/2`, so a sweep of `off` crosses the band: a
    /// near passage decides and reaches the root, and a passage whose
    /// margin lies in band reads it not reached.
    #[test]
    fn a_root_whose_reach_margin_lies_in_band_is_set_aside() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the run's band");
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let face = body.faces().next().expect("a face").0;
        let key = body.get_face(face).expect("the face").surface;
        *body.surface_mut(key).expect("its surface") = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let (q, d) = (Point3::new(-3.0, 0.6, 0.5), Vec3::new(1.0, 0.0, 0.0));
        let root = 2.2;
        let met = |off: f64| Met {
            edge: crate::entity::EdgeKey::default(),
            faces: [face, face],
            at: root - off,
            span: (root - off, root - off),
            cross: [Cross::Root(0); 2],
            gap: Gap::ON_CARRIER,
        };
        let (mut decided, mut in_band) = (0, 0);
        for i in 0..400 {
            let off = 10f64.powf(-8.0 + f64::from(i) * 0.02);
            let m = met(off);
            let margin = reach_margin(
                &body,
                face,
                &geom::Ray::new(q, geom::stated_direction(d)),
                &m,
                root,
            )
            .expect("a carrier");
            let reached = reaches_root_in_band(
                &body,
                face,
                &geom::Ray::new(q, geom::stated_direction(d)),
                &m,
                root,
                band,
                SCHEDULE_ROWS,
            )
            .ok();
            match decide(SCHEDULE_ROWS.reaches(), Margin::of(margin), band) {
                Ok(Sign::Positive) => assert_eq!(reached, Some(false), "off {off:e}"),
                Ok(_) => {
                    decided += 1;
                    assert_eq!(reached, Some(true), "off {off:e}: decided, reached");
                }
                Err(diag) if crate::validate::in_band(diag.source()) => {
                    in_band += 1;
                    assert_eq!(
                        reached,
                        Some(false),
                        "off {off:e}: margin {margin:e} in band, set aside"
                    );
                }
                Err(diag) => panic!("off {off:e}: a margin no band reads: {diag:?}"),
            }
        }
        assert!(
            decided > 0 && in_band > 0,
            "at ε {:e}: {decided} decided, {in_band} in band",
            tol.eps()
        );
    }
}

#[cfg(test)]
mod cone_ray_rows {
    //! The ray's cone arm reads the line × cone door's rungs.
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use geom_core::Tol;

    /// **A ray a centiradian off a cone face's generator and a micrometre
    /// off the face is decided, not grazed.** The cap of the right cone
    /// about `+z` to height 2; a ray in the tangent plane at `(1, 0, 1)`,
    /// turned `0.01` rad off the generator there and moved `10⁻⁶` m off
    /// the cone along its normal, misses it outward and crosses it twice
    /// inward, at ε 1e-9. The depth the door reads is the discriminant
    /// over `|A|·R`, `|A| ≈ 5·10⁻⁵` here: a discriminant read over the
    /// face's reach alone puts both in the zero band, and the ray grazes.
    #[test]
    fn a_ray_near_a_generator_and_just_off_a_cone_face_is_decided() {
        let (body, face) = crate::test_support_fixtures::cone_cap(
            core::f64::consts::FRAC_PI_4,
            2.0,
            Tol::witness(),
        );
        let band = Band::new(1e-9, 1e-8).expect("the band");
        let charts = SolidFaces::of_body(&body).expect("its faces").charts;
        let geos = [(
            face,
            face_geo(&body, face, &charts, band).expect("the face's geometry"),
        )];
        assert!(
            matches!(
                geos[0].1,
                FaceGeo::Cone { .. } | FaceGeo::PartialCone { .. }
            ),
            "a cone face"
        );
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let (g, n) = (Vec3::new(s, 0.0, s), Vec3::new(s, 0.0, -s));
        let d = g * 0.01f64.cos() + Vec3::new(0.0, 1.0, 0.0) * 0.01f64.sin();
        for (label, off, two) in [("outward", 1e-6, false), ("inward", -1e-6, true)] {
            let ray = geom::Ray::new(
                Point3::new(1.0, 0.0, 1.0) + n * off - d * 0.5,
                geom::stated_direction(d),
            );
            let (roots, missed) =
                match carrier_roots(&RayFaces::every(&geos), &ray, 4.0, band, SCHEDULE_ROWS) {
                    Ok(got) => got,
                    Err(fault) => panic!("{label}: decided, got {fault:?}"),
                };
            if two {
                assert_eq!(roots.len(), 2, "{label}: two crossings");
            } else {
                assert!(roots.is_empty() && missed == [face], "{label}: a miss");
            }
        }
    }

    /// What a ray from `q` along `d` reads of `face` alone.
    fn cast(
        (body, face): &(Body<f64>, FaceKey),
        q: Point3<f64>,
        d: Vec3<f64>,
        band: Band,
    ) -> Result<Option<Strict>, RayFault<PointInSolidError>> {
        let charts = SolidFaces::of_body(body).expect("its faces").charts;
        let geo = face_geo(body, *face, &charts, band).expect("the face's geometry");
        assert!(matches!(geo, FaceGeo::Cone { .. }), "a cone face's region");
        let ball = selection_ball(body, &[*face], q, band).expect("the face's ball");
        let geos = [(*face, geo)];
        cast_ray(
            body,
            &RayFaces::every(&geos),
            ball,
            geom::stated_direction(d),
            band,
        )
    }

    /// **A ray that meets a cone face far from its apex is read**: across the cap
    /// of the right cone to height 2, whose ball is about the apex and as large
    /// as the slant, the ray nearest the apex at between half the ball's radius
    /// and the whole. Red where the ray is set aside at less than the ball.
    #[test]
    fn a_ray_by_the_rim_of_a_cones_ball_reads_the_face_it_meets() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the band");
        let cap = crate::test_support_fixtures::cone_cap(core::f64::consts::FRAC_PI_4, 2.0, tol);
        for (x, z) in [(0.3, 1.5), (1.0, 1.9), (1.9, 1.99)] {
            let near = f64::hypot(x, z) / (2.0 * core::f64::consts::SQRT_2);
            assert!(0.5 < near && near < 1.0, "{near} of the ball's radius");
            for back in [3.0, 0.0] {
                let got = cast(&cap, Point3::new(x, -back, z), Vec3::unit_y(), band);
                let want = if back > 0.0 { Strict::Out } else { Strict::In };
                assert!(
                    matches!(got, Ok(Some(side)) if side == want),
                    "{x} {z} from {back} back: {got:?}"
                );
            }
        }
    }

    /// **A ray through a cone's apex is set aside where the face holds the
    /// apex, and crosses nothing where it does not.** The cap's face holds
    /// it, and a ray let past it there loses the crossing by which it leaves
    /// the cap; the band's stops a metre short of it, and from the apex
    /// every ray, of whatever direction, passes through it. The ray starts
    /// at the apex, and short of it.
    #[test]
    fn a_ray_through_an_apex_is_set_aside_by_the_face_that_holds_it_alone() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the band");
        let cap = crate::test_support_fixtures::cone_cap(core::f64::consts::FRAC_PI_4, 2.0, tol);
        let frustum = crate::test_support_fixtures::seamless_cone_band(1.0, 2.0, tol);
        for (held, wall) in [(true, cap), (false, frustum)] {
            for d in crate::containment::SCHEDULE {
                for back in [0.0, 0.3] {
                    let d = d.normalize();
                    let got = cast(&wall, Point3::origin() - d * back, d, band);
                    match got {
                        Err(RayFault::Graze) if held => {}
                        Ok(None) if !held => {}
                        got => panic!("held {held}, {d:?} from {back} back: {got:?}"),
                    }
                }
            }
        }
    }

    /// **A ray from the apex along a ruling is set aside, though the face
    /// does not hold the apex**: it meets the face along its whole length,
    /// which the door reads before the apex. So is one that leaves the
    /// ruling by no more than the band over the face, and one whose leaving
    /// is in the band's gap. One turned definitely off the ruling, to either
    /// side of it, meets the cone at the apex alone.
    #[test]
    fn a_ray_along_a_ruling_is_set_aside_by_a_face_short_of_the_apex() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the band");
        let wall = crate::test_support_fixtures::seamless_cone_band(1.0, 2.0, tol);
        for (turned, crosses) in [(0.0, false), (0.1, false), (2.0, false), (100.0, true)] {
            for side in [1.0, -1.0] {
                for nappe in [1.0, -1.0] {
                    let lean = core::f64::consts::FRAC_PI_4 + side * turned * tol.eps();
                    let d = Vec3::new(lean.sin() * 0.6, lean.sin() * 0.8, lean.cos()) * nappe;
                    match cast(&wall, Point3::origin(), d, band) {
                        Err(RayFault::Graze | RayFault::InBand(_)) if !crosses => {}
                        Ok(None) if crosses => {}
                        got => panic!("{turned} eps to {side}, nappe {nappe}: {got:?}"),
                    }
                }
            }
        }
    }
}

/// **A spline face's unread stretch never reads as no crossing.** The
/// line arm types a stretch by why it is unread (`Escalated` where a
/// decision fell in the band's gap), and the region landing reader skips
/// an `Escalated` window off a leg by its centre; but that reader crosses
/// an edge with a plane only (`OnSurface::across`, `under`), never a
/// spline face, so the arm's windows reach point containment alone, where
/// any window near the face refuses the ray ([`spline_crossings`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_crossing_rows {
    use super::*;

    /// The loft prism's flared wall, one cell: its crest at `x = 1.375`,
    /// `z = 1`.
    fn wall() -> Surface<f64> {
        let kv = |p: usize| {
            let k = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
            geom_core::spline::Knots::from(geom_core::KnotVector::clamped(k, p).unwrap())
        };
        let mut control = Vec::new();
        for y in [-1.0, 1.0] {
            for (x, z) in [(1.0, 0.0), (1.75, 1.0), (1.0, 2.0)] {
                control.push(Point3::new(x, y, z));
            }
        }
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(kv(1), kv(2), control, vec![1.0; 6]).unwrap(),
        ))
    }

    #[test]
    fn a_ray_touching_a_spline_wall_refuses_rather_than_reading_no_crossing() {
        let band = Band::new(1e-9, 1e-6).unwrap();
        let ray = geom::Ray::new(
            Point3::new(1.375, 0.3, -1.0),
            geom_core::UnitVec3::exact_z(),
        );
        let got = spline_crossings(&ray, &wall(), 4.0, band, FaceKey::default(), |_| false);
        assert!(
            matches!(got, Err(RayFault::InBand(_) | RayFault::Graze)),
            "a touch sets the ray aside: {:?}",
            got.map(|c| c.len())
        );
        // Across it, off the crest, the same wall is crossed once.
        let across = geom::Ray::new(
            Point3::new(0.0, 0.3, 1.1),
            geom_core::UnitVec3::new(
                Vec3::new(1.0, 0.0, 0.0),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap(),
        );
        let got = spline_crossings(&across, &wall(), 5.0, band, FaceKey::default(), |_| false);
        assert!(
            matches!(&got, Ok(c) if c.len() == 1),
            "{:?}",
            got.map(|c| c.len())
        );
    }

    /// The plane `x = 1.375` as a spline face, one cell.
    fn flat() -> Surface<f64> {
        let k = geom_core::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let k = geom_core::spline::Knots::from(k);
        let mut control = Vec::new();
        for y in [-1.0, 1.0] {
            for z in [0.0, 2.0] {
                control.push(Point3::new(1.375, y, z));
            }
        }
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// **A touch decided at every member is a graze that leaves nothing
    /// undecided**, at a point and over a box, so the leaf is refused at
    /// once: a ray in the face's own plane is no search that stopped short.
    #[test]
    fn a_ray_in_a_flat_spline_face_grazes_at_every_member() {
        fn row<T: geom_brep::ScalarLanes>(x: T) {
            let band = Band::new(1e-6, 1.01e-6).unwrap();
            let at = |v: f64| T::from_f64(v);
            let ray = geom::Ray::new(
                Point3::new(x, at(0.3), at(-1.0)),
                geom_core::UnitVec3::exact_z(),
            );
            let wall = flat().fixture_at(geom_core::lift::Embed);
            let (got, left) = geom_core::k_stats::detached(|| {
                spline_crossings(&ray, &wall, at(4.0), band, FaceKey::default(), |_| false)
                    .map(|c| c.len())
            });
            assert!(matches!(got, Err(RayFault::Graze)), "{got:?}");
            assert!(left.recorded().escalations.is_empty(), "{left:?}");
        }
        row::<f64>(1.375);
        row(geom_core::Interval::from_bounds(1.375 - 1e-9, 1.375 + 1e-9));
    }

    /// **A spline face's crossing reads at a dual as its base build's.**
    /// The arm's crossing is a proposal: the walk takes its candidate and
    /// bracket on the value channel, so a ray across [`wall`] at `Dual64`,
    /// every number a constant, is crossed once, at the `f64` build's
    /// advance and charge, bit for bit, with its incidence.
    #[test]
    fn a_spline_faces_crossing_reads_at_a_dual_as_its_base_build() {
        use geom_core::Dual64;
        let band = Band::new(1e-9, 1e-6).unwrap();
        let lift = Dual64::constant;
        let dir = geom_core::UnitVec3::new(
            Vec3::new(1.0, 0.0, 0.0),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let base = spline_crossings(
            &geom::Ray::new(Point3::new(0.0, 0.3, 1.1), dir),
            &wall(),
            5.0,
            band,
            FaceKey::default(),
            |_| false,
        )
        .expect("the wall reads at f64");
        let dual = spline_crossings(
            &geom::Ray::new(
                Point3::new(lift(0.0), lift(0.3), lift(1.1)),
                geom_core::UnitVec3::new(
                    Vec3::new(lift(1.0), lift(0.0), lift(0.0)),
                    geom_core::test_support::StandIn::Reading,
                    band,
                )
                .unwrap(),
            ),
            &wall().fixture_at(geom_core::lift::Stated(&lift)),
            lift(5.0),
            band,
            FaceKey::default(),
            |_| false,
        )
        .expect("the wall reads at a dual");
        let [((t, slack), side)] = base[..] else {
            panic!("one crossing at f64: {}", base.len());
        };
        let [((t_dual, slack_dual), side_dual)] = dual[..] else {
            panic!("one crossing at a dual: {}", dual.len());
        };
        assert_eq!(
            (t.to_bits(), slack.to_bits()),
            (t_dual.to_bits(), slack_dual.to_bits()),
            "the dual places the crossing where its base build does"
        );
        let (
            RootSide::Spline { incidence, .. },
            RootSide::Spline {
                incidence: dual_in, ..
            },
        ) = (side, side_dual)
        else {
            panic!("a spline face's crossing");
        };
        assert_eq!(incidence, dual_in, "the same incidence");
        // The wall's crossing at `z = 1.1`: `x = 1 + 0.75·(1 − (1 − 1.1)²)`
        // on its quadratic in `z`, read off the control rows.
        let z: f64 = 1.1;
        let s = z / 2.0;
        let x = (1.0 - s).powi(2) + 2.0 * s * (1.0 - s) * 1.75 + s * s;
        assert!(
            (t - x).abs() < 1e-6,
            "the crossing is the wall's: {t} against {x}"
        );
    }

    /// **A sliver no box moves is terminal no more beside a reading that did
    /// not settle**, at the two sites that rank one over the other: the
    /// faces sharing a crossing, and the rays aimed for the side at
    /// infinity. A narrower box may settle the other reading.
    #[test]
    fn a_terminal_sliver_beside_an_unsettled_reading_is_terminal_no_more() {
        use crate::side_reader::{MarkKind, SetAside, SetAsideWhy};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (zero, escalate) = (band.zero(), band.escalate());
        // An enclosure wholly in band.
        let at = geom_core::Interval::from_bounds(
            0.6 * zero + 0.4 * escalate,
            0.4 * zero + 0.6 * escalate,
        );
        let diag = decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(at),
            band,
        )
        .map_err(geom_core::Escalation::erased)
        .unwrap_err();
        assert!(diag.terminal_sliver, "{diag:?}");
        let face = FaceKey::default();
        let terminal = |fault: RayFault<PointInSolidError>| match fault {
            RayFault::InBand(PointInSolidError::Escalated { diag, .. }) => diag.terminal_sliver,
            other => panic!("the sliver is kept: {other:?}"),
        };

        let sliver = || {
            Some(RayFault::InBand(PointInSolidError::Escalated {
                face,
                diag,
            }))
        };
        let kept = |open| unread_crossing(open, |()| face).unwrap_err();
        assert!(terminal(kept(vec![((), sliver()), ((), None)])));
        // A graze claims nothing at every member no more beside one either.
        let graze = || ((), Some(RayFault::Graze));
        assert!(matches!(kept(vec![graze(), ((), None)]), RayFault::Graze));
        for open in [
            vec![graze(), ((), Some(RayFault::Unsettled))],
            vec![((), Some(RayFault::Unsettled)), graze()],
        ] {
            assert!(matches!(kept(open), RayFault::Unsettled));
        }
        for open in [
            vec![((), sliver()), ((), Some(RayFault::Unsettled))],
            vec![((), Some(RayFault::Unsettled)), ((), sliver())],
        ] {
            assert!(!terminal(kept(open)));
        }

        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let (solid, _) = body.solids().next().unwrap();
        let sel = SolidFaces::of(&body, solid).unwrap();
        let aimed = |beside: SetAsideWhy| {
            let set_aside = [
                SetAsideWhy::marked(MarkKind::Corner, [face; 2], diag),
                beside,
            ]
            .map(|why| SetAside {
                aimed: face,
                aim: None,
                why,
            });
            let read = QueryInfinity::new();
            let filled = read.set(Ok(Err(SideUnread::Fallback {
                volume: PointInSolidError::Escalated { face, diag },
                aimed: 2,
                set_aside: set_aside.to_vec(),
            })));
            assert!(filled.is_ok());
            missed_side(&sel, band, tol, &read).unwrap_err()
        };
        assert!(terminal(aimed(SetAsideWhy::Graze)));
        assert!(!terminal(aimed(SetAsideWhy::Unplaced)));
    }

    /// **A crossing of a carrier two faces share, one of which holds it and
    /// one of which stops on no margin**: passed over where the two face one
    /// way, since faces of one sense tile their carrier; unread where they
    /// face opposite ways, since the other may hold it too and cancel it.
    /// Alone, a face that stops leaves the ray unsettled, and not read as
    /// crossing nothing at every member.
    #[test]
    fn an_unread_face_is_passed_over_only_beside_one_of_its_own_sense() {
        use crate::sector_face::tests::{planar_chart, spline_topped_cube};
        use crate::spline_trim::{Piece, Trim, bezier_cells};
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |flip: bool, held: bool| {
            let chart = planar_chart(vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]);
            let (mut body, top) = spline_topped_cube(chart.clone(), geom_brep::FaceSense::ALONG);
            // Another face of the cube, on the top's own surface record.
            let other = body.faces().map(|(k, _)| k).find(|&k| k != top).unwrap();
            let surface = body.get_face(top).unwrap().surface;
            let sense = geom_brep::FaceSense::of_same_sense(!flip);
            let record = body.faces.get_mut(other).unwrap();
            (record.surface, record.sense) = (surface, sense);
            let geo = |visits: usize, sense| {
                let unit = Rect {
                    u: (0.0, 1.0),
                    v: (0.0, 1.0),
                };
                let p = [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]].map(Piece::vertex);
                let square = (0..4)
                    .map(|k| Piece::segment(p[k], p[(k + 1) % 4]))
                    .collect();
                FaceGeo::Spline {
                    surface: Surface::Nurbs(std::sync::Arc::new(chart.clone())),
                    cells: ChartCells::Every(bezier_cells(&chart).unwrap()),
                    trim: Trim::from_pieces(square, unit, [0.0; 2], [None, None], visits).unwrap(),
                    sense,
                }
            };
            // The top holds the crossing; the other's reading runs out of
            // work before it reads a piece.
            let mut geos = vec![(other, geo(0, sense))];
            if held {
                geos.push((top, geo(PIECE_VISITS, geom_brep::FaceSense::ALONG)));
            }
            let q = Point3::new(0.45, 0.4, 0.5);
            let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
            let ball = selection_ball(&body, &faces, q, band).unwrap();
            let d = geom::stated_direction(Vec3::new(0.05, 0.03, 1.0).normalize());
            let crossings = ray_crossings(
                &body,
                &RayFaces::every(&geos),
                (ball, d, 0.0),
                band,
                SCHEDULE_ROWS,
            )
            .unwrap();
            crossings.first_count_as(
                (SCHEDULE_ROWS.order(), &crate::ray_walk::BySpans),
                band,
                RayHit::count,
                |at, place| {
                    place
                        .read(at, SCHEDULE_ROWS, band)
                        .map_err(|f| f.map(|_| ()))
                },
                |_, _| Ok(()),
                |hits| RayHit::unread(hits, |_, _, _| ()),
            )
        };
        assert!(matches!(read(false, true), Ok(Some(_))), "one sense");
        assert!(
            matches!(read(true, true), Err(RayFault::Unsettled)),
            "opposite senses"
        );
        assert!(
            matches!(read(false, false), Err(RayFault::Unsettled)),
            "no face holds it"
        );
    }
}

/// **A box of query points that records as its middle does answers as each
/// of its points does** ([`point_in_solid`]), over solids whose rays pass
/// edges, corners, thin wedges and a wall's rims, the box wide enough that
/// its rays' crossings are not in order and its passes not placed. The
/// counts are the same with every one-sided test logged, so this holds the
/// answers and does not tell the two doors apart.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod boxed_query_rows {
    use super::{SolidContainment, point_in_solid};
    use crate::Body;
    use geom_core::k_stats::{Bracket, Recorded};
    use geom_core::{Band, Interval, Point3, Tol};

    fn ask<T: geom_core::Decide + crate::props::AtRestPolicy>(
        body: &Body<T>,
        q: Point3<T>,
    ) -> (Option<SolidContainment>, Recorded) {
        let tol = Tol::witness();
        let frame = Bracket::open();
        let band = Band::linear(tol).unwrap();
        let got = point_in_solid(body, q, band, tol).ok();
        (got, frame.finish())
    }

    fn row(name: &str, real: &Body<f64>, boxed: &Body<Interval>, size: [f64; 3], seed: u64) {
        let mut s = seed;
        let mut unit = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut certified, mut wrong) = (0, 0);
        for _ in 0..60 {
            let c = size.map(|w| w * (1.4 * unit() - 0.2));
            let r = [1e-8, 1e-6, 1e-4, 1e-2, 5e-2][(unit() * 5.0) as usize];
            let [x, y, z] = c.map(|x| Interval::from_bounds(x - r, x + r));
            let (over, rec) = ask(boxed, Point3::new(x, y, z));
            let (own, at) = ask(real, Point3::new(c[0], c[1], c[2]));
            if over.is_none() || rec != at {
                continue;
            }
            certified += 1;
            wrong += usize::from(own != over);
            for _ in 0..4 {
                let m = c.map(|x| x + (2.0 * unit() - 1.0) * r);
                let got = ask(real, Point3::new(m[0], m[1], m[2])).0;
                wrong += usize::from(got.is_some() && got != over);
            }
        }
        assert_eq!(wrong, 0, "{name}");
        assert!(certified > 0, "{name}");
    }

    fn prisms(name: &str, profile: &[(f64, f64)], h: f64, size: [f64; 3], seed: u64) {
        let tol = Tol::witness();
        let real = crate::test_support::prism::<f64>(profile, h, tol).body;
        let boxed = crate::test_support::prism::<Interval>(profile, h, tol).body;
        row(name, &real, &boxed, size, seed);
    }

    #[test]
    fn a_boxed_query_of_a_notched_prism_answers_as_its_points() {
        let l = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        prisms("notched", &l, 1.0, [2.0, 2.0, 1.0], 0x1111_2222_3333_4444);
    }

    #[test]
    fn a_boxed_query_of_a_thin_wedge_answers_as_its_points() {
        let w = [(0.0, 0.0), (1.0, 0.0), (1.0, 1e-3)];
        prisms("wedge", &w, 1.0, [1.0, 1e-3, 1.0], 0x5555_6666_7777_8888);
    }

    #[test]
    fn a_boxed_query_of_a_thin_slab_answers_as_its_points() {
        let w = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        // A slab as thin as the tolerance has no edge between its faces.
        let h = (100.0 * Tol::witness().eps()).max(1e-6);
        prisms("slab", &w, h, [1.0, 1.0, h], 0x9999_aaaa_bbbb_cccc);
    }

    #[test]
    fn a_boxed_query_of_a_drum_answers_as_its_points() {
        let tol = Tol::witness();
        let real = crate::test_support::seamless_drum::<f64>(1.0, 1.0, tol);
        let boxed = crate::test_support::seamless_drum::<Interval>(1.0, 1.0, tol);
        row(
            "drum",
            &real,
            &boxed,
            [1.0, 1.0, 1.0],
            0xdddd_eeee_ffff_1111,
        );
    }
}
